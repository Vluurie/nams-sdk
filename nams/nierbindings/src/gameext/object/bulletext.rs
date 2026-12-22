//! `BehaviorBullet`: a projectile.
//!
//! Built on `BehaviorAppBase`, so a bullet is an actor in its own right, with a model and a place
//! in the lanes. The pod's shots are bullets, and so is what its programs send out.

use std::ffi::CString;
use std::mem::transmute;

use nams_sdk_derive::with_unchecked;

use crate::CStrPtr;
use crate::bindings::BOOL;
use crate::bindings::Effect::EffectContainerId;
use crate::bindings::Hw::cVec3;
use crate::bindings::app::Enums::eObj;
use crate::bindings::cModel::Behavior::BAB::BehaviorBullet::{BehaviorBullet, BulletType};
use crate::bindings::cModel::Behavior::{Behavior, Entity};
use crate::bindings::cModel::Entity::EntityHandle;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    BehaviorBullet_AttachAnchor0ToEntityBone, BehaviorBullet_AttachAnchor1ToEntityBone,
    BehaviorBullet_SetAnchor1WorldPos, BehaviorBullet_SetEffectByContainerId,
    BehaviorBullet_SetExplodeEffectIds, BehaviorBullet_SetHitEffectIds,
    BehaviorBullet_SetHomingPosition, BehaviorBullet_SetHomingTarget,
    BehaviorBullet_SetHomingTargetViaPosition, BehaviorBullet_SetImpactSoundName,
    BehaviorBullet_SetScaleAndRootMotionScale, BehaviorBullet_SetupBullet,
};
use crate::gameext::threads::Scene;

impl BehaviorBullet {
    /// The post-init recalculation, called after bullet fields are written directly.
    pub fn vt_post_init_recalc(&mut self) {
        // SAFETY: `self.vt` points to a valid vtable with slot 8 taking `*mut BehaviorBullet`.
        unsafe {
            transmute::<usize, extern "C" fn(*mut BehaviorBullet)>(
                self.vt.cast::<usize>().add(8).read(),
            )(self)
        }
    }

    /// Homes on `target` for `homing_time` ticks after `homing_delay` ticks (ticks at time scale 1.0, clamped at zero), turning `turn_rate` of the remaining angle but at most `max_turn_angle` radians per flight step; does nothing when `target` has no behavior or no lock-on extension.
    #[allow(deprecated)]
    pub fn set_homing_target(
        &mut self,
        target: &mut Entity,
        homing_time: f32,
        turn_rate: f32,
        max_turn_angle: f32,
        homing_delay: f32,
    ) {
        // SAFETY: `self` is a live `BehaviorBullet` and `target` a live `Entity`.
        unsafe {
            BehaviorBullet_SetHomingTarget(
                self,
                target,
                homing_time.max(0.0),
                turn_rate,
                max_turn_angle,
                homing_delay.max(0.0),
            )
        }
    }

    /// Homes on the world point `position` for `homing_time` ticks after `homing_delay` ticks (ticks at time scale 1.0, clamped at zero), turning `turn_rate` of the remaining angle but at most `max_turn_angle` radians per flight step; clears the target handle, and a `homing_time` of zero only stores the point.
    #[allow(deprecated)]
    pub fn set_homing_position(
        &mut self,
        position: &cVec3,
        homing_time: f32,
        turn_rate: f32,
        max_turn_angle: f32,
        homing_delay: f32,
    ) {
        let mut position = *position;
        // SAFETY: `self` is a live `BehaviorBullet` and `position` a local copy.
        unsafe {
            BehaviorBullet_SetHomingPosition(
                self,
                &mut position,
                homing_time.max(0.0),
                turn_rate,
                max_turn_angle,
                homing_delay.max(0.0),
            )
        }
    }

    /// Homes for `homing_time` ticks after `homing_delay` ticks, aiming at `position` while `position_time` ticks run down and at `target` after that (ticks at time scale 1.0, clamped at zero), turning `turn_rate` of the remaining angle but at most `max_turn_angle` radians per flight step; does nothing, the point included, when `target` has no behavior or no lock-on extension.
    #[allow(deprecated, clippy::too_many_arguments)]
    pub fn set_homing_target_via_position(
        &mut self,
        target: &mut Entity,
        position: &cVec3,
        position_time: f32,
        homing_time: f32,
        turn_rate: f32,
        max_turn_angle: f32,
        homing_delay: f32,
    ) {
        let mut position = *position;
        // SAFETY: `self` is a live `BehaviorBullet`, `target` a live `Entity` and `position` a local copy.
        unsafe {
            BehaviorBullet_SetHomingTargetViaPosition(
                self,
                target,
                &mut position,
                position_time.max(0.0),
                homing_time.max(0.0),
                turn_rate,
                max_turn_angle,
                homing_delay.max(0.0),
            )
        }
    }

    /// World position the bullet homes on while it tracks no lock-on target; for `TARGETED_MORTAR_SHOT`, `LOBBED_BOMB` and `LOCKON_STRIKE_SHOT` bullets also the point it flies to.
    pub fn target_position(&self) -> cVec3 {
        self.target_position
    }

    /// Sets the world position the bullet homes on while it tracks no lock-on target; for `TARGETED_MORTAR_SHOT`, `LOBBED_BOMB` and `LOCKON_STRIKE_SHOT` bullets also the point it flies to.
    pub fn set_target_position(&mut self, position: cVec3) {
        self.target_position = position;
    }

    /// Projectile behavior variant driving this bullet's update dispatch.
    pub fn bullet_type(&self) -> BulletType {
        self.bullet_type
    }

    /// World position recorded when this bullet began its trajectory or current phase.
    pub fn initial_position(&self) -> cVec3 {
        self.initial_position
    }

    /// Remaining homing time in ticks at time scale 1.0; the bullet steers only while it is above zero.
    pub fn homing_time(&self) -> f32 {
        self.homing_time
    }

    /// Sets the remaining homing time in ticks at time scale 1.0, clamped at zero; the homing cutoff time is left unchanged.
    pub fn set_homing_time(&mut self, ticks: f32) {
        self.homing_time = ticks.max(0.0);
    }

    /// Remaining ticks at time scale 1.0 the bullet aims at its target position instead of its target; non-zero only after `set_homing_target_via_position`.
    pub fn homing_position_time(&self) -> f32 {
        self.homing_position_time
    }

    /// Homing ends once the remaining homing time is below this value, in ticks at time scale 1.0; only checked while the bullet is inside the homing stop distance.
    pub fn homing_cutoff_time(&self) -> f32 {
        self.homing_cutoff_time
    }

    /// Remaining ticks at time scale 1.0 before the bullet starts to steer; the homing time does not count down while it runs.
    pub fn homing_delay(&self) -> f32 {
        self.homing_delay
    }

    /// Sets the ticks at time scale 1.0 before the bullet starts to steer, clamped at zero; the homing time does not count down while it runs.
    pub fn set_homing_delay(&mut self, ticks: f32) {
        self.homing_delay = ticks.max(0.0);
    }

    /// Fraction (0 to 1) of the angle to the aim point the bullet turns per flight step, not scaled by the time scale; `HACKING_HOMING_SHOT` bullets raise it every update up to 1.0.
    pub fn homing_turn_rate(&self) -> f32 {
        self.homing_turn_rate
    }

    /// Sets the fraction (0 to 1) of the angle to the aim point the bullet turns per flight step, not scaled by the time scale; `HACKING_HOMING_SHOT` bullets raise it every update up to 1.0.
    pub fn set_homing_turn_rate(&mut self, rate: f32) {
        self.homing_turn_rate = rate;
    }

    /// Largest turn in radians the bullet makes per flight step while homing; `BulletType::TYPE_0x2b` bullets raise it every update up to pi.
    pub fn homing_max_turn_angle(&self) -> f32 {
        self.homing_max_turn_angle
    }

    /// Sets the largest turn in radians the bullet makes per flight step while homing; `BulletType::TYPE_0x2b` bullets raise it every update up to pi.
    pub fn set_homing_max_turn_angle(&mut self, radians: f32) {
        self.homing_max_turn_angle = radians;
    }

    /// Distance in world units to the aim point below which the bullet stops steering; inside it homing ends as soon as the homing time drops below the homing cutoff time.
    pub fn homing_stop_distance(&self) -> f32 {
        self.homing_stop_distance
    }

    /// Sets the distance in world units to the aim point below which the bullet stops steering; inside it homing ends as soon as the homing time drops below the homing cutoff time.
    pub fn set_homing_stop_distance(&mut self, distance: f32) {
        self.homing_stop_distance = distance;
    }

    /// Multiplier on the bullet's per-tick movement, 1.0 at normal speed; `BulletType::TYPE_0x2b` bullets move without reading it.
    pub fn speed_scale(&self) -> f32 {
        self.speed_scale
    }

    /// Sets the multiplier on the bullet's per-tick movement; `BulletType::TYPE_0x2b` bullets move without reading it.
    pub fn set_speed_scale(&mut self, scale: f32) {
        self.speed_scale = scale;
    }

    /// Handle of the entity that fired this bullet.
    pub fn shooter_handle(&self) -> EntityHandle {
        self.handle_shooter
    }

    /// Handle of the homing target entity tracked by this bullet.
    pub fn homing_target_handle(&self) -> EntityHandle {
        self.homing_target
    }

    /// Live behavior of the homing target tracked by this bullet, or `None` when unset or gone.
    pub fn homing_target_behavior(&self) -> Option<&Behavior> {
        self.homing_target.get_behavior::<Behavior>()
    }

    /// Handle of the first entity struck by this bullet.
    pub fn first_hit_entity(&self) -> EntityHandle {
        self.first_hit_entity
    }

    /// Handle of the parent bullet that spawned this child projectile.
    pub fn parent_bullet_handle(&self) -> EntityHandle {
        self.parent_bullet_handle
    }

    /// Base damage in hit points dealt by this bullet.
    pub fn damage(&self) -> i32 {
        self.damage
    }

    /// Sets the base damage in hit points dealt by this bullet.
    pub fn set_damage(&mut self, damage: i32) {
        self.damage = damage;
    }

    /// Damage scale multiplier of this bullet.
    pub fn damage_scale(&self) -> f32 {
        self.damage_scale
    }

    /// Sets the damage scale multiplier of this bullet.
    pub fn set_damage_scale(&mut self, scale: f32) {
        self.damage_scale = scale;
    }

    /// Stun gauge damage dealt by this bullet.
    pub fn stun_damage(&self) -> i32 {
        self.stun_damage
    }

    /// Sets the stun gauge damage dealt by this bullet.
    pub fn set_stun_damage(&mut self, stun: i32) {
        self.stun_damage = stun;
    }

    /// Collision hit radius of this bullet in world units.
    pub fn hit_radius(&self) -> f32 {
        self.hit_radius
    }

    /// Sets the collision hit radius in world units, clamped at zero.
    pub fn set_hit_radius(&mut self, radius: f32) {
        self.hit_radius = radius.max(0.0);
    }

    /// Explosion blast radius of this bullet in world units.
    pub fn explosion_radius(&self) -> f32 {
        self.explosion_radius
    }

    /// Sets the explosion blast radius in world units, clamped at zero.
    pub fn set_explosion_radius(&mut self, radius: f32) {
        self.explosion_radius = radius.max(0.0);
    }

    /// Knockback impulse parameter carried by this bullet.
    pub fn knockback_param(&self) -> f32 {
        self.hit_knockback_param
    }

    /// World-space velocity vector of this bullet.
    pub fn world_velocity(&self) -> cVec3 {
        self.world_velocity
    }

    /// Sets the world-space velocity vector of this bullet.
    pub fn set_world_velocity(&mut self, velocity: cVec3) {
        self.world_velocity = velocity;
    }

    /// Elapsed flight time of this bullet in seconds.
    pub fn elapsed_time(&self) -> f32 {
        self.elapsed_time
    }

    /// Remaining despawn delay timer in seconds.
    pub fn despawn_delay_timer(&self) -> f32 {
        self.despawn_delay_timer
    }

    /// Sets the despawn delay timer in seconds, clamped at zero.
    pub fn set_despawn_delay_timer(&mut self, seconds: f32) {
        self.despawn_delay_timer = seconds.max(0.0);
    }

    /// Whether this bullet's attack hitbox is active.
    pub fn is_hitbox_active(&self) -> bool {
        self.hitbox_active.get()
    }

    /// Whether this bullet's attack hitbox is explicitly disabled.
    pub fn is_hitbox_disabled(&self) -> bool {
        self.hitbox_disabled.get()
    }

    /// Disables or re-enables this bullet's attack hitbox.
    pub fn set_hitbox_disabled(&mut self, disabled: bool) {
        self.hitbox_disabled = BOOL::from(disabled);
    }

    /// Health points of a destructible bullet or energy orb.
    pub fn bullet_hp(&self) -> i32 {
        self.bullet_hp
    }

    /// Sets the health points of a destructible bullet or energy orb.
    pub fn set_bullet_hp(&mut self, hp: i32) {
        self.bullet_hp = hp;
    }

    /// Whether this bullet pierces targets instead of stopping on contact.
    pub fn pierces_on_hit(&self) -> bool {
        self.pierce_on_hit.get()
    }

    /// Enables or disables piercing through targets on contact.
    pub fn set_pierce_on_hit(&mut self, pierce: bool) {
        self.pierce_on_hit = BOOL::from(pierce);
    }

    /// Remaining ricochet bounce count.
    pub fn ricochet_count(&self) -> i32 {
        self.ricochet_count
    }

    /// Sets the remaining ricochet bounce count, clamped at zero.
    pub fn set_ricochet_count(&mut self, count: i32) {
        self.ricochet_count = count.max(0);
    }

    /// Whether impact sound effects are suppressed for this bullet.
    pub fn suppresses_impact_sound(&self) -> bool {
        self.suppress_impact_sound.get()
    }

    /// Enables or disables suppressing impact sound effects.
    pub fn set_suppress_impact_sound(&mut self, suppress: bool) {
        self.suppress_impact_sound = BOOL::from(suppress);
    }

    /// Whether this bullet recorded a terrain or world collision hit.
    pub fn has_collision_hit(&self) -> bool {
        self.has_collision_hit.get()
    }

    /// Whether speed damping is active on this bullet.
    pub fn speed_damp_enabled(&self) -> bool {
        self.speed_damp_enabled.get()
    }

    /// Configures speed damping with `enabled`, `rate`, and target `factor`.
    pub fn set_speed_damp(&mut self, enabled: bool, rate: f32, factor: f32) {
        self.speed_damp_enabled = BOOL::from(enabled);
        self.speed_damp_rate = rate;
        self.speed_damp_factor = factor;
    }

    /// Whether offscreen culling is enabled for this bullet.
    pub fn offscreen_cull_enabled(&self) -> bool {
        self.offscreen_cull_enabled.get()
    }

    /// Enables or disables offscreen culling for this bullet.
    pub fn set_offscreen_cull_enabled(&mut self, enabled: bool) {
        self.offscreen_cull_enabled = BOOL::from(enabled);
    }

    /// Initializes shooter ownership, lifetime, and particle effect for this bullet, ignoring non-finite lifetimes.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn setup(
        &mut self,
        _scene: &mut Scene<'_>,
        shooter: &mut Entity,
        mut container: EffectContainerId,
        effect_id: i32,
        lifetime: f32,
        use_player_displacement: bool,
    ) {
        if !lifetime.is_finite() {
            return;
        }
        // SAFETY: caller upholds the scene-thread invariant for emitting bullet effects.
        unsafe {
            BehaviorBullet_SetupBullet(
                self,
                shooter,
                &mut container,
                effect_id,
                lifetime,
                i32::from(use_player_displacement),
            );
        }
    }

    /// Sets the bullet's model scale and synchronizes its animation manager root-motion scale to `scale.x`.
    #[allow(deprecated)]
    pub fn set_scale_with_root_motion(&mut self, mut scale: cVec3) {
        if !scale.is_finite() {
            return;
        }
        unsafe { BehaviorBullet_SetScaleAndRootMotionScale(self, &mut scale) };
    }

    /// Anchors this bullet's primary beam endpoint to `bone_id` on `entity` with local `offset`, ignoring non-finite offsets.
    #[allow(deprecated)]
    pub fn attach_anchor0_to_bone(
        &mut self,
        entity: &mut Entity,
        bone_id: i32,
        mut offset: cVec3,
    ) {
        if !offset.is_finite() {
            return;
        }
        unsafe { BehaviorBullet_AttachAnchor0ToEntityBone(self, entity, bone_id, &mut offset) };
    }

    /// Anchors this bullet's secondary beam endpoint to `bone_id` on `entity` with local `offset`, ignoring non-finite offsets.
    #[allow(deprecated)]
    pub fn attach_anchor1_to_bone(
        &mut self,
        entity: &mut Entity,
        bone_id: i32,
        mut offset: cVec3,
    ) {
        if !offset.is_finite() {
            return;
        }
        unsafe { BehaviorBullet_AttachAnchor1ToEntityBone(self, entity, bone_id, &mut offset) };
    }

    /// Detaches the secondary beam endpoint from any entity and sets its world position, ignoring non-finite positions.
    #[allow(deprecated)]
    pub fn set_anchor1_world_pos(&mut self, mut world_pos: cVec3) {
        if !world_pos.is_finite() {
            return;
        }
        unsafe { BehaviorBullet_SetAnchor1WorldPos(self, &mut world_pos) };
    }

    /// Replaces this bullet's active trail effect with `effect_id` from `container`, fading out the previous effect.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn set_effect_by_container(
        &mut self,
        _scene: &mut Scene<'_>,
        mut container: EffectContainerId,
        effect_id: i32,
    ) {
        // SAFETY: caller upholds the scene-thread invariant for updating effect and bullet registry state.
        unsafe { BehaviorBullet_SetEffectByContainerId(self, &mut container, effect_id) };
    }

    /// Sets the object bank and effect id played when this bullet hits a target.
    #[allow(deprecated)]
    pub fn set_hit_effect(&mut self, effect_obj: eObj, effect_id: u32) {
        unsafe { BehaviorBullet_SetHitEffectIds(self, effect_obj, effect_id) };
    }

    /// Sets the object bank and effect id played when this bullet explodes.
    #[allow(deprecated)]
    pub fn set_explode_effect(&mut self, effect_obj: eObj, effect_id: i32) {
        unsafe { BehaviorBullet_SetExplodeEffectIds(self, effect_obj, effect_id) };
    }

    /// Sets the impact sound event name on this bullet; false when `sound_name` exceeds 63 bytes or contains NUL.
    #[allow(deprecated)]
    pub fn set_impact_sound(&mut self, sound_name: &str) -> bool {
        if sound_name.len() >= 64 {
            return false;
        }
        let Ok(cstr) = CString::new(sound_name) else {
            return false;
        };
        // SAFETY: `cstr` is a NUL-terminated string within the 64-byte destination buffer limit.
        unsafe { BehaviorBullet_SetImpactSoundName(self, cstr.as_cptr()) };
        true
    }
}
