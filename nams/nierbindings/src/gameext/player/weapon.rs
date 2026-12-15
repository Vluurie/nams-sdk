//! Weapons.
//!
//! `BehaviorWeapon` is the class of a character's weapon. It is built on `BehaviorAppBase` and is
//! an object of its own: a `Pl0000` holds the handles of its weapons in five weapon slots, and next
//! to each weapon a `BehaviorWpParent`, a second object the weapon hangs on while it is drawn.
//! Sheathed, a weapon sits on a bone of its owner. Drawn, it follows its parent, the parent
//! follows its owner's root, and the weapon plays on its own animation manager the clip named like
//! the owner's current clip; except for 9S it follows only while the two names match.

use std::ptr::null_mut;

use crate::CCharArrayExt;
use crate::bindings::BOOL;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    BehaviorWeapon_EmitDisappearEffect, BehaviorWeapon_EndFlyToPoint, BehaviorWeapon_EndLaunch,
    BehaviorWeapon_EndThrow, BehaviorWeapon_ReleaseThrow, BehaviorWeapon_SetRootMotionXzScale,
    BehaviorWeapon_StartFlyToPoint, BehaviorWeapon_StartLaunch, BehaviorWeapon_StartThrow,
};
use crate::bindings::{
    Hw::cVec3,
    cModel::{
        Behavior::{BehaviorWeapon, Entity},
        BehaviorEx::{ExAtkCombo, ExWeaponInfo},
        DmgWkDamageType,
        Entity::EntityHandle,
    },
};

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
}
