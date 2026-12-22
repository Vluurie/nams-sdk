//! Weapons.
//!
//! `BehaviorWeapon` is the class of a character's weapon. It is built on `BehaviorAppBase` and is
//! an object of its own: a `Pl0000` holds the handles of its weapons in five weapon slots, and next
//! to each weapon a `BehaviorWpParent`, a second object the weapon hangs on while it is drawn.
//! Sheathed, a weapon sits on a bone of its owner. Drawn, it follows its parent, the parent
//! follows its owner's root, and the weapon plays on its own animation manager the clip named like
//! the owner's current clip; except for 9S it follows only while the two names match.

use std::ptr::{from_ref, null_mut};

use nams_sdk_derive::with_unchecked;

use crate::CCharArrayExt;
use crate::bindings::BOOL;
use crate::bindings::Math::Matrix4x4f;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    BehaviorWeapon_DetachFromOwnerHands, BehaviorWeapon_EmitDisappearEffect,
    BehaviorWeapon_EndFlyToPoint, BehaviorWeapon_EndLaunch, BehaviorWeapon_EndThrow,
    BehaviorWeapon_HideWithParticle, BehaviorWeapon_IsHeldOrTransitioning,
    BehaviorWeapon_IsMaxCharged, BehaviorWeapon_PlayIdleMotion, BehaviorWeapon_ReleaseThrow,
    BehaviorWeapon_SetRootMotionXzScale, BehaviorWeapon_ShowWithParticle,
    BehaviorWeapon_StartFlyToPoint, BehaviorWeapon_StartLaunch, BehaviorWeapon_StartThrow,
    ExWeaponInfo_AdvanceMuzzle, ExWeaponInfo_AllocSpawnedEntityArray,
    ExWeaponInfo_DestroySpawnedEntities, ExWeaponInfo_DetachBullets,
    ExWeaponInfo_EmitMuzzleEffect, ExWeaponInfo_GetCurrentMuzzle,
    ExWeaponInfo_RegisterSpawnedEntity, ExWeaponInfo_ScheduleSpawnedBulletsDespawn,
    ExWeaponInfo_TransformSpawnedEntities, ExWeaponInfo_TransformSpawnedEntitiesByMatrix,
    GetObjIdByWeaponId, GetWeaponLevelParams, HasWeaponTrait, RollWeaponDamage,
};
use crate::bindings::{
    Hw::{SaveData::EWeapon, cVec3},
    app::Enums::eObj,
    cModel::{
        Behavior::{
            BAB::{WeaponParamLevel, WeaponParamTable},
            BehaviorWeapon, BehaviorWpParent, Entity,
        },
        BehaviorEx::{ExAtkCombo, ExWeaponInfo, ExWeaponMuzzleSlot},
        DmgWkDamageType,
        Entity::EntityHandle,
    },
};
use crate::game_globals;
use crate::gameext::threads::Scene;
use crate::zeroed_unchecked;

impl BehaviorWeapon {
    /// Whether the weapon is flying toward a world point on its own.
    pub fn is_flying_to_point(&self) -> bool {
        self.fly_to_point_active.get()
    }

    /// Sends the weapon flying toward the world position `target`, a tenth of the remaining distance per update, until [`Self::end_fly_to_point`].
    #[allow(deprecated)]
    pub fn start_fly_to_point(&mut self, mut target: cVec3) {
        // SAFETY: `self` is a live `BehaviorWeapon` and `target` is a local the call copies.
        unsafe { BehaviorWeapon_StartFlyToPoint(self, &mut target) }
    }

    /// Stops a flight to a point and puts the weapon away with the disappear effect.
    #[allow(deprecated)]
    pub fn end_fly_to_point(&mut self) {
        // SAFETY: `self` is a live `BehaviorWeapon`.
        unsafe { BehaviorWeapon_EndFlyToPoint(self) }
    }

    /// World position the weapon flies toward while flying to a point, and the point it started from while launched.
    pub fn flight_anchor_pos(&self) -> cVec3 {
        self.flight_anchor_pos
    }

    /// Whether the weapon was launched in a straight line and has not landed yet.
    pub fn is_launched(&self) -> bool {
        self.launch_active.get()
    }

    /// Launches the weapon in a straight line along `dir`, normalized and, with a `Pl0000` owner, transformed by that owner's matrix.
    #[allow(deprecated)]
    pub fn launch(&mut self, mut dir: cVec3) {
        // SAFETY: `self` is a live `BehaviorWeapon` and `dir` is a local the call copies.
        unsafe { BehaviorWeapon_StartLaunch(self, &mut dir) }
    }

    /// Ends a launch and plays the disappear effect.
    #[allow(deprecated)]
    pub fn end_launch(&mut self) {
        // SAFETY: `self` is a live `BehaviorWeapon`.
        unsafe { BehaviorWeapon_EndLaunch(self) }
    }

    /// Direction a launched weapon moves along from its start point, in world units per time-scaled frame; `None` while it is not launched.
    pub fn launch_dir(&self) -> Option<cVec3> {
        self.launch_active.get().then_some(self.launch_dir)
    }

    /// Whether the weapon is in a throw.
    pub fn is_thrown(&self) -> bool {
        self.throw_active.get()
    }

    /// Starts a throw, with the weapon moving to its hold position beside its owner; does nothing when the owner is not a `Pl0000`.
    #[allow(deprecated)]
    pub fn start_throw(&mut self) {
        // SAFETY: `self` is a live `BehaviorWeapon`.
        unsafe { BehaviorWeapon_StartThrow(self) }
    }

    /// Releases a throw at `target` or with no target, `variant` 0 and any other value choosing two different release stages; acts only in the throw's hold stage.
    #[allow(deprecated)]
    pub fn release_throw(&mut self, target: Option<&mut Entity>, variant: u32) {
        let target = target.map_or(null_mut(), |target| &raw mut *target);
        // SAFETY: `self` is a live `BehaviorWeapon` and `target` is a live `Entity` or null, which the call checks.
        unsafe { BehaviorWeapon_ReleaseThrow(self, target, variant) }
    }

    /// Ends a throw, plays the disappear effect and stops the throw loop sound.
    #[allow(deprecated)]
    pub fn end_throw(&mut self) {
        // SAFETY: `self` is a live `BehaviorWeapon`.
        unsafe { BehaviorWeapon_EndThrow(self) }
    }

    /// Time-scaled frames left in the current throw stage before the throw ends, reloaded with a new value at the start of each stage; `None` while the weapon is not thrown.
    pub fn throw_frames_left(&self) -> Option<f32> {
        self.throw_active.get().then_some(self.throw_timer)
    }

    /// Handle of the entity a released throw homes on; reset while the throw has no target.
    pub fn throw_target(&self) -> EntityHandle {
        self.throw_target_handle
    }

    /// Plays the effect and sound of the weapon vanishing where it is and removes its clip's effects; from object id `wp0800` up it only removes the clip's effects.
    #[allow(deprecated)]
    pub fn emit_disappear_effect(&mut self) {
        // SAFETY: `self` is a live `BehaviorWeapon`.
        unsafe { BehaviorWeapon_EmitDisappearEffect(self) }
    }

    /// Weapon updates left while a weapon that was just put away vanishes, with its normal update paused; counts update calls, not seconds and not time-scaled frames.
    pub fn disappear_frames_left(&self) -> f32 {
        self.disappear_timer
    }

    /// Factor on the sideways and forward movement of the weapon's own clip, 1.0 = unscaled.
    pub fn root_motion_xz_scale(&self) -> f32 {
        self.root_motion_xz_scale
    }

    /// Seconds the root motion scale holds before it goes back to 1.0, counted down by the weapon's scaled frame time.
    pub fn root_motion_xz_scale_secs(&self) -> f32 {
        self.root_motion_xz_scale_secs
    }

    /// Scales the sideways and forward movement of the weapon's own clip by `scale` for `hold_secs` seconds, clamped at zero, after which it goes back to 1.0.
    #[allow(deprecated)]
    pub fn set_root_motion_xz_scale(&mut self, scale: f32, hold_secs: f32) {
        // SAFETY: `self` is a live `BehaviorWeapon`.
        unsafe { BehaviorWeapon_SetRootMotionXzScale(self, scale, hold_secs.max(0.0)) }
    }

    /// Handle of the character owning this weapon.
    pub fn owner_handle(&self) -> EntityHandle {
        self.owning_player_handle
    }

    /// Handle of the weapon parent entity this weapon follows while drawn.
    pub fn parent_handle(&self) -> EntityHandle {
        self.parent_handle
    }

    /// Weapon slot index assigned by the owning character.
    pub fn weapon_slot_index(&self) -> i32 {
        self.weapon_slot_index
    }

    /// Weapon table identifier of this weapon.
    pub fn weapon_id(&self) -> i32 {
        self.weaponId
    }

    /// Whether the weapon is currently attached to its owner's hands.
    pub fn is_attached_to_owner_hands(&self) -> bool {
        self.attached_to_owner_hands.get()
    }

    /// Whether the weapon is playing its idle motion.
    pub fn is_playing_idle_motion(&self) -> bool {
        self.is_playing_idle_motion.get()
    }

    /// Whether following the parent entity transform is suppressed.
    pub fn suppress_follow(&self) -> bool {
        self.suppress_follow.get()
    }

    /// Enables or suppresses following the parent entity transform.
    pub fn set_suppress_follow(&mut self, suppress: bool) {
        self.suppress_follow = BOOL::from(suppress);
    }

    /// Current charge level of the weapon.
    pub fn charge_level(&self) -> i32 {
        self.chargeLevel
    }

    /// Elapsed skill charge timer in seconds.
    pub fn skill_charge_timer(&self) -> f32 {
        self.skill_charge_timer
    }

    /// Flat attack power bonus added to hits from this weapon.
    pub fn flat_damage_bonus(&self) -> i32 {
        self.flat_damage_bonus
    }

    /// Sets the flat attack power bonus added to hits from this weapon.
    pub fn set_flat_damage_bonus(&mut self, bonus: i32) {
        self.flat_damage_bonus = bonus;
    }

    /// Damage multiplier applied to hits from this weapon.
    pub fn damage_multiplier(&self) -> f32 {
        self.damage_multiplier
    }

    /// Sets the damage multiplier applied to hits from this weapon.
    pub fn set_damage_multiplier(&mut self, multiplier: f32) {
        self.damage_multiplier = multiplier;
    }

    /// Fire rate multiplier of this weapon.
    pub fn fire_rate_scale(&self) -> f32 {
        self.fire_rate_scale
    }

    /// Sets the fire rate multiplier of this weapon, clamped at zero.
    pub fn set_fire_rate_scale(&mut self, scale: f32) {
        self.fire_rate_scale = scale.max(0.0);
    }

    /// Shots remaining in the current clip.
    pub fn clip_ammo_remaining(&self) -> i32 {
        self.clip_ammo_remaining
    }

    /// Sets the shots remaining in the current clip, clamped at zero.
    pub fn set_clip_ammo_remaining(&mut self, ammo: i32) {
        self.clip_ammo_remaining = ammo.max(0);
    }

    /// Maximum shots held by one clip.
    pub fn clip_ammo_capacity(&self) -> i32 {
        self.clip_ammo_capacity
    }

    /// Total reserve ammunition remaining.
    pub fn total_ammo_remaining(&self) -> i32 {
        self.total_ammo_remaining
    }

    /// Sets the total reserve ammunition remaining, clamped at zero.
    pub fn set_total_ammo_remaining(&mut self, ammo: i32) {
        self.total_ammo_remaining = ammo.max(0);
    }

    /// Remaining shot cooldown timer in frames.
    pub fn shot_cooldown_timer(&self) -> f32 {
        self.shot_cooldown_timer
    }

    /// World position of the floating sheathed weapon.
    pub fn floating_pos(&self) -> cVec3 {
        self.floating_pos
    }

    /// Euler angles of the floating sheathed weapon.
    pub fn floating_euler(&self) -> cVec3 {
        self.floating_euler
    }

    /// Remaining hover timer during a thrown weapon's airborne hold phase.
    pub fn thrown_hover_timer(&self) -> f32 {
        self.thrown_hover_timer
    }

    /// Target world position toward which a thrown weapon flies.
    pub fn thrown_flight_target_pos(&self) -> cVec3 {
        self.thrown_flight_target_pos.into()
    }

    /// Current world-space flight velocity vector of a thrown weapon.
    pub fn thrown_flight_vel(&self) -> cVec3 {
        self.thrown_flight_vel
    }

    /// Accumulated spin angle in radians for a thrown weapon.
    pub fn thrown_spin_angle(&self) -> f32 {
        self.thrown_spin_angle
    }

    /// Whether the sheathed floating weapon currently has its rotation interpolation boost active.
    pub fn is_floating_lerp_boost_active(&self) -> bool {
        self.floating_lerp_boost_active.get()
    }

    /// Whether the weapon mesh display is enabled.
    pub fn is_display_enabled(&self) -> bool {
        self.is_display_enabled.get()
    }

    /// Enables or hides the weapon mesh display.
    pub fn set_display_enabled(&mut self, enabled: bool) {
        self.is_display_enabled = BOOL::from(enabled);
    }

    /// Whether the status visual effect attached to this weapon is active.
    pub fn is_status_fx_active(&self) -> bool {
        self.is_status_fx_active.get()
    }

    /// Embedded weapon metadata extension.
    pub fn weapon_info(&self) -> &ExWeaponInfo {
        &self.ex_weapon_info
    }

    /// Mutable embedded weapon metadata extension.
    pub fn weapon_info_mut(&mut self) -> &mut ExWeaponInfo {
        &mut self.ex_weapon_info
    }

    /// Embedded attack combo state of this weapon.
    pub fn attack_combo(&self) -> &ExAtkCombo {
        &self.ExAtkCombo_1
    }

    /// Mutable embedded attack combo state of this weapon.
    pub fn attack_combo_mut(&mut self) -> &mut ExAtkCombo {
        &mut self.ExAtkCombo_1
    }

    /// Clears particle-hide state and emits the appear particle matching this weapon's category when owned by a `Pl0000`.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn show_with_particle(&mut self, _scene: &mut Scene<'_>) {
        // SAFETY: `self` is a live `BehaviorWeapon` on the scene thread; the callee updates hide state and emits VFX.
        unsafe { BehaviorWeapon_ShowWithParticle(self) };
    }

    /// Marks the weapon hidden with particles, emits the vanish effect for its category, and fades out any floating aura.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn hide_with_particle(&mut self, _scene: &mut Scene<'_>) {
        // SAFETY: `self` is a live `BehaviorWeapon` on the scene thread; the callee updates hide state and emits VFX.
        unsafe { BehaviorWeapon_HideWithParticle(self) };
    }

    /// Whether the weapon is attached to its owner's hands or still transitioning out of a hand hold.
    #[allow(deprecated)]
    pub fn is_held_or_transitioning(&self) -> bool {
        // SAFETY: `self` is a live `BehaviorWeapon` and the callee only reads hand-attachment state fields.
        unsafe { BehaviorWeapon_IsHeldOrTransitioning((&raw const *self).cast_mut()) }.get()
    }

    /// Detaches this weapon from its owner's hands, resetting bone flags and idle animation when attached or when `force` is true.
    #[allow(deprecated)]
    pub fn detach_from_owner_hands(&mut self, force: bool) {
        // SAFETY: `self` is a live `BehaviorWeapon`; the callee resolves its owner handle and detaches hand bones.
        unsafe { BehaviorWeapon_DetachFromOwnerHands(self, BOOL::from(force)) };
    }

    /// Plays this weapon's idle motion according to its model category and owner state.
    #[allow(deprecated)]
    pub fn play_idle_motion(&mut self) {
        unsafe { BehaviorWeapon_PlayIdleMotion(self) };
    }

    /// Whether this weapon has reached its maximum charge level.
    #[allow(deprecated)]
    pub fn is_max_charged(&self) -> bool {
        // SAFETY: `self` is a live `BehaviorWeapon` and the callee only reads its charge level field.
        unsafe { BehaviorWeapon_IsMaxCharged(from_ref(self).cast_mut()) }.get()
    }
}

impl WeaponParamTable {
    /// Weapon stat parameters for `obj_id` at 1-based `weapon_level` (clamped to 1..=4), or `None` when not found.
    #[allow(deprecated)]
    pub fn level_params(&self, obj_id: eObj, weapon_level: i32) -> Option<WeaponParamLevel> {
        // SAFETY: `WeaponParamLevel` is a POD struct populated by `GetWeaponLevelParams`.
        let mut out: WeaponParamLevel = unsafe { zeroed_unchecked() };
        // SAFETY: `self` is a live `WeaponParamTable` and the callee only reads its entries.
        let found = unsafe {
            GetWeaponLevelParams(
                from_ref(self).cast_mut(),
                &mut out,
                u32::from(obj_id) as i32,
                weapon_level,
            )
        }
        .get();
        found.then_some(out)
    }

    /// Whether weapon `weapon_id` has trait `trait_id`, optionally requiring the weapon to be upgraded to max level.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn has_weapon_trait(
        &self,
        _scene: &Scene<'_>,
        weapon_id: i32,
        trait_id: i32,
        require_max_level: bool,
    ) -> bool {
        if require_max_level && game_globals().P_PLAYER_INVENTORY.is_null() {
            return false;
        }
        // SAFETY: caller upholds the scene-thread invariant and inventory is verified non-null when required.
        unsafe {
            HasWeaponTrait(
                from_ref(self).cast_mut(),
                weapon_id,
                trait_id,
                i32::from(require_max_level),
            )
        }
        .get()
    }
}

impl BehaviorWpParent {
    /// Handle of the character owning this weapon parent.
    pub fn owner_handle(&self) -> EntityHandle {
        self.owning_player_handle
    }

    /// Handle of the entity whose lock-on direction this weapon parent faces.
    pub fn lockon_source_handle(&self) -> EntityHandle {
        self.lockon_source_handle
    }

    /// Sets the entity handle whose lock-on direction this weapon parent faces.
    pub fn set_lockon_source_handle(&mut self, handle: EntityHandle) {
        self.lockon_source_handle = handle;
    }

    /// Whether this weapon parent follows its owner's transform.
    pub fn is_following_owner(&self) -> bool {
        self.follow_owner.get()
    }

    /// Enables or disables following the owner's transform.
    pub fn set_follow_owner(&mut self, follow: bool) {
        self.follow_owner = BOOL::from(follow);
    }

    /// Whether this weapon parent rotates to face the active lock-on target.
    pub fn faces_lockon(&self) -> bool {
        self.face_lockon.get()
    }

    /// Enables or disables rotating toward the active lock-on target.
    pub fn set_face_lockon(&mut self, face: bool) {
        self.face_lockon = BOOL::from(face);
    }
}

/// Resolves the model object id for weapon `weapon` from the weapon info table, or `None` when not found.
#[with_unchecked]
#[allow(deprecated)]
pub fn weapon_obj_id(_scene: &Scene<'_>, weapon: EWeapon) -> Option<eObj> {
    // SAFETY: `WEAPON_INFO_TABLE` is live on the scene thread and the callee only reads its entries.
    let obj_id = unsafe { GetObjIdByWeaponId(game_globals().WEAPON_INFO_TABLE.as_ptr(), weapon) };
    (obj_id != eObj::OBJ_INVALID).then_some(obj_id)
}

/// Rolls one damage value for `weapon_id` from its unlocked level and kill-count traits, advancing the shared RNG; returns `0` when inventory or weapon entry is absent.
#[with_unchecked]
#[allow(deprecated)]
pub fn roll_weapon_damage(_scene: &mut Scene<'_>, weapon_id: i32) -> i32 {
    if game_globals().P_PLAYER_INVENTORY.is_null() {
        return 0;
    }
    // SAFETY: `P_PLAYER_INVENTORY` was checked non-null and `WEAPON_PARAM_TABLE` is live on the scene thread.
    unsafe { RollWeaponDamage(game_globals().WEAPON_PARAM_TABLE.as_ptr(), weapon_id) }
}

impl ExWeaponInfo {
    /// Weapon type category code from the weapon configuration.
    pub fn weapon_type(&self) -> i32 {
        self.weapon_type
    }

    /// Default hit reaction type from the weapon configuration.
    pub fn reaction_type(&self) -> DmgWkDamageType {
        self.reaction_type
    }

    /// Projectile lifetime in frames.
    pub fn lifetime_frames(&self) -> i32 {
        self.lifetime_frames
    }

    /// Base attack power for level 1.
    pub fn power(&self) -> i32 {
        self.power
    }

    /// Base stun power per hit.
    pub fn stun(&self) -> i32 {
        self.stun
    }

    /// Projectile speed in world units per frame.
    pub fn speed(&self) -> f32 {
        self.speed
    }

    /// Projectile collision radius in world units.
    pub fn radius(&self) -> f32 {
        self.radius
    }

    /// Explosive blast radius in world units.
    pub fn bomb_radius(&self) -> f32 {
        self.bomb_radius
    }

    /// Delay in frames between consecutive shots.
    pub fn wait_frames(&self) -> i32 {
        self.wait_frames
    }

    /// Shots restored per reload cycle.
    pub fn reload_num(&self) -> i32 {
        self.reload_num
    }

    /// Reload delay in frames.
    pub fn reload_wait(&self) -> i32 {
        self.reload_wait
    }

    /// Maximum total ammo capacity.
    pub fn total_num(&self) -> i32 {
        self.total_num
    }

    /// Attack power values for weapon upgrade levels 1 through 4.
    pub fn level_powers(&self) -> [i32; 4] {
        [self.power, self.power_lv2, self.power_lv3, self.power_lv4]
    }

    /// Charged attack power values for levels 3 and 4.
    pub fn charge_powers(&self) -> [i32; 2] {
        [self.power_chg_lv3, self.power_chg_lv4]
    }

    /// Whether shots require individual trigger presses rather than continuous fire.
    pub fn is_trigger_fire(&self) -> bool {
        self.trig_fire.get()
    }

    /// Whether sight-over targeting is enabled for this weapon.
    pub fn has_sight_over(&self) -> bool {
        self.has_sight_over.get()
    }

    /// Duration in seconds for sight-over targeting.
    pub fn sight_over_secs(&self) -> f32 {
        self.sight_over_secs
    }

    /// Sound event name played on firing, or `None` when not valid UTF-8.
    pub fn fire_se_name(&self) -> Option<&str> {
        self.se_fire_name.to_str().ok()
    }

    /// Number of projectiles fired per trigger or burst.
    pub fn num(&self) -> u32 {
        self.num
    }

    /// Index of the currently selected muzzle slot.
    pub fn active_muzzle_index(&self) -> usize {
        self.active_muzzle_index as usize
    }

    /// All ten configured muzzle slots on this weapon extension.
    pub fn muzzles(&self) -> &[ExWeaponMuzzleSlot; 10] {
        &self.muzzles
    }

    /// Copy of the active muzzle slot when in range and enabled, or `None` otherwise.
    #[allow(deprecated)]
    pub fn current_muzzle(&self) -> Option<ExWeaponMuzzleSlot> {
        if (self.active_muzzle_index as usize) >= self.muzzles.len() {
            return None;
        }
        // SAFETY: `ExWeaponMuzzleSlot` is a POD struct initialized by `GetCurrentMuzzle`.
        let mut slot: ExWeaponMuzzleSlot = unsafe { zeroed_unchecked() };
        // SAFETY: `active_muzzle_index < 10` was checked above and `GetCurrentMuzzle` only reads `self`.
        let ok = unsafe { ExWeaponInfo_GetCurrentMuzzle(from_ref(self).cast_mut(), &mut slot) }
            .get();
        ok.then_some(slot)
    }

    /// Advances `active_muzzle_index` to the next enabled muzzle slot, wrapping around the 10-slot array.
    #[allow(deprecated)]
    pub fn advance_muzzle(&mut self) {
        if (self.active_muzzle_index as usize) >= self.muzzles.len() {
            self.active_muzzle_index = (self.muzzles.len() - 1) as u32;
        }
        // SAFETY: `self` is a valid mutable `ExWeaponInfo` with in-range `active_muzzle_index`.
        unsafe { ExWeaponInfo_AdvanceMuzzle(self) };
    }

    /// Plays the configured fire sound and emits the active muzzle's particle effect on the owner.
    #[allow(deprecated)]
    pub fn emit_muzzle_effect(&mut self, use_core_fallback: bool) {
        if self.owner().is_none() || (self.active_muzzle_index as usize) >= self.muzzles.len() {
            return;
        }
        // SAFETY: `owner()` and `active_muzzle_index < 10` were verified above.
        unsafe { ExWeaponInfo_EmitMuzzleEffect(self, BOOL::from(use_core_fallback)) };
    }

    /// Capacity of the tracked spawned-entity ring buffer.
    pub fn max_spawned_entities(&self) -> usize {
        usize::try_from(self.max_spawned_entities).unwrap_or(0)
    }

    /// Allocates `capacity` tracked spawned-entity handle slots on the scene work heap.
    #[allow(deprecated)]
    pub fn alloc_spawned_entity_slots(&mut self, capacity: i32) -> bool {
        if capacity <= 0 {
            return false;
        }
        // SAFETY: `self` is a valid mutable `ExWeaponInfo` and `g_SceneWorkHeap` is the scene heap.
        unsafe {
            ExWeaponInfo_AllocSpawnedEntityArray(
                self,
                game_globals().g_SceneWorkHeap.as_ptr(),
                capacity,
            )
        }
        .get()
    }

    /// Records `entity` into the next ring-buffer slot, destroying any entity previously stored in that slot.
    #[allow(deprecated)]
    pub fn register_spawned_entity(&mut self, entity: &mut Entity) {
        let cap = self.max_spawned_entities;
        if self.owner().is_none()
            || cap <= 0
            || (cap as usize) > self.spawned_entities.arr.count
            || self.next_spawn_slot < 0
            || self.next_spawn_slot >= cap
        {
            return;
        }
        // SAFETY: `owner()`, handle array length, and `next_spawn_slot` bounds were verified above.
        unsafe { ExWeaponInfo_RegisterSpawnedEntity(self, entity) };
    }

    /// Destroys every live entity currently tracked in this weapon's spawned-entity ring buffer.
    #[allow(deprecated)]
    pub fn destroy_spawned_entities(&mut self) {
        let cap = self.max_spawned_entities;
        if self.owner().is_none() || cap <= 0 || (cap as usize) > self.spawned_entities.arr.count {
            return;
        }
        // SAFETY: `owner()` and handle array bounds were verified above.
        unsafe { ExWeaponInfo_DestroySpawnedEntities(self) };
    }

    /// Applies rotation transform `transform` and resets the model on every live tracked spawned entity.
    #[allow(deprecated)]
    pub fn transform_spawned_entities(&mut self, transform: &Matrix4x4f) {
        let cap = self.max_spawned_entities;
        if cap <= 0 || (cap as usize) > self.spawned_entities.arr.count {
            return;
        }
        // SAFETY: handle array bounds were verified above and the callee only reads `transform`.
        unsafe { ExWeaponInfo_TransformSpawnedEntities(self, from_ref(transform).cast_mut()) };
    }

    /// Applies position transform `matrix` to every live tracked spawned entity.
    #[allow(deprecated)]
    pub fn transform_spawned_entities_by_matrix(&mut self, matrix: &Matrix4x4f) {
        let cap = self.max_spawned_entities;
        if cap <= 0 || (cap as usize) > self.spawned_entities.arr.count {
            return;
        }
        // SAFETY: handle array bounds were verified above and the callee only reads `matrix`.
        unsafe {
            ExWeaponInfo_TransformSpawnedEntitiesByMatrix(self, from_ref(matrix).cast_mut());
        }
    }

    /// Clamps the remaining lifetime of every tracked `BehaviorBullet` around `base_delay` frames.
    #[allow(deprecated)]
    pub fn schedule_spawned_bullets_despawn(&mut self, base_delay: f32) {
        let cap = self.max_spawned_entities;
        if cap <= 0 || (cap as usize) > self.spawned_entities.arr.count {
            return;
        }
        // SAFETY: handle array bounds were verified above.
        unsafe { ExWeaponInfo_ScheduleSpawnedBulletsDespawn(self, base_delay) };
    }

    /// Detaches every live tracked `BehaviorBullet`, zeroing its attachment offsets and extending its lifetime.
    #[allow(deprecated)]
    pub fn detach_bullets(&mut self) {
        let cap = self.max_spawned_entities;
        if cap <= 0 || (cap as usize) > self.spawned_entities.arr.count {
            return;
        }
        // SAFETY: handle array bounds were verified above.
        unsafe { ExWeaponInfo_DetachBullets(self) };
    }
}
