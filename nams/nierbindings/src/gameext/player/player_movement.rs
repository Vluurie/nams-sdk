//! Velocity, gravity and ground contact of a playable character.

use std::ffi::CString;
use std::ptr::null_mut;

use crate::CStrPtr;
use crate::bindings::BOOL;
use crate::bindings::Hw::cVec3;
use crate::bindings::Math::cVec4;
use crate::bindings::cModel::Behavior::BAB::Pl0000::Pl0000;
use crate::bindings::cModel::Behavior::Entity;
use crate::bindings::cModel::Entity::EntityHandle;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    Pl0000_CheckIsFalling, Pl0000_GetPartnerNavAnchorPos, Pl0000_IsFootprintSuppressedState,
    Pl0000_RecoverAndResetPosition, Pl0000_SetArtilleryHandleAndTimer,
    Pl0000_SetElevatorRideTarget, Pl0000_SetLeaderPlayerHandle, Pl0000_StartEnterTransporter,
    Pl0000_StartLeaveTransporter, Pl0000_SteerAirVelocity,
};

impl Pl0000 {
    /// Velocity in world units per 60 fps frame at time scale 1, gravity-aligned with y up; the physics step moves the player by it each update.
    pub fn velocity(&self) -> cVec3 {
        self.velocity
    }

    /// Sets the velocity in world units per 60 fps frame at time scale 1, gravity-aligned with y up; movement states also write it, so the running one can overwrite it before the physics step.
    pub fn set_velocity(&mut self, velocity: cVec3) {
        self.velocity = velocity;
    }

    /// Time scale of this update as a multiplier, 1.0 for one 60 fps frame, refreshed from the entity's time scale twice per update, before and after the attack speed is applied.
    pub fn time_scale(&self) -> f32 {
        self.time_scale
    }

    /// Vertical velocity in world units per frame the movement state left this update, before gravity; on a landing frame it is the impact speed the landing state reads one frame later, -0.5 or below plays the hard landing.
    pub fn pre_physics_velocity_y(&self) -> f32 {
        self.pre_physics_velocity_y
    }

    /// Zeroes the velocity in this update's physics step, drops the ground snap distance to 0 unless a later override raises it and skips the fall clamp on steep ground; cleared at the start of every update, so call it each frame from inside a movement state.
    pub fn block_velocity_this_frame(&mut self) {
        self.velocity_blocked = BOOL::TRUE;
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
        (self.touches_ground.get() && entity.is_some()).then_some(entity)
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

    /// Whether the single air dash has already been spent since leaving the ground.
    pub fn air_dash_used(&self) -> bool {
        self.air_dash_used.get()
    }

    /// Sets whether the air dash has already been spent.
    pub fn set_air_dash_used(&mut self, used: bool) {
        self.air_dash_used = BOOL::from(used);
    }

    /// Direction index of the active dash.
    pub fn dash_direction(&self) -> i32 {
        self.dash_direction
    }

    /// Whether pod gliding is currently blocked.
    pub fn is_pod_glide_blocked(&self) -> bool {
        self.pod_glide_blocked.get()
    }

    /// Allows or blocks pod gliding.
    pub fn set_pod_glide_blocked(&mut self, blocked: bool) {
        self.pod_glide_blocked = BOOL::from(blocked);
    }

    /// Whether the character is standing on a steep slope.
    pub fn is_on_steep_slope(&self) -> bool {
        self.is_on_steep_slope.get()
    }

    /// Whether a horizontal wall collision occurred this update.
    pub fn has_horizontal_wall_hit(&self) -> bool {
        self.has_horizontal_wall_hit.get()
    }

    /// Surface normal of the last horizontal wall collision.
    pub fn wall_hit_normal(&self) -> cVec3 {
        self.wall_hit_normal
    }

    /// World position of the last horizontal wall collision contact.
    pub fn wall_hit_pos(&self) -> cVec3 {
        self.wall_hit_pos
    }

    /// World-space target position tracked by the character's head look-at controller.
    pub fn head_look_at_target(&self) -> cVec3 {
        self.head_look_at_target
    }

    /// Velocity offset applied during a flight-unit boost impulse.
    pub fn flight_boost_vel_offset(&self) -> cVec3 {
        self.flight_boost_vel_offset
    }

    /// World anchor position tracked while in behind-the-back free shooting mode.
    pub fn behind_free_shooting_anchor_pos(&self) -> cVec3 {
        self.behind_free_shooting_anchor_pos
    }

    /// Normalized progress along the active shooting-section bezier path.
    pub fn shmup_bezier_progress(&self) -> f32 {
        self.shmup_bezier_progress
    }

    /// Aim yaw angle in radians during shooting sections.
    pub fn shmup_aim_yaw(&self) -> f32 {
        self.shmup_aim_yaw
    }

    /// Knockback velocity vector applied during shooting sections.
    pub fn shmup_knockback_vel(&self) -> cVec3 {
        self.shmup_knockback_vel
    }

    /// Handle of the active shooting-section boss entity, or `None` when unset.
    pub fn shmup_boss_handle(&self) -> Option<EntityHandle> {
        self.shmup_em4000_boss_handle
            .is_some()
            .then_some(self.shmup_em4000_boss_handle)
    }

    /// Surface normal of the current ground contact.
    pub fn ground_contact_normal(&self) -> cVec3 {
        self.ground_contact_normal
    }

    /// World position of the character's most recent grounded contact.
    pub fn latest_ground_pos(&self) -> cVec3 {
        self.latest_ground_pos
    }

    /// Accumulated timer in seconds spent falling out of bounds toward void respawn.
    pub fn void_fall_respawn_timer(&self) -> f32 {
        self.void_fall_respawn_timer
    }

    /// Current sprint speed parameter.
    pub fn sprint_speed(&self) -> f32 {
        self.m_flSprintSpeed
    }

    /// Sets the sprint speed parameter, clamped at zero.
    pub fn set_sprint_speed(&mut self, speed: f32) {
        self.m_flSprintSpeed = speed.max(0.0);
    }

    /// Whether the character's current state suppresses recording trail footprints.
    #[allow(deprecated)]
    pub fn is_footprint_suppressed(&self) -> bool {
        // SAFETY: `self` is a live `Pl0000` and the callee only reads its movement state field.
        unsafe { Pl0000_IsFootprintSuppressedState((&raw const *self).cast_mut()) }.get()
    }

    /// Recovers the character to ground near `pos`, relocating weapons and pod, applying non-lethal fall damage, and granting brief invulnerability; false when `pos` is not finite.
    #[allow(deprecated)]
    pub fn recover_and_reset_position(&mut self, pos: cVec3) -> bool {
        if !pos.is_finite() {
            return false;
        }
        let mut target = cVec4::new(pos.x, pos.y, pos.z, 1.0);
        // SAFETY: `self` is a live `Pl0000` and `target` is a local vector the callee only reads.
        unsafe { Pl0000_RecoverAndResetPosition(self, &mut target) };
        true
    }

    /// World position of this character's partner navigation anchor when active, or `None` when inactive.
    #[allow(deprecated)]
    pub fn partner_nav_anchor_pos(&self) -> Option<cVec3> {
        let mut out = cVec4::zero();
        // SAFETY: `self` is a live `Pl0000` and the callee only reads its anchor flag/vector and writes `out`.
        let active =
            unsafe { Pl0000_GetPartnerNavAnchorPos((&raw const *self).cast_mut(), &mut out) }.get();
        active.then(|| out.into())
    }

    /// Sets the leader player handle followed by this character.
    #[allow(deprecated)]
    pub fn set_leader_player_handle(&mut self, mut handle: EntityHandle) {
        // SAFETY: `self` is a live `Pl0000` and `handle` is a local copy the callee only reads.
        unsafe { Pl0000_SetLeaderPlayerHandle(self, &mut handle) };
    }

    /// Assigns the nearby artillery handle and refreshes its reach timer to 0.2 seconds.
    #[allow(deprecated)]
    pub fn set_artillery_handle(&mut self, mut handle: EntityHandle) {
        // SAFETY: `self` is a live `Pl0000` and `handle` is a local copy the callee only reads.
        unsafe { Pl0000_SetArtilleryHandleAndTimer(self, &mut handle) };
    }

    /// Whether the character is touching the ground.
    pub fn touches_ground(&self) -> bool {
        self.touches_ground.get()
    }

    /// Number of jumps performed since leaving the ground.
    pub fn jump_count(&self) -> i32 {
        self.jump_count
    }

    /// Sets the number of jumps performed since leaving the ground.
    pub fn set_jump_count(&mut self, count: i32) {
        self.jump_count = count;
    }

    /// Elapsed jump timer in seconds.
    pub fn jump_timer(&self) -> f32 {
        self.jump_timer
    }

    /// Whether the character is currently sprinting.
    pub fn is_sprinting(&self) -> bool {
        self.is_sprinting.get()
    }

    /// Whether the character is currently dashing.
    pub fn is_dashing(&self) -> bool {
        self.is_dashing.get()
    }

    /// Character level cached on this player.
    pub fn level(&self) -> i32 {
        self.level
    }

    /// Whether noclip collision bypass including ground is active.
    pub fn is_noclip(&self) -> bool {
        self.noclip_including_ground.get()
    }

    /// Enables or disables noclip collision bypass with a timer duration in seconds.
    pub fn set_noclip(&mut self, enabled: bool, duration: f32) {
        self.noclip_including_ground = BOOL::from(enabled);
        self.noclip_timer = if enabled { duration.max(0.0) } else { 0.0 };
    }

    /// Airborne movement velocity vector.
    pub fn air_move_velocity(&self) -> cVec3 {
        self.air_move_velocity
    }

    /// Transitions to the fall animation state when airborne without ground lock, returning whether falling began.
    #[allow(deprecated)]
    pub fn check_is_falling(&mut self) -> bool {
        unsafe { Pl0000_CheckIsFalling(self) }.get()
    }

    /// Sets the elevator ride target entity, bone index, and local offset on this character and active companions.
    #[allow(deprecated)]
    pub fn set_elevator_ride_target(
        &mut self,
        elevator: Option<&mut Entity>,
        bone_id: i32,
        mut offset: cVec3,
    ) {
        if !offset.is_finite() {
            return;
        }
        if self.m_hBuddy.is_some() && self.m_hBuddy.handle == self.get_handle().handle {
            return;
        }
        let elevator_ptr = elevator.map_or(null_mut(), |entity| &raw mut *entity);
        // SAFETY: `elevator_ptr` is null or a live `Entity`, and `m_hBuddy` does not alias `self`.
        unsafe { Pl0000_SetElevatorRideTarget(self, elevator_ptr, bone_id, &mut offset) };
    }

    /// Enters the transporter arrival animation state bound to `transporter`.
    #[allow(deprecated)]
    pub fn start_enter_transporter(&mut self, transporter: &mut Entity) {
        unsafe { Pl0000_StartEnterTransporter(self, transporter) };
    }

    /// Starts the transporter exit animation state; false when `anim_name` exceeds 4 bytes, contains NUL, or `blend_time` is not finite.
    #[allow(deprecated)]
    pub fn start_leave_transporter(
        &mut self,
        anim_name: &str,
        step_count: i32,
        blend_time: f32,
    ) -> bool {
        if anim_name.len() >= 5 || !blend_time.is_finite() {
            return false;
        }
        let Ok(cstr) = CString::new(anim_name) else {
            return false;
        };
        // SAFETY: `cstr` is a NUL-terminated string within the 5-byte destination buffer limit.
        unsafe { Pl0000_StartLeaveTransporter(self, cstr.as_cptr(), step_count, blend_time) };
        true
    }
}
