//! Pod fire state and parking.

#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

use crate::bindings::BOOL;
use crate::bindings::Hw::cVec3;
use crate::bindings::cModel::Behavior::BAB::Pl0000::Pl0000;
use crate::bindings::cModel::Behavior::BehaviorFunnel;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    BehaviorFunnel_CanFire, BehaviorFunnel_ClearStopAtPos, BehaviorFunnel_ConsumeShot,
    BehaviorFunnel_GetShotBulletCount, BehaviorFunnel_StopAtPos, Pl0000_ClearPodStopAtPos,
    Pl0000_StopPodAtPos,
};

impl BehaviorFunnel {
    /// Frames at 60 fps until the pod may fire again, counted down by time scale times cooldown rate.
    pub fn fire_cooldown(&self) -> f32 {
        self.fire_cooldown
    }

    /// Sets the frames at 60 fps until the pod may fire again, at least 0.
    pub fn set_fire_cooldown(&mut self, frames: f32) {
        self.fire_cooldown = frames.max(0.0);
    }

    /// Frames at 60 fps left of a second fire lock, which only a plugin sets.
    pub fn fire_block_timer(&self) -> f32 {
        self.fire_block_timer
    }

    /// Blocks firing for `frames` frames at 60 fps, at least 0; it counts down like the fire cooldown.
    pub fn block_fire_for(&mut self, frames: f32) {
        self.fire_block_timer = frames.max(0.0);
    }

    /// Frames at 60 fps until ammo refills; after that one shot returns every 10 frames.
    pub fn ammo_refill_timer(&self) -> f32 {
        self.ammo_refill_timer
    }

    /// Sets the frames at 60 fps until ammo refills, at least 0.
    pub fn set_ammo_refill_timer(&mut self, frames: f32) {
        self.ammo_refill_timer = frames.max(0.0);
    }

    /// Whether fire input reached the pod in this update; the pod clears it at the end of its update.
    pub fn fire_held(&self) -> bool {
        self.fire_held.get()
    }

    /// Shots left; a weapon without an ammo maximum never counts them down.
    pub fn ammo(&self) -> i32 {
        self.ammo
    }

    /// Sets the shots left, at least 0; the refill clamps it to the weapon's maximum.
    pub fn set_ammo(&mut self, shots: i32) {
        self.ammo = shots.max(0);
    }

    /// Factor on the countdown of the fire cooldown and the fire lock, 1.0 at spawn.
    pub fn fire_cooldown_rate(&self) -> f32 {
        self.fire_cooldown_rate
    }

    /// Sets the countdown factor of the fire cooldown and the fire lock, at least 0.
    pub fn set_fire_cooldown_rate(&mut self, rate: f32) {
        self.fire_cooldown_rate = rate.max(0.0);
    }

    /// World position the pod is parked at, `None` while it follows its owner.
    pub fn stop_pos(&self) -> Option<cVec3> {
        self.stopped_at_pos.get().then_some(self.stop_pos)
    }

    /// Whether fire cooldown, fire lock and ammo allow a shot; parking and the owner's gates are not tested.
    #[allow(deprecated)]
    pub fn can_fire(&mut self) -> bool {
        // SAFETY: `self` is a live pod, exclusively borrowed for the call.
        unsafe { BehaviorFunnel_CanFire(self) }.get()
    }

    /// Spends one shot: takes one ammo, delays the refill by 60 frames and starts the fire cooldown.
    #[allow(deprecated)]
    pub fn consume_shot(&mut self) {
        // SAFETY: `self` is a live pod, exclusively borrowed for the call.
        unsafe { BehaviorFunnel_ConsumeShot(self, BOOL::FALSE, BOOL::FALSE) };
    }

    /// Bullets one shot spawns according to the pod's weapon data.
    #[allow(deprecated)]
    pub fn shot_bullet_count(&mut self) -> i32 {
        // SAFETY: `self` is a live pod, exclusively borrowed for the call.
        unsafe { BehaviorFunnel_GetShotBulletCount(self) }
    }

    /// Parks the pod at a world position, where it stays and does not fire until released.
    #[allow(deprecated)]
    pub fn stop_at(&mut self, mut pos: cVec3) {
        // SAFETY: `self` is a live pod and `pos` outlives the call, which only copies it.
        unsafe { BehaviorFunnel_StopAtPos(self, &mut pos) };
    }

    /// Releases a parked pod so it follows its owner again.
    #[allow(deprecated)]
    pub fn clear_stop(&mut self) {
        // SAFETY: `self` is a live pod, exclusively borrowed for the call.
        unsafe { BehaviorFunnel_ClearStopAtPos(self) };
    }
}

impl Pl0000 {
    /// Whether this player's active pod was parked through the player.
    pub fn pod_stopped_at_pos(&self) -> bool {
        self.pod_stopped_at_pos.get()
    }

    /// Parks the active pod at a world position; does nothing when there is no active pod.
    #[allow(deprecated)]
    pub fn stop_pod_at(&mut self, mut pos: cVec3) {
        // SAFETY: `self` is a live player and `pos` outlives the call, which only copies it.
        unsafe { Pl0000_StopPodAtPos(self, &mut pos) };
    }

    /// Releases the active pod from its parked position.
    #[allow(deprecated)]
    pub fn clear_pod_stop(&mut self) {
        // SAFETY: `self` is a live player, exclusively borrowed for the call.
        unsafe { Pl0000_ClearPodStopAtPos(self) };
    }
}
