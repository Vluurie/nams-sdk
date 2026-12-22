//! Animals, riding them, and the manager that brings gone animals back.

#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

use std::marker::PhantomData;
use std::ptr::{NonNull, from_ref};

use nams_sdk_derive::with_unchecked;

use crate::HasVTable;
use crate::bindings::BOOL;
use crate::bindings::Effect::ParticleSocket;
use crate::bindings::Hw::Graphics::AnimalRespawnManager;
use crate::bindings::Hw::{ActEventManager, ActEventType, cVec3};
use crate::bindings::Math::cVec4;
use crate::bindings::cModel::Behavior::BAB::BaAnimal::{BaAnimal, Baa000, Baa010, Baa020};
use crate::bindings::cModel::Behavior::BAB::BehaviorAppBase;
use crate::bindings::cModel::Behavior::BAB::Pl0000::Pl0000;
use crate::bindings::cModel::Behavior::BehaviorFish;
use crate::bindings::cModel::Entity::EntityHandle;
use crate::bindings::cModel::cDmgHitWk;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    AnimalRespawnManager_ClearLists, AnimalRespawnManager_CountBySource,
    AnimalRespawnManager_RegisterTrackedAnimal, BaAnimal_ApplyDamageHit,
    BaAnimal_ClearRideInteractionTarget, BaAnimal_DismountRider, BaAnimal_ShouldIgnoreDamageFrom,
    BaAnimal_SpawnFootstepParticle, Baa000_FindSafeFleeDirectionRaycast, Baa000_InitCorpseState,
    Baa000_IsThreatInViewRange, Baa000_StartFleeFromPosition, Baa000_TurnTowardPoint,
    Baa000_setEscapePos, Baa000_setProwl, Baa010_ApplyRiddenVelocity, Baa010_DismountRider,
    Baa010_SetMoveTargetAndIdleTimer, Pl0000_CanJumpOnAnimal, Pl0000_IsInDieMoveOrStaggerState,
    Pl0000_ProcessForceBreakFree, Pl0000_StartRiding,
};
use crate::bindings::hap::Puid;
use crate::game_globals;
use crate::gameext::act_event::act_event_manager;
use crate::gameext::cobjext::IscObjChild;
use crate::gameext::threads::Scene;

const PROMPT_REACH_SQ: f32 = 5.29;

impl BaAnimal {
    /// Whether a player rides this animal.
    pub fn is_ridden(&self) -> bool {
        self.has_rider.get()
    }

    /// The player riding this animal; `None` when nobody rides it or the rider is gone.
    pub fn rider(&self) -> Option<&Pl0000> {
        if !self.has_rider.get() {
            return None;
        }
        let handle = match self.downcast::<Baa000>() {
            Some(animal) => animal.rider_catch.target_handle,
            None => self.downcast::<Baa010>()?.rider_catch.target_handle,
        };
        handle.get_behavior::<Pl0000>()
    }

    /// Whether this kind of animal can be ridden: `Baa000` and `Baa010` can, `Baa020` cannot.
    pub fn can_be_ridden(&self) -> bool {
        self.downcast::<Baa000>().is_some() || self.downcast::<Baa010>().is_some()
    }

    /// Configured level of this animal.
    pub fn level(&self) -> i32 {
        self.animal_level
    }

    /// Last recorded threat world position tracked by this animal.
    pub fn threat_pos(&self) -> cVec3 {
        self.threat_pos
    }

    /// Whether this animal is currently interacting with a placed feed item.
    pub fn is_feed_interact_active(&self) -> bool {
        self.feed_interact_active.get()
    }

    /// World position of the currently tracked feed item.
    pub fn feed_item_pos(&self) -> cVec3 {
        self.feed_item_pos
    }

    /// Releases any active feed or ride interaction target from the player item manager and resets target fields.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn clear_ride_interaction_target(&mut self, _scene: &mut Scene<'_>) {
        // SAFETY: `self` is a live `BaAnimal` and caller upholds the scene-thread invariant.
        unsafe { BaAnimal_ClearRideInteractionTarget(self) };
    }

    /// Emits footstep particles for active foot sequence flags using terrain `kind`.
    #[with_unchecked]
    pub fn spawn_footstep_particles(&mut self, _scene: &mut Scene<'_>, kind: i32) {
        let f = self.vt().vSpawnFootstepParticles;
        // SAFETY: `self` is a live `BaAnimal`, `f` comes from its own vtable, and caller upholds the thread invariant.
        unsafe { f(self, kind) };
    }

    /// Spawns one footstep particle `call_id` at `bone_id` for `floor_attribute` into `socket`.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn spawn_footstep_particle(
        &mut self,
        _scene: &mut Scene<'_>,
        call_id: i32,
        bone_id: i32,
        floor_attribute: u32,
        socket: &mut ParticleSocket,
    ) {
        // SAFETY: `self` and `socket` are live and caller upholds the scene-thread invariant.
        unsafe { BaAnimal_SpawnFootstepParticle(self, call_id, bone_id, floor_attribute, socket) };
    }

    /// Applies `hit` damage to this animal, optionally showing HUD feedback, and returns whether damage was applied.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn apply_damage_hit(
        &mut self,
        _scene: &mut Scene<'_>,
        hit: &mut cDmgHitWk,
        show_hud: bool,
    ) -> bool {
        // SAFETY: `self` and `hit` are live and caller upholds the scene-thread invariant.
        unsafe { BaAnimal_ApplyDamageHit(self, hit, BOOL::from(show_hud)) }.get()
    }

    /// Whether incoming `hit` should be ignored by this animal.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn should_ignore_damage_from(&self, _scene: &Scene<'_>, hit: &cDmgHitWk) -> bool {
        // SAFETY: `self` and `hit` are live, caller upholds the thread invariant, and the callee only reads them.
        unsafe {
            BaAnimal_ShouldIgnoreDamageFrom(from_ref(self).cast_mut(), from_ref(hit).cast_mut())
        }
        .get()
    }

    /// Dismounts any active rider from this rideable animal, returning `false` when unridden or unrideable.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn dismount_rider(&mut self, _scene: &mut Scene<'_>) -> bool {
        if !self.has_rider.get() || !self.can_be_ridden() {
            return false;
        }
        // SAFETY: `self` is a live rideable `BaAnimal` (`Baa000`/`Baa010`) and caller upholds the thread invariant.
        unsafe { BaAnimal_DismountRider(self) };
        true
    }

    /// Whether this animal is standing on the ground.
    pub fn is_grounded(&self) -> bool {
        self.is_grounded.get()
    }

    /// Current linear velocity vector of this animal.
    pub fn velocity(&self) -> cVec3 {
        self.velocity
    }

    /// Sets the linear velocity vector of this animal.
    pub fn set_velocity(&mut self, velocity: cVec3) {
        self.velocity = velocity;
    }

    /// Whether gravity simulation is currently disabled on this animal.
    pub fn is_gravity_disabled(&self) -> bool {
        self.disable_gravity.get()
    }

    /// Enables or disables gravity simulation on this animal.
    pub fn set_gravity_disabled(&mut self, disabled: bool) {
        self.disable_gravity = BOOL::from(disabled);
    }

    /// Current mesh fade alpha applied to this animal.
    pub fn mesh_fade_alpha(&self) -> f32 {
        self.mesh_fade_alpha
    }
}

impl Baa000 {
    /// Starts fleeing away from `threat_pos`, stepping the shared RNG once; returns false when `threat_pos` is not finite.
    #[allow(deprecated)]
    pub fn start_flee_from(&mut self, threat_pos: cVec3) -> bool {
        if !threat_pos.is_finite() {
            return false;
        }
        let mut pos = cVec4::new(threat_pos.x, threat_pos.y, threat_pos.z, 1.0);
        // SAFETY: `self` is a live `Baa000` and `pos` is a local vector the callee only reads.
        unsafe { Baa000_StartFleeFromPosition(self, &mut pos) };
        true
    }

    /// Transitions this boar into its corpse state, clearing ride interaction and updating animations.
    #[allow(deprecated)]
    pub fn init_corpse_state(&mut self) {
        // SAFETY: `self` is a live `Baa000`, exclusively borrowed for the call.
        unsafe { Baa000_InitCorpseState(self) };
    }

    /// Refreshes the nearest player or buddy threat handle and reports whether it lies within the 120-degree front cone, 3 world units vertically, and 15 world units distance.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn is_threat_in_view_range(&mut self, _scene: &Scene<'_>) -> bool {
        // SAFETY: `self` is exclusively borrowed and `&Scene` prevents concurrent entity mutations during threat lookup.
        unsafe { Baa000_IsThreatInViewRange(self) }.get()
    }

    /// Sets this boar's scripted escape destination `pos` and enters its escape state; false when `pos` is not finite.
    #[allow(deprecated)]
    pub fn set_escape_pos(&mut self, pos: cVec3) -> bool {
        if !pos.is_finite() {
            return false;
        }
        let mut target = cVec4::new(pos.x, pos.y, pos.z, 1.0);
        // SAFETY: `self` is a live `Baa000` and `target` is a local vector the callee only reads.
        unsafe { Baa000_setEscapePos(self, &mut target) };
        true
    }

    /// Enables prowl mode on this boar and resets it to its neutral state.
    #[allow(deprecated)]
    pub fn set_prowl(&mut self) {
        // SAFETY: `self` is a live `Baa000`, exclusively borrowed for the call.
        unsafe { Baa000_setProwl(self) };
    }

    /// Rotates this boar's yaw toward `target` using `rate` and `max_step` radians; false when any input is not finite.
    #[allow(deprecated)]
    pub fn turn_toward_point(&mut self, target: cVec3, rate: f32, max_step: f32) -> bool {
        if !(target.is_finite() && rate.is_finite() && max_step.is_finite()) {
            return false;
        }
        let mut pos = cVec4::new(target.x, target.y, target.z, 1.0);
        // SAFETY: `self` is a live `Baa000` and `pos` is a local vector the callee only reads.
        unsafe { Baa000_TurnTowardPoint(self, &mut pos, rate, max_step) };
        true
    }

    /// Raycasts 15 world units along `dir` from `start_pos` (recursing if blocked) to find a safe flee destination; `None` on non-finite inputs or failure.
    #[allow(deprecated)]
    pub fn find_safe_flee_position(
        &mut self,
        _scene: &Scene<'_>,
        start_pos: cVec3,
        dir: cVec3,
    ) -> Option<cVec3> {
        if !(start_pos.is_finite() && dir.is_finite()) {
            return None;
        }
        let mut out_pos = cVec4::zero();
        let mut start = cVec4::new(start_pos.x, start_pos.y, start_pos.z, 1.0);
        let mut direction = cVec4::new(dir.x, dir.y, dir.z, 0.0);
        // SAFETY: `self` is exclusively borrowed and `&Scene` protects world collision raycasts.
        let ok = unsafe {
            Baa000_FindSafeFleeDirectionRaycast(self, &mut out_pos, &mut start, &mut direction)
        }
        .get();
        ok.then(|| out_pos.into())
    }
}

impl Baa010 {
    /// Sets this moose's movement destination to `target` and rolls a fresh idle duration (250..320 frames) via RNG; false when `target` is not finite.
    #[allow(deprecated)]
    pub fn set_move_target(&mut self, target: cVec3) -> bool {
        if !target.is_finite() {
            return false;
        }
        let mut pos = cVec4::new(target.x, target.y, target.z, 1.0);
        // SAFETY: `self` is a live `Baa010` and `pos` is a local vector the callee only reads.
        unsafe { Baa010_SetMoveTargetAndIdleTimer(self, &mut pos) };
        true
    }

    /// Dismounts any rider from this moose and runs moose-specific dismount cleanup.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn dismount_rider(&mut self, _scene: &mut Scene<'_>) {
        // SAFETY: `self` is a live `Baa010` and caller upholds the scene-thread invariant.
        unsafe { Baa010_DismountRider(self) };
    }

    /// Applies forward ridden velocity at `speed` with optional immediate speed snap or fast damping; false when `speed` is not finite.
    #[allow(deprecated)]
    pub fn apply_ridden_velocity(&mut self, speed: f32, instant: bool, fast_damp: bool) -> bool {
        if !speed.is_finite() {
            return false;
        }
        // SAFETY: `self` is a live `Baa010`, exclusively borrowed for the call.
        unsafe {
            Baa010_ApplyRiddenVelocity(self, speed, i32::from(instant), i32::from(fast_damp));
        }
        true
    }
}

impl Baa000 {
    /// Applies forward ridden velocity at `speed` with optional immediate speed snap or fast damping; false when `speed` is not finite.
    #[allow(deprecated)]
    pub fn apply_ridden_velocity(&mut self, speed: f32, instant: bool, fast_damp: bool) -> bool {
        if !speed.is_finite() {
            return false;
        }
        // SAFETY: `Baa000` and `Baa010` share the same `BaAnimal` base and `rider_catch` layout.
        unsafe {
            Baa010_ApplyRiddenVelocity(
                (self as *mut Baa000).cast(),
                speed,
                i32::from(instant),
                i32::from(fast_damp),
            );
        }
        true
    }
}

impl Baa020 {
    /// Whether this bird acts as the leader of its flock.
    pub fn is_flock_leader(&self) -> bool {
        self.is_flock_leader.get()
    }

    /// Number of flock members configured on this bird leader, clamped to the handle array length.
    pub fn flock_member_count(&self) -> usize {
        usize::try_from(self.flock_member_count)
            .unwrap_or(0)
            .min(self.flock_handles.len())
    }

    /// Slice of registered flock member handles tracked by this bird leader.
    pub fn flock_handles(&self) -> &[EntityHandle] {
        &self.flock_handles[..self.flock_member_count()]
    }

    /// Current flight speed of this bird.
    pub fn fly_speed(&self) -> f32 {
        self.fly_speed
    }

    /// Current world-space flight direction vector of this bird.
    pub fn fly_direction(&self) -> cVec3 {
        self.fly_direction
    }

    /// Normalized progress along this bird's flight route curve.
    pub fn fly_curve_progress(&self) -> f32 {
        self.fly_curve_progress
    }

    /// Route action identifier followed by this bird.
    pub fn route_puid(&self) -> Puid {
        self.route_puid.clone()
    }
}

impl Pl0000 {
    /// Whether this player rides an animal or another mount.
    pub fn is_riding(&self) -> bool {
        self.riding.get()
    }

    /// The object this player rides, an animal or an enemy; `None` when not riding or once the mount is gone.
    pub fn mount(&self) -> Option<&BehaviorAppBase> {
        if !self.riding.get() {
            return None;
        }
        self.ex_catch.target_handle.get_behavior::<BehaviorAppBase>()
    }

    /// The animal this player rides; `None` when not riding, when the mount is not an animal or once it is gone.
    pub fn ridden_animal(&self) -> Option<&BaAnimal> {
        if !self.riding.get() {
            return None;
        }
        self.ex_catch.target_handle.get_behavior::<BaAnimal>()
    }

    /// Whether this is the player the user controls, the only one ride prompts and act events act on.
    pub fn is_controlled_player(&self) -> bool {
        game_globals()
            .DAT_handle_controlled_player
            .get_entity()
            .is_some_and(|entity| from_ref(entity) == self.entity_info.cast_const())
    }

    /// Puts this player on the animal `animal` names at once, skipping the jump, when its ride prompt could be taken now: the controlled player, alive, on the ground, free to interact, not staggering or dying, not riding, within 2.3 m across the ground of the animal's root bone (times a `Baa000`'s height scale), act events running; the animal alive, unridden and rideable, whatever it is doing; false and nothing happens otherwise; can step the main RNG.
    #[allow(deprecated)]
    pub fn ride(&mut self, animal: EntityHandle) -> bool {
        let Some(animal) = animal.get_behavior::<BaAnimal>() else {
            return false;
        };
        if self.riding.get()
            || animal.has_rider.get()
            || !animal.can_be_ridden()
            || !animal.is_alive()
            || !self.is_controlled_player()
            || ActEventManager::blocked()
            || !act_event_manager().considers(ActEventType::JumpOnAnimal)
        {
            return false;
        }
        let Some(root) = animal.modelInfoExt.get_bone(0).map(|bone| bone.get_pos()) else {
            return false;
        };
        let reach = if animal.downcast::<Baa000>().is_some() {
            let scale = animal.model_transform_0x10.scale.y;
            scale * scale * PROMPT_REACH_SQ
        } else {
            PROMPT_REACH_SQ
        };
        let pos = self.model_transform_0x10.position;
        let ground_root = cVec3::new(root.x, 0.0, root.z);
        if ground_root.squared_distance_to(&cVec3::new(pos.x, 0.0, pos.z)) > reach {
            return false;
        }
        let mount = animal.entity_info;
        if mount.is_null() {
            return false;
        }
        // SAFETY: `self` is a live player and `mount` the entity of the live `animal`; the callee only reads both.
        if !unsafe { Pl0000_CanJumpOnAnimal(self, mount) }.get() {
            return false;
        }
        // SAFETY: `self` is a live player; the callee only reads its state.
        if unsafe { Pl0000_IsInDieMoveOrStaggerState(self) }.get() {
            return false;
        }
        // SAFETY: `self` is live and exclusively borrowed, `mount` is the entity of a live animal whose reference is not used past this point, and the checks above are the ones the ride prompt makes before the player jumps on.
        unsafe { Pl0000_StartRiding(self, mount) };
        self.riding.get()
    }

    /// Gets off the mount as the interact button does: the player jumps off at the mount's back and the mount is released, an enemy mount waiting out its ride cooldown; false and nothing happens when not riding; can step the main RNG.
    #[allow(deprecated)]
    pub fn dismount(&mut self) -> bool {
        if !self.riding.get() {
            return false;
        }
        // SAFETY: `self` is a live player, exclusively borrowed; the callee resolves the mount through its handle and skips it once it is gone.
        unsafe { Pl0000_ProcessForceBreakFree(self, BOOL::TRUE) };
        true
    }
}

/// Read view of the animal respawn manager, valid while the scene token is borrowed.
#[derive(Clone, Copy)]
pub struct AnimalRespawnRef<'t> {
    ptr: NonNull<AnimalRespawnManager>,
    _token: PhantomData<&'t ()>,
}

impl<'t> AnimalRespawnRef<'t> {
    /// Borrows the animal respawn manager for reading on the scene thread.
    pub fn of(_scene: &'t Scene<'_>) -> Self {
        Self {
            ptr: NonNull::from(&*game_globals().g_AnimalRespawn),
            _token: PhantomData,
        }
    }

    /// How many animals spawned by `source`, a layout entry or a spawner action, the manager watches alive or waits to bring back; 0 before it starts or for an unset puid.
    #[allow(deprecated)]
    pub fn count_from(self, source: &Puid) -> u32 {
        let mut key = source.clone();
        // SAFETY: the callee takes the manager's own lock and only reads `key`.
        let count = unsafe { AnimalRespawnManager_CountBySource(self.ptr.as_ptr(), &mut key) };
        u32::try_from(count).unwrap_or(0)
    }
}

/// Write view of the animal respawn manager, valid while the scene token is borrowed exclusively.
pub struct AnimalRespawnMut<'t> {
    ptr: NonNull<AnimalRespawnManager>,
    _token: PhantomData<&'t mut ()>,
}

impl<'t> AnimalRespawnMut<'t> {
    /// Borrows the animal respawn manager for changes on the scene thread.
    pub fn of(_scene: &'t mut Scene<'_>) -> Self {
        Self {
            ptr: NonNull::from(&mut *game_globals().g_AnimalRespawn),
            _token: PhantomData,
        }
    }

    /// A read view that cannot outlive this write view.
    pub fn as_ref(&self) -> AnimalRespawnRef<'_> {
        AnimalRespawnRef {
            ptr: self.ptr,
            _token: PhantomData,
        }
    }

    /// Forgets every watched animal and every pending respawn: animals already gone stay gone, and living ones are not brought back once they are gone.
    #[allow(deprecated)]
    pub fn forget_all(&mut self) {
        // SAFETY: `&mut Scene` keeps the other tasks and the lanes, the manager's only other users, from running; the callee skips lists that were never set up.
        unsafe { AnimalRespawnManager_ClearLists(self.ptr.as_ptr()) };
    }

    /// Registers `handle` with the animal respawn manager when it resolves to a `BaAnimal`, returning `true` if tracked.
    pub fn register_tracked(&mut self, handle: EntityHandle) -> bool {
        // SAFETY: `&mut Scene` guarantees exclusive scene-thread access to the respawn manager.
        unsafe { self.ptr.as_mut().register_tracked_unchecked(handle) }
    }
}

impl AnimalRespawnManager {
    /// Registers `handle` with this animal respawn manager without a scene token.
    ///
    /// # Safety
    /// Caller must run on the scene thread or a gameplay lane where the manager's internal lock synchronizes access.
    #[doc(hidden)]
    #[allow(deprecated)]
    pub unsafe fn register_tracked_unchecked(&mut self, mut handle: EntityHandle) -> bool {
        // SAFETY: `self` is a live `AnimalRespawnManager` and `baa_handle` points to a valid handle.
        unsafe { AnimalRespawnManager_RegisterTrackedAnimal(self, &mut handle) }.get()
    }
}

impl BehaviorFish {
    /// Anchor entity handle bound to this swimming fish, or `None` when unset.
    pub fn anchor_entity_handle(&self) -> Option<EntityHandle> {
        self.anchor_entity_handle
            .is_some()
            .then_some(self.anchor_entity_handle)
    }

    /// Child entity handle linked to this swimming fish, or `None` when unset.
    pub fn child_entity_handle(&self) -> Option<EntityHandle> {
        self.child_entity_handle
            .is_some()
            .then_some(self.child_entity_handle)
    }

    /// Current swimming velocity vector of this fish.
    pub fn velocity(&self) -> cVec3 {
        self.velocity
    }

    /// Remaining swim lifetime timer on this fish.
    pub fn swim_lifetime_timer(&self) -> f32 {
        self.swim_lifetime_timer
    }
}
