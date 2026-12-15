//! The camera.
//!
//! One game camera object follows one actor. Every frame the camera manager ticks it: it takes the
//! followed actor's position, moves the look-at target by a per-object offset, and puts the eye at
//! the orbit distance behind that target along the view angles; during lock-on the same build runs
//! against the lock-on target. The values come from a parameter set per object kind, loaded when the
//! followed object changes, and a camera mode switches between the ways the camera behaves. Edits to
//! the view are made on the eye, target and up vector and have to be committed, because the camera
//! reseeds them every frame from its own position-target-up data.
//!
//! ```text
//!   cCameraTransform   eye · target · up · view angles · orbit distance
//!     └ cCameraBase    + the camera instance: view and projection matrices
//!       └ cCameraApp   + external pitch/yaw/zoom deltas, the followed entity, shake
//!         └ cCameraGame  + the actor it follows, lock-on target, mode, per-object parameters
//! ```
//!
//! NAMS puts its own offsets on top of the follow camera through the `player_camera_settings`
//! entity, and replaces the debug free camera with its own.

use std::ptr::from_ref;
use std::slice::from_raw_parts;

use crate::bindings::BOOL;
use crate::bindings::Hw::cVec3;
use crate::bindings::Math::{Matrix4x4f, cVec4};
use crate::bindings::app::Enums::eObj;
use crate::bindings::cModel::Behavior::EmBase::EmBase;
use crate::bindings::cModel::Behavior::{Behavior, Entity};
use crate::bindings::cModel::Entity::EntityHandle;
use crate::bindings::cModel::cModelWork::Camera::{
    AutoLockonStruct, CCameraParams, CameraData, CameraDataBlock, CameraInterpParams,
    CameraOffsetByNumEntry, CameraParam12Entry, CameraParam12Values, CameraRequest,
    UsedInCharacterController, cCameraApp, cCameraBase, cCameraGame, cCameraInstance,
    cCameraShakeAxis,
};
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    AutoLockonList_ResetBonusTimer, AutoLockonStruct_FindNearestEntityInLocalSpace,
    AutoLockonStruct_FindNearestEntityWithinRange, AutoLockonStruct_IsLockonDisableExpired,
    AutoLockonStruct_RequestDisableInputPopup, CameraRequest_SetDistance, CameraRequest_SetFovy,
    CameraRequest_SetOffset, CameraRequest_SetPosition, CameraRequest_SetRotationX,
    CameraRequest_SetRotationY, CameraRequest_SetRotationZ, CameraRequest_SetTarget,
    CameraRequest_SetTargetOverwrite, CameraRequest_SetUpVector,
    Fw_cCameraTransform_GetAspectRatio, GetHorizontalCamRotationSpeed, GetVerticalCamRotationSpeed,
    PreventLastEnemyDeath, cCameraGame_IsBossCameraLimitActive, cCameraGame_IsShootingTopFixed,
    cCameraGame_IsTopDownView, cCameraGame_SetBaseMatrixOverride, cCameraGame_SetDistanceOverride,
    cCameraGame_SetFovOverride, cCameraGame_SetInterpSpeedOverride, cCameraGame_SetOffset,
    cCameraGame_SetPathCameraInterpRate, cCameraGame_SetPositionOverride,
    cCameraGame_SetSpectateTarget, cCameraGame_SetTargetOffsetOverride,
    cCameraGame_SetTargetOverride, cCameraGame_SetUpOverride, cCameraGame_SetViewAngleXMin,
    cCameraGame_SetViewAnglesOverride, cCameraInstance_GetFOV,
};
use crate::bindings::funcgen::Funcs::{
    CCameraGame_SetTargetHandle, Fw_cCameraBase_739500_project_3d_space_to_screen,
    Fw_cCameraBase_set_cam_block, Fw_cCameraTransform_UpdateSourceFromViewangles,
    Fw_cCameraTransform_UpdateTargetFromViewangles, Fw_cCameraTransform_UpdateUpFromViewangles,
    ResetCamera, cCameraApp_ApplyUpVectorRotations, cCameraApp_SyncViewangles,
    cCameraApp_SyncViewanglesAndDistance, cCameraGame_Default, cCameraGame_SetCameraMode,
    cCameraGame_SetCameraParamsForObj, cCameraGame_UpdateOrbitViewer,
    cCameraInstance_auto_calc_inverse_view_proj,
};
use crate::game_globals;

/// How fast the camera turns up and down, from the camera options: 0.1 at setting 0 up to 1 at
/// setting 10, then 0.2 more for every step above.
#[allow(deprecated)]
pub fn camera_vertical_turn_speed() -> f32 {
    unsafe { GetVerticalCamRotationSpeed() }
}

/// How fast the camera turns sideways, from the camera options: 0.1 at setting 0 up to 1 at
/// setting 10, then 0.2 more for every step above. While hacking, a setting below 4 counts as 4.
#[allow(deprecated)]
pub fn camera_horizontal_turn_speed() -> f32 {
    unsafe { GetHorizontalCamRotationSpeed() }
}

///Calculates the inverse_view_projection from camera position, target point and up vector
pub fn calc_inverse_view_proj() {
    unsafe {
        cCameraInstance_auto_calc_inverse_view_proj(game_globals().cCameraGame.as_ptr(), 1, 1)
    };
}

/// Turns the camera behind the unit it follows in its next update: pitch 0, yaw that unit's
/// yaw + π, shown the next 4 frames without easing. Does nothing when the camera follows no unit.
pub fn reset_camera() {
    unsafe {
        ResetCamera(game_globals().cCameraGame.as_ptr());
    }
}

impl AutoLockonStruct {
    /// Returns the entity handle of every node in the "fight" list — the auto-lockon targets
    /// (enemies, plus the players registered for lock-on). Walks the intrusive linked list
    /// from `fight_list_start` to `fight_list_end`.
    pub fn get_enemy_handles(&self) -> Vec<EntityHandle> {
        let mut handles = Vec::new();
        let mut node = self.enemy_list_start;
        unsafe {
            while !node.is_null() && node != self.enemy_list_end {
                handles.push((*node).handle);
                node = (*node).next;
            }
        }
        handles
    }

    /// Keeps `em` alive at 1 health when no other enemy in the lock-on list is alive, enabled
    /// and not suspended. With `same_enabled_type_only` only enemies with `em`'s
    /// `enabled_type` count. Does nothing when the list's lock is not initialized.
    #[allow(deprecated)]
    pub fn prevent_last_enemy_death(&mut self, em: &mut EmBase, same_enabled_type_only: bool) {
        unsafe { PreventLastEnemyDeath(self, em, BOOL::from(same_enabled_type_only)) }
    }

    /// Sets the lock-on bonus timer back to 180.
    #[allow(deprecated)]
    pub fn reset_bonus_timer(&mut self) {
        unsafe { AutoLockonList_ResetBonusTimer(self) }
    }

    /// Asks for the HUD's popup that a command was refused, with its sound: what the game asks
    /// for when a stop flag (`GAME_STOP_PL_*`) refuses a press, with `kind` 1, on this list
    /// ([`auto_lockon_list`]).
    #[allow(deprecated)]
    pub fn request_disable_input_popup(&mut self, kind: i32) {
        unsafe { AutoLockonStruct_RequestDisableInputPopup(self, kind) }
    }

    /// Nearest tracked lock-on entity within `max_dist` world units of `ref_entity`; `None` when uninitialized, `max_dist` is invalid, or none lies in range.
    #[allow(deprecated)]
    pub fn find_nearest_entity_within_range(
        &self,
        ref_entity: &Entity,
        max_dist: f32,
    ) -> Option<&Entity> {
        if !(max_dist.is_finite() && max_dist >= 0.0) {
            return None;
        }
        // SAFETY: `self` and `ref_entity` are live and the callee locks its list mutex while searching read-only.
        unsafe {
            AutoLockonStruct_FindNearestEntityWithinRange(
                (&raw const *self).cast_mut(),
                (&raw const *ref_entity).cast_mut(),
                max_dist,
            )
            .as_ref()
        }
    }

    /// Nearest tracked lock-on entity in the local coordinate space of `ref_entity`, or `None` when uninitialized or none matches.
    #[allow(deprecated)]
    pub fn find_nearest_entity_in_local_space(&self, ref_entity: &Entity) -> Option<&Entity> {
        // SAFETY: `self` and `ref_entity` are live and the callee locks its list mutex while searching read-only.
        unsafe {
            AutoLockonStruct_FindNearestEntityInLocalSpace(
                (&raw const *self).cast_mut(),
                (&raw const *ref_entity).cast_mut(),
            )
            .as_ref()
        }
    }

    /// Whether the lock-on disable timer has expired on this lock-on list.
    #[allow(deprecated)]
    pub fn is_lockon_disable_expired(&self) -> bool {
        // SAFETY: `self` is a live `AutoLockonStruct` and the callee locks its mutex to check the disable timer.
        unsafe { AutoLockonStruct_IsLockonDisableExpired((&raw const *self).cast_mut()) }.get()
    }
}

impl CameraInterpParams {
    /// Field-of-view override in degrees, or negative when inactive.
    pub fn fov_override(&self) -> f32 {
        self.fov_override
    }

    /// Interpolation rate override, or negative when inactive.
    pub fn interp_rate_override(&self) -> f32 {
        self.interp_rate_override
    }

    /// Follow-lead enable factor.
    pub fn follow_lead_enabled(&self) -> f32 {
        self.follow_lead_enabled
    }

    /// Follow-lead distance scale factor.
    pub fn follow_lead_scale(&self) -> f32 {
        self.follow_lead_scale
    }

    /// Follow-lead interpolation rate while moving.
    pub fn follow_lead_moving_lerp(&self) -> f32 {
        self.follow_lead_moving_lerp
    }

    /// Follow-lead interpolation rate while idle.
    pub fn follow_lead_idle_lerp(&self) -> f32 {
        self.follow_lead_idle_lerp
    }

    /// Follow camera target offset vector.
    pub fn follow_offset(&self) -> cVec3 {
        self.follow_offset
    }

    /// Base offset vector used for camera collision sweeps.
    pub fn collision_base_offset(&self) -> cVec3 {
        self.collision_base_offset
    }

    /// Orbit distance override, or negative when inactive.
    pub fn distance_override(&self) -> f32 {
        self.distance_override
    }
}

impl CameraData {
    /// Default follow orbit distance in world units.
    pub fn default_distance(&self) -> f32 {
        self.default_distance
    }

    /// Active follow orbit distance in world units.
    pub fn active_distance(&self) -> f32 {
        self.active_distance
    }

    /// Target look-at height offset above the followed entity.
    pub fn target_height(&self) -> f32 {
        self.targetHeight
    }

    /// Interpolation rate for follow target height changes.
    pub fn target_height_interp_rate(&self) -> f32 {
        self.targetHeightInterpRate
    }

    /// Interpolation rate for orbit distance changes.
    pub fn distance_interp_rate(&self) -> f32 {
        self.distanceInterpRate
    }

    /// Default vertical field of view in degrees.
    pub fn default_fov_deg(&self) -> f32 {
        self.default_fov_deg
    }

    /// Narrow/zoomed vertical field of view in degrees.
    pub fn narrow_fov_deg(&self) -> f32 {
        self.narrow_fov_deg
    }

    /// Flight lock-on vertical field of view in degrees.
    pub fn flight_lockon_fov_deg(&self) -> f32 {
        self.flight_lockon_fov_deg
    }

    /// Auto-follow angle threshold in degrees.
    pub fn auto_follow_angle_threshold_deg(&self) -> f32 {
        self.auto_follow_angle_threshold_deg
    }

    /// Dialogue camera distance in world units.
    pub fn talk_distance(&self) -> f32 {
        self.talk_dist
    }

    /// Battle target height offsets for near, middle, and far enemy counts.
    pub fn battle_heights(&self) -> (f32, f32, f32) {
        (
            self.battle_height_near,
            self.battle_height_middle,
            self.battle_height_far,
        )
    }

    /// Battle camera distances for near, middle, and far enemy counts.
    pub fn battle_distances(&self) -> (f32, f32, f32) {
        (
            self.enemy_count_near_cam_distance,
            self.enemy_count_mid_cam_distance,
            self.enemy_count_far_cam_distance,
        )
    }
}

impl CameraDataBlock {
    /// Whether this camera data block has been applied to the active camera.
    pub fn is_applied(&self) -> bool {
        self.is_applied.get()
    }

    /// Camera tuning parameters held in this block.
    pub fn data(&self) -> &CameraData {
        &self.data
    }

    /// Mutable camera tuning parameters held in this block.
    pub fn data_mut(&mut self) -> &mut CameraData {
        &mut self.data
    }
}

impl CameraParam12Values {
    /// Follow orbit distance in world units.
    pub fn distance(&self) -> f32 {
        self.distance
    }

    /// Camera pitch angle in degrees.
    pub fn pitch_deg(&self) -> f32 {
        self.pitch_deg
    }

    /// Target look-at height offset in world units.
    pub fn target_height(&self) -> f32 {
        self.target_height
    }

    /// Vertical field of view in degrees.
    pub fn fov_deg(&self) -> f32 {
        self.fov_deg
    }

    /// Base camera interpolation rate.
    pub fn interp_rate(&self) -> f32 {
        self.interp_rate
    }
}

impl CameraParam12Entry {
    /// CRC-32 hash of this camera parameter preset key, or `0` when empty.
    pub fn key_crc(&self) -> u32 {
        self.key.get_crc()
    }

    /// Camera tuning values bound to this preset key.
    pub fn values(&self) -> &CameraParam12Values {
        &self.values
    }
}

impl CameraOffsetByNumEntry {
    /// Minimum nearby enemy count threshold for this offset tier.
    pub fn min_enemy_count(&self) -> f32 {
        self.min_enemy_count
    }

    /// Additional orbit distance applied at this tier.
    pub fn distance_offset(&self) -> f32 {
        self.distance_offset
    }

    /// Additional look-at height offset applied at this tier.
    pub fn height_offset(&self) -> f32 {
        self.height_offset
    }
}

impl CCameraParams {
    /// Named per-action camera parameter entries loaded from parameter data.
    pub fn entries(&self) -> &[CameraParam12Entry] {
        if self.entries_data.is_null() || self.entries_count == 0 {
            return &[];
        }
        // SAFETY: `entries_data` points to `entries_count` initialized `CameraParam12Entry` values.
        unsafe { from_raw_parts(self.entries_data, self.entries_count as usize) }
    }

    /// Enemy-count camera distance and height offset tiers.
    pub fn offset_by_num(&self) -> &[CameraOffsetByNumEntry] {
        if self.offset_by_num_data.is_null() || self.offset_by_num_count == 0 {
            return &[];
        }
        // SAFETY: `offset_by_num_data` points to `offset_by_num_count` initialized entries.
        unsafe { from_raw_parts(self.offset_by_num_data, self.offset_by_num_count as usize) }
    }

    /// Default vertical field of view in degrees.
    pub fn default_fovy(&self) -> f32 {
        self.default_fovy
    }

    /// Zoomed vertical field of view in degrees.
    pub fn zoom_fovy(&self) -> f32 {
        self.zoom_fovy
    }

    /// Dialogue vertical field of view in degrees.
    pub fn talk_fovy(&self) -> f32 {
        self.talk_fovy
    }

    /// Default look-at height offset in world units.
    pub fn default_height(&self) -> f32 {
        self.default_height
    }
}

impl CameraRequest {
    /// Bitmask of override fields populated on this camera request.
    pub fn override_flags(&self) -> u32 {
        self.override_flags
    }

    /// Requested camera eye position in world units.
    pub fn position(&self) -> cVec3 {
        self.position
    }

    /// Requested camera look-at target in world units.
    pub fn target(&self) -> cVec3 {
        self.target
    }

    /// Requested camera up vector.
    pub fn up(&self) -> cVec3 {
        self.up
    }

    /// Requested camera rotation angles in radians.
    pub fn rotation(&self) -> cVec3 {
        self.rotation
    }

    /// Requested orbit distance in world units.
    pub fn distance(&self) -> f32 {
        self.distance
    }

    /// Requested vertical field of view in radians.
    pub fn fovy_rad(&self) -> f32 {
        self.fovy_rad
    }

    /// Requested target offset vector in world units.
    pub fn offset(&self) -> cVec3 {
        self.offset
    }

    /// Sets the requested eye position, ignoring non-finite vectors.
    #[allow(deprecated)]
    pub fn set_position(&mut self, mut pos: cVec3) {
        if !pos.is_finite() {
            return;
        }
        // SAFETY: `self` and `pos` are valid locals for the request setter.
        unsafe { CameraRequest_SetPosition(self, &mut pos) };
    }

    /// Sets the requested look-at target, ignoring non-finite vectors.
    #[allow(deprecated)]
    pub fn set_target(&mut self, mut target: cVec3) {
        if !target.is_finite() {
            return;
        }
        // SAFETY: `self` and `target` are valid locals for the request setter.
        unsafe { CameraRequest_SetTarget(self, &mut target) };
    }

    /// Sets an overwriting look-at target, ignoring non-finite vectors.
    #[allow(deprecated)]
    pub fn set_target_overwrite(&mut self, mut target: cVec3) {
        if !target.is_finite() {
            return;
        }
        // SAFETY: `self` and `target` are valid locals for the request setter.
        unsafe { CameraRequest_SetTargetOverwrite(self, &mut target) };
    }

    /// Sets the requested camera up vector, ignoring non-finite vectors.
    #[allow(deprecated)]
    pub fn set_up(&mut self, mut up: cVec3) {
        if !up.is_finite() {
            return;
        }
        // SAFETY: `self` and `up` are valid locals for the request setter.
        unsafe { CameraRequest_SetUpVector(self, &mut up) };
    }

    /// Sets the requested camera target offset, ignoring non-finite vectors.
    #[allow(deprecated)]
    pub fn set_offset(&mut self, mut offset: cVec3) {
        if !offset.is_finite() {
            return;
        }
        // SAFETY: `self` and `offset` are valid locals for the request setter.
        unsafe { CameraRequest_SetOffset(self, &mut offset) };
    }

    /// Sets the requested pitch angle in radians, ignoring non-finite values.
    #[allow(deprecated)]
    pub fn set_rotation_x(&mut self, angle_x: f32) {
        if !angle_x.is_finite() {
            return;
        }
        // SAFETY: `self` is a valid mutable `CameraRequest`.
        unsafe { CameraRequest_SetRotationX(self, angle_x) };
    }

    /// Sets the requested yaw angle in radians, ignoring non-finite values.
    #[allow(deprecated)]
    pub fn set_rotation_y(&mut self, angle_y: f32) {
        if !angle_y.is_finite() {
            return;
        }
        // SAFETY: `self` is a valid mutable `CameraRequest`.
        unsafe { CameraRequest_SetRotationY(self, angle_y) };
    }

    /// Sets the requested roll angle in radians, ignoring non-finite values.
    #[allow(deprecated)]
    pub fn set_rotation_z(&mut self, angle_z: f32) {
        if !angle_z.is_finite() {
            return;
        }
        // SAFETY: `self` is a valid mutable `CameraRequest`.
        unsafe { CameraRequest_SetRotationZ(self, angle_z) };
    }

    /// Sets the requested orbit distance in world units, ignoring non-finite values.
    #[allow(deprecated)]
    pub fn set_distance(&mut self, distance: f32) {
        if !distance.is_finite() {
            return;
        }
        // SAFETY: `self` is a valid mutable `CameraRequest`.
        unsafe { CameraRequest_SetDistance(self, distance) };
    }

    /// Sets the requested vertical field of view in radians, ignoring non-finite values.
    #[allow(deprecated)]
    pub fn set_fovy_rad(&mut self, fovy_rad: f32) {
        if !fovy_rad.is_finite() {
            return;
        }
        // SAFETY: `self` is a valid mutable `CameraRequest`.
        unsafe { CameraRequest_SetFovy(self, fovy_rad) };
    }
}

/// The lock-on list: the enemies and registered players the auto lock-on picks targets from.
pub fn auto_lockon_list() -> &'static mut AutoLockonStruct {
    &mut game_globals().g_AUTOLOCKON_LIST
}

/// The single global game camera, which follows one actor (see `cCameraGame::followed_actor`).
pub fn camera() -> &'static mut cCameraGame {
    &mut game_globals().cCameraGame
}

impl cCameraGame {
    /// Active follow camera parameter table loaded for the followed entity.
    pub fn camera_data(&self) -> &CameraData {
        &self.cameraData
    }

    /// Mutable follow camera parameter table loaded for the followed entity.
    pub fn camera_data_mut(&mut self) -> &mut CameraData {
        &mut self.cameraData
    }

    /// The eye position in world units from the camera's own position-target-up data, without the timed view offsets that are added on top of it.
    pub fn eye(&self) -> cVec3 {
        self.base.ptu_data.m_vPosition
    }

    /// The actor this camera follows. It is an object of its own, not part of the camera.
    pub fn followed_actor(&self) -> Option<&'static Behavior> {
        unsafe { self.cam_actor.as_ref() }
    }

    /// Mutable [`Self::followed_actor`].
    pub fn followed_actor_mut(&mut self) -> Option<&'static mut Behavior> {
        unsafe { self.cam_actor.as_mut() }
    }

    /// Whether a boss fight limits how far the camera turns: its pitch or its yaw limit is on
    /// and that limit's timer still runs.
    #[allow(deprecated)]
    pub fn boss_camera_limit_active(&self) -> bool {
        unsafe { cCameraGame_IsBossCameraLimitActive((&raw const *self).cast_mut()) != 0 }
    }

    /// Whether the camera is currently in top-down view mode.
    #[allow(deprecated)]
    pub fn is_top_down_view(&self) -> bool {
        // SAFETY: `self` is a live `cCameraGame` and the query only reads its mode fields.
        unsafe { cCameraGame_IsTopDownView((&raw const *self).cast_mut()) }.get()
    }

    /// Whether the camera is currently in fixed top-down shooting mode.
    #[allow(deprecated)]
    pub fn is_shooting_top_fixed(&self) -> bool {
        // SAFETY: `self` is a live `cCameraGame` and the query only reads its mode fields.
        unsafe { cCameraGame_IsShootingTopFixed((&raw const *self).cast_mut()) }.get()
    }

    /// The look-at point in world units from the camera's own position-target-up data, without the timed view offsets that are added on top of it.
    pub fn look_target(&self) -> cVec3 {
        self.base.ptu_data.m_vTarget
    }

    /// Asks the camera's next update to run its collision pass once, which moves the eye in front of level geometry between the target and the eye; that update clears the request also on the paths that skip the pass.
    pub fn request_collision_avoidance(&mut self) {
        self.collision_avoidance_requested = 1;
    }

    /// Sets the camera target to follow `entity`.
    pub fn set_target(&mut self, entity: &mut Entity) {
        unsafe {
            CCameraGame_SetTargetHandle(&mut self.base.cache, entity);
        }
    }

    /// Resets the camera to default mode (clears manual lockon, restores
    /// follow-cam state).
    pub fn reset_to_default(&mut self) {
        unsafe { cCameraGame_Default(self) };
    }

    /// Loads camera tuning parameters (distance, fov etc.) for
    /// the specified `obj_id`. Used when the controlled entity changes type
    /// (e.g. player → hijacked machine).
    pub fn set_params_for_obj(&mut self, obj_id: eObj) {
        unsafe { cCameraGame_SetCameraParamsForObj(self, obj_id) };
    }

    /// Sets the active camera mode (raw mode id).
    pub fn set_camera_mode(&mut self, mode: i32) {
        unsafe { cCameraGame_SetCameraMode(self, mode) };
    }

    /// Runs one frame of orbit control: ticks the camera shakes once per frame, turns the eye around the fixed target with the right stick, or the mouse while its right button is held, keeping the pitch between −1.51 and 0 radians, and commits the view.
    pub fn update_orbit_viewer(&mut self) {
        unsafe { cCameraGame_UpdateOrbitViewer(self) };
    }

    /// The per-frame blend factor toward the camera goal, forced while its timer runs.
    pub fn interp_speed_override(&self) -> Option<f32> {
        (0.0 < self.interpSpeedOverrideTimer).then_some(self.interpSpeedOverride)
    }

    /// Sets the goal blend to `speed` for `seconds` seconds; `apply_to_source` sets the eye's too.
    #[allow(deprecated)]
    pub fn set_interp_speed_override(&mut self, speed: f32, seconds: f32, apply_to_source: bool) {
        // SAFETY: `self` is a live camera and the call only writes fields of it.
        unsafe {
            cCameraGame_SetInterpSpeedOverride(
                self,
                speed,
                seconds.max(0.0),
                i32::from(apply_to_source),
            )
        };
    }

    /// Sets the HAP path camera's turn and shift blend to `rate` per frame for `seconds` seconds.
    #[allow(deprecated)]
    pub fn set_path_camera_interp_rate(&mut self, rate: f32, seconds: f32) {
        // SAFETY: `self` is a live camera and the call only writes fields of it.
        unsafe { cCameraGame_SetPathCameraInterpRate(self, rate, seconds.max(0.0)) };
    }

    /// The entity the camera follows in place of its normal target, while that order's timer runs.
    pub fn spectate_target(&self) -> Option<EntityHandle> {
        (0.0 < self.spectateTargetTimer).then_some(self.spectateTargetHandle)
    }

    /// Follows `entity` for `seconds` seconds, except while hacking or once `entity` is gone.
    #[allow(deprecated)]
    pub fn set_spectate_target(&mut self, entity: &mut Entity, seconds: f32) {
        // SAFETY: `self` is a live camera and `entity` a live entity whose handle the call copies.
        unsafe { cCameraGame_SetSpectateTarget(self, entity, seconds.max(0.0)) };
    }

    /// The world matrix the camera offsets are built in, forced while its timer runs.
    pub fn base_matrix_override(&self) -> Option<&Matrix4x4f> {
        (0.0 < self.baseMatrixOverrideTimer).then_some(&self.baseMatrixOverride)
    }

    /// Builds the camera offsets in `matrix` for `seconds` seconds; some readers drop its scale.
    #[allow(deprecated)]
    pub fn set_base_matrix_override(&mut self, mut matrix: Matrix4x4f, seconds: f32) {
        // SAFETY: `self` is a live camera and `matrix` a local the call only reads.
        unsafe { cCameraGame_SetBaseMatrixOverride(self, &mut matrix, seconds.max(0.0)) };
    }

    /// The forced eye position in world units while its timer runs.
    pub fn position_override(&self) -> Option<cVec3> {
        (0.0 < self.positionOverrideTimer).then_some(self.positionOverride)
    }

    /// Forces the eye to `position` (world units) for `seconds` seconds, not during events.
    #[allow(deprecated)]
    pub fn set_position_override(&mut self, mut position: cVec3, seconds: f32) {
        // SAFETY: `self` is a live camera and `position` a local the call only reads.
        unsafe { cCameraGame_SetPositionOverride(self, &mut position, seconds.max(0.0)) };
    }

    /// The forced look-at point in world units while its timer runs.
    pub fn target_override(&self) -> Option<cVec3> {
        (0.0 < self.targetOverrideTimer).then_some(self.targetOverride)
    }

    /// Forces the look-at point to `target` (world units) for `seconds` seconds, not during events.
    #[allow(deprecated)]
    pub fn set_target_override(&mut self, mut target: cVec3, seconds: f32) {
        // SAFETY: `self` is a live camera and `target` a local the call only reads.
        unsafe { cCameraGame_SetTargetOverride(self, &mut target, seconds.max(0.0)) };
    }

    /// The forced up direction while its timer runs; only the HAP path camera reads it.
    pub fn up_override(&self) -> Option<cVec3> {
        (0.0 < self.upOverrideTimer).then_some(self.upOverride)
    }

    /// Forces the HAP path camera's up direction to `up` for `seconds` seconds, not during events.
    #[allow(deprecated)]
    pub fn set_up_override(&mut self, mut up: cVec3, seconds: f32) {
        // SAFETY: `self` is a live camera and `up` a local the call only reads.
        unsafe { cCameraGame_SetUpOverride(self, &mut up, seconds.max(0.0)) };
    }

    /// The forced field of view in radians while its timer runs.
    pub fn fov_override(&self) -> Option<f32> {
        (0.0 < self.fovOverrideTimer).then_some(self.fovOverride)
    }

    /// Forces the field of view to `fov_rad` radians for `seconds` seconds.
    #[allow(deprecated)]
    pub fn set_fov_override(&mut self, fov_rad: f32, seconds: f32) {
        // SAFETY: `self` is a live camera and the call only writes fields of it.
        unsafe { cCameraGame_SetFovOverride(self, fov_rad, seconds.max(0.0)) };
    }

    /// The forced orbit distance in world units while its timer runs, not the live distance.
    pub fn distance_override(&self) -> Option<f32> {
        (0.0 < self.distanceOverrideTimer).then_some(self.distanceOverride)
    }

    /// Forces the orbit distance to `distance` world units for `seconds` seconds.
    #[allow(deprecated)]
    pub fn set_distance_override(&mut self, distance: f32, seconds: f32) {
        // SAFETY: `self` is a live camera and the call only writes fields of it.
        unsafe { cCameraGame_SetDistanceOverride(self, distance, seconds.max(0.0)) };
    }

    /// The forced pitch and yaw in radians while their timer runs; the setter takes degrees.
    pub fn view_angles_override(&self) -> Option<(f32, f32)> {
        (0.0 < self.viewAnglesOverrideTimer)
            .then_some((self.viewAngleXOverride, self.viewAngleYOverride))
    }

    /// Forces pitch and yaw, given in degrees and stored in radians, for `seconds` seconds.
    #[allow(deprecated)]
    pub fn set_view_angles_override(&mut self, pitch_deg: f32, yaw_deg: f32, seconds: f32) {
        // SAFETY: `self` is a live camera and the call only writes fields of it.
        unsafe { cCameraGame_SetViewAnglesOverride(self, pitch_deg, yaw_deg, seconds.max(0.0)) };
    }

    /// Forces only the pitch to `pitch_rad` radians for `seconds` seconds in most camera modes.
    pub fn set_pitch_override(&mut self, pitch_rad: f32, seconds: f32) {
        self.viewAngleXOverride = pitch_rad;
        self.viewAngleXOverrideTimer = seconds.max(0.0);
    }

    /// Keeps the pitch at or above `min_deg` degrees for `seconds` seconds.
    #[allow(deprecated)]
    pub fn set_pitch_min(&mut self, min_deg: f32, seconds: f32) {
        // SAFETY: `self` is a live camera and the call only writes fields of it.
        unsafe { cCameraGame_SetViewAngleXMin(self, min_deg, seconds.max(0.0)) };
    }

    /// The offset in world units the follow camera adds to its view offset while its timer runs.
    pub fn view_offset_add(&self) -> Option<cVec3> {
        (0.0 < self.offsetTimer).then_some(self.offset)
    }

    /// Adds `offset` in world units to the follow camera's view offset for `seconds` seconds.
    #[allow(deprecated)]
    pub fn set_view_offset_add(&mut self, mut offset: cVec3, seconds: f32) {
        // SAFETY: `self` is a live camera and `offset` a local the call only reads.
        unsafe { cCameraGame_SetOffset(self, &mut offset, seconds.max(0.0)) };
    }

    /// The follow camera's forced view offset in world units while its timer runs.
    pub fn target_offset_override(&self) -> Option<cVec3> {
        (0.0 < self.targetOffsetOverrideTimer).then_some(self.targetOffsetOverride)
    }

    /// Sets the follow camera's view offset to `offset` for `seconds` seconds, over any added one.
    #[allow(deprecated)]
    pub fn set_target_offset_override(&mut self, mut offset: cVec3, seconds: f32) {
        // SAFETY: `self` is a live camera and `offset` a local the call only reads.
        unsafe { cCameraGame_SetTargetOffsetOverride(self, &mut offset, seconds.max(0.0)) };
    }
}

impl cCameraApp {
    /// The editable view state of this camera: eye position, look-at target, up
    /// vector, view angles and orbit distance. Changes only become visible after
    /// [`commit_cam_block`](Self::commit_cam_block).
    pub fn view_state_mut(&mut self) -> &mut UsedInCharacterController {
        &mut self.base.base.base.uicc
    }

    /// Recomputes the view angles (pitch and yaw from the eye→target direction,
    /// roll from the up vector) after the eye or target moved.
    #[allow(deprecated)]
    pub fn sync_viewangles(&mut self) {
        unsafe { cCameraApp_SyncViewangles(self) };
    }

    /// Same as [`sync_viewangles`](Self::sync_viewangles), and additionally
    /// recomputes the orbit distance from the eye→target length.
    #[allow(deprecated)]
    pub fn sync_viewangles_and_distance(&mut self) {
        unsafe { cCameraApp_SyncViewanglesAndDistance(self) };
    }

    /// Moves the eye so it sits at the current orbit distance from the target,
    /// along the current view angles. The target stays fixed.
    #[allow(deprecated)]
    pub fn update_source_from_viewangles(&mut self) {
        unsafe { Fw_cCameraTransform_UpdateSourceFromViewangles(&mut self.base.base.base) };
    }

    /// Moves the look-at target to match the current view angles. The eye stays
    /// fixed.
    #[allow(deprecated)]
    pub fn update_target_from_viewangles(&mut self) {
        unsafe { Fw_cCameraTransform_UpdateTargetFromViewangles(&mut self.base.base.base) };
    }

    /// Rebuilds the up vector from the current view angles, applying roll.
    #[allow(deprecated)]
    pub fn update_up_from_viewangles(&mut self) {
        unsafe { Fw_cCameraTransform_UpdateUpFromViewangles(&mut self.base.base.base) };
    }

    /// Pushes the edited eye/target/up into the live camera, so the next
    /// rendered frame uses them.
    #[allow(deprecated)]
    pub fn commit_cam_block(&mut self) {
        unsafe {
            let view = &raw mut self.base.base.base.uicc;
            Fw_cCameraBase_set_cam_block(
                &mut self.base.base,
                &mut (*view).m_vSource,
                &mut (*view).m_vTarget,
                &mut (*view).m_vUp,
            );
        }
    }

    /// Like [`commit_cam_block`](Self::commit_cam_block), but publishes `up`
    /// as the camera's up vector instead of the view state's own one.
    #[allow(deprecated)]
    pub fn commit_cam_block_with_up(&mut self, up: &mut cVec3) {
        unsafe {
            let view = &raw mut self.base.base.base.uicc;
            Fw_cCameraBase_set_cam_block(
                &mut self.base.base,
                &mut (*view).m_vSource,
                &mut (*view).m_vTarget,
                up,
            );
        }
    }

    /// Tilts the up vector by the camera-shake rotation and the configured
    /// camera roll, then re-syncs the view angles.
    #[allow(deprecated)]
    pub fn apply_up_vector_rotations(&mut self) {
        unsafe { cCameraApp_ApplyUpVectorRotations(self) };
    }
}

impl cCameraShakeAxis {
    /// Advances this shake axis' animation by one frame, dispatched through the
    /// virtual table so subclassed axes run their own update.
    pub fn vtick(&mut self) {
        unsafe { ((*self.base.vt).vTick)(&mut self.base) }
    }
}

impl cCameraBase {
    /// The camera instance that holds this camera's view and projection matrices, `None` when none is attached.
    pub fn instance(&self) -> Option<&cCameraInstance> {
        unsafe { self.cam_instance.as_ref() }
    }

    /// Mutable `instance`: the camera instance with this camera's matrices, `None` when none is attached.
    pub fn instance_mut(&mut self) -> Option<&mut cCameraInstance> {
        unsafe { self.cam_instance.as_mut() }
    }

    /// The vertical field of view of the camera instance in radians, `None` when no instance is attached.
    #[allow(deprecated)]
    pub fn field_of_view(&mut self) -> Option<f32> {
        if self.cam_instance.is_null() {
            return None;
        }
        Some(unsafe { cCameraInstance_GetFOV(&mut self.cam_instance) })
    }

    /// The width-to-height aspect ratio the camera instance's projection uses, `None` when no instance is attached.
    #[allow(deprecated)]
    pub fn aspect_ratio(&mut self) -> Option<f32> {
        if self.cam_instance.is_null() {
            return None;
        }
        Some(unsafe { Fw_cCameraTransform_GetAspectRatio(&mut self.cam_instance) })
    }

    /// Projects `world_pos` onto the camera's viewport: x and y in viewport pixels from the top left, z the projected depth 0..1, w the distance in front of the camera along its view axis in world units; (0, 0, 0, 1) when the depth falls outside 0..1.
    pub fn world_to_screen(&self, mut world_pos: cVec3) -> cVec4 {
        let mut out = Default::default();
        // SAFETY: `self`, `out`, and `world_pos` are valid locals for the projection call.
        unsafe {
            Fw_cCameraBase_739500_project_3d_space_to_screen(
                from_ref(self).cast_mut(),
                &mut out,
                &mut world_pos,
            );
        }
        out
    }

    /// Whether `pos` projects onto the screen, widened by `margin` (a fraction of the
    /// screen size) on every side.
    pub fn is_on_screen(&self, pos: cVec3, margin: f32) -> bool {
        let graphics = &game_globals().g_GraphicsGlobals;
        let width = graphics.m_iScreenWidth as f32;
        let height = graphics.m_iScreenHeight as f32;
        let screen = self.world_to_screen(pos);
        let margin_x = width * margin;
        let margin_y = height * margin;
        screen.w > 1.0
            && -margin_x < screen.x
            && screen.x < width + margin_x
            && -margin_y < screen.y
            && screen.y < height + margin_y
    }

    /// Whether `pos` lies behind the camera plane.
    pub fn is_behind(&self, pos: cVec3) -> bool {
        self.world_to_screen(pos).w <= 1.0
    }
}
