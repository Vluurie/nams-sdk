//! Enemies.
//!
//! `EmBase` is the class behind every `em` object. It is built on `BehaviorAppBase`, and the
//! enemy types (`Em0000`, `Em1000`, …) are built on it. One is constructed from the object
//! table entry when a layout or a spawn creates the object, ticked in the lane that entry
//! assigns, and freed when the object is terminated. Instances are reachable through the scene's
//! entity list and through the enemy manager, which keeps the handles of the active enemies and
//! the one under the player's control.

use std::ffi::CStr;
use std::ptr::{from_mut, from_ref, null_mut};

use nams_sdk_derive::with_unchecked;

use crate::bindings::BOOL;
use crate::bindings::Math::cVec4;
use crate::bindings::cModel::Behavior::EmBase::RandomRange;
use crate::bindings::cModel::Behavior::{Behavior, Entity, SoundEventFlags};
use crate::bindings::cModel::CharaterController::CharacterController;
use crate::bindings::cModel::cDmgHitWk;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    ApplyNodeShootingParamsToGun, EmBase_1406b7880, EmBase_1406faaa0, EmBase_ApplyCombustEffect,
    EmBase_ApplyStunEffect, EmBase_CalculateDamage, EmBase_CanBeStunned, EmBase_ClearHateTarget,
    EmBase_EmitViewerParticle, EmBase_EndVoltEffect, EmBase_FireAimedBulletFromBone,
    EmBase_FireBone130Bullet, EmBase_FireControlledHeadBullet, EmBase_FireControlledWeaponShot,
    EmBase_FireHoverFlightBullet, EmBase_FireRingSpread21Bullets, EmBase_GetAttackDamageScale,
    EmBase_GetCharacterController, EmBase_GetExpInfoByLevel, EmBase_IsVoltEffectActive,
    EmBase_OnAccBoostHijacked, EmBase_ResetRecoveryCollisionPositions,
    EmBase_SetClosestAvoidEntity, EmBase_SetMoveLockTimer, EmBase_SetTargetHandle,
    EmBase_SpawnFootstepParticle, EmBase_SpawnShockwaveRingBullet, EmBase_TryEnterStunState,
    EmBase_UpdateAggroTarget, EmBase_UpdateAttachedLaserBeam, EmBase_UpdateAttackHitboxes,
    EmBase_UpdateBuddyFootPrintFollow, EmBase_UpdateCombustEffect,
    EmBase_UpdateControlledEnemyCamera, EmBase_UpdateElectricShieldAttack,
    EmBase_UpdateFlashlightTaunt, EmBase_UpdateFootstepSounds, EmBase_UpdateGravityAndTriggerPush,
    EmBase_UpdateGravityZoneAndGroundCollision, EmBase_UpdateGroundAndWallCollision,
    EmBase_UpdateGroupFormationAndCooldowns, EmBase_UpdateHackedAndSubjugatedState,
    EmBase_UpdateHackingPropagationBeam, EmBase_UpdateHijackBoostEffect,
    EmBase_UpdatePlayerControlledEnemy, EmBase_UpdateRiddenInput, EmBase_UpdateSlopePitchRoll,
    EmBase_UpdateTargetLookAtAngles, EmBase_UpdateWeaponAutoFire, EmBase_changeEnemy,
    EmBase_changeNPC, EmBase_clearDispHpBar, EmBase_endCoverBoar, EmBase_endSleep,
    EmBase_offAlwaysSuperArmor, EmBase_offHackingEnable, EmBase_onAlwaysSuperArmor,
    EmBase_onHackingEnable, EmBase_setDieRtn, EmBase_setSandAppearWaitClear, EmBase_startSlide,
    EmBase_update_bounds, EmBase_vSetLevel, IsPlayerOriginAttack, RandomRange_Init,
    RandomRange_Roll,
    ResetShootingGuns, SpawnShootingBullet, SpawnShootingBulletBurst, UpdateShootingGuns,
    UpdateShootingLaser, UpdateShootingLaserWeave, UpdateShootingWeaveAndFire,
    remote_control_machines,
};
use crate::{CStrPtr, HasVTable};
use crate::bindings::{
    Hw::cVec3,
    cModel::{
        Behavior::{
            BAB::{BehaviorAppBase, Pl0000::Pl0000},
            EmBase::{EmBase, EmBaseManagerImplement, EnemySearchNav},
        },
        BehaviorEx::Damage::ExDamage,
        Entity::{BoneLookAtController, EntityHandle},
    },
    funcgen::Funcs::{
        EmBase_CanBeTaunted, EmBase_KillAfterHackOver, EmBase_OnHijacked,
        EmBase_SetupViewerPlacement, EmBase_activate_taunt, EmBase_vUpdateCameraAlpha,
        EmBaseManagerImplement_vHasControlledEnemy, EmBaseManagerImplement_vIsHijacked,
        GetEmBaseManager,
    },
};
use crate::gameext::get_player;
use crate::gameext::threads::Scene;
use crate::generics::StaticArray;
use crate::zeroed_unchecked;

impl RandomRange {
    /// A range from `min` to `max` whose `value` is already drawn, in hundredths from the C runtime `rand`.
    #[allow(deprecated)]
    pub fn rolled(max: f32, min: f32) -> Self {
        let mut range: RandomRange = unsafe { zeroed_unchecked() };
        unsafe { RandomRange_Init(&mut range, max, min) };
        range
    }

    /// Draws a new `value` between `min` and `max` in hundredths, from the C runtime `rand` plus `seed_offset`.
    #[allow(deprecated)]
    pub fn roll(&mut self, seed_offset: i32) {
        unsafe { RandomRange_Roll(self, seed_offset) };
    }
}

impl EmBase {
    /// Fires one shooting-section shot along `dir` from `offset`, both in the space of the muzzle: this enemy's transform, or bone `muzzle_parts_no` (-1: the transform) of `shooter`.
    #[allow(deprecated)]
    pub fn spawn_shooting_bullet(
        &mut self,
        dir: &mut cVec4,
        offset: &mut cVec4,
        speed_scale: f32,
        shooter: Option<&mut EmBase>,
        muzzle_parts_no: i32,
    ) {
        let shooter = shooter.map_or(null_mut(), |shooter| &raw mut *shooter);
        unsafe { SpawnShootingBullet(self, dir, offset, speed_scale, shooter, muzzle_parts_no) };
    }

    /// Fires the 50-shot burst of the shooting sections along `dir` from `offset`; with `linked` the other 49 shots are registered on the first one.
    #[allow(deprecated)]
    pub fn spawn_shooting_bullet_burst(
        &mut self,
        dir: &mut cVec4,
        offset: &mut cVec4,
        linked: bool,
        speed_scale: f32,
    ) {
        unsafe { SpawnShootingBulletBurst(self, dir, offset, BOOL::from(linked), speed_scale) };
    }

    /// Takes this enemy out of play through its class's `vDeactivate`.
    pub fn deactivate(&mut self) {
        let f = self.vt().vDeactivate;
        unsafe { f(self) }
    }

    /// Sets this enemy's level and recalculates its level-scaled stats.
    #[allow(deprecated)]
    pub fn set_level(&mut self, level: i32) -> bool {
        // SAFETY: `self` is a valid exclusively borrowed `EmBase`.
        unsafe { EmBase_vSetLevel(self, level) }
    }

    /// Empties the gun list of the shooting sections and, on an `em0030`, lists its gun parts that are set up as guns again.
    #[allow(deprecated)]
    pub fn reset_shooting_guns(&mut self) {
        unsafe { ResetShootingGuns(self) };
    }

    /// Gives gun `gun` of the shooting sections the firing values that node `node` of the followed curve action sets for it.
    #[allow(deprecated)]
    pub fn apply_node_shooting_params_to_gun(&mut self, node: i32, gun: i32) {
        unsafe { ApplyNodeShootingParamsToGun(self, node, gun) };
    }

    /// Ticks the guns in the gun list of the shooting sections.
    #[allow(deprecated)]
    pub fn update_shooting_guns(&mut self) {
        unsafe { UpdateShootingGuns(self) };
    }

    /// Ticks the weave beside the path and the own gun of an enemy of the shooting sections.
    #[allow(deprecated)]
    pub fn update_shooting_weave_and_fire(&mut self) {
        unsafe { UpdateShootingWeaveAndFire(self) };
    }

    /// Ticks the weave beside the path of an enemy of the shooting sections that fires the laser.
    #[allow(deprecated)]
    pub fn update_shooting_laser_weave(&mut self) {
        unsafe { UpdateShootingLaserWeave(self) };
    }

    /// Ticks the laser of an enemy of the shooting sections: its charge, beam and pause, with their sounds.
    #[allow(deprecated)]
    pub fn update_shooting_laser(&mut self) {
        unsafe { UpdateShootingLaser(self) };
    }

    /// The input this enemy acts on while a player steers it: its own controller while it is a
    /// buddy or under 2B's control, else the controller of the player that caught it. `None`
    /// while no player steers it.
    #[allow(deprecated)]
    pub fn character_controller(&self) -> Option<&CharacterController> {
        unsafe { EmBase_GetCharacterController((&raw const *self).cast_mut()).as_ref() }
    }

    /// Mutable [`Self::character_controller`].
    #[allow(deprecated)]
    pub fn character_controller_mut(&mut self) -> Option<&mut CharacterController> {
        unsafe { EmBase_GetCharacterController(self).as_mut() }
    }

    pub fn home_position(&self) -> cVec3 {
        self.home_pos.into()
    }

    pub fn set_home_position(&mut self, position: cVec3) {
        self.home_pos = position.into();
    }

    pub fn territory_radius(&self) -> f32 {
        self.territory_radius
    }

    pub fn set_territory_radius(&mut self, radius: f32) {
        self.territory_radius = radius;
    }

    pub fn keep_distance(&self) -> f32 {
        self.keep_distance
    }

    pub fn set_keep_distance(&mut self, distance: f32) {
        self.keep_distance = distance;
    }

    pub fn approach_distance(&self) -> f32 {
        self.approach_distance
    }

    pub fn set_approach_distance(&mut self, distance: f32) {
        self.approach_distance = distance;
    }

    pub fn target_distance(&self) -> f32 {
        self.target_dist_sq.sqrt()
    }

    pub fn has_target_in_sight(&self) -> bool {
        self.target_in_sight.get()
    }

    pub fn is_hacked(&self) -> bool {
        self.is_hacked.get()
    }

    pub fn hate_target_handle(&self) -> EntityHandle {
        self.hate_target_handle
    }

    #[allow(deprecated)]
    pub fn calculate_damage(&mut self, base_damage: i32, level_difference: i32) -> i32 {
        unsafe { EmBase_CalculateDamage(self, base_damage, level_difference) }
    }

    /// Whether `hit` came from the player side: true for the hit's `attack_source_type` values
    /// the game lists as player attacks (0-7, 0x17-0x30 except 0x19, 0x33, 0x38-0x55,
    /// 0x57-0x5f, 0x62-0x6b), false for every other value.
    #[allow(deprecated)]
    pub fn is_player_origin_attack(&self, hit: &cDmgHitWk) -> bool {
        unsafe {
            IsPlayerOriginAttack((&raw const *self).cast_mut(), (&raw const *hit).cast_mut()).get()
        }
    }

    /// The enemy's level as stored on it; no enemy class overrides this read.
    pub fn get_level(&mut self) -> i32 {
        self.vt_get_level()
    }

    /// The enemy's maximum health in hit points as stored on it; no enemy class overrides this read.
    pub fn get_max_health(&mut self) -> i32 {
        self.vt_get_max_health()
    }

    pub fn target_handle(&self) -> EntityHandle {
        self.target_handle
    }

    #[allow(deprecated)]
    pub fn set_target(&mut self, mut target: EntityHandle) {
        unsafe { EmBase_SetTargetHandle(self, &mut target) }
    }

    /// Drops the enemy's hate target and rerolls the random value stored beside it, from the C runtime `rand`, not the main RNG.
    #[allow(deprecated)]
    pub fn clear_hate_target(&mut self) {
        unsafe { EmBase_ClearHateTarget(self) }
    }

    /// Stops the enemy's animations from moving it across the ground for `duration` seconds of its time, replacing a running lock; their vertical motion and turning still apply.
    #[allow(deprecated)]
    pub fn lock_movement_for(&mut self, duration: f32) {
        unsafe { EmBase_SetMoveLockTimer(self, duration) }
    }

    #[allow(deprecated)]
    pub fn set_hacking_enabled(&mut self, enabled: bool) {
        unsafe {
            if enabled {
                EmBase_onHackingEnable(self);
            } else {
                EmBase_offHackingEnable(self);
            }
        }
    }

    #[allow(deprecated)]
    pub fn set_super_armor(&mut self, enabled: bool) {
        unsafe {
            if enabled {
                EmBase_onAlwaysSuperArmor(self);
            } else {
                EmBase_offAlwaysSuperArmor(self);
            }
        }
    }

    #[allow(deprecated)]
    pub fn set_hostile(&mut self, hostile: bool) {
        unsafe {
            if hostile {
                EmBase_changeEnemy(self);
            } else {
                EmBase_changeNPC(self);
            }
        }
    }

    #[allow(deprecated)]
    pub fn wake(&mut self) {
        unsafe { EmBase_endSleep(self) }
    }

    /// Hides the enemy's HP gauge at once and stops its update from requesting the gauge again.
    #[allow(deprecated)]
    pub fn hide_health_bar(&mut self) {
        unsafe { EmBase_clearDispHpBar(self) }
    }

    #[allow(deprecated)]
    pub fn on_accessory_hijacked(&mut self, player: &mut Entity) {
        unsafe { EmBase_OnAccBoostHijacked(self, player) }
    }

    /// Lets the enemy's damage receivers take hits again, or makes the damage check skip all of them so no hit lands on the enemy.
    pub fn set_receives_hits(&mut self, enabled: bool) {
        self.exDamage.set_receives_hits(enabled);
    }

    #[allow(deprecated)]
    pub fn control(&mut self) {
        let player = get_player().map_or(null_mut(), from_mut);
        // SAFETY: `player` is null or a live `Pl0000`, and the handle belongs to `self`.
        unsafe {
            remote_control_machines(player, &mut self.get_handle(), 0, 0);
        }
    }

    #[allow(deprecated)]
    pub fn control_by_player(&mut self, player: Option<&'static mut Pl0000>) {
        let player = player.map_or(null_mut(), from_mut);
        // SAFETY: `player` is null or a live `Pl0000`, and the handle belongs to `self`.
        unsafe {
            remote_control_machines(player, &mut self.get_handle(), 0, 0);
        }
    }

    /// Transfers control from `player` to this enemy, optionally playing the control effect and updating save data.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn remote_control(
        &mut self,
        _scene: &mut Scene<'_>,
        player: &mut Pl0000,
        play_effect: bool,
        update_save: bool,
    ) {
        let mut handle = self.get_handle();
        // SAFETY: `player` and `self` are live behaviors and caller upholds the thread invariant.
        unsafe {
            remote_control_machines(
                player,
                &mut handle,
                i32::from(play_effect),
                i32::from(update_save),
            );
        }
    }

    /// Whether this enemy's actions are currently locked.
    pub fn is_action_locked(&self) -> bool {
        let f = self.vt().vIsActionLocked;
        // SAFETY: `self` is a live `EmBase` and `f` comes from its own vtable and only reads state.
        unsafe { f(from_ref(self).cast_mut()) }.get()
    }

    /// Destroys child entities owned by this enemy.
    pub fn destroy_child_entities(&mut self) {
        let f = self.vt().vDestroyChildEntities;
        // SAFETY: `self` is a live `EmBase` and `f` comes from its own vtable.
        unsafe { f(self) };
    }

    pub fn goRomeoJuliet(&mut self) {
        unsafe {
            crate::bindings::funcgen::Funcs::EmBase_goRomeoJuliet(self);
        }
    }

    pub fn stopRomeoJuliet(&mut self) {
        unsafe {
            crate::bindings::funcgen::Funcs::EmBase_stopRomeoJuliet(self);
        }
    }

    /// Whether the enemy is currently in a state where it can be taunted
    /// (alive, not stunned, not in a taunt-immune state).
    pub fn can_be_taunted(&mut self) -> bool {
        unsafe { EmBase_CanBeTaunted(self) }.get()
    }

    /// Triggers the taunt state on this enemy with the given multiplier
    /// (1.0 = base, higher = stronger taunt via TauntUp chip equivalents).
    pub fn activate_taunt(&mut self, multiplier: f32) {
        unsafe { EmBase_activate_taunt(self, multiplier) }
    }

    /// True while the taunt timer still has meaningful headroom. Used to
    /// gate re-activation: a fresh call would reset timer/duration to 15.0
    /// and re-emit particle + sound, so we only refresh near expiry.
    pub fn is_taunt_active(&self) -> bool {
        self.taunt_timer > 0.5
    }

    /// Marks this enemy as hijacked
    pub fn on_hijacked(&mut self, player_handle: &mut EntityHandle, hack_type: i32) {
        unsafe { EmBase_OnHijacked(self, player_handle, hack_type) };
    }

    /// Schedules this enemy to die after the player releases hijack control.
    pub fn kill_after_hack_over(&mut self) {
        unsafe { EmBase_KillAfterHackOver(self) };
    }

    /// Squared world-space distance to another cVec3.
    pub fn squared_distance_to(&self, other: &cVec3) -> f32 {
        let p = self.base.Behavior.cObj.cModel.get_pos();
        let dx = p.x - other.x;
        let dy = p.y - other.y;
        let dz = p.z - other.z;
        dx * dx + dy * dy + dz * dz
    }

    /// Whether the enemy's class allows hacking it now: always true except for `Em1100` and `Em0030`, which decide from their own state.
    pub fn can_be_hacked(&mut self) -> bool {
        let f = self.vt().vCanBeHacked;
        unsafe { f(self).get() }
    }

    /// True only for `Em1100`, false for every other enemy class.
    pub fn has_hacking_charge_override(&mut self) -> bool {
        let f = self.vt().vHasHackingChargeOverride;
        unsafe { f(self).get() }
    }

    pub fn hacking_charge(&mut self) -> f32 {
        let f = self.vt().vGetHackingCharge;
        unsafe { f(self) }
    }

    pub fn viewer_view_distance(&mut self) -> f32 {
        let f = self.vt().vGetViewerViewDistance;
        unsafe { f(self) }
    }

    pub fn setup_viewer_placement(&mut self) {
        unsafe { EmBase_SetupViewerPlacement(self) }
    }

    /// 30 for every enemy class but `Em1100`, which returns 99999 while one of its object values is 3 or 5.
    pub fn hacking_range_weight(&mut self) -> f32 {
        let f = self.vt().vGetHackingRangeWeight;
        unsafe { f(self) }
    }

    /// 1 for every enemy class but `Em3000`, which returns 0 while one of its own values is 4.
    pub fn hacking_flag_0x530(&mut self) -> i32 {
        let f = self.vt().vRequiresHackingMinigame;
        i32::from(unsafe { f(self) }.get())
    }

    /// The enemy's level through its class's level read, which for every enemy class returns the stored level.
    pub fn vt_get_level(&mut self) -> i32 {
        let f = self.vt().vGetLevel;
        unsafe { f(&mut self.base) }
    }

    /// The enemy's maximum health in hit points through its class's read, which for every enemy class returns the stored value.
    pub fn vt_get_max_health(&mut self) -> i32 {
        let f = self.vt().vGetMaxHealth;
        unsafe { f(&mut self.base.Behavior) }
    }

    pub fn on_hacking_success(&mut self, damage: i32) {
        let f = self.vt().vOnHackingSuccess;
        unsafe {
            f(&mut self.base.Behavior, damage);
        }
    }

    #[allow(deprecated)]
    pub fn update_camera_alpha(&mut self) {
        unsafe { EmBase_vUpdateCameraAlpha(self) };
    }

    /// Transitions this enemy into its death routine.
    #[allow(deprecated)]
    pub fn set_die_rtn(&mut self) {
        // SAFETY: `self` is a valid mutable `EmBase`.
        unsafe { EmBase_setDieRtn(self) };
    }

    /// Resets swept collision bounds on this enemy after a direct position change.
    #[allow(deprecated)]
    pub fn update_bounds(&mut self) {
        // SAFETY: `self` is a valid mutable `EmBase`.
        unsafe { EmBase_update_bounds(self) };
    }

    /// Whether the pod's net effect is active on this enemy; it ends once 1 second of its time is left.
    pub fn is_net_stunned(&self) -> bool {
        self.net_effect_active.get()
    }

    /// Time left on the net effect of this enemy, in seconds; 0 while none is running.
    pub fn net_stun_remaining(&self) -> f32 {
        self.net_effect_timer
    }

    /// Whether a net effect can be applied to this enemy now: false while the effect socket of its net effect is still active.
    pub fn can_apply_net_stun(&mut self) -> bool {
        let f = self.vt().vCanApplyNetEffect;
        // SAFETY: `self` is a live `EmBase` and `f` is the slot of its own vtable.
        unsafe { f(self) }.get()
    }

    /// Whether the pod's volt effect is active on this enemy and has time left.
    #[allow(deprecated)]
    pub fn is_volt_shocked(&self) -> bool {
        // SAFETY: `self` is a live `EmBase` and the callee only reads it.
        unsafe { EmBase_IsVoltEffectActive((&raw const *self).cast_mut()) }.get()
    }

    /// Whether a volt effect can be applied to this enemy now: false while the effect socket of its volt effect is still active.
    pub fn can_apply_volt_shock(&mut self) -> bool {
        let f = self.vt().vCanApplyVoltEffect;
        // SAFETY: `self` is a live `EmBase` and `f` is the slot of its own vtable.
        unsafe { f(self) }.get()
    }

    /// Time left on the volt effect of this enemy, in seconds; its damage ticks run while this is above 0.
    pub fn volt_shock_remaining(&self) -> f32 {
        self.volt_effect_timer
    }

    /// Base damage of one damage tick of the volt effect, in damage points.
    pub fn volt_tick_damage(&self) -> i32 {
        self.volt_tick_damage
    }

    /// Damage multiplier of the volt effect; each tick applies a fifth of it as its damage scale.
    pub fn volt_damage_scale(&self) -> f32 {
        self.volt_damage_scale
    }

    /// Ends the volt effect state and its visuals only: the timer and the damage ticks keep running until the timer is out.
    #[allow(deprecated)]
    pub fn end_volt_shock(&mut self) {
        // SAFETY: `self` is a live `EmBase`.
        unsafe { EmBase_EndVoltEffect(self) };
    }

    /// Whether the pod's flash bomb effect is active on this enemy; it ends once 1 second of its time is left.
    pub fn is_flash_stunned(&self) -> bool {
        self.flash_bomb_effect_active.get()
    }

    /// Time left on the flash bomb effect of this enemy, in seconds; 0 while none is running.
    pub fn flash_stun_remaining(&self) -> f32 {
        self.flash_bomb_effect_timer
    }

    /// Whether a flash bomb effect can be applied to this enemy now: false while the effect socket of its flash bomb effect is still active.
    pub fn can_apply_flash_stun(&mut self) -> bool {
        let f = self.vt().vCanApplyFlashBombEffect;
        // SAFETY: `self` is a live `EmBase` and `f` is the slot of its own vtable.
        unsafe { f(self) }.get()
    }

    /// Stun gauge of this enemy in gauge points; hits drain it only while it can be stunned, its stun time is 0 and it is outside its stun state and `AnimationState::State_0x9c`, it regains 1 point every 10 frames after a 120-frame delay, and it refills to [`Self::stun_gauge_max`] when it empties and when the stun recovery ends.
    pub fn stun_gauge(&self) -> i32 {
        self.stun_gauge
    }

    /// Sets the stun gauge of this enemy in gauge points, kept between 0 and [`Self::stun_gauge_max`].
    pub fn set_stun_gauge(&mut self, points: i32) {
        self.stun_gauge = points.min(self.stun_gauge_max).max(0);
    }

    /// Full stun gauge of this enemy in gauge points, set from its level row; the gauge refills to it.
    pub fn stun_gauge_max(&self) -> i32 {
        self.stun_gauge_max
    }

    /// Frames until the stun gauge regains its next point: 120 after each hit that drains it, then 10 per point.
    pub fn stun_gauge_regen_frames(&self) -> f32 {
        self.stun_gauge_regen_timer
    }

    /// Frames of stun time left on this enemy; while it is above 0 hits shorten it by damage / max health * 100 frames, `AnimationState::State_0x89` holds it at 10 frames, and some classes set it for their own stun states.
    pub fn stun_frames_left(&self) -> f32 {
        self.stun_state_timer
    }

    /// Sets the frames of stun time left on this enemy, at least 0; it enters no stun state, see [`Self::try_enter_stun`].
    pub fn set_stun_frames_left(&mut self, frames: f32) {
        self.stun_state_timer = frames.max(0.0);
    }

    /// Whether this enemy had stun time left and health above 0 at its last update; not refreshed in `AnimationState::State_0x89` or while its object flag bit 3 is set, and not proof that it is in its stun state.
    pub fn is_stunned(&self) -> bool {
        self.is_stunned.get()
    }

    /// Whether this enemy can be stunned at all: false for a list of enemy types, while its object flag `Active` is set, and for a buddy or 2B-controlled enemy while one global flag is set.
    #[allow(deprecated)]
    pub fn can_be_stunned(&self) -> bool {
        // SAFETY: `self` is a live `EmBase` and the callee only reads it.
        unsafe { EmBase_CanBeStunned((&raw const *self).cast_mut()) }.get()
    }

    /// Puts this enemy into its stun state and returns true when it can be stunned and [`Self::stun_frames_left`] is already above 0; it sets no stun time.
    #[allow(deprecated)]
    pub fn try_enter_stun(&mut self) -> bool {
        // SAFETY: `self` is a live `EmBase`.
        unsafe { EmBase_TryEnterStunState(self) }.get()
    }

    /// Stuns this enemy for `seconds` seconds, at least 0, with the Stun chip's visual and sound and doubled damage taken for that time; no effect unless it is alive and lock-on targetable, and its stun state is entered only when [`Self::try_enter_stun`] allows it.
    #[allow(deprecated)]
    pub fn apply_stun_effect(&mut self, seconds: f32) {
        // SAFETY: `self` is a live `EmBase`.
        unsafe { EmBase_ApplyStunEffect(self, seconds.max(0.0)) };
    }

    /// Seconds left of the Stun chip effect on this enemy; damage it takes is doubled while this is above 0.
    pub fn stun_effect_remaining(&self) -> f32 {
        self.stun_effect_timer
    }

    /// Sets this enemy on fire for `seconds` seconds, at least 0, with the Combust chip's visual and sound; no effect unless it is alive and lock-on targetable, and its fire area of radius 3 world units ignites other enemies after 1 second of exposure.
    #[allow(deprecated)]
    pub fn apply_combust_effect(&mut self, seconds: f32) {
        // SAFETY: `self` is a live `EmBase`.
        unsafe { EmBase_ApplyCombustEffect(self, seconds.max(0.0)) };
    }

    /// Seconds left of the burn on this enemy; it takes 1% of its max health, at least 1, every second while this is above 0.
    pub fn combust_remaining(&self) -> f32 {
        self.combust_effect_timer
    }

    /// Seconds of fire exposure this enemy has gathered outside its own burn; above 1 it catches fire for 5 seconds, and it decays back to 0 outside fire.
    pub fn combust_fire_exposure(&self) -> f32 {
        self.combust_fire_exposure_time
    }

    /// Keeps the health of this enemy at or above `min_health` health points and above 0 for `seconds` seconds, at least 0, after which the floor is cleared; a floor at max health blocks all damage for that time.
    pub fn hold_min_health(&mut self, min_health: i32, seconds: f32) {
        let seconds = seconds.max(0.0);
        self.death_immunity_timer = seconds;
        self.death_immunity_min_health = if seconds > 0.0 { min_health } else { 0 };
    }

    /// Whether this enemy is standing on the ground.
    pub fn is_grounded(&self) -> bool {
        self.is_grounded.get()
    }

    /// Whether this enemy is in hovering flight mode.
    pub fn is_hovering(&self) -> bool {
        self.is_hovering_mode.get()
    }

    /// Whether this enemy is currently in water.
    pub fn is_in_water(&self) -> bool {
        self.m_bInWater.get()
    }

    /// World position of the detected water surface under this enemy.
    pub fn water_surface_pos(&self) -> cVec3 {
        self.m_vWaterSurfacePos
    }

    /// Remaining invincibility timer in seconds.
    pub fn muteki_timer(&self) -> f32 {
        self.muteki_timer
    }

    /// Sets the invincibility timer in seconds, clamped at zero.
    pub fn set_muteki_timer(&mut self, seconds: f32) {
        self.muteki_timer = seconds.max(0.0);
    }

    /// Remaining timed super-armor duration in seconds.
    pub fn super_armor_timer(&self) -> f32 {
        self.super_armor_timer
    }

    /// Sets the timed super-armor duration in seconds, clamped at zero.
    pub fn set_super_armor_timer(&mut self, seconds: f32) {
        self.super_armor_timer = seconds.max(0.0);
    }

    /// Whether this enemy currently has super-armor active.
    pub fn has_super_armor(&self) -> bool {
        self.super_armor.get() || self.always_super_armor.get() || self.super_armor_timer > 0.0
    }

    /// Whether permanent super-armor is enabled on this enemy.
    pub fn has_always_super_armor(&self) -> bool {
        self.always_super_armor.get()
    }

    /// Whether this enemy carries an active damage-reduction shield.
    pub fn has_damage_reduction_shield(&self) -> bool {
        self.has_damage_reduction_shield.get()
    }

    /// Whether this enemy is intangible to hits and collision.
    pub fn is_intangible(&self) -> bool {
        self.is_intangible.get()
    }

    /// Enables or disables intangibility on this enemy.
    pub fn set_intangible(&mut self, intangible: bool) {
        self.is_intangible = BOOL::from(intangible);
    }

    /// Whether player hits against this enemy are clamped to 1 damage.
    pub fn clamps_player_damage_to_one(&self) -> bool {
        self.clamp_player_damage_to_one.get()
    }

    /// Enables or disables clamping player damage to 1 on this enemy.
    pub fn set_clamp_player_damage_to_one(&mut self, clamp: bool) {
        self.clamp_player_damage_to_one = BOOL::from(clamp);
    }

    /// Whether aggro acquisition and incoming damage are suppressed.
    pub fn suppresses_aggro_and_damage(&self) -> bool {
        self.suppress_aggro_and_damage.get()
    }

    /// Enables or disables suppressing aggro and incoming damage.
    pub fn set_suppress_aggro_and_damage(&mut self, suppress: bool) {
        self.suppress_aggro_and_damage = BOOL::from(suppress);
    }

    /// Whether normal damage calculation is disabled on this enemy.
    pub fn is_damage_calc_disabled(&self) -> bool {
        self.damage_calc_disabled.get()
    }

    /// Enables or disables normal damage calculation on this enemy.
    pub fn set_damage_calc_disabled(&mut self, disabled: bool) {
        self.damage_calc_disabled = BOOL::from(disabled);
    }

    /// Whether hacking is enabled on this enemy.
    pub fn is_hacking_enabled(&self) -> bool {
        self.hacking_enabled.get() && !self.no_hack.get()
    }

    /// Current aggro awareness state identifier.
    pub fn aggro_state(&self) -> i32 {
        self.aggro_state
    }

    /// Elapsed time in seconds since losing sight of the target.
    pub fn lost_target_timer(&self) -> f32 {
        self.lost_target_timer
    }

    /// Remaining primary attack cooldown timer in seconds.
    pub fn attack_cooldown_timer(&self) -> f32 {
        self.attack_cooldown_timer
    }

    /// Remaining secondary attack cooldown timer in seconds.
    pub fn secondary_attack_cooldown(&self) -> f32 {
        self.secondary_attack_cooldown
    }

    /// Assigned rank in the group attack queue.
    pub fn attack_queue_rank(&self) -> i32 {
        self.attack_queue_rank
    }

    /// Handle of the last entity that struck this enemy.
    pub fn last_attacker_handle(&self) -> EntityHandle {
        self.last_attacker_handle
    }

    /// Knockback recoil velocity applied from the last hit.
    pub fn hit_recoil_velocity(&self) -> cVec3 {
        self.hit_recoil_vel
    }

    /// Remaining hitstop freeze duration in frames.
    pub fn hitstop_frames(&self) -> i32 {
        self.hitstop_frames
    }

    /// Horizontal XZ distance to the current target in world units.
    pub fn target_distance_xz(&self) -> f32 {
        self.target_dist_sq_xz.max(0.0).sqrt()
    }

    /// Signed vertical height difference to the current target in world units.
    pub fn target_height_diff(&self) -> f32 {
        self.target_height_diff
    }

    /// Signed yaw angle in radians from this enemy's facing toward its target.
    pub fn yaw_to_target(&self) -> f32 {
        self.yaw_to_target
    }

    /// Embedded damage reception extension of this enemy.
    pub fn damage_ext(&self) -> &ExDamage {
        &self.exDamage
    }

    /// Mutable embedded damage reception extension of this enemy.
    pub fn damage_ext_mut(&mut self) -> &mut ExDamage {
        &mut self.exDamage
    }

    /// Resets both embedded recovery collision volumes to `pos` and clears recovery offset state; false when `pos` is not finite.
    #[allow(deprecated)]
    pub fn reset_recovery_collision_positions(&mut self, pos: cVec3) -> bool {
        if !pos.is_finite() {
            return false;
        }
        let mut target = cVec4::from(pos);
        // SAFETY: `self` is a live `EmBase` and `target` is a local vector the callee only reads.
        unsafe { EmBase_ResetRecoveryCollisionPositions(self, &mut target) };
        true
    }

    /// Transitions this enemy into its active slide sub-state when currently in slide setup state.
    #[allow(deprecated)]
    pub fn start_slide(&mut self) {
        // SAFETY: `self` is a live `EmBase`, exclusively borrowed for the state check and transition.
        unsafe { EmBase_startSlide(self) };
    }

    /// Releases any boar cover handle and clears the boar cover flag on this enemy.
    #[allow(deprecated)]
    pub fn end_cover_boar(&mut self) {
        // SAFETY: `self` is a live `EmBase`, exclusively borrowed for the call.
        unsafe { EmBase_endCoverBoar(self) };
    }

    /// Clears the desert sand-appear wait flag and transitions this enemy into its emerge state.
    #[allow(deprecated)]
    pub fn clear_sand_appear_wait(&mut self) {
        // SAFETY: `self` is a live `EmBase`, exclusively borrowed for the call.
        unsafe { EmBase_setSandAppearWaitClear(self) };
    }

    /// Whether this enemy is currently under 2B/player direct control.
    pub fn is_2b_controlled(&self) -> bool {
        self.is_2b_controlled.get()
    }

    /// Whether this enemy is flagged as a remote-hackable hijack target.
    pub fn is_remote_hackable_hijack_target(&self) -> bool {
        self.is_remote_hackable_hijack_target.get()
    }

    /// Current remote hacking progress gauge value on this enemy.
    pub fn remote_hacking_gauge(&self) -> f32 {
        self.remote_hacking_gauge
    }

    /// Current remote hacking buildup stage on this enemy.
    pub fn remote_hacking_stage(&self) -> i32 {
        self.remote_hacking_stage
    }

    /// Current guard poise remaining before a guard break.
    pub fn guard_poise(&self) -> i32 {
        self.guard_poise
    }

    /// Maximum guard poise capacity configured on this enemy.
    pub fn guard_poise_max(&self) -> i32 {
        self.guard_poise_max
    }

    /// Whether this enemy leads a coordinated enemy group formation.
    pub fn is_group_leader(&self) -> bool {
        self.is_group_leader.get()
    }

    /// Handle of the leader of this enemy's group formation, or `None` when unset.
    pub fn group_leader_handle(&self) -> Option<EntityHandle> {
        self.group_leader_handle
            .is_some()
            .then_some(self.group_leader_handle)
    }

    /// Whether this enemy is currently sliding down a steep slope.
    pub fn is_slope_slide_active(&self) -> bool {
        self.slope_slide_active.get()
    }

    /// Number of consecutive damage hits received by this enemy.
    pub fn consecutive_damage_hit_count(&self) -> i32 {
        self.consecutive_damage_hit_count
    }

    /// Number of knockdown-contributing hits accumulated on this enemy.
    pub fn knockdown_hit_count(&self) -> i32 {
        self.knockdown_hit_count
    }

    /// Whether a head look-at target was requested for this enemy this update.
    pub fn is_look_at_target_requested(&self) -> bool {
        self.look_at_target_requested.get()
    }

    /// Whether automatic firing is permitted on this enemy without the standard firing flag.
    pub fn allows_auto_fire_without_flag(&self) -> bool {
        self.allow_auto_fire_without_flag.get()
    }

    /// Embedded search-navigation waypoint state of this enemy.
    pub fn search_nav(&self) -> &EnemySearchNav {
        &self.search_nav
    }

    /// Embedded dialogue head look-at controller of this enemy.
    pub fn talk_head_look_at(&self) -> &BoneLookAtController {
        &self.talk_head_look_at
    }

    /// Embedded combat head look-at controller of this enemy.
    pub fn combat_head_look_at(&self) -> &BoneLookAtController {
        &self.combat_head_look_at
    }

    /// Handle of the shield entity held by this enemy, or `None` when unset.
    pub fn shield_handle(&self) -> Option<EntityHandle> {
        self.shield_handle.is_some().then_some(self.shield_handle)
    }

    /// Handle of the EMP spine attachment on this enemy, or `None` when unset.
    pub fn emp_spine_handle(&self) -> Option<EntityHandle> {
        self.emp_spine_handle
            .is_some()
            .then_some(self.emp_spine_handle)
    }

    /// Handle of the secondary parts entity on this enemy, or `None` when unset.
    pub fn em_parts_handle(&self) -> Option<EntityHandle> {
        self.em_parts_handle
            .is_some()
            .then_some(self.em_parts_handle)
    }

    /// Handle of equipment currently attached to this enemy, or `None` when unset.
    pub fn attached_equipment(&self) -> Option<EntityHandle> {
        self.attached_equipment
            .is_some()
            .then_some(self.attached_equipment)
    }

    /// Whether this enemy currently has a shield equipped.
    pub fn has_shield_equipped(&self) -> bool {
        self.has_shield_equipped != 0
    }

    /// Whether this enemy is currently unarmed.
    pub fn is_unarmed(&self) -> bool {
        self.is_unarmed != 0
    }

    /// Whether primary weapon mesh display is suppressed on this enemy.
    pub fn suppresses_primary_weapon_display(&self) -> bool {
        self.suppress_primary_weapon_display.get()
    }

    /// Remaining cooldown timer before another shield hit reaction triggers.
    pub fn shield_hit_cooldown(&self) -> f32 {
        self.shield_hit_cooldown
    }

    /// Remaining cooldown timer before this enemy may dodge again.
    pub fn dodge_cooldown(&self) -> f32 {
        self.dodge_cooldown
    }

    /// Remaining cooldown timer before this enemy may re-enter a stun state.
    pub fn stun_reenter_cooldown(&self) -> f32 {
        self.stun_reenter_cooldown
    }

    /// Remaining timer during which gravity is suppressed on this enemy.
    pub fn gravity_suppression_timer(&self) -> f32 {
        self.gravity_suppression_timer
    }

    /// Activates this enemy and refreshes visibility on its model, weapons, and attached equipment.
    pub fn activate(&mut self) {
        let f = self.vt().vActivate;
        // SAFETY: `self` is a live `EmBase` and `f` comes from its own vtable.
        unsafe { f(self) };
    }

    /// Applies scaled damage to this enemy through `vOnDamage` and returns the computed damage before intangibility clamping.
    pub fn apply_damage(
        &mut self,
        base_damage: i32,
        hit: Option<&mut cDmgHitWk>,
        damage_scale: f32,
    ) -> u32 {
        let f = self.vt().vOnDamage;
        let hit_ptr = hit.map_or(null_mut(), from_mut);
        // SAFETY: `self` is a live `EmBase`, `hit_ptr` is null or valid for the call, and `f` is its own vtable slot.
        unsafe { f(self, base_damage, hit_ptr, damage_scale) }
    }

    /// Starts or schedules hitstop on this enemy for `frames` frames at time `scale` after `delay` frames.
    pub fn start_hit_stop(&mut self, frames: i32, scale: f32, delay: i32) {
        let f = self.vt().vSetHitStop;
        let behavior: &mut Behavior = self;
        // SAFETY: `behavior` is a live `EmBase` viewed as `Behavior` and `f` is its own vtable slot.
        unsafe { f(behavior, frames.max(0), scale, delay.max(0)) };
    }

    /// Evaluates attack eligibility and starts an attack or controlled action when allowed.
    pub fn try_attack(&mut self) -> bool {
        let f = self.vt().vTryAttack;
        // SAFETY: `self` is a live `EmBase` and `f` comes from its own vtable.
        unsafe { f(self) }.get()
    }

    /// Emits sound event `name` at world position `pos` through `vEmitSoundAtPos`, returning the sound handle or 0.
    pub fn emit_sound_at_pos(
        &mut self,
        name: &CStr,
        mut pos: cVec4,
        attached: Option<&mut BehaviorAppBase>,
        bone_id: Option<u32>,
        flags: SoundEventFlags,
    ) -> u32 {
        let f = self.vt().vEmitSoundAtPos;
        let attached_ptr = attached.map_or(null_mut(), from_mut);
        let bone = bone_id.unwrap_or(u32::MAX);
        // SAFETY: `self` is a live `EmBase`, `name` is NUL-terminated, `pos` is a local vector, and `f` is its own vtable slot.
        unsafe { f(self, name.as_cptr(), &mut pos, attached_ptr, bone, flags) }
    }

    /// Fires a bullet from `bone_id` (or the model transform when `None`), optionally aimed at the current target with random spread; advances the main RNG.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn fire_aimed_bullet_from_bone(
        &mut self,
        _scene: &mut Scene<'_>,
        bone_id: Option<u16>,
        mut local_offset: cVec4,
        speed_scale: f32,
        aim_at_target: bool,
        alt_weapon_type: bool,
        random_spread_rad: Option<f32>,
        out_muzzle_pos: Option<&mut cVec4>,
    ) {
        let bone = bone_id.map_or(-1, i32::from);
        let (apply_spread, spread_rad) = match random_spread_rad {
            Some(rad) => (BOOL::TRUE, rad),
            None => (BOOL::FALSE, 0.0),
        };
        let out_ptr = out_muzzle_pos.map_or(null_mut(), from_mut);
        // SAFETY: `self` is a live `EmBase`, caller upholds the thread invariant, and pointers are valid or null.
        unsafe {
            EmBase_FireAimedBulletFromBone(
                self,
                bone,
                &mut local_offset,
                speed_scale,
                BOOL::from(aim_at_target),
                BOOL::from(alt_weapon_type),
                out_ptr,
                apply_spread,
                spread_rad,
            );
        }
    }

    /// Spawns an expanding shockwave ring bullet owned by this enemy at `position`.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn spawn_shockwave_ring(
        &mut self,
        _scene: &mut Scene<'_>,
        mut position: cVec4,
        speed: f32,
        lifetime_frames: f32,
        mut rotation: cVec4,
        radius: f32,
        alt_weapon_type: bool,
    ) {
        // SAFETY: `self` is a live `EmBase`, caller upholds the thread invariant, and vector pointers are valid locals.
        unsafe {
            EmBase_SpawnShockwaveRingBullet(
                self,
                &mut position,
                speed,
                lifetime_frames,
                &mut rotation,
                radius,
                BOOL::from(alt_weapon_type),
            );
        }
    }

    /// Fires a 21-bullet radial spread from `bone_id` (or the model transform when `None`), optionally writing the muzzle world position; advances the main RNG.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn fire_ring_spread_21_bullets(
        &mut self,
        _scene: &mut Scene<'_>,
        bone_id: Option<u16>,
        mut local_offset: cVec4,
        out_muzzle_pos: Option<&mut cVec4>,
    ) {
        let bone = bone_id.map_or(-1, i32::from);
        let out_ptr = out_muzzle_pos.map_or(null_mut(), from_mut);
        // SAFETY: `self` is a live `EmBase`, caller upholds the thread invariant, and pointers are valid or null.
        unsafe { EmBase_FireRingSpread21Bullets(self, bone, &mut local_offset, out_ptr) };
    }

    /// Fires a hover-flight bullet from bone `0xf01` of this enemy's primary class weapon when it is an `Em0030`; advances the main RNG.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn fire_hover_flight_bullet(&mut self, _scene: &mut Scene<'_>) {
        // SAFETY: `self` is a live `EmBase` and caller upholds the thread invariant.
        unsafe { EmBase_FireHoverFlightBullet(self) };
    }

    /// Fires a burst from this controlled enemy's primary class weapon, consuming ammo and emitting muzzle effects; advances the main RNG.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn fire_controlled_weapon_shot(&mut self, _scene: &mut Scene<'_>) {
        // SAFETY: `self` is a live `EmBase` and caller upholds the thread invariant.
        unsafe { EmBase_FireControlledWeaponShot(self) };
    }

    /// Fires a head-mounted bullet from bone 1 of this controlled enemy; advances the main RNG.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn fire_controlled_head_bullet(&mut self, _scene: &mut Scene<'_>) {
        // SAFETY: `self` is a live `EmBase` and caller upholds the thread invariant.
        unsafe { EmBase_FireControlledHeadBullet(self) };
    }

    /// Fires a bullet from bone `0x130` with weapon-type mode bit `mode & 1`; advances the main RNG.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn fire_bone_130_bullet(&mut self, _scene: &mut Scene<'_>, mode: u32) {
        // SAFETY: `self` is a live `EmBase` and caller upholds the thread invariant.
        unsafe { EmBase_FireBone130Bullet(self, mode) };
    }

    /// Updates the attached laser beam entity's transform and state on this enemy.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn update_attached_laser_beam(&mut self, _scene: &mut Scene<'_>) {
        // SAFETY: `self` is a live `EmBase` and caller upholds the thread invariant.
        unsafe { EmBase_UpdateAttachedLaserBeam(self) };
    }

    /// Whether this enemy is acting as a player buddy or is directly controlled by 2B.
    pub fn is_buddy_or_controlled_by_2b(&self) -> bool {
        self.is_player_buddy.get() || self.is_2b_controlled.get()
    }

    /// Base attack value computed from this enemy's level table row, object variant, and damage-reduction shield.
    #[allow(deprecated)]
    pub fn exp_base_attack_for_level(&self) -> i32 {
        // SAFETY: `self` is a live `EmBase` and the callee only reads its level row and flags.
        unsafe { EmBase_GetExpInfoByLevel(from_ref(self).cast_mut()) }
    }

    /// Outgoing attack damage multiplier from variant, corpse scale, buddy/control flags, and active taunt.
    #[allow(deprecated)]
    pub fn attack_damage_scale(&self) -> f32 {
        // SAFETY: `self` is a live `EmBase` and the callee only reads its own state and global flags.
        unsafe { EmBase_GetAttackDamageScale(from_ref(self).cast_mut()) }
    }

    /// Starts the 2-second gravity pull effect toward `center`; returns `false` when `center` is not finite.
    pub fn set_gravity_pull_effect(&mut self, center: cVec3) -> bool {
        if !center.is_finite() {
            return false;
        }
        self.gravity_pull_timer = 2.0;
        self.gravity_pull_center = cVec4::new(center.x, center.y, center.z, 1.0);
        true
    }

    /// Updates the closest entity to avoid when `handle` is closer than the current one and resets the 0.2s avoid timer.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn set_closest_avoid_entity(&mut self, _scene: &mut Scene<'_>, mut handle: EntityHandle) {
        // SAFETY: `self` is a live `EmBase`, `handle` is a valid local, and caller upholds the thread invariant.
        unsafe { EmBase_SetClosestAvoidEntity(self, &mut handle) };
    }

    /// Emits viewer particle `effect_id` on this enemy's viewer socket, optionally propagating to active `Em0030Parts`.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn emit_viewer_particle(
        &mut self,
        _scene: &mut Scene<'_>,
        effect_id: i32,
        propagate_em0030_parts: bool,
    ) {
        // SAFETY: `self` is a live `EmBase` and caller upholds the thread invariant.
        unsafe { EmBase_EmitViewerParticle(self, effect_id, BOOL::from(propagate_em0030_parts)) };
    }

    /// Spawns a footstep ground or water splash effect at `bone_id` (or model transform when `None`).
    #[allow(deprecated)]
    pub fn spawn_footstep_particle(
        &mut self,
        footstep_type: i32,
        bone_id: Option<u16>,
        material_flags: u32,
    ) {
        let bone = bone_id.map_or(-1, i32::from);
        // SAFETY: `self` is a live `EmBase` and the callee bounds-checks the bone index.
        unsafe { EmBase_SpawnFootstepParticle(self, footstep_type, bone, material_flags) };
    }

    /// Recomputes this enemy's time scale from animation state, difficulty, slow-motion blend, and hitstop state.
    #[allow(deprecated)]
    pub fn update_time_scale(&mut self) {
        // SAFETY: `self` is a live `EmBase`.
        unsafe { EmBase_1406faaa0(self) };
    }

    /// Refreshes the controlled player's `CharacterController` pointer and applies forced-move or talk-range stick input.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn update_controlled_ai_input(&mut self, _scene: &mut Scene<'_>) {
        // SAFETY: `self` is a live `EmBase` and caller upholds the thread invariant.
        unsafe { EmBase_1406b7880(self) };
    }

    /// Updates aggro awareness state and acquires or clears the current target handle.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn update_aggro_target(&mut self, _scene: &mut Scene<'_>) {
        // SAFETY: `self` is a live `EmBase` and caller upholds the thread invariant.
        unsafe { EmBase_UpdateAggroTarget(self) };
    }

    /// Updates active melee/weapon attack hitboxes and attack alert flags for this enemy.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn update_attack_hitboxes(&mut self, _scene: &mut Scene<'_>) {
        // SAFETY: `self` is a live `EmBase` and caller upholds the thread invariant.
        unsafe { EmBase_UpdateAttackHitboxes(self) };
    }

    /// Runs ground and wall collision ray/capsule sweeps and penetration resolution for this enemy.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn update_ground_and_wall_collision(&mut self, _scene: &mut Scene<'_>) {
        // SAFETY: `self` is a live `EmBase` and caller upholds the thread invariant.
        unsafe { EmBase_UpdateGroundAndWallCollision(self) };
    }

    /// Applies gravity acceleration and path-trigger push forces to this enemy.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn update_gravity_and_trigger_push(&mut self, _scene: &mut Scene<'_>) {
        // SAFETY: `self` is a live `EmBase` and caller upholds the thread invariant.
        unsafe { EmBase_UpdateGravityAndTriggerPush(self) };
    }

    /// Updates gravity zone orientation, ground ray collision, slope slide, and bone attachment for this enemy.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn update_gravity_zone_and_ground_collision(&mut self, _scene: &mut Scene<'_>) {
        // SAFETY: `self` is a live `EmBase` and caller upholds the thread invariant.
        unsafe { EmBase_UpdateGravityZoneAndGroundCollision(self) };
    }

    /// Raycasts terrain under this enemy to align its slope pitch and roll angles.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn update_slope_pitch_roll(&mut self, _scene: &mut Scene<'_>) {
        // SAFETY: `self` is a live `EmBase` and caller upholds the thread invariant.
        unsafe { EmBase_UpdateSlopePitchRoll(self) };
    }

    /// Computes yaw and pitch angles from this enemy toward its current target's lock-on point.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn update_target_look_at_angles(&mut self, _scene: &Scene<'_>) {
        // SAFETY: `self` is a live `EmBase` and caller upholds the thread invariant.
        unsafe { EmBase_UpdateTargetLookAtAngles(self) };
    }

    /// Ticks automatic weapon firing, ammo consumption, and bullet spawning for this enemy.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn update_weapon_auto_fire(&mut self, _scene: &mut Scene<'_>) {
        // SAFETY: `self` is a live `EmBase` and caller upholds the thread invariant.
        unsafe { EmBase_UpdateWeaponAutoFire(self) };
    }

    /// Ticks burn damage, fire spread exposure, and combust particle decay on this enemy.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn update_combust_effect(&mut self, _scene: &mut Scene<'_>) {
        // SAFETY: `self` is a live `EmBase` and caller upholds the thread invariant.
        unsafe { EmBase_UpdateCombustEffect(self) };
    }

    /// Updates coordinated enemy group membership, formation movement requests, and attack cooldowns.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn update_group_formation_and_cooldowns(&mut self, _scene: &mut Scene<'_>) {
        // SAFETY: `self` is a live `EmBase` and caller upholds the thread invariant.
        unsafe { EmBase_UpdateGroupFormationAndCooldowns(self) };
    }

    /// Ticks the hijack-boost buff timer and draws aggro from nearby enemies.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn update_hijack_boost_effect(&mut self, _scene: &mut Scene<'_>) {
        // SAFETY: `self` is a live `EmBase` and caller upholds the thread invariant.
        unsafe { EmBase_UpdateHijackBoostEffect(self) };
    }

    /// Updates remote-hacking progress, subjugated state transitions, and hijack interaction events.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn update_hacked_and_subjugated_state(&mut self, _scene: &mut Scene<'_>) {
        // SAFETY: `self` is a live `EmBase` and caller upholds the thread invariant.
        unsafe { EmBase_UpdateHackedAndSubjugatedState(self) };
    }

    /// Updates the hacking propagation beam projectiles and hacking gauge HUD for this enemy.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn update_hacking_propagation_beam(&mut self, _scene: &mut Scene<'_>) {
        // SAFETY: `self` is a live `EmBase` and caller upholds the thread invariant.
        unsafe { EmBase_UpdateHackingPropagationBeam(self) };
    }

    /// Processes direct player control actions, self-destruct hold, and weapon firing on a controlled enemy.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn update_player_controlled_enemy(&mut self, _scene: &mut Scene<'_>) {
        // SAFETY: `self` is a live `EmBase` and caller upholds the thread invariant.
        unsafe { EmBase_UpdatePlayerControlledEnemy(self) };
    }

    /// Reads movement and jump inputs from a player riding this enemy and handles dismount triggers.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn update_ridden_input(&mut self, _scene: &mut Scene<'_>) {
        // SAFETY: `self` is a live `EmBase` and caller upholds the thread invariant.
        unsafe { EmBase_UpdateRiddenInput(self) };
    }

    /// Updates buddy path-following along the controlled player's recent footprint trail.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn update_buddy_footprint_follow(&mut self, _scene: &mut Scene<'_>) {
        // SAFETY: `self` is a live `EmBase` and caller upholds the thread invariant.
        unsafe { EmBase_UpdateBuddyFootPrintFollow(self) };
    }

    /// Updates manual lock-on and auto-target camera tracking while this enemy is player-controlled.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn update_controlled_enemy_camera(&mut self, _scene: &mut Scene<'_>) {
        // SAFETY: `self` is a live `EmBase` and caller upholds the thread invariant.
        unsafe { EmBase_UpdateControlledEnemyCamera(self) };
    }

    /// Ticks this enemy's electric shield hitbox and emits shield damage hits into the world.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn update_electric_shield_attack(&mut self, _scene: &mut Scene<'_>) {
        // SAFETY: `self` is a live `EmBase` and caller upholds the thread invariant.
        unsafe { EmBase_UpdateElectricShieldAttack(self) };
    }

    /// Evaluates flashlight beam exposure from the player's pod to build and trigger flashlight taunt.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn update_flashlight_taunt(&mut self, _scene: &mut Scene<'_>) {
        // SAFETY: `self` is a live `EmBase` and caller upholds the thread invariant.
        unsafe { EmBase_UpdateFlashlightTaunt(self) };
    }

    /// Emits footstep sounds and particles based on animation sequence events and ground contact.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn update_footstep_sounds(&mut self, _scene: &mut Scene<'_>) {
        // SAFETY: `self` is a live `EmBase` and caller upholds the thread invariant.
        unsafe { EmBase_UpdateFootstepSounds(self) };
    }

    /// Whether this enemy is acting as a player-allied buddy.
    pub fn is_player_buddy(&self) -> bool {
        self.is_player_buddy.get()
    }

    /// Whether this enemy is currently under remote hijack control.
    pub fn is_remotely_controlled(&self) -> bool {
        self.is_remotely_controlled.get()
    }

    /// Handle of the entity currently hijacking this enemy, or `None` when unset.
    pub fn hijacker_handle(&self) -> Option<EntityHandle> {
        self.hijacker_handle
            .is_some()
            .then_some(self.hijacker_handle)
    }

    /// Handle of the player owning this enemy as a buddy, or `None` when unset.
    pub fn buddy_owner_handle(&self) -> Option<EntityHandle> {
        self.buddy_owner_player_handle
            .is_some()
            .then_some(self.buddy_owner_player_handle)
    }

    /// Handle of the rider mounted on this enemy, or `None` when unset.
    pub fn mounted_rider_handle(&self) -> Option<EntityHandle> {
        self.mounted_rider_handle
            .is_some()
            .then_some(self.mounted_rider_handle)
    }

    /// Handle of the mount entity this enemy is riding, or `None` when unset.
    pub fn mount_entity_handle(&self) -> Option<EntityHandle> {
        self.mount_entity_handle
            .is_some()
            .then_some(self.mount_entity_handle)
    }

    /// Remaining taunt duration on this enemy in seconds.
    pub fn taunt_timer(&self) -> f32 {
        self.taunt_timer
    }

    /// Damage multiplier currently active from taunt on this enemy.
    pub fn taunt_multiplier(&self) -> f32 {
        self.taunt_multiplier
    }

    /// Remaining death-immunity floor timer on this enemy in seconds.
    pub fn death_immunity_timer(&self) -> f32 {
        self.death_immunity_timer
    }

    /// Remaining zero-gravity status timer on this enemy in seconds.
    pub fn zero_gravity_timer(&self) -> f32 {
        self.zero_gravity_timer
    }

    /// Whether the HP bar display is suppressed on this enemy.
    pub fn is_hp_bar_hidden(&self) -> bool {
        self.display_hp_bar_off.get()
    }

    /// Enables or disables suppressing the HP bar display on this enemy.
    pub fn set_hp_bar_hidden(&mut self, hidden: bool) {
        self.display_hp_bar_off = BOOL::from(hidden);
    }

    /// Whether this enemy vanishes on death without playing a corpse death state.
    pub fn is_disappear_die(&self) -> bool {
        self.disappear_die.get()
    }

    /// Enables or disables vanishing immediately on death for this enemy.
    pub fn set_disappear_die(&mut self, disappear: bool) {
        self.disappear_die = BOOL::from(disappear);
    }

    /// Whether eye glow visual effects are suppressed on this enemy.
    pub fn suppresses_eye_fx(&self) -> bool {
        self.suppress_eye_fx.get()
    }

    /// Enables or disables suppressing eye glow visual effects on this enemy.
    pub fn set_suppress_eye_fx(&mut self, suppress: bool) {
        self.suppress_eye_fx = BOOL::from(suppress);
    }
}

impl EnemySearchNav {
    /// Owner entity handle tracked by this search navigation state, or `None` when unset.
    pub fn owner_handle(&self) -> Option<EntityHandle> {
        self.owner_handle.is_some().then_some(self.owner_handle)
    }

    /// Whether waypoint search navigation is currently active.
    pub fn is_active(&self) -> bool {
        self.active.get()
    }

    /// Whether direct line-of-sight exists toward the search target.
    pub fn has_direct_los(&self) -> bool {
        self.has_direct_los.get()
    }

    /// Final world-space target position of this search navigation query.
    pub fn target_pos(&self) -> cVec3 {
        self.target_pos
    }

    /// Next intermediate world-space waypoint position along the search path.
    pub fn next_waypoint_pos(&self) -> cVec3 {
        self.next_waypoint_pos
    }

    /// Current navigation graph node index.
    pub fn current_node_index(&self) -> u8 {
        self.current_node_index
    }

    /// Destination navigation graph node index.
    pub fn target_node_index(&self) -> u8 {
        self.target_node_index
    }
}

/// Returns the global enemy manager, or None if not yet initialized.
pub fn em_base_manager() -> Option<&'static mut EmBaseManagerImplement> {
    unsafe { GetEmBaseManager().as_mut() }
}

impl EmBaseManagerImplement {
    /// Whether `enemy` is registered in the manager's list of hijacked enemies.
    pub fn is_hijacked(&mut self, enemy: &mut EmBase) -> bool {
        unsafe { EmBaseManagerImplement_vIsHijacked(self, enemy) != 0 }
    }

    /// Whether `enemy` is registered in the manager's list of hijacked enemies.
    #[deprecated(note = "use is_hijacked(enemy)")]
    pub fn should_skip(&mut self, enemy: &mut EmBase) -> bool {
        self.is_hijacked(enemy)
    }

    /// Whether the controlled-enemy handle the manager keeps resolves to a live enemy.
    pub fn has_tracked_enemy(&mut self) -> bool {
        unsafe { EmBaseManagerImplement_vHasControlledEnemy(self, null_mut()) != 0 }
    }

    pub fn rebuild_target_lists(&mut self) {
        let f = self.vt().vRebuildTargetLists;
        unsafe { f(self) }
    }

    pub fn purge_and_tick_timers(&mut self) {
        let f = self.vt().vPurgeAndTickTimers;
        unsafe { f(self) }
    }

    pub fn any_hijacked_flagged(&mut self) -> bool {
        let f = self.vt().vHasRemoteHackableHijackedEnemy;
        unsafe { f(self) != 0 }
    }

    /// The manager's list of enemy handles, up to 256, for changes; resolve each handle before use.
    pub fn active_enemies_mut(&mut self) -> &mut StaticArray<EntityHandle, 256> {
        &mut self.all_enemies
    }

    /// The manager's list of enemy handles, up to 256; resolve each handle before use.
    pub fn active_enemies(&self) -> &StaticArray<EntityHandle, 256> {
        &self.all_enemies
    }

    /// Currently tracked hostile enemy handles, up to 256; resolve each handle before use.
    pub fn hostile_enemies(&self) -> &StaticArray<EntityHandle, 256> {
        &self.hostile_enemies
    }

    /// Currently tracked attack-boosted enemy handles, up to 256; resolve each handle before use.
    pub fn boosted_enemies(&self) -> &StaticArray<EntityHandle, 256> {
        &self.boosted_enemies
    }

    /// Whether any managed enemy is currently flagged as aggressive.
    pub fn any_enemy_aggressive(&self) -> bool {
        self.any_enemy_aggressive != 0
    }

    /// Whether any managed enemy is currently flagged as in battle.
    pub fn any_enemy_in_battle(&self) -> bool {
        self.any_enemy_in_battle != 0
    }

    /// The listed enemies that resolve, are not hijacked, lie closer than the square root of `squared_radius` to `player_pos`, can be taunted and have at most 0.5 left on their taunt timer; empty while the manager's controlled-enemy handle resolves.
    pub fn tauntable_enemies(
        &mut self,
        player_pos: &cVec3,
        squared_radius: f32,
    ) -> Vec<&'static mut EmBase> {
        if self.has_tracked_enemy() {
            return Vec::new();
        }
        let count = self.active_enemies().len();
        let mut out = Vec::new();
        for i in 0..count {
            let Some(enemy) = self.active_enemies_mut()[i].get_behavior_mut::<EmBase>() else {
                continue;
            };
            if self.is_hijacked(enemy) {
                continue;
            }
            if enemy.squared_distance_to(player_pos) >= squared_radius {
                continue;
            }
            if !enemy.can_be_taunted() {
                continue;
            }
            if enemy.is_taunt_active() {
                continue;
            }
            out.push(enemy);
        }
        out
    }
}
