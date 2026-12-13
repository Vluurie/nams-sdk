//! Weapons.
//!
//! `BehaviorWeapon` is the class of a character's weapon. It is built on `BehaviorAppBase` and is
//! an object of its own: a `Pl0000` holds the handles of its weapons in five weapon slots, and next
//! to each weapon a `BehaviorWpParent`, a second object the weapon hangs on while it is drawn.
//! Sheathed, a weapon sits on a bone of its owner. Drawn, it follows its parent, the parent
//! follows its owner's root, and the weapon plays on its own animation manager the clip named like
//! the owner's current clip; except for 9S it follows only while the two names match.

use std::ptr::null_mut;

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
}
