//! Camera views.

#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

use std::f32::consts::PI;
use std::marker::PhantomData;
use std::ptr::{NonNull, null_mut};

use nams_sdk_derive::with_unchecked;

use crate::bindings::BOOL;
use crate::bindings::Hw::cVec3;
use crate::bindings::Math::{Matrix4x4f, cVec4};
use crate::bindings::cModel::Behavior::Entity;
use crate::bindings::cModel::Entity::EntityHandle;
use crate::bindings::cModel::cModelWork::Camera::{
    CameraData, CameraMode, CameraState, cCameraGame, cCameraInstance,
};
use crate::bindings::funcgen::Funcs::{ResetCamera, cCameraGame_GetSpectatedUnit};
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    cCameraGame_FreezeCamera, cCameraGame_RequestCameraReset, cCameraGame_RequestLookAt,
    cCameraGame_SetAnimCamera, cCameraGame_SetViewAngleXMax, cCameraGame_SyncSpectatedUnitYaw,
    cCameraGame_TransformCameraByMatrix,
};
use crate::game_globals;
use crate::gameext::threads::Scene;

/// Read view of the camera, valid while the scene token is borrowed.
#[derive(Clone, Copy)]
pub struct CameraRef<'t> {
    ptr: NonNull<cCameraGame>,
    _token: PhantomData<&'t ()>,
}

impl<'t> CameraRef<'t> {
    /// Borrows the camera for reading on the scene thread.
    #[with_unchecked]
    pub fn of(_scene: &'t Scene<'_>) -> Self {
        Self {
            ptr: NonNull::from(&*game_globals().cCameraGame),
            _token: PhantomData,
        }
    }

    fn camera(self) -> &'t cCameraGame {
        // SAFETY: `&Scene` keeps the camera update and every other writer of the camera out for `'t`.
        unsafe { self.ptr.as_ref() }
    }

    /// The eye position in world units, before the shake of this frame is added.
    pub fn eye(self) -> cVec3 {
        self.camera().ptu_data.m_vPosition
    }

    /// The point the camera looks at in world units, before the shake of this frame is added.
    pub fn target(self) -> cVec3 {
        self.camera().ptu_data.m_vTarget
    }

    /// The distance between [`eye`](Self::eye) and [`target`](Self::target) in world units.
    pub fn distance(self) -> f32 {
        self.camera().ptu_data.distance
    }

    /// The vertical field of view in radians.
    pub fn fov(self) -> f32 {
        self.camera().ptu_data.fov
    }

    /// The roll in radians the camera turns its view by; a view from [`CameraMut::show_view`] carries its own.
    pub fn roll(self) -> f32 {
        self.camera().ptu_data.rotationZ2
    }

    /// Pitch and yaw in radians the follow camera places its eye around the target by; camera input, [`CameraMut::turn_behind`], [`CameraMut::look_at`] and the pitch limits change them.
    pub fn view_angles(self) -> (f32, f32) {
        let angles = self.camera().m_vViewangles;
        (angles.x, angles.y)
    }

    /// The current camera mode.
    pub fn mode(self) -> CameraMode {
        self.camera().cameraMode
    }

    /// The actor the camera follows, `None` when it follows none.
    pub fn followed_actor(self) -> Option<EntityHandle> {
        // SAFETY: the call only reads the camera and resolves its handles; a non-null result is a live actor that `&Scene` keeps alive.
        let actor = unsafe { cCameraGame_GetSpectatedUnit(self.ptr.as_ptr()).as_ref() }?;
        // SAFETY: a set entity record stays the actor's until termination clears the pointer.
        unsafe { actor.entity_info.as_ref() }.map(|entity| entity.handle)
    }

    /// Whether camera shake moves and tilts the view.
    pub fn shake_enabled(self) -> bool {
        self.camera().camera_shake_enabled.get()
    }

    /// Seconds the camera still holds still, `None` while it is not frozen.
    pub fn frozen_for(self) -> Option<f32> {
        let camera = self.camera();
        (0.0 < camera.freezeTimer).then_some(camera.freezeTimer)
    }

    /// The lowest pitch in radians the camera input may turn to, while that limit's timer runs.
    pub fn pitch_min(self) -> Option<f32> {
        let camera = self.camera();
        (0.0 < camera.viewAngleXMinTimer).then_some(camera.viewAngleXMin)
    }

    /// The highest pitch in radians the camera input may turn to, while that limit's timer runs.
    pub fn pitch_max(self) -> Option<f32> {
        let camera = self.camera();
        (0.0 < camera.viewAngleXMaxTimer).then_some(camera.viewAngleXMax)
    }

    /// The rendered view with its matrices, eye position and axes, `None` when none is attached.
    pub fn instance(self) -> Option<&'t cCameraInstance> {
        self.camera().instance()
    }

    /// Projects `world_pos` onto the camera's viewport: x and y in viewport pixels from the top left, z the projected depth 0..1, w the distance in front of the camera along its view axis in world units; (0, 0, 0, 1) when the depth falls outside 0..1.
    pub fn world_to_screen(self, world_pos: cVec3) -> cVec4 {
        self.camera().world_to_screen(world_pos)
    }

    /// Unprojects `screen_pos` (viewport X/Y and depth Z) into world space, returning `None` when no camera instance is attached.
    pub fn screen_to_world(self, screen_pos: cVec3) -> Option<cVec4> {
        self.camera().screen_to_world(screen_pos)
    }

    /// Whether `pos` projects onto the screen, widened by `margin` (a fraction of the screen size) on every side.
    pub fn is_on_screen(self, pos: cVec3, margin: f32) -> bool {
        self.camera().is_on_screen(pos, margin)
    }

    /// The per-frame blend factor toward the camera goal, forced while its timer runs.
    pub fn interp_speed_override(self) -> Option<f32> {
        self.camera().interp_speed_override()
    }

    /// The entity the camera follows in place of its normal target, while that order's timer runs.
    pub fn spectate_target(self) -> Option<EntityHandle> {
        self.camera().spectate_target()
    }

    /// The world matrix the camera offsets are built in, forced while its timer runs.
    pub fn base_matrix_override(self) -> Option<&'t Matrix4x4f> {
        self.camera().base_matrix_override()
    }

    /// The forced eye position in world units while its timer runs.
    pub fn position_override(self) -> Option<cVec3> {
        self.camera().position_override()
    }

    /// The forced look-at point in world units while its timer runs.
    pub fn target_override(self) -> Option<cVec3> {
        self.camera().target_override()
    }

    /// The forced up direction while its timer runs; only the HAP path camera reads it.
    pub fn up_override(self) -> Option<cVec3> {
        self.camera().up_override()
    }

    /// The forced field of view in radians while its timer runs.
    pub fn fov_override(self) -> Option<f32> {
        self.camera().fov_override()
    }

    /// The forced orbit distance in world units while its timer runs, not the live distance.
    pub fn distance_override(self) -> Option<f32> {
        self.camera().distance_override()
    }

    /// The forced pitch and yaw in radians while their timer runs; the setter takes degrees.
    pub fn view_angles_override(self) -> Option<(f32, f32)> {
        self.camera().view_angles_override()
    }

    /// The offset in world units the follow camera adds to its view offset while its timer runs.
    pub fn view_offset_add(self) -> Option<cVec3> {
        self.camera().view_offset_add()
    }

    /// The follow camera's forced view offset in world units while its timer runs.
    pub fn target_offset_override(self) -> Option<cVec3> {
        self.camera().target_offset_override()
    }

    /// Camera mode active prior to the current mode.
    pub fn previous_mode(self) -> CameraMode {
        self.camera().previousCameraMode
    }

    /// Sub-state of the active camera controller.
    pub fn state(self) -> CameraState {
        self.camera().cameraState
    }

    /// Target orbit distance configured for the current camera mode.
    pub fn mode_distance(self) -> f32 {
        self.camera().modeDistance
    }

    /// Target vertical field of view in radians configured for the current camera mode.
    pub fn mode_fov(self) -> f32 {
        self.camera().modeFov
    }

    /// Whether search-mode camera framing is active.
    pub fn is_search_mode_active(self) -> bool {
        self.camera().search_mode_active.get()
    }

    /// Whether a HAP camera override is currently driving the view.
    pub fn is_hap_override_active(self) -> bool {
        self.camera().is_hap_camera_override_active.get()
    }

    /// Whether the dialogue talk camera is active.
    pub fn is_talk_camera_active(self) -> bool {
        self.camera().talkCameraActive.get()
    }

    /// Entity focused by the dialogue talk camera, or `None` when inactive.
    pub fn talk_target(self) -> Option<EntityHandle> {
        let camera = self.camera();
        (camera.talkCameraActive.get() && camera.talkTargetHandle.is_some())
            .then_some(camera.talkTargetHandle)
    }

    /// Entity handle currently held as the manual lock-on camera target.
    pub fn manual_lockon_target(self) -> EntityHandle {
        self.camera().manual_lockon_handle
    }

    /// Entity handle currently held as the flight-unit lock-on camera target.
    pub fn flight_lockon_target(self) -> EntityHandle {
        self.camera().flight_lockon_target_handle
    }

    /// Whether idle camera sway is enabled.
    pub fn sway_active(self) -> bool {
        self.camera().sway_active.get()
    }

    /// Amplitude multiplier applied to camera sway.
    pub fn sway_amplitude_scale(self) -> f32 {
        self.camera().sway_amplitude_scale
    }

    /// Speed multiplier applied to camera sway.
    pub fn sway_speed_scale(self) -> f32 {
        self.camera().sway_speed_scale
    }

    /// Horizontal and vertical camera slide offsets in world units.
    pub fn slide_offset(self) -> (f32, f32) {
        let camera = self.camera();
        (camera.flSlideOffsetX, camera.flSlideOffsetY)
    }

    /// Lateral side-shift offset currently applied to the camera.
    pub fn side_shift_offset(self) -> f32 {
        self.camera().sideShiftOffset
    }

    /// Whether horizontal and vertical boss camera angle limits are enabled.
    pub fn boss_limit_active(self) -> (bool, bool) {
        let camera = self.camera();
        (
            camera.bossCameraLimitXEnabled.get(),
            camera.bossCameraLimitYEnabled.get(),
        )
    }

    /// Whether geometry collision avoidance is currently skipped.
    pub fn collision_avoidance_skipped(self) -> bool {
        self.camera().skipCollisionAvoidance.get()
    }

    /// Whether a HAP scripted camera request is active on this camera.
    pub fn is_hap_camera_requested(self) -> bool {
        self.camera().hapCameraRequest != 0
    }

    /// Whether the active HAP scripted camera follows a camera path.
    pub fn uses_hap_camera_path(self) -> bool {
        self.camera().hapCameraUsePath != 0
    }

    /// Whether camera geometry hit collision checks are disabled.
    pub fn is_camera_hit_disabled(self) -> bool {
        self.camera().disableCameraHit != 0
    }

    /// Fixed forward direction vector used in fixed-forward camera mode.
    pub fn fixed_forward_direction(self) -> cVec4 {
        self.camera().fixedForwardDirection
    }

    /// Read view of the camera's configuration parameters.
    pub fn data(self) -> CameraDataRef<'t> {
        CameraDataRef {
            ptr: NonNull::from(&self.camera().camera_data_block.data),
            _token: PhantomData,
        }
    }
}

/// Write view of the camera, valid while the scene token is borrowed exclusively.
pub struct CameraMut<'t> {
    ptr: NonNull<cCameraGame>,
    _token: PhantomData<&'t mut ()>,
}

impl<'t> CameraMut<'t> {
    /// Borrows the camera for changes on the scene thread.
    #[with_unchecked]
    pub fn of(_scene: &'t mut Scene<'_>) -> Self {
        Self {
            ptr: NonNull::from(&mut *game_globals().cCameraGame),
            _token: PhantomData,
        }
    }

    /// A read view that cannot outlive this write view.
    pub fn as_ref(&self) -> CameraRef<'_> {
        CameraRef {
            ptr: self.ptr,
            _token: PhantomData,
        }
    }

    fn camera_mut(&mut self) -> &mut cCameraGame {
        // SAFETY: `&mut Scene` gives this view the only access to the camera for `'t`.
        unsafe { self.ptr.as_mut() }
    }

    /// Holds the camera where it is for `seconds` seconds; 0 ends a freeze.
    #[allow(deprecated)]
    pub fn freeze(&mut self, seconds: f32) {
        // SAFETY: `&mut Scene` gives this view the only access to the camera, and the call only writes its freeze timer.
        unsafe { cCameraGame_FreezeCamera(self.ptr.as_ptr(), seconds.max(0.0)) };
    }

    /// Keeps the pitch at or below `max_deg` degrees for `seconds` seconds.
    #[allow(deprecated)]
    pub fn set_pitch_max(&mut self, max_deg: f32, seconds: f32) {
        // SAFETY: `&mut Scene` gives this view the only access to the camera, and the call only writes its pitch maximum.
        unsafe { cCameraGame_SetViewAngleXMax(self.ptr.as_ptr(), max_deg, seconds.max(0.0)) };
    }

    /// Turns the follow camera toward `position` (world units) by `rate` of the remaining angle, at most `max_step` radians per frame, while the point lies within `max_angle` radians of the view and neither input nor a turn-behind turns the camera.
    /// Acts in the next camera update only, so call it every frame; false when a value is not finite.
    #[allow(deprecated)]
    pub fn look_at(
        &mut self,
        mut position: cVec3,
        max_angle: f32,
        rate: f32,
        max_step: f32,
    ) -> bool {
        if !(position.is_finite()
            && max_angle.is_finite()
            && rate.is_finite()
            && max_step.is_finite())
        {
            return false;
        }
        // SAFETY: `&mut Scene` gives this view the only access to the camera, and the call copies `position` into it.
        unsafe {
            cCameraGame_RequestLookAt(self.ptr.as_ptr(), &mut position, max_angle, rate, max_step)
        };
        true
    }

    /// Turns the camera behind the actor it follows, plus `yaw_offset` radians, and level for `frames` frames at 60 fps, each frame by `rate` of the rest and at most `max_pitch_step` and `max_yaw_step` radians; the camera input waits meanwhile.
    /// Does nothing when the camera follows no actor; false when a value is not finite.
    #[allow(deprecated)]
    pub fn turn_behind(
        &mut self,
        frames: f32,
        yaw_offset: f32,
        rate: f32,
        max_pitch_step: f32,
        max_yaw_step: f32,
    ) -> bool {
        let values = [frames, yaw_offset, rate, max_pitch_step, max_yaw_step];
        if !values.iter().all(|value| value.is_finite()) {
            return false;
        }
        // SAFETY: `&mut Scene` gives this view the only access to the camera; the call reads the followed actor and writes the turn-behind fields.
        unsafe {
            cCameraGame_RequestCameraReset(
                self.ptr.as_ptr(),
                frames.max(0.0),
                yaw_offset,
                rate,
                max_pitch_step,
                max_yaw_step,
            )
        };
        true
    }

    /// Turns the camera behind the actor it follows in its next update: pitch 0, yaw that actor's yaw + π, shown the next 4 frames without easing. Does nothing when the camera follows no actor.
    pub fn reset_behind(&mut self) {
        // SAFETY: `&mut Scene` gives this view the only access to the camera; the call reads the followed actor and writes the view angles.
        unsafe { ResetCamera(self.ptr.as_ptr()) };
    }

    /// Aligns the camera follow yaw target behind the currently spectated unit (using its enemy facing when hijacking an enemy) over a 15-frame blend.
    #[allow(deprecated)]
    pub fn sync_spectated_unit_yaw(&mut self) {
        // SAFETY: `&mut Scene` guarantees exclusive access to the camera while resolving the spectated unit.
        unsafe { cCameraGame_SyncSpectatedUnitYaw(self.ptr.as_ptr()) };
    }

    /// Shows the view from `eye` to `target` (world units), rolled by `roll` radians, with a vertical field of view of `fov` radians, in the next camera update in place of its own view.
    /// Call it every frame to hold the view; false when a value is not finite, `eye` equals `target` or `fov` is not between 0 and π.
    #[allow(deprecated)]
    pub fn show_view(&mut self, mut eye: cVec3, mut target: cVec3, roll: f32, fov: f32) -> bool {
        if !(eye.is_finite() && target.is_finite() && roll.is_finite() && 0.0 < fov && fov < PI)
            || eye.distance_squared(&target) <= 0.0
        {
            return false;
        }
        let delta = target - eye;
        let pitch = delta.y.atan2(delta.x.hypot(delta.z));
        let yaw = (-delta.x).atan2(-delta.z);
        let (sx, cx) = pitch.sin_cos();
        let (sy, cy) = yaw.sin_cos();
        let (sz, cz) = roll.sin_cos();
        let mut up = cVec3::new(cz * sx * sy - sz * cy, cz * cx, cz * sx * cy + sz * sy);
        // SAFETY: `&mut Scene` gives this view the only access to the camera; the call copies the three vectors and stores no owner.
        unsafe {
            cCameraGame_SetAnimCamera(
                self.ptr.as_ptr(),
                &mut eye,
                &mut target,
                &mut up,
                roll,
                fov,
                null_mut(),
                -1,
            )
        };
        self.camera_mut().anim_cam_use_up = BOOL::TRUE;
        true
    }

    /// Moves and turns the eye, target and up of the camera by `transform`, so the view keeps its place relative to an object moved by the same transform; the debug camera mode skips it.
    /// False when the matrix holds a value that is not finite, its last column is not (0, 0, 0, 1) or it cannot be inverted.
    #[allow(deprecated)]
    pub fn move_with(&mut self, mut transform: Matrix4x4f) -> bool {
        let (x, y, z, w) = (transform.x, transform.y, transform.z, transform.w);
        let rows_finite = [x, y, z, w].iter().all(cVec4::is_finite);
        let affine = x.w == 0.0 && y.w == 0.0 && z.w == 0.0 && w.w == 1.0;
        let determinant = x.x * (y.y * z.z - y.z * z.y) - x.y * (y.x * z.z - y.z * z.x)
            + x.z * (y.x * z.y - y.y * z.x);
        if !(rows_finite && affine && determinant.is_finite() && determinant != 0.0) {
            return false;
        }
        // SAFETY: `&mut Scene` gives this view the only access to the camera, and the call only reads `transform`.
        unsafe { cCameraGame_TransformCameraByMatrix(self.ptr.as_ptr(), &mut transform) };
        true
    }

    /// Turns camera shake on or off; while off, no shake moves or tilts the view.
    pub fn set_shake_enabled(&mut self, enabled: bool) {
        self.camera_mut().camera_shake_enabled = BOOL::from(enabled);
    }

    /// Sets the goal blend to `speed` for `seconds` seconds; `apply_to_source` sets the eye's too.
    pub fn set_interp_speed_override(&mut self, speed: f32, seconds: f32, apply_to_source: bool) {
        self.camera_mut()
            .set_interp_speed_override(speed, seconds, apply_to_source);
    }

    /// Sets the HAP path camera's turn and shift blend to `rate` per frame for `seconds` seconds.
    pub fn set_path_camera_interp_rate(&mut self, rate: f32, seconds: f32) {
        self.camera_mut().set_path_camera_interp_rate(rate, seconds);
    }

    /// Follows `entity` for `seconds` seconds, except while hacking or once `entity` is gone.
    pub fn set_spectate_target(&mut self, entity: &mut Entity, seconds: f32) {
        self.camera_mut().set_spectate_target(entity, seconds);
    }

    /// Builds the camera offsets in `matrix` for `seconds` seconds; some readers drop its scale.
    pub fn set_base_matrix_override(&mut self, matrix: Matrix4x4f, seconds: f32) {
        self.camera_mut().set_base_matrix_override(matrix, seconds);
    }

    /// Forces the eye to `position` (world units) for `seconds` seconds, not during events.
    pub fn set_position_override(&mut self, position: cVec3, seconds: f32) {
        self.camera_mut().set_position_override(position, seconds);
    }

    /// Forces the look-at point to `target` (world units) for `seconds` seconds, not during events.
    pub fn set_target_override(&mut self, target: cVec3, seconds: f32) {
        self.camera_mut().set_target_override(target, seconds);
    }

    /// Forces the HAP path camera's up direction to `up` for `seconds` seconds, not during events.
    pub fn set_up_override(&mut self, up: cVec3, seconds: f32) {
        self.camera_mut().set_up_override(up, seconds);
    }

    /// Forces the field of view to `fov_rad` radians for `seconds` seconds.
    pub fn set_fov_override(&mut self, fov_rad: f32, seconds: f32) {
        self.camera_mut().set_fov_override(fov_rad, seconds);
    }

    /// Forces the orbit distance to `distance` world units for `seconds` seconds.
    pub fn set_distance_override(&mut self, distance: f32, seconds: f32) {
        self.camera_mut().set_distance_override(distance, seconds);
    }

    /// Forces pitch and yaw, given in degrees and stored in radians, for `seconds` seconds.
    pub fn set_view_angles_override(&mut self, pitch_deg: f32, yaw_deg: f32, seconds: f32) {
        self.camera_mut()
            .set_view_angles_override(pitch_deg, yaw_deg, seconds);
    }

    /// Forces only the pitch to `pitch_rad` radians for `seconds` seconds in most camera modes.
    pub fn set_pitch_override(&mut self, pitch_rad: f32, seconds: f32) {
        self.camera_mut().set_pitch_override(pitch_rad, seconds);
    }

    /// Keeps the pitch at or above `min_deg` degrees for `seconds` seconds.
    pub fn set_pitch_min(&mut self, min_deg: f32, seconds: f32) {
        self.camera_mut().set_pitch_min(min_deg, seconds);
    }

    /// Adds `offset` in world units to the follow camera's view offset for `seconds` seconds.
    pub fn set_view_offset_add(&mut self, offset: cVec3, seconds: f32) {
        self.camera_mut().set_view_offset_add(offset, seconds);
    }

    /// Sets the follow camera's view offset to `offset` for `seconds` seconds, over any added one.
    pub fn set_target_offset_override(&mut self, offset: cVec3, seconds: f32) {
        self.camera_mut()
            .set_target_offset_override(offset, seconds);
    }

    /// Asks the camera's next update to run its collision pass once, which moves the eye in front of level geometry between the target and the eye; that update clears the request also on the paths that skip the pass.
    pub fn request_collision_avoidance(&mut self) {
        self.camera_mut().request_collision_avoidance();
    }

    /// Configures idle camera sway activation, amplitude scale, and speed scale.
    pub fn set_sway(&mut self, active: bool, amplitude_scale: f32, speed_scale: f32) {
        let camera = self.camera_mut();
        camera.sway_active = BOOL::from(active);
        camera.sway_amplitude_scale = amplitude_scale.max(0.0);
        camera.sway_speed_scale = speed_scale.max(0.0);
    }

    /// Enables or disables skipping geometry collision avoidance on the camera.
    pub fn set_skip_collision_avoidance(&mut self, skip: bool) {
        self.camera_mut().skipCollisionAvoidance = BOOL::from(skip);
    }

    /// Enables or disables camera geometry hit collision checks.
    pub fn set_camera_hit_disabled(&mut self, disabled: bool) {
        self.camera_mut().disableCameraHit = i32::from(disabled);
    }

    /// Write view of the camera's configuration parameters.
    pub fn data_mut(&mut self) -> CameraDataMut<'_> {
        CameraDataMut {
            ptr: NonNull::from(&mut self.camera_mut().camera_data_block.data),
            _token: PhantomData,
        }
    }
}

impl cCameraGame {
    /// Moves and turns the eye, target, and up of the camera by `transform`.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn transform_by_matrix(&mut self, _scene: &mut Scene<'_>, mut transform: Matrix4x4f) {
        // SAFETY: `&mut Scene` gives exclusive scene-thread access to the camera, and the call only reads `transform`.
        unsafe { cCameraGame_TransformCameraByMatrix(self, &mut transform) };
    }
}

/// Read view of camera distance, field of view, dialogue, and combat framing parameters.
#[derive(Clone, Copy)]
pub struct CameraDataRef<'t> {
    ptr: NonNull<CameraData>,
    _token: PhantomData<&'t ()>,
}

impl<'t> CameraDataRef<'t> {
    fn data(self) -> &'t CameraData {
        // SAFETY: borrowed from `CameraRef<'t>` under `&Scene`, excluding concurrent writers for `'t`.
        unsafe { self.ptr.as_ref() }
    }

    /// Base follow distance in world units.
    pub fn default_distance(self) -> f32 {
        self.data().default_distance
    }

    /// Current effective follow distance in world units.
    pub fn active_distance(self) -> f32 {
        self.data().active_distance
    }

    /// Auto-follow yaw angle threshold in degrees.
    pub fn auto_follow_angle_threshold_deg(self) -> f32 {
        self.data().auto_follow_angle_threshold_deg
    }

    /// Vertical target offset height in world units.
    pub fn target_height(self) -> f32 {
        self.data().targetHeight
    }

    /// Interpolation rate for vertical target height changes.
    pub fn target_height_interp_rate(self) -> f32 {
        self.data().targetHeightInterpRate
    }

    /// Interpolation rate for follow distance changes.
    pub fn distance_interp_rate(self) -> f32 {
        self.data().distanceInterpRate
    }

    /// Standard vertical field of view in degrees.
    pub fn default_fov_deg(self) -> f32 {
        self.data().default_fov_deg
    }

    /// Narrow vertical field of view in degrees used for zoomed framing.
    pub fn narrow_fov_deg(self) -> f32 {
        self.data().narrow_fov_deg
    }

    /// Vertical field of view in degrees during flight-unit lock-on.
    pub fn flight_lockon_fov_deg(self) -> f32 {
        self.data().flight_lockon_fov_deg
    }

    /// Camera distance in world units during dialogue talk framing.
    pub fn talk_dist(self) -> f32 {
        self.data().talk_dist
    }

    /// Eye position interpolation factor during dialogue talk framing.
    pub fn talk_pos_interp(self) -> f32 {
        self.data().talk_pos_interp
    }

    /// Look-at target interpolation factor during dialogue talk framing.
    pub fn talk_view_interp(self) -> f32 {
        self.data().talk_view_interp
    }

    /// Target blend ratio along the path during path-based talk framing.
    pub fn talk_path_target_rate(self) -> f32 {
        self.data().talk_path_target_rate
    }

    /// Interpolation factor for path-based talk target framing.
    pub fn talk_path_target_interp(self) -> f32 {
        self.data().talk_path_target_interp
    }

    /// Vertical field of view in degrees during path-based talk framing.
    pub fn talk_path_fov_deg(self) -> f32 {
        self.data().talk_path_fov_deg
    }

    /// Camera distance in world units during path-based talk framing.
    pub fn talk_path_dist(self) -> f32 {
        self.data().talk_path_dist
    }

    /// Near enemy-count check radius in world units.
    pub fn enemy_count_near_radius(self) -> f32 {
        self.data().enemy_count_near_radius
    }

    /// Mid-range enemy-count check radius in world units.
    pub fn enemy_count_mid_radius(self) -> f32 {
        self.data().enemy_count_mid_radius
    }

    /// Far enemy-count check radius in world units.
    pub fn enemy_count_far_radius(self) -> f32 {
        self.data().enemy_count_far_radius
    }

    /// Camera follow distance for the near enemy-count band.
    pub fn enemy_count_near_cam_distance(self) -> f32 {
        self.data().enemy_count_near_cam_distance
    }

    /// Camera follow distance for the mid-range enemy-count band.
    pub fn enemy_count_mid_cam_distance(self) -> f32 {
        self.data().enemy_count_mid_cam_distance
    }

    /// Camera follow distance for the far enemy-count band.
    pub fn enemy_count_far_cam_distance(self) -> f32 {
        self.data().enemy_count_far_cam_distance
    }

    /// Combat vertical height offset for the near distance band.
    pub fn battle_height_near(self) -> f32 {
        self.data().battle_height_near
    }

    /// Combat vertical height offset for the middle distance band.
    pub fn battle_height_middle(self) -> f32 {
        self.data().battle_height_middle
    }

    /// Combat vertical height offset for the far distance band.
    pub fn battle_height_far(self) -> f32 {
        self.data().battle_height_far
    }
}

/// Write view of camera distance, field of view, dialogue, and combat framing parameters.
pub struct CameraDataMut<'t> {
    ptr: NonNull<CameraData>,
    _token: PhantomData<&'t mut ()>,
}

impl<'t> CameraDataMut<'t> {
    /// A read view that cannot outlive this write view.
    pub fn as_ref(&self) -> CameraDataRef<'_> {
        CameraDataRef {
            ptr: self.ptr,
            _token: PhantomData,
        }
    }

    fn data_mut(&mut self) -> &mut CameraData {
        // SAFETY: borrowed exclusively from `CameraMut` under `&mut Scene` for `'t`.
        unsafe { self.ptr.as_mut() }
    }

    /// Sets the base follow distance in world units; ignores non-finite values.
    pub fn set_default_distance(&mut self, distance: f32) -> bool {
        if !distance.is_finite() {
            return false;
        }
        self.data_mut().default_distance = distance.max(0.0);
        true
    }

    /// Sets the active follow distance in world units; ignores non-finite values.
    pub fn set_active_distance(&mut self, distance: f32) -> bool {
        if !distance.is_finite() {
            return false;
        }
        self.data_mut().active_distance = distance.max(0.0);
        true
    }

    /// Sets the standard vertical field of view in degrees; false when outside (0, 180).
    pub fn set_default_fov_deg(&mut self, fov_deg: f32) -> bool {
        if !(fov_deg.is_finite() && 0.0 < fov_deg && fov_deg < 180.0) {
            return false;
        }
        self.data_mut().default_fov_deg = fov_deg;
        true
    }

    /// Sets the narrow vertical field of view in degrees; false when outside (0, 180).
    pub fn set_narrow_fov_deg(&mut self, fov_deg: f32) -> bool {
        if !(fov_deg.is_finite() && 0.0 < fov_deg && fov_deg < 180.0) {
            return false;
        }
        self.data_mut().narrow_fov_deg = fov_deg;
        true
    }

    /// Sets the flight-unit lock-on vertical field of view in degrees; false when outside (0, 180).
    pub fn set_flight_lockon_fov_deg(&mut self, fov_deg: f32) -> bool {
        if !(fov_deg.is_finite() && 0.0 < fov_deg && fov_deg < 180.0) {
            return false;
        }
        self.data_mut().flight_lockon_fov_deg = fov_deg;
        true
    }

    /// Sets the dialogue talk framing distance in world units; ignores non-finite values.
    pub fn set_talk_dist(&mut self, dist: f32) -> bool {
        if !dist.is_finite() {
            return false;
        }
        self.data_mut().talk_dist = dist.max(0.0);
        true
    }

    /// Sets the dialogue talk eye position interpolation factor; ignores non-finite values.
    pub fn set_talk_pos_interp(&mut self, interp: f32) -> bool {
        if !interp.is_finite() {
            return false;
        }
        self.data_mut().talk_pos_interp = interp.max(0.0);
        true
    }

    /// Sets the dialogue talk target interpolation factor; ignores non-finite values.
    pub fn set_talk_view_interp(&mut self, interp: f32) -> bool {
        if !interp.is_finite() {
            return false;
        }
        self.data_mut().talk_view_interp = interp.max(0.0);
        true
    }

    /// Sets the path-based talk vertical field of view in degrees; false when outside (0, 180).
    pub fn set_talk_path_fov_deg(&mut self, fov_deg: f32) -> bool {
        if !(fov_deg.is_finite() && 0.0 < fov_deg && fov_deg < 180.0) {
            return false;
        }
        self.data_mut().talk_path_fov_deg = fov_deg;
        true
    }

    /// Sets the path-based talk framing distance in world units; ignores non-finite values.
    pub fn set_talk_path_dist(&mut self, dist: f32) -> bool {
        if !dist.is_finite() {
            return false;
        }
        self.data_mut().talk_path_dist = dist.max(0.0);
        true
    }

    /// Sets the near, mid, and far enemy-count check radii; ignores non-finite values.
    pub fn set_enemy_count_radii(&mut self, near: f32, mid: f32, far: f32) -> bool {
        if !(near.is_finite() && mid.is_finite() && far.is_finite()) {
            return false;
        }
        let data = self.data_mut();
        data.enemy_count_near_radius = near.max(0.0);
        data.enemy_count_mid_radius = mid.max(0.0);
        data.enemy_count_far_radius = far.max(0.0);
        true
    }

    /// Sets the near, mid, and far enemy-count camera distances; ignores non-finite values.
    pub fn set_enemy_count_cam_distances(&mut self, near: f32, mid: f32, far: f32) -> bool {
        if !(near.is_finite() && mid.is_finite() && far.is_finite()) {
            return false;
        }
        let data = self.data_mut();
        data.enemy_count_near_cam_distance = near.max(0.0);
        data.enemy_count_mid_cam_distance = mid.max(0.0);
        data.enemy_count_far_cam_distance = far.max(0.0);
        true
    }

    /// Sets the near, middle, and far combat vertical height offsets; ignores non-finite values.
    pub fn set_battle_heights(&mut self, near: f32, middle: f32, far: f32) -> bool {
        if !(near.is_finite() && middle.is_finite() && far.is_finite()) {
            return false;
        }
        let data = self.data_mut();
        data.battle_height_near = near;
        data.battle_height_middle = middle;
        data.battle_height_far = far;
        true
    }
}
