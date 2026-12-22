//! Hacking session state, hacking enemy views, and hacking enemy manager access.
#![deny(unsafe_op_in_unsafe_fn)]

use std::marker::PhantomData;
use std::ptr::{NonNull, from_ref, null_mut};

use nams_sdk_derive::with_unchecked;

use crate::HasVTable;
use crate::bindings::Effect::ParticleSocket;
use crate::bindings::EnemyHacking::{HackingEnemyManager, HackingEnemyManagerImplement};
use crate::bindings::GameGlobals;
use crate::bindings::Hw::cVec3;
use crate::bindings::app::Enums::eObj;
use crate::bindings::cModel::Behavior::BAB::Hacking::{HackingBomb, HackingEnemy};
use crate::bindings::cModel::Behavior::BAB::Player::BehaviorStateFlags;
use crate::bindings::cModel::Behavior::BehaviorHackingGround;
use crate::bindings::cModel::Behavior::BehaviorHackingGroundFlat;
use crate::bindings::cModel::Behavior::Entity;
use crate::bindings::cModel::Entity::EntityHandle;
use crate::bindings::cModel::cDmgHitWk;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    BehaviorHackingGround_EmitHazardParticle, GetHackingEnemyManager,
    HackingEnemy_ApplyPlayerHitstop, HackingEnemy_FireBulletPattern, HackingEnemy_GetTargetPos,
    HackingEnemy_SetTargetHandle, HackingEnemy_UpdateAimDirection, HackingEnemy_disableDamage,
    HackingEnemy_enableDamage, HackingEnemy_setDieRtn, HackingEnemy_updateDeath, isHackingBgObjId,
};
use crate::bindings::hap::HackingState;
use crate::bindings::lib::Game::{GAME_FLAGS_BITS_1, STA_FLAGS_BITS_0};
use crate::gameext::threads::Scene;
use crate::generics::StaticArray;

impl HackingEnemyManager {
    /// Registers `entity` with this hacking enemy manager.
    pub fn register_entity(&mut self, entity: &mut Entity) {
        let f = self.vt().vRegister;
        // SAFETY: `self` is a live `HackingEnemyManager`, `entity` is valid, and `f` comes from its own vtable.
        unsafe { f(self, entity) };
    }
}

impl HackingEnemy {
    /// Triggers the hacking enemy death routine on this enemy.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn set_die_rtn(&mut self, _scene: &mut Scene<'_>) {
        // SAFETY: `self` is a live `HackingEnemy` and `&mut Scene` or caller upholds scene-thread invariants.
        unsafe { HackingEnemy_setDieRtn(self) };
    }

    /// Disables damage reception and displays the shield effect on this hacking enemy.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn disable_damage(&mut self, _scene: &mut Scene<'_>) {
        // SAFETY: `self` is a live `HackingEnemy` and `&mut Scene` or caller upholds scene-thread invariants.
        unsafe { HackingEnemy_disableDamage(self) };
    }

    /// Applies player hitstop freeze frames triggered by `hit` on this hacking enemy.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn apply_player_hitstop(&mut self, _scene: &mut Scene<'_>, hit: &mut cDmgHitWk) {
        // SAFETY: `self` and `hit` are live and `&mut Scene` or caller upholds scene-thread invariants.
        unsafe { HackingEnemy_ApplyPlayerHitstop(self, hit) };
    }

    /// Sets the target entity `handle` and target bone index (`-1` for none) on this hacking enemy.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn set_target_handle(
        &mut self,
        _scene: &mut Scene<'_>,
        mut handle: EntityHandle,
        target_bone_id: i32,
    ) {
        // SAFETY: `self` is a live `HackingEnemy`, `handle` is a valid local, and `&mut Scene` or caller upholds scene-thread invariants.
        unsafe { HackingEnemy_SetTargetHandle(self, &mut handle, target_bone_id) };
    }

    /// Advances the death animation and cleanup sequence on this hacking enemy.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn update_death(&mut self, _scene: &mut Scene<'_>) {
        // SAFETY: `self` is a live `HackingEnemy` and `&mut Scene` or caller upholds scene-thread invariants.
        unsafe { HackingEnemy_updateDeath(self) };
    }

    /// Fires this hacking enemy's configured bullet pattern using `spawn_offset`.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn fire_bullet_pattern(&mut self, _scene: &mut Scene<'_>, mut spawn_offset: cVec3) {
        if !spawn_offset.is_finite() {
            return;
        }
        // SAFETY: `self` is a live `HackingEnemy`, `spawn_offset` is a valid local, and `&mut Scene` or caller upholds scene-thread invariants.
        unsafe { HackingEnemy_FireBulletPattern(self, &mut spawn_offset) };
    }

    /// Updates this hacking enemy's aim direction toward its current target.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn update_aim_direction(&mut self, _scene: &mut Scene<'_>) {
        // SAFETY: `self` is a live `HackingEnemy` and `&mut Scene` or caller upholds scene-thread invariants.
        unsafe { HackingEnemy_UpdateAimDirection(self) };
    }

    /// Resolves the world-space position of this hacking enemy's current target.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn target_pos(&self, _scene: &Scene<'_>) -> cVec3 {
        let mut out = cVec3::ZERO;
        // SAFETY: `self` is a live `HackingEnemy`, `out` is a valid local, and `&Scene` or caller prevents concurrent entity mutation.
        unsafe { HackingEnemy_GetTargetPos(from_ref(self).cast_mut(), &mut out) };
        out
    }

    /// Returns whether `obj_id` is a hacking background object ID.
    #[allow(deprecated)]
    pub fn is_hacking_bg_obj_id(obj_id: eObj) -> bool {
        // SAFETY: pure lookup on `obj_id`.
        unsafe { isHackingBgObjId(obj_id) }
    }
}

const OBJ_HACKING_NON_TARGET_CORE: u32 = 0x40003;
const OBJ_HACKING_BLOCK_A: u32 = 0x40015;
const OBJ_HACKING_NON_TARGET_EMITTER: u32 = 0x40026;
const OBJ_HACKING_DAMAGE_IMMUNE: u32 = 0x40027;
const OBJ_HACKING_DEFENSE_TARGET: u32 = 0x40028;
const OBJ_HACKING_BLOCK_B: u32 = 0x4002b;
const OBJ_HACKING_BLOCK_C: u32 = 0x4002d;

/// Read view of hacking session flags and state, valid while the `Scene` token is borrowed.
#[derive(Clone, Copy)]
pub struct HackingSessionRef<'t> {
    _token: PhantomData<(&'t (), *const ())>,
}

impl<'t> HackingSessionRef<'t> {
    /// Returns a read view of the current hacking session state.
    pub fn get(_scene: &'t Scene<'_>) -> Self {
        Self {
            _token: PhantomData,
        }
    }

    /// Current hacking state machine phase.
    pub fn state(self) -> HackingState {
        // SAFETY: `GameGlobals::ptr()` points to initialized globals and `&Scene` prevents concurrent mutation.
        unsafe { *(*GameGlobals::ptr()).g_HackingState.as_ptr() }
    }

    /// Whether hacking gameplay is currently active.
    pub fn is_gameplay_active(self) -> bool {
        // SAFETY: `GameGlobals::ptr()` points to initialized globals and `&Scene` prevents concurrent mutation.
        unsafe {
            (*(*GameGlobals::ptr()).g_GameFlagSets.as_ptr())
                .GAME_FLAGS_1
                .contains(GAME_FLAGS_BITS_1::GAME_HACKING)
        }
    }

    /// Whether a hacking transition is currently in progress.
    pub fn is_transitioning(self) -> bool {
        // SAFETY: `GameGlobals::ptr()` points to initialized globals and `&Scene` prevents concurrent mutation.
        let flag = unsafe {
            (*(*GameGlobals::ptr()).g_GameFlagSets.as_ptr())
                .STA_FLAGS_0
                .contains(STA_FLAGS_BITS_0::STA_HACKING_TRANSITION)
        };
        flag || self.state() != HackingState::IDLE
    }

    /// Whether hacking gameplay is active or transitioning in or out.
    pub fn is_active_or_transitioning(self) -> bool {
        self.is_gameplay_active() || self.is_transitioning()
    }

    /// Whether the humanoid-hacking game flag is currently set.
    pub fn is_hacking_humanoid(self) -> bool {
        // SAFETY: `GameGlobals::ptr()` points to initialized globals and `&Scene` prevents concurrent mutation.
        unsafe {
            (*(*GameGlobals::ptr()).g_GameFlagSets.as_ptr())
                .GAME_FLAGS_1
                .contains(GAME_FLAGS_BITS_1::GAME_HACKING_HUMANOID)
        }
    }
}

/// Read view of a live `HackingEnemy` behavior, valid while the `Scene` token is borrowed.
#[derive(Clone, Copy)]
pub struct HackingEnemyRef<'t> {
    ptr: NonNull<HackingEnemy>,
    _token: PhantomData<(&'t (), *const ())>,
}

impl<'t> HackingEnemyRef<'t> {
    /// Resolves `handle` to a read view when it points to a live `HackingEnemy`.
    pub fn from_handle(scene: &'t Scene<'_>, handle: EntityHandle) -> Option<Self> {
        let enemy = handle.behavior::<HackingEnemy>(scene)?;
        Some(Self {
            ptr: NonNull::from(enemy),
            _token: PhantomData,
        })
    }

    /// Live entity handle of this hacking enemy, if bound to an entity record.
    pub fn entity_handle(self) -> Option<EntityHandle> {
        // SAFETY: `self.ptr` points to a live `HackingEnemy` for `'t`.
        let entity = unsafe { (&*self.ptr.as_ptr()).entity_info };
        if entity.is_null() {
            return None;
        }
        // SAFETY: `entity` is non-null and lives while the behavior is alive for `'t`.
        let handle = unsafe { (*entity).handle };
        (handle.handle != 0).then_some(handle)
    }

    /// Object identifier of this hacking enemy.
    pub fn obj_id(self) -> eObj {
        // SAFETY: `self.ptr` points to a live `HackingEnemy` for `'t`.
        unsafe { (&*self.ptr.as_ptr()).objID }
    }

    /// Hacking-specific hit point counter.
    pub fn hp(self) -> i32 {
        // SAFETY: `self.ptr` points to a live `HackingEnemy` for `'t`.
        unsafe { (*self.ptr.as_ptr()).hp }
    }

    /// Base behavior health value.
    pub fn health(self) -> i32 {
        // SAFETY: `self.ptr` points to a live `HackingEnemy` for `'t`.
        unsafe { (&*self.ptr.as_ptr()).health }
    }

    /// Whether this hacking enemy has finished model setup and is active.
    pub fn is_active(self) -> bool {
        // SAFETY: `self.ptr` points to a live `HackingEnemy` for `'t`.
        unsafe {
            (&*self.ptr.as_ptr())
                .flag_0x5c0
                .contains(BehaviorStateFlags::IS_ACTIVE)
        }
    }

    /// Whether this hacking enemy has entered its dead state.
    pub fn is_dead(self) -> bool {
        // SAFETY: `self.ptr` points to a live `HackingEnemy` for `'t`.
        unsafe { (*self.ptr.as_ptr()).is_dead }.get()
    }

    /// Whether hit point reduction is suppressed for this hacking enemy.
    pub fn is_hp_invulnerable(self) -> bool {
        // SAFETY: `self.ptr` points to a live `HackingEnemy` for `'t`.
        unsafe { (*self.ptr.as_ptr()).hp_invulnerable }.get()
    }

    /// Whether damage reception is currently disabled on this hacking enemy.
    pub fn is_damage_disabled(self) -> bool {
        // SAFETY: `self.ptr` points to a live `HackingEnemy` for `'t`.
        unsafe { (*self.ptr.as_ptr()).damage_disabled }.get()
    }

    /// Whether this object identifier is classified as a hacking background object.
    #[allow(deprecated)]
    pub fn is_bg_object(self) -> bool {
        // SAFETY: pure classification function over `eObj`.
        unsafe { isHackingBgObjId(self.obj_id()) }
    }

    /// Whether this object identifier is a destructible hacking block.
    pub fn is_block(self) -> bool {
        matches!(
            u32::from(self.obj_id()),
            OBJ_HACKING_BLOCK_A | OBJ_HACKING_BLOCK_B | OBJ_HACKING_BLOCK_C
        )
    }

    /// Whether this object identifier is a defense target rather than a hostile enemy.
    pub fn is_defense_target(self) -> bool {
        u32::from(self.obj_id()) == OBJ_HACKING_DEFENSE_TARGET
    }

    /// Whether this hacking enemy is an active, damageable hostile target.
    pub fn is_defeatable(self) -> bool {
        let raw = u32::from(self.obj_id());
        self.is_active()
            && !self.is_dead()
            && !self.is_damage_disabled()
            && !self.is_hp_invulnerable()
            && self.hp() > 0
            && self.health() > 0
            && !self.is_bg_object()
            && !self.is_block()
            && !self.is_defense_target()
            && raw != OBJ_HACKING_NON_TARGET_CORE
            && raw != OBJ_HACKING_NON_TARGET_EMITTER
            && raw != OBJ_HACKING_DAMAGE_IMMUNE
    }

    /// Current target entity handle tracked by this hacking enemy, or `None` when unset.
    pub fn target_handle(self) -> Option<EntityHandle> {
        // SAFETY: `self.ptr` points to a live `HackingEnemy` for `'t`.
        let enemy = unsafe { &*self.ptr.as_ptr() };
        (enemy.has_target.get() && enemy.target_handle.is_some()).then_some(enemy.target_handle)
    }

    /// Whether this hacking enemy is currently targeting the player avatar.
    pub fn is_targeting_player(self) -> bool {
        // SAFETY: `self.ptr` points to a live `HackingEnemy` for `'t`.
        unsafe { (*self.ptr.as_ptr()).target_is_player }.get()
    }

    /// Whether this hacking enemy has an active self-destruct countdown.
    pub fn is_self_destruct_active(self) -> bool {
        // SAFETY: `self.ptr` points to a live `HackingEnemy` for `'t`.
        unsafe { (*self.ptr.as_ptr()).self_destruct_countdown_active }.get()
    }

    /// Elapsed self-destruct countdown timer in seconds.
    pub fn self_destruct_timer(self) -> f32 {
        // SAFETY: `self.ptr` points to a live `HackingEnemy` for `'t`.
        unsafe { (*self.ptr.as_ptr()).self_destruct_timer }
    }

    /// Configured total self-destruct countdown duration in seconds.
    pub fn self_destruct_duration(self) -> f32 {
        // SAFETY: `self.ptr` points to a live `HackingEnemy` for `'t`.
        unsafe { (*self.ptr.as_ptr()).self_destruct_duration }
    }

    /// Whether this hacking enemy is actively moving.
    pub fn is_moving(self) -> bool {
        // SAFETY: `self.ptr` points to a live `HackingEnemy` for `'t`.
        unsafe { (*self.ptr.as_ptr()).is_moving }.get()
    }

    /// Current movement speed of this hacking enemy.
    pub fn move_speed(self) -> f32 {
        // SAFETY: `self.ptr` points to a live `HackingEnemy` for `'t`.
        unsafe { (*self.ptr.as_ptr()).current_move_speed }
    }

    /// Whether this hacking enemy's weapon emitter is enabled.
    pub fn is_gun_enabled(self) -> bool {
        // SAFETY: `self.ptr` points to a live `HackingEnemy` for `'t`.
        unsafe { (*self.ptr.as_ptr()).gun_enable }.get()
    }

    /// Whether this hacking enemy is currently firing bullets.
    pub fn is_firing(self) -> bool {
        // SAFETY: `self.ptr` points to a live `HackingEnemy` for `'t`.
        unsafe { (*self.ptr.as_ptr()).is_firing }.get()
    }

    /// Number of destructible orange shots fired in the current volley cycle.
    pub fn orange_shots_fired(self) -> i32 {
        // SAFETY: `self.ptr` points to a live `HackingEnemy` for `'t`.
        unsafe { (*self.ptr.as_ptr()).orange_shots_fired }
    }

    /// Number of indestructible dark shots fired in the current volley cycle.
    pub fn blackshots_fired(self) -> i32 {
        // SAFETY: `self.ptr` points to a live `HackingEnemy` for `'t`.
        unsafe { (*self.ptr.as_ptr()).blackshots_fired }
    }

    /// Child entity handles spawned by this hacking enemy, at most 40.
    pub fn spawned_child_handles(self) -> &'t [EntityHandle] {
        // SAFETY: `self.ptr` points to a live `HackingEnemy` for `'t`.
        unsafe { (*self.ptr.as_ptr()).spawned_child_handles.as_slice() }
    }

    /// Whether a bomb detonation is pending on this hacking enemy.
    pub fn is_bomb_explosion_pending(self) -> bool {
        // SAFETY: `self.ptr` points to a live `HackingEnemy` for `'t`.
        unsafe { (*self.ptr.as_ptr()).bomb_explosion_pending }.get()
    }

    /// Remaining shield fade transition timer in seconds.
    pub fn shield_fade_timer(self) -> f32 {
        // SAFETY: `self.ptr` points to a live `HackingEnemy` for `'t`.
        unsafe { (*self.ptr.as_ptr()).shield_fade_timer }
    }
}

impl HackingBomb {
    /// Owner entity handle that spawned this hacking bomb, or `None` when unset.
    pub fn owner_handle(&self) -> Option<EntityHandle> {
        self.owner_handle.is_some().then_some(self.owner_handle)
    }

    /// Total fuse duration configured on this hacking bomb in seconds.
    pub fn fuse_duration(&self) -> f32 {
        self.fuse_duration
    }

    /// Elapsed fuse timer on this hacking bomb in seconds.
    pub fn fuse_timer(&self) -> f32 {
        self.fuse_timer
    }

    /// Remaining despawn timer on this hacking bomb in seconds.
    pub fn despawn_timer(&self) -> f32 {
        self.despawn_timer
    }

    /// Blast radius of this hacking bomb in world units.
    pub fn explosion_radius(&self) -> f32 {
        self.explosion_radius
    }

    /// Configured damage power of this hacking bomb's explosion.
    pub fn explosion_power(&self) -> i32 {
        self.explosion_power
    }

    /// World-space linear velocity vector of this hacking bomb.
    pub fn velocity(&self) -> cVec3 {
        self.velocity
    }

    /// Angular spin speed of this hacking bomb.
    pub fn spin_speed(&self) -> f32 {
        self.spin_speed
    }
}

impl BehaviorHackingGround {
    /// Current active hazard tier level of this hacking arena ground.
    pub fn hazard_level(&self) -> i32 {
        self.level
    }

    /// Maximum hazard tier level configured on this hacking arena ground.
    pub fn max_hazard_level(&self) -> i32 {
        self.max_level
    }

    /// Active telegraph warning tier level on this hacking arena ground.
    pub fn warning_level(&self) -> i32 {
        self.warning_level
    }

    /// Configured telegraph warning duration in seconds.
    pub fn sign_duration(&self) -> f32 {
        self.signTime
    }

    /// Elapsed telegraph warning timer in seconds.
    pub fn sign_timer(&self) -> f32 {
        self.sign_timer
    }

    /// Emits hazard particle `effect_id` on `socket` across `mesh_indices`.
    #[allow(deprecated)]
    pub fn emit_hazard_particle(
        &mut self,
        socket: &mut ParticleSocket,
        effect_id: i32,
        mesh_indices: &[u8],
    ) {
        let count = i32::try_from(mesh_indices.len()).unwrap_or(i32::MAX);
        let ptr = if count == 0 {
            null_mut()
        } else {
            mesh_indices.as_ptr().cast_mut()
        };
        // SAFETY: `self` and `socket` are live, and `ptr` is null when `count == 0` or valid for `count` bytes.
        unsafe { BehaviorHackingGround_EmitHazardParticle(self, socket, effect_id, ptr, count) };
    }
}

impl BehaviorHackingGroundFlat {
    /// Owner entity handle bound to this flat hacking ground arena, or `None` when unset.
    pub fn owner_handle(&self) -> Option<EntityHandle> {
        self.owner_handle.is_some().then_some(self.owner_handle)
    }

    /// Number of active hazard tiles configured on this flat hacking ground, capped at the tile buffer size.
    pub fn active_tile_count(&self) -> usize {
        usize::try_from(self.active_tile_count)
            .unwrap_or(0)
            .min(self.tiles.len())
    }

    /// Active hazard tile layout mode on this flat hacking ground.
    pub fn hazard_mode(&self) -> i32 {
        self.hazard_mode
    }
}

/// Write view of a live `HackingEnemy` behavior, valid while the `Scene` token is borrowed exclusively.
pub struct HackingEnemyMut<'t> {
    inner: HackingEnemyRef<'t>,
}

impl<'t> HackingEnemyMut<'t> {
    /// Resolves `handle` to a write view when it points to a live `HackingEnemy`.
    pub fn from_handle(scene: &'t mut Scene<'_>, handle: EntityHandle) -> Option<Self> {
        HackingEnemyRef::from_handle(&*scene, handle).map(|inner| Self { inner })
    }

    /// A read view that cannot outlive this write view.
    pub fn as_ref(&self) -> HackingEnemyRef<'_> {
        self.inner
    }

    /// Zeroes hit points and triggers the hacking enemy death routine.
    #[allow(deprecated)]
    pub fn set_die_rtn(&mut self) {
        // SAFETY: `&mut Scene` is held exclusively and `self.inner.ptr` is a live `HackingEnemy`.
        unsafe {
            let enemy = self.inner.ptr.as_ptr();
            (*enemy).hp = 0;
            (&mut *enemy).set_health(0);
            HackingEnemy_setDieRtn(enemy);
        }
    }

    /// Starts fading out damage immunity so this hacking enemy can take damage.
    #[allow(deprecated)]
    pub fn enable_damage(&mut self) {
        // SAFETY: `&mut Scene` is held exclusively and `self.inner.ptr` is a live `HackingEnemy`.
        unsafe { HackingEnemy_enableDamage(self.inner.ptr.as_ptr()) };
    }

    /// Disables damage reception and displays the shield effect on this hacking enemy.
    #[allow(deprecated)]
    pub fn disable_damage(&mut self) {
        // SAFETY: `&mut Scene` is held exclusively and `self.inner.ptr` is a live `HackingEnemy`.
        unsafe { HackingEnemy_disableDamage(self.inner.ptr.as_ptr()) };
    }
}

/// Read view of the hacking enemy manager, valid while the `Scene` token is borrowed.
#[derive(Clone, Copy)]
pub struct HackingEnemyManagerRef<'t> {
    ptr: NonNull<HackingEnemyManagerImplement>,
    _token: PhantomData<(&'t (), *const ())>,
}

impl<'t> HackingEnemyManagerRef<'t> {
    /// Returns a read view when the hacking enemy manager is allocated.
    #[allow(deprecated)]
    pub fn get(_scene: &'t Scene<'_>) -> Option<Self> {
        // SAFETY: `&Scene` prevents concurrent mutation while querying the manager pointer.
        let ptr = NonNull::new(unsafe { GetHackingEnemyManager() })?;
        Some(Self {
            ptr,
            _token: PhantomData,
        })
    }

    /// Whether no hostile hacking enemy has been defeated yet since the roster became empty.
    pub fn is_initial_wave(self) -> bool {
        // SAFETY: `self.ptr` points to the live manager for `'t`.
        unsafe { (*self.ptr.as_ptr()).is_initial_wave }.get()
    }

    /// Registered hostile hacking enemy handles.
    pub fn enemy_handles(self) -> impl Iterator<Item = EntityHandle> + 't {
        // SAFETY: the token keeps the manager handle array unchanged for `'t`.
        let list: &'t StaticArray<EntityHandle, 256> = unsafe { &(*self.ptr.as_ptr()).enemies };
        list.into_iter().copied()
    }

    /// Registered destructible hacking block handles.
    pub fn block_handles(self) -> impl Iterator<Item = EntityHandle> + 't {
        // SAFETY: the token keeps the manager handle array unchanged for `'t`.
        let list: &'t StaticArray<EntityHandle, 256> = unsafe { &(*self.ptr.as_ptr()).blocks };
        list.into_iter().copied()
    }

    /// Registered end-credits shooting target handles.
    pub fn endroll_enemy_handles(self) -> impl Iterator<Item = EntityHandle> + 't {
        // SAFETY: the token keeps the manager handle array unchanged for `'t`.
        let list: &'t StaticArray<EntityHandle, 256> =
            unsafe { &(*self.ptr.as_ptr()).endroll_enemies };
        list.into_iter().copied()
    }

    /// Live `HackingEnemy` read views currently registered in the enemy roster.
    pub fn enemies(self) -> impl Iterator<Item = HackingEnemyRef<'t>> {
        self.enemy_handles().filter_map(|handle| {
            let enemy = handle.get_behavior::<HackingEnemy>()?;
            Some(HackingEnemyRef {
                ptr: NonNull::from(enemy),
                _token: PhantomData,
            })
        })
    }
}

/// Write view of the hacking enemy manager, valid while the `Scene` token is borrowed exclusively.
pub struct HackingEnemyManagerMut<'t> {
    inner: HackingEnemyManagerRef<'t>,
}

impl<'t> HackingEnemyManagerMut<'t> {
    /// Returns a write view when the hacking enemy manager is allocated.
    pub fn get(scene: &'t mut Scene<'_>) -> Option<Self> {
        HackingEnemyManagerRef::get(&*scene).map(|inner| Self { inner })
    }

    /// A read view that cannot outlive this write view.
    pub fn as_ref(&self) -> HackingEnemyManagerRef<'_> {
        self.inner
    }

    /// Triggers the death routine on every active, damageable hostile enemy in the roster.
    pub fn defeat_active_enemies(&mut self) -> usize {
        let handles: Vec<EntityHandle> = self.inner.enemy_handles().collect();
        let mut defeated = 0usize;
        for handle in handles {
            let Some(enemy) = handle.get_behavior_mut::<HackingEnemy>() else {
                continue;
            };
            let mut view = HackingEnemyMut {
                inner: HackingEnemyRef {
                    ptr: NonNull::from(enemy),
                    _token: PhantomData,
                },
            };
            if view.as_ref().is_defeatable() {
                view.set_die_rtn();
                defeated += 1;
            }
        }
        defeated
    }
}
