//! `BehaviorBullet`: a projectile.
//!
//! Built on `BehaviorAppBase`, so a bullet is an actor in its own right, with a model and a place
//! in the lanes. The pod's shots are bullets, and so is what its programs send out.

use std::mem::transmute;

use crate::bindings::Hw::cVec3;
use crate::bindings::cModel::Behavior::BAB::BehaviorBullet::BehaviorBullet;
use crate::bindings::cModel::Behavior::Entity;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    BehaviorBullet_SetHomingPosition, BehaviorBullet_SetHomingTarget,
    BehaviorBullet_SetHomingTargetViaPosition,
};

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

    /// World position the bullet homes on while it tracks no lock-on target; for `BulletTypeMaybe::TYPE_0xa`, `TYPE_0xb` and `TYPE_0xc` bullets also the point it flies to.
    pub fn target_position(&self) -> cVec3 {
        self.target_position
    }

    /// Sets the world position the bullet homes on while it tracks no lock-on target; for `BulletTypeMaybe::TYPE_0xa`, `TYPE_0xb` and `TYPE_0xc` bullets also the point it flies to.
    pub fn set_target_position(&mut self, position: cVec3) {
        self.target_position = position;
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

    /// Fraction (0 to 1) of the angle to the aim point the bullet turns per flight step, not scaled by the time scale; `BulletTypeMaybe::TYPE_0x2b` bullets raise it every update up to 1.0.
    pub fn homing_turn_rate(&self) -> f32 {
        self.homing_turn_rate
    }

    /// Sets the fraction (0 to 1) of the angle to the aim point the bullet turns per flight step, not scaled by the time scale; `BulletTypeMaybe::TYPE_0x2b` bullets raise it every update up to 1.0.
    pub fn set_homing_turn_rate(&mut self, rate: f32) {
        self.homing_turn_rate = rate;
    }

    /// Largest turn in radians the bullet makes per flight step while homing; `BulletTypeMaybe::TYPE_0x2b` bullets raise it every update up to pi.
    pub fn homing_max_turn_angle(&self) -> f32 {
        self.homing_max_turn_angle
    }

    /// Sets the largest turn in radians the bullet makes per flight step while homing; `BulletTypeMaybe::TYPE_0x2b` bullets raise it every update up to pi.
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

    /// Multiplier on the bullet's per-tick movement, 1.0 at normal speed; `BulletTypeMaybe::TYPE_0x2b` bullets move without reading it.
    pub fn speed_scale(&self) -> f32 {
        self.speed_scale
    }

    /// Sets the multiplier on the bullet's per-tick movement; `BulletTypeMaybe::TYPE_0x2b` bullets move without reading it.
    pub fn set_speed_scale(&mut self, scale: f32) {
        self.speed_scale = scale;
    }
}
