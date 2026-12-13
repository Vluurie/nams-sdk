//! Velocity, gravity and ground contact of a playable character.

use crate::bindings::BOOL;
use crate::bindings::Hw::cVec3;
use crate::bindings::cModel::Behavior::BAB::Pl0000::Pl0000;
use crate::bindings::cModel::Entity::EntityHandle;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::Pl0000_SteerAirVelocity;

impl Pl0000 {
    /// Velocity in world units per 60 fps frame at time scale 1, gravity-aligned with y up; the physics step moves the player by it each update.
    pub fn velocity(&self) -> cVec3 {
        self.controller.velocity
    }

    /// Sets the velocity in world units per 60 fps frame at time scale 1, gravity-aligned with y up; movement states also write it, so the running one can overwrite it before the physics step.
    pub fn set_velocity(&mut self, velocity: cVec3) {
        self.controller.velocity = velocity;
    }

    /// Time scale of this update as a multiplier, 1.0 for one 60 fps frame, refreshed from the entity's time scale twice per update, before and after the attack speed is applied.
    pub fn time_scale(&self) -> f32 {
        self.controller.time_scale
    }

    /// Vertical velocity in world units per frame the movement state left this update, before gravity; on a landing frame it is the impact speed the landing state reads one frame later, -0.5 or below plays the hard landing.
    pub fn pre_physics_velocity_y(&self) -> f32 {
        self.controller.pre_physics_velocity_y
    }

    /// Zeroes the velocity in this update's physics step, drops the ground snap distance to 0 unless a later override raises it and skips the fall clamp on steep ground; cleared at the start of every update, so call it each frame from inside a movement state.
    pub fn block_velocity_this_frame(&mut self) {
        self.controller.velocity_blocked = BOOL::TRUE;
    }

    /// Gravity of this update in world units per frame per frame, 0.01 unless the running movement state changed it.
    pub fn gravity(&self) -> f32 {
        self.gravity
    }

    /// Sets the gravity of this update's physics step in world units per frame per frame; reset to 0.01 at the start of every update before the movement states run, so set it each frame from inside a movement state.
    pub fn set_gravity_this_frame(&mut self, gravity: f32) {
        self.gravity = gravity;
    }

    /// Whether gravity and ground contact run for the player this update: the high-resolution grid at its position is ready, it is attached to another entity, it is in the bunker or one unnamed scene flag is set; while false the velocity is not applied and the ground step is skipped.
    pub fn is_ground_collision_ready(&self) -> bool {
        self.ground_collision_ready.get()
    }

    /// 60 fps frames left in which the player is kept on the ground after a warp, counted down by the time scale.
    pub fn ground_lock_frames(&self) -> f32 {
        self.warp_ground_lock_timer
    }

    /// Keeps the player on the ground for `frames` 60 fps frames, clamped at zero and counted down by the time scale: the velocity is zeroed, the ground snap reaches 1 world unit, the jump count resets and falling is not detected.
    pub fn lock_to_ground_for(&mut self, frames: f32) {
        self.warp_ground_lock_timer = frames.max(0.0);
    }

    /// The entity the player stands on, `None` in the air or when none was recorded; stepping from it onto ground without an entity keeps it, so it can name an entity the player has left.
    pub fn ground_entity(&self) -> Option<EntityHandle> {
        let entity = self.ground_entity;
        (self.controller.touches_ground.get() && entity.is_some()).then_some(entity)
    }

    /// Belt conveyor motion in world units per second added to the position with the time scale; nonzero only while the entity stood on is a belt conveyor, and still applied in the air until a second jump or a light attack clears that entity.
    pub fn conveyor_velocity(&self) -> cVec3 {
        self.conveyor_velocity
    }

    /// World position at the start of this update, copied in every pre-update; the physics and collision steps sweep from it to the current position.
    pub fn prev_position(&self) -> cVec3 {
        self.prev_position
    }

    /// World motion in world units between the previous pre-update and this one, root motion and platforms included.
    pub fn frame_displacement(&self) -> cVec3 {
        self.frame_displacement
    }

    /// Steers the x and z velocity toward `speed` world units per frame along the input direction, keeping 0.9 of the old x and z per call or 0.5 with `fast_blend`; `along_facing` follows the model facing and sets x and z directly, and without it blocked or weak input decays x and z by 0.93 per call, not time-scaled.
    #[allow(deprecated)]
    pub fn steer_air_velocity(&mut self, speed: f32, along_facing: bool, fast_blend: bool) {
        // SAFETY: `self` is a live `Pl0000`; the call writes only the x and z of its velocity.
        unsafe {
            Pl0000_SteerAirVelocity(
                self,
                speed,
                BOOL::from(along_facing),
                BOOL::from(fast_blend),
            )
        };
    }
}
