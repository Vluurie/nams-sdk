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

use std::ptr::{from_mut, from_ref, null_mut};
use std::slice::from_raw_parts;

use nams_sdk_derive::with_unchecked;

use crate::bindings::BOOL;
use crate::bindings::Hw::cVec3;
use crate::bindings::Math::{Matrix4x4f, cVec4};
use crate::bindings::app::Enums::eObj;
use crate::bindings::cModel::Behavior::EmBase::EmBase;
use crate::bindings::cModel::Behavior::{Behavior, Entity};
use crate::bindings::cModel::Entity::EntityHandle;
use crate::bindings::cModel::cModelWork::Camera::{
    AutoLockonStruct, CCameraParams, CameraData, CameraDataBlock, CameraInterpParams, CameraMode,
    CameraOffsetByNumEntry, CameraParam12Entry, CameraParam12Values, CameraRequest,
    UsedInCharacterController, cCameraApp, cCameraBase, cCameraGame, cCameraInstance,
    cCameraShakeAxis,
};
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    AutoLockonList_ResetBonusTimer, AutoLockonStruct_CanLockOnToObjId,
    AutoLockonStruct_CountEnemiesInRadius, AutoLockonStruct_FindBestTargetInConeExcluding,
    AutoLockonStruct_FindEntityByObjId, AutoLockonStruct_FindNearestEntityInLocalSpace,
    AutoLockonStruct_FindNearestEntityWithinRange, AutoLockonStruct_FindNearestFightListEnemy,
    AutoLockonStruct_IsLockonDisableExpired, AutoLockonStruct_RaiseCombatAlertTimer,
    AutoLockonStruct_RequestDisableInputPopup, AutoLockonStruct_SetLockonDisableTimer,
    AutoLockonStruct_ShowDamageNumber, AutoLockonStruct_ShowDamageNumberAtPosition,
    CameraRequest_SetDistance, CameraRequest_SetFovy, CameraRequest_SetOffset,
    CameraRequest_SetPosition, CameraRequest_SetRotationX, CameraRequest_SetRotationY,
    CameraRequest_SetRotationZ, CameraRequest_SetTarget, CameraRequest_SetTargetOverwrite,
    CameraRequest_SetUpVector, Fw_cCameraBase_Project3DToScreen, Fw_cCameraBase_UsesInvProj,
    Fw_cCameraTransform_GetAspectRatio, GetCameraZoomSpeedSetting, GetHorizontalCamRotationSpeed,
    GetSettingCameraDistanceCombat, GetSettingCameraDistanceStrandart, GetVerticalCamRotationSpeed,
    PreventLastEnemyDeath, Settings_CameraPursuitSpeed, Settings_GetCamRel_7, Settings_GetCamRel_8,
    Settings_GetCamRel_9_Horizontal_auto_adjust, cCameraGame_CopyCamParams,
    cCameraGame_IsBossCameraLimitActive, cCameraGame_IsShootingTopFixed, cCameraGame_IsTopDownView,
    cCameraGame_ResetCameraShake, cCameraGame_ResetFollowParamsAndFov,
    cCameraGame_RequestHapOffsetCamera, cCameraGame_ResetSlideOffsets, cCameraGame_SetBaseMatrixOverride,
    cCameraGame_SetDistanceOverride, cCameraGame_SetFovOverride,
    cCameraGame_SetInterpSpeedOverride, cCameraGame_SetLockOnFollowRateScale,
    cCameraGame_SetOffset, cCameraGame_SetPathCameraInterpRate, cCameraGame_SetPositionOverride,
    cCameraGame_SetSpectateTarget, cCameraGame_SetTargetOffsetOverride,
    cCameraGame_SetTargetOverride, cCameraGame_SetUpOverride, cCameraGame_SetViewAngleXMin,
    cCameraGame_SetViewAnglesOverride, cCameraInstance_GetFOV,
};
use crate::bindings::funcgen::Funcs::{
    CCameraGame_SetTargetHandle, Fw_cCameraBase_739500_project_3d_space_to_screen,
    Fw_cCameraBase_set_cam_block, Fw_cCameraTransform_UpdateSourceFromViewangles,
    Fw_cCameraTransform_UpdateTargetFromViewangles, Fw_cCameraTransform_UpdateUpFromViewangles,
    ResetCamera, cCameraApp_ApplyUpVectorRotations, cCameraApp_SyncViewangles,
    cCameraApp_SyncViewanglesAndDistance, cCameraGame_BeginTalkCamera, cCameraGame_Default,
    cCameraGame_EndTalkCamera, cCameraGame_SetCameraMode, cCameraGame_SetCameraParamsForObj,
    cCameraGame_UpdateOrbitViewer, cCameraInstance_auto_calc_inverse_view_proj,
};
use crate::game_globals;
use crate::gameext::threads::{CanPlay, Scene};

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

/// Standard camera distance multiplier derived from the camera distance option (clamped during hacking).
#[allow(deprecated)]
pub fn camera_standard_distance_scale() -> f32 {
    // SAFETY: reads camera settings and global flags only.
    unsafe { GetSettingCameraDistanceStrandart() }
}

/// Combat camera distance multiplier derived from the combat camera distance option (clamped during hacking).
#[allow(deprecated)]
pub fn camera_combat_distance_scale() -> f32 {
    // SAFETY: reads camera settings and global flags only.
    unsafe { GetSettingCameraDistanceCombat() }
}

/// Follow camera pursuit speed multiplier derived from the pursuit speed option.
#[allow(deprecated)]
pub fn camera_pursuit_speed_scale() -> f32 {
    // SAFETY: reads camera settings and global flags only.
    unsafe { Settings_CameraPursuitSpeed() }
}

/// Whether automatic enemy camera tracking is enabled in user camera settings.
#[allow(deprecated)]
pub fn camera_auto_enemy_tracking_enabled() -> bool {
    // SAFETY: reads user camera settings only.
    unsafe { Settings_GetCamRel_7() != 0 }
}

/// Vertical auto-adjust camera speed multiplier derived from user camera settings.
#[allow(deprecated)]
pub fn camera_vertical_auto_adjust_scale() -> f32 {
    // SAFETY: reads user camera settings only.
    unsafe { Settings_GetCamRel_8() }
}

/// Horizontal auto-adjust camera speed multiplier derived from user camera settings.
#[allow(deprecated)]
pub fn camera_horizontal_auto_adjust_scale() -> f32 {
    // SAFETY: reads user camera settings only.
    unsafe { Settings_GetCamRel_9_Horizontal_auto_adjust() }
}

/// Camera zoom speed multiplier derived from user camera settings.
#[allow(deprecated)]
pub fn camera_zoom_speed_scale() -> f32 {
    // SAFETY: reads user camera settings only.
    unsafe { GetCameraZoomSpeedSetting() }
}

///Calculates the inverse_view_projection from camera position, target point and up vector
pub fn calc_inverse_view_proj() {
    unsafe {
        cCameraInstance_auto_calc_inverse_view_proj(
            game_globals().cCameraGame.as_ptr().cast(),
            BOOL::TRUE,
            BOOL::TRUE,
        )
    };
}

/// Calculates the inverse view-projection matrix from camera position, target point and up vector,
/// optionally saving the previous matrix and updating the sub-camera.
#[with_unchecked]
pub fn calc_inverse_view_proj_ex(
    _scene: &mut Scene<'_>,
    save_previous_matrix: bool,
    update_sub_camera: bool,
) {
    // SAFETY: `&mut Scene` guarantees exclusive scene-thread access to the global camera matrices.
    unsafe {
        cCameraInstance_auto_calc_inverse_view_proj(
            game_globals().cCameraGame.as_ptr().cast(),
            BOOL::from(save_previous_matrix),
            BOOL::from(update_sub_camera),
        );
    }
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

    /// Counts living enemies in the lock-on list within `radius` meters of `pos`, filtered by the given flags and optional `filter_obj_id`.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn count_enemies_in_radius(
        &self,
        _token: &impl CanPlay,
        mut pos: cVec3,
        radius: f32,
        exclude_friendly_and_npc: bool,
        exclude_animals: bool,
        include_untargetable: bool,
        filter_obj_id: Option<eObj>,
        require_hostile_check: bool,
    ) -> u32 {
        if !(radius.is_finite() && radius >= 0.0) {
            return 0;
        }
        // SAFETY: `self` is a live `AutoLockonStruct`, caller upholds the thread invariant, and the callee locks its mutex.
        let count = unsafe {
            AutoLockonStruct_CountEnemiesInRadius(
                from_ref(self).cast_mut(),
                &mut pos,
                radius,
                i32::from(exclude_friendly_and_npc),
                i32::from(exclude_animals),
                i32::from(include_untargetable),
                filter_obj_id.unwrap_or(eObj::OBJ_INVALID),
                i32::from(require_hostile_check),
            )
        };
        u32::try_from(count).unwrap_or(0)
    }

    /// Finds the tightest-angle target in the lock-on cone from `origin` along `search_dir`, skipping handles in `excluded`.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn find_best_target_in_cone_excluding(
        &self,
        _token: &impl CanPlay,
        mut search_dir: cVec3,
        mut origin: cVec3,
        max_distance: f32,
        max_cone_angle_rad: f32,
        target_list_mode: u32,
        excluded: &[EntityHandle],
        check_line_of_sight: bool,
    ) -> Option<EntityHandle> {
        if !(search_dir.is_finite()
            && origin.is_finite()
            && max_distance.is_finite()
            && max_cone_angle_rad.is_finite())
        {
            return None;
        }
        let mut excluded_ptrs: Vec<*mut Entity> = excluded
            .iter()
            .filter_map(|handle| handle.get_entity().map(|e| from_ref(e).cast_mut()))
            .collect();
        let excluded_ptr = if excluded_ptrs.is_empty() {
            null_mut()
        } else {
            excluded_ptrs.as_mut_ptr()
        };
        let excluded_len = i32::try_from(excluded_ptrs.len()).unwrap_or(i32::MAX);
        // SAFETY: `excluded_ptrs` lives for the call, caller upholds the thread invariant, and the callee locks its mutex.
        let entity = unsafe {
            AutoLockonStruct_FindBestTargetInConeExcluding(
                from_ref(self).cast_mut(),
                &mut search_dir,
                &mut origin,
                max_distance,
                max_cone_angle_rad,
                target_list_mode,
                excluded_ptr,
                excluded_len,
                BOOL::from(check_line_of_sight),
            )
            .as_ref()
        }?;
        Some(entity.handle)
    }

    /// Finds the first entity in the enemy lock-on list matching `obj_id`, optionally skipping `exclude`.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn find_entity_by_obj_id(
        &self,
        _token: &impl CanPlay,
        obj_id: eObj,
        exclude: Option<EntityHandle>,
    ) -> Option<EntityHandle> {
        let exclude_ptr = exclude
            .and_then(|handle| handle.get_entity())
            .map_or(null_mut(), |e| from_ref(e).cast_mut());
        // SAFETY: caller upholds the thread invariant and the callee locks its list mutex.
        let entity = unsafe {
            AutoLockonStruct_FindEntityByObjId(from_ref(self).cast_mut(), obj_id, exclude_ptr)
                .as_ref()
        }?;
        Some(entity.handle)
    }

    /// Displays a floating damage number of `damage` at `position`, optionally linked to `target` and styled as critical.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn show_damage_number_at_position(
        &mut self,
        _scene: &mut Scene<'_>,
        damage: i32,
        target: Option<&mut Entity>,
        mut position: cVec3,
        is_critical: bool,
    ) {
        if !position.is_finite() {
            return;
        }
        let target_ptr = target.map_or(null_mut(), from_mut);
        // SAFETY: `self` is a live `AutoLockonStruct`, `target_ptr` is valid or null, and caller upholds the thread invariant.
        unsafe {
            AutoLockonStruct_ShowDamageNumberAtPosition(
                self,
                damage,
                target_ptr,
                &mut position,
                BOOL::from(is_critical),
            );
        }
    }

    /// Displays a floating damage number of `damage` on `target` at `bone_id` with `lockon_offset`, optionally styled as critical.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn show_damage_number(
        &mut self,
        _scene: &mut Scene<'_>,
        damage: i32,
        target: Option<&mut Entity>,
        bone_id: i32,
        mut lockon_offset: cVec3,
        is_critical: bool,
    ) {
        if !lockon_offset.is_finite() {
            return;
        }
        let target_ptr = target.map_or(null_mut(), from_mut);
        // SAFETY: `self` is a live `AutoLockonStruct`, `target_ptr` is valid or null, and caller upholds the thread invariant.
        unsafe {
            AutoLockonStruct_ShowDamageNumber(
                self,
                damage,
                target_ptr,
                bone_id,
                &mut lockon_offset,
                BOOL::from(is_critical),
            );
        }
    }

    /// Whether `obj_id` is eligible for extended lock-on targeting.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn can_lock_on_to(&self, _token: &impl CanPlay, obj_id: eObj) -> bool {
        // SAFETY: `self` is a live `AutoLockonStruct` and caller upholds the thread invariant.
        unsafe { AutoLockonStruct_CanLockOnToObjId(from_ref(self).cast_mut(), obj_id) }.get()
    }

    /// Finds the nearest enemy in the fight list within `radius` world units of `pos`, optionally skipping `exclude`.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn find_nearest_fight_list_enemy(
        &self,
        _token: &impl CanPlay,
        mut pos: cVec3,
        radius: f32,
        exclude: Option<EntityHandle>,
        include_untargetable: bool,
    ) -> Option<EntityHandle> {
        if !(pos.is_finite() && radius.is_finite() && radius >= 0.0) {
            return None;
        }
        let exclude_ptr = exclude
            .and_then(|handle| handle.get_entity())
            .map_or(null_mut(), |e| from_ref(e).cast_mut());
        // SAFETY: caller upholds the thread invariant and the callee locks its list mutex.
        let entity = unsafe {
            AutoLockonStruct_FindNearestFightListEnemy(
                from_ref(self).cast_mut(),
                &mut pos,
                radius,
                exclude_ptr,
                i32::from(include_untargetable),
            )
            .as_ref()
        }?;
        Some(entity.handle)
    }

    /// Raises the combat alert timer to at least `frames` frames.
    #[allow(deprecated)]
    pub fn raise_combat_alert_timer(&mut self, frames: i32) {
        // SAFETY: `self` is exclusively borrowed and the callee acquires its own mutex.
        unsafe { AutoLockonStruct_RaiseCombatAlertTimer(self, frames.max(0)) };
    }

    /// Disables auto-lockon searches for `duration_secs` seconds, clamped at zero.
    #[allow(deprecated)]
    pub fn disable_temporarily(&mut self, duration_secs: f32) {
        // SAFETY: `self` is exclusively borrowed and the callee acquires its own mutex.
        unsafe { AutoLockonStruct_SetLockonDisableTimer(self, duration_secs.max(0.0)) };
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
    /// Starts the talk camera aimed at `target`, or no-ops when `target` is `None`.
    #[allow(deprecated)]
    pub fn begin_talk_camera(&mut self, target: Option<&mut Entity>) {
        // SAFETY: `self` is exclusively borrowed and `target` is null or a live entity.
        unsafe { cCameraGame_BeginTalkCamera(self, target.map_or(null_mut(), from_mut)) };
    }

    /// Ends an active talk camera session.
    #[allow(deprecated)]
    pub fn end_talk_camera(&mut self) {
        // SAFETY: `self` is exclusively borrowed.
        unsafe { cCameraGame_EndTalkCamera(self) };
    }

    /// Active follow camera parameter table loaded for the followed entity.
    pub fn camera_data(&self) -> &CameraData {
        &self.camera_data_block.data
    }

    /// Mutable follow camera parameter table loaded for the followed entity.
    pub fn camera_data_mut(&mut self) -> &mut CameraData {
        &mut self.camera_data_block.data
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
        unsafe { cCameraGame_IsBossCameraLimitActive((&raw const *self).cast_mut()).get() }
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
        // SAFETY: `CameraMode` is a transparent `i32` newtype passed to the engine mode setter.
        unsafe { cCameraGame_SetCameraMode(self, CameraMode::new_unchecked(mode)) };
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

    /// Resets active camera shake axes and shake state on this camera.
    #[allow(deprecated)]
    pub fn reset_camera_shake(&mut self) {
        // SAFETY: `self` is a live `cCameraGame`, exclusively borrowed for the call.
        unsafe { cCameraGame_ResetCameraShake(self) };
    }

    /// Resets follow camera parameters and field of view back to their defaults.
    #[allow(deprecated)]
    pub fn reset_follow_params_and_fov(&mut self) {
        // SAFETY: `self` is a live `cCameraGame`, exclusively borrowed for the call.
        unsafe { cCameraGame_ResetFollowParamsAndFov(self) };
    }

    /// Copies active camera parameters into this camera's runtime working state.
    #[allow(deprecated)]
    pub fn copy_cam_params(&mut self) {
        // SAFETY: `self` is a live `cCameraGame`, exclusively borrowed for the call.
        unsafe { cCameraGame_CopyCamParams(self) };
    }

    /// Sets the lock-on camera follow rate scale factor, ignoring non-finite values.
    #[allow(deprecated)]
    pub fn set_lockon_follow_rate_scale(&mut self, rate_scale: f32) {
        if !rate_scale.is_finite() {
            return;
        }
        // SAFETY: `self` is a live `cCameraGame`, exclusively borrowed for the call.
        unsafe { cCameraGame_SetLockOnFollowRateScale(self, rate_scale) };
    }

    /// Resets camera slide offset timers and offset vectors to zero.
    #[allow(deprecated)]
    pub fn reset_slide_offsets(&mut self) {
        // SAFETY: `self` is a live `cCameraGame`, exclusively borrowed for the call.
        unsafe { cCameraGame_ResetSlideOffsets(self) };
    }

    /// Requests a HAP camera position offset toward `position`.
    #[allow(deprecated)]
    pub fn request_hap_offset_camera(&mut self, mut position: cVec3) {
        // SAFETY: `self` is a live `cCameraGame` and `position` is a valid local vector.
        unsafe { cCameraGame_RequestHapOffsetCamera(self, &mut position) };
    }
}

impl cCameraApp {
    /// The view the camera is drawn with: eye position, look-at target and up vector (shake,
    /// sway and roll included once the camera has committed its view), view angles and orbit
    /// distance.
    pub fn view_state(&self) -> &UsedInCharacterController {
        &self.uicc
    }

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

    /// Projects `world_pos` onto the camera's viewport, returning `None` when non-finite or when projected depth falls outside `0..=1`.
    #[allow(deprecated)]
    pub fn try_world_to_screen(&mut self, mut world_pos: cVec3) -> Option<cVec4> {
        if !world_pos.is_finite() {
            return None;
        }
        let mut out = cVec4::new(0.0, 0.0, 0.0, 1.0);
        // SAFETY: `self`, `out`, and `world_pos` are valid locals for the projection call.
        let ok = unsafe { Fw_cCameraBase_Project3DToScreen(self, &mut out, &mut world_pos) };
        ok.get().then_some(out)
    }

    /// Whether `world_pos` projects within the viewport bounds (`0..=width`, `0..=height`) in front of the camera.
    pub fn is_in_viewport(&mut self, world_pos: cVec3) -> bool {
        if self.cam_instance.is_null() {
            return false;
        }
        let Some(screen) = self.try_world_to_screen(world_pos) else {
            return false;
        };
        let graphics = &game_globals().g_GraphicsGlobals;
        screen.w >= 0.0
            && screen.x >= 0.0
            && screen.x <= graphics.m_iScreenWidth as f32
            && screen.y >= 0.0
            && screen.y <= graphics.m_iScreenHeight as f32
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

    /// Unprojects `screen_pos` (viewport X/Y and depth Z) into world space, returning `None` when no camera instance is attached.
    #[allow(deprecated)]
    pub fn screen_to_world(&self, mut screen_pos: cVec3) -> Option<cVec4> {
        if self.cam_instance.is_null() || !screen_pos.is_finite() {
            return None;
        }
        let mut out = cVec4::zero();
        // SAFETY: `self.cam_instance` was checked non-null and `out`/`screen_pos` are valid locals.
        unsafe {
            Fw_cCameraBase_UsesInvProj(from_ref(self).cast_mut(), &mut out, &mut screen_pos);
        }
        Some(out)
    }

    /// Recomputes this camera's view, inverse-view, and view-projection matrices from its eye, target, and up vectors.
    #[allow(deprecated)]
    pub fn update_view_matrices(&mut self, save_previous_matrix: bool, update_sub_camera: bool) {
        if self.cam_instance.is_null() {
            return;
        }
        // SAFETY: `self.cam_instance` was checked non-null immediately above.
        unsafe {
            cCameraInstance_auto_calc_inverse_view_proj(
                self,
                BOOL::from(save_previous_matrix),
                BOOL::from(update_sub_camera),
            );
        }
    }
}
