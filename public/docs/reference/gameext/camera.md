# `nierbindings::gameext::camera`

_Generated from the comments in the source._

## `nierbindings::gameext::camera::camera_instance`

Source: [camera_instance.rs](../../../../nams/nierbindings/src/gameext/camera/camera_instance.rs)

| Item | What it does |
| --- | --- |
| `fn cCameraInstance::near(&self) -> f32` | Distance from the camera to the near clip plane in world units, one of the values the projection matrix is built from. |
| `fn cCameraInstance::far(&self) -> f32` | Distance from the camera to the far clip plane in world units, one of the values the projection matrix is built from. |
| `fn cCameraInstance::fov(&self) -> f32` | The vertical field of view in radians the projection matrix is built from; the camera stores it when it commits its view. |
| `fn cCameraInstance::view(&self) -> &Matrix4x4f` | World-to-view matrix, a right-handed look-at from the eye to the target, rebuilt at every matrix update. |
| `fn cCameraInstance::view_inverse(&self) -> &Matrix4x4f` | Inverse of the view matrix, the camera's placement in the world; its last row is the eye position. |
| `fn cCameraInstance::projection(&self) -> &Matrix4x4f` | Perspective projection matrix built from the vertical field of view, the aspect ratio and the near and far planes. |
| `fn cCameraInstance::old_view_proj(&self) -> &Matrix4x4f` | The view-projection matrix of the update before the latest one, copied when that update keeps the previous matrix. |
| `fn cCameraInstance::position(&self) -> cVec4` | The eye position in world units, read from the last row of the inverse view matrix. |
| `fn cCameraInstance::right(&self) -> cVec3` | The direction to the right of the view in world space, of length 1. |
| `fn cCameraInstance::up(&self) -> cVec3` | The up direction of the view in world space, of length 1. |
| `fn cCameraInstance::forward(&self) -> cVec3` | The direction the view looks along in world space, of length 1. |
| `fn LightAndCameraRelManager::start_commu(&mut self, kind: i32) -> bool` | Starts communication sequence `kind` on this manager. |
| `fn LightAndCameraRelManager::end_commu(&mut self, kind: i32)` | Ends communication sequence `kind` on this manager. |

## `nierbindings::gameext::camera::camera_shake`

Camera shake.

Source: [camera_shake.rs](../../../../nams/nierbindings/src/gameext/camera/camera_shake.rs)

| Item | What it does |
| --- | --- |
| `struct CameraShake` | One request for a held camera offset; a shake is the same request repeated every frame. |
| `fn CameraShake::request(self, _scene: &Scene<'_>) -> bool` | Starts the request and returns false while one of higher priority runs; steps the main RNG twice. |
| `fn request_camera_shake_pulse(_scene: &Scene<'_>, mut offset: cVec3, mut rotation: cVec3, priority: i8) -> bool` | Moves the camera by `offset` world units and turns its up vector by the euler angles `rotation` in radians, both relative to the camera's heading, until the second shake tick after the request; returns false while a request of higher priority runs. |

## `nierbindings::gameext::camera::camera_view`

Camera views.

Source: [camera_view.rs](../../../../nams/nierbindings/src/gameext/camera/camera_view.rs)

| Item | What it does |
| --- | --- |
| `struct CameraRef` | Read view of the camera, valid while the scene token is borrowed. |
| `fn CameraRef::of(_scene: &'t Scene<'_>) -> Self` | Borrows the camera for reading on the scene thread. |
| `fn CameraRef::eye(self) -> cVec3` | The eye position in world units, before the shake of this frame is added. |
| `fn CameraRef::target(self) -> cVec3` | The point the camera looks at in world units, before the shake of this frame is added. |
| `fn CameraRef::distance(self) -> f32` | The distance between `eye` and `target` in world units. |
| `fn CameraRef::fov(self) -> f32` | The vertical field of view in radians. |
| `fn CameraRef::roll(self) -> f32` | The roll in radians the camera turns its view by; a view from `CameraMut::show_view` carries its own. |
| `fn CameraRef::view_angles(self) -> (f32, f32)` | Pitch and yaw in radians the follow camera places its eye around the target by; camera input, `CameraMut::turn_behind`, `CameraMut::look_at` and the pitch limits change them. |
| `fn CameraRef::mode(self) -> CameraMode` | The current camera mode. |
| `fn CameraRef::followed_actor(self) -> Option<EntityHandle>` | The actor the camera follows, `None` when it follows none. |
| `fn CameraRef::shake_enabled(self) -> bool` | Whether camera shake moves and tilts the view. |
| `fn CameraRef::frozen_for(self) -> Option<f32>` | Seconds the camera still holds still, `None` while it is not frozen. |
| `fn CameraRef::pitch_min(self) -> Option<f32>` | The lowest pitch in radians the camera input may turn to, while that limit's timer runs. |
| `fn CameraRef::pitch_max(self) -> Option<f32>` | The highest pitch in radians the camera input may turn to, while that limit's timer runs. |
| `fn CameraRef::instance(self) -> Option<&'t cCameraInstance>` | The rendered view with its matrices, eye position and axes, `None` when none is attached. |
| `fn CameraRef::world_to_screen(self, world_pos: cVec3) -> cVec4` | Projects `world_pos` onto the camera's viewport: x and y in viewport pixels from the top left, z the projected depth 0..1, w the distance in front of the camera along its view axis in world units; (0, 0, 0, 1) when the depth falls outside 0..1. |
| `fn CameraRef::screen_to_world(self, screen_pos: cVec3) -> Option<cVec4>` | Unprojects `screen_pos` (viewport X/Y and depth Z) into world space, returning `None` when no camera instance is attached. |
| `fn CameraRef::is_on_screen(self, pos: cVec3, margin: f32) -> bool` | Whether `pos` projects onto the screen, widened by `margin` (a fraction of the screen size) on every side. |
| `fn CameraRef::interp_speed_override(self) -> Option<f32>` | The per-frame blend factor toward the camera goal, forced while its timer runs. |
| `fn CameraRef::spectate_target(self) -> Option<EntityHandle>` | The entity the camera follows in place of its normal target, while that order's timer runs. |
| `fn CameraRef::base_matrix_override(self) -> Option<&'t Matrix4x4f>` | The world matrix the camera offsets are built in, forced while its timer runs. |
| `fn CameraRef::position_override(self) -> Option<cVec3>` | The forced eye position in world units while its timer runs. |
| `fn CameraRef::target_override(self) -> Option<cVec3>` | The forced look-at point in world units while its timer runs. |
| `fn CameraRef::up_override(self) -> Option<cVec3>` | The forced up direction while its timer runs; only the HAP path camera reads it. |
| `fn CameraRef::fov_override(self) -> Option<f32>` | The forced field of view in radians while its timer runs. |
| `fn CameraRef::distance_override(self) -> Option<f32>` | The forced orbit distance in world units while its timer runs, not the live distance. |
| `fn CameraRef::view_angles_override(self) -> Option<(f32, f32)>` | The forced pitch and yaw in radians while their timer runs; the setter takes degrees. |
| `fn CameraRef::view_offset_add(self) -> Option<cVec3>` | The offset in world units the follow camera adds to its view offset while its timer runs. |
| `fn CameraRef::target_offset_override(self) -> Option<cVec3>` | The follow camera's forced view offset in world units while its timer runs. |
| `fn CameraRef::previous_mode(self) -> CameraMode` | Camera mode active prior to the current mode. |
| `fn CameraRef::state(self) -> CameraState` | Sub-state of the active camera controller. |
| `fn CameraRef::mode_distance(self) -> f32` | Target orbit distance configured for the current camera mode. |
| `fn CameraRef::mode_fov(self) -> f32` | Target vertical field of view in radians configured for the current camera mode. |
| `fn CameraRef::is_search_mode_active(self) -> bool` | Whether search-mode camera framing is active. |
| `fn CameraRef::is_hap_override_active(self) -> bool` | Whether a HAP camera override is currently driving the view. |
| `fn CameraRef::is_talk_camera_active(self) -> bool` | Whether the dialogue talk camera is active. |
| `fn CameraRef::talk_target(self) -> Option<EntityHandle>` | Entity focused by the dialogue talk camera, or `None` when inactive. |
| `fn CameraRef::manual_lockon_target(self) -> EntityHandle` | Entity handle currently held as the manual lock-on camera target. |
| `fn CameraRef::flight_lockon_target(self) -> EntityHandle` | Entity handle currently held as the flight-unit lock-on camera target. |
| `fn CameraRef::sway_active(self) -> bool` | Whether idle camera sway is enabled. |
| `fn CameraRef::sway_amplitude_scale(self) -> f32` | Amplitude multiplier applied to camera sway. |
| `fn CameraRef::sway_speed_scale(self) -> f32` | Speed multiplier applied to camera sway. |
| `fn CameraRef::slide_offset(self) -> (f32, f32)` | Horizontal and vertical camera slide offsets in world units. |
| `fn CameraRef::side_shift_offset(self) -> f32` | Lateral side-shift offset currently applied to the camera. |
| `fn CameraRef::boss_limit_active(self) -> (bool, bool)` | Whether horizontal and vertical boss camera angle limits are enabled. |
| `fn CameraRef::collision_avoidance_skipped(self) -> bool` | Whether geometry collision avoidance is currently skipped. |
| `fn CameraRef::is_hap_camera_requested(self) -> bool` | Whether a HAP scripted camera request is active on this camera. |
| `fn CameraRef::uses_hap_camera_path(self) -> bool` | Whether the active HAP scripted camera follows a camera path. |
| `fn CameraRef::is_camera_hit_disabled(self) -> bool` | Whether camera geometry hit collision checks are disabled. |
| `fn CameraRef::fixed_forward_direction(self) -> cVec4` | Fixed forward direction vector used in fixed-forward camera mode. |
| `fn CameraRef::data(self) -> CameraDataRef<'t>` | Read view of the camera's configuration parameters. |
| `struct CameraMut` | Write view of the camera, valid while the scene token is borrowed exclusively. |
| `fn CameraMut::of(_scene: &'t mut Scene<'_>) -> Self` | Borrows the camera for changes on the scene thread. |
| `fn CameraMut::as_ref(&self) -> CameraRef<'_>` | A read view that cannot outlive this write view. |
| `fn CameraMut::freeze(&mut self, seconds: f32)` | Holds the camera where it is for `seconds` seconds; 0 ends a freeze. |
| `fn CameraMut::set_pitch_max(&mut self, max_deg: f32, seconds: f32)` | Keeps the pitch at or below `max_deg` degrees for `seconds` seconds. |
| `fn CameraMut::look_at(&mut self, mut position: cVec3, max_angle: f32, rate: f32, max_step: f32) -> bool` | Turns the follow camera toward `position` (world units) by `rate` of the remaining angle, at most `max_step` radians per frame, while the point lies within `max_angle` radians of the view and neither input nor a turn-behind turns the camera. Acts in the next camera update only, so call it every frame; false when a value is not finite. |
| `fn CameraMut::turn_behind(&mut self, frames: f32, yaw_offset: f32, rate: f32, max_pitch_step: f32, max_yaw_step: f32) -> bool` | Turns the camera behind the actor it follows, plus `yaw_offset` radians, and level for `frames` frames at 60 fps, each frame by `rate` of the rest and at most `max_pitch_step` and `max_yaw_step` radians; the camera input waits meanwhile. Does nothing when the camera follows no actor; false when a value is not finite. |
| `fn CameraMut::reset_behind(&mut self)` | Turns the camera behind the actor it follows in its next update: pitch 0, yaw that actor's yaw + π, shown the next 4 frames without easing. Does nothing when the camera follows no actor. |
| `fn CameraMut::sync_spectated_unit_yaw(&mut self)` | Aligns the camera follow yaw target behind the currently spectated unit (using its enemy facing when hijacking an enemy) over a 15-frame blend. |
| `fn CameraMut::show_view(&mut self, mut eye: cVec3, mut target: cVec3, roll: f32, fov: f32) -> bool` | Shows the view from `eye` to `target` (world units), rolled by `roll` radians, with a vertical field of view of `fov` radians, in the next camera update in place of its own view. Call it every frame to hold the view; false when a value is not finite, `eye` equals `target` or `fov` is not between 0 and π. |
| `fn CameraMut::move_with(&mut self, mut transform: Matrix4x4f) -> bool` | Moves and turns the eye, target and up of the camera by `transform`, so the view keeps its place relative to an object moved by the same transform; the debug camera mode skips it. False when the matrix holds a value that is not finite, its last column is not (0, 0, 0, 1) or it cannot be inverted. |
| `fn CameraMut::set_shake_enabled(&mut self, enabled: bool)` | Turns camera shake on or off; while off, no shake moves or tilts the view. |
| `fn CameraMut::set_interp_speed_override(&mut self, speed: f32, seconds: f32, apply_to_source: bool)` | Sets the goal blend to `speed` for `seconds` seconds; `apply_to_source` sets the eye's too. |
| `fn CameraMut::set_path_camera_interp_rate(&mut self, rate: f32, seconds: f32)` | Sets the HAP path camera's turn and shift blend to `rate` per frame for `seconds` seconds. |
| `fn CameraMut::set_spectate_target(&mut self, entity: &mut Entity, seconds: f32)` | Follows `entity` for `seconds` seconds, except while hacking or once `entity` is gone. |
| `fn CameraMut::set_base_matrix_override(&mut self, matrix: Matrix4x4f, seconds: f32)` | Builds the camera offsets in `matrix` for `seconds` seconds; some readers drop its scale. |
| `fn CameraMut::set_position_override(&mut self, position: cVec3, seconds: f32)` | Forces the eye to `position` (world units) for `seconds` seconds, not during events. |
| `fn CameraMut::set_target_override(&mut self, target: cVec3, seconds: f32)` | Forces the look-at point to `target` (world units) for `seconds` seconds, not during events. |
| `fn CameraMut::set_up_override(&mut self, up: cVec3, seconds: f32)` | Forces the HAP path camera's up direction to `up` for `seconds` seconds, not during events. |
| `fn CameraMut::set_fov_override(&mut self, fov_rad: f32, seconds: f32)` | Forces the field of view to `fov_rad` radians for `seconds` seconds. |
| `fn CameraMut::set_distance_override(&mut self, distance: f32, seconds: f32)` | Forces the orbit distance to `distance` world units for `seconds` seconds. |
| `fn CameraMut::set_view_angles_override(&mut self, pitch_deg: f32, yaw_deg: f32, seconds: f32)` | Forces pitch and yaw, given in degrees and stored in radians, for `seconds` seconds. |
| `fn CameraMut::set_pitch_override(&mut self, pitch_rad: f32, seconds: f32)` | Forces only the pitch to `pitch_rad` radians for `seconds` seconds in most camera modes. |
| `fn CameraMut::set_pitch_min(&mut self, min_deg: f32, seconds: f32)` | Keeps the pitch at or above `min_deg` degrees for `seconds` seconds. |
| `fn CameraMut::set_view_offset_add(&mut self, offset: cVec3, seconds: f32)` | Adds `offset` in world units to the follow camera's view offset for `seconds` seconds. |
| `fn CameraMut::set_target_offset_override(&mut self, offset: cVec3, seconds: f32)` | Sets the follow camera's view offset to `offset` for `seconds` seconds, over any added one. |
| `fn CameraMut::request_collision_avoidance(&mut self)` | Asks the camera's next update to run its collision pass once, which moves the eye in front of level geometry between the target and the eye; that update clears the request also on the paths that skip the pass. |
| `fn CameraMut::set_sway(&mut self, active: bool, amplitude_scale: f32, speed_scale: f32)` | Configures idle camera sway activation, amplitude scale, and speed scale. |
| `fn CameraMut::set_skip_collision_avoidance(&mut self, skip: bool)` | Enables or disables skipping geometry collision avoidance on the camera. |
| `fn CameraMut::set_camera_hit_disabled(&mut self, disabled: bool)` | Enables or disables camera geometry hit collision checks. |
| `fn CameraMut::data_mut(&mut self) -> CameraDataMut<'_>` | Write view of the camera's configuration parameters. |
| `fn cCameraGame::transform_by_matrix(&mut self, _scene: &mut Scene<'_>, mut transform: Matrix4x4f)` | Moves and turns the eye, target, and up of the camera by `transform`. |
| `struct CameraDataRef` | Read view of camera distance, field of view, dialogue, and combat framing parameters. |
| `fn CameraDataRef::default_distance(self) -> f32` | Base follow distance in world units. |
| `fn CameraDataRef::active_distance(self) -> f32` | Current effective follow distance in world units. |
| `fn CameraDataRef::auto_follow_angle_threshold_deg(self) -> f32` | Auto-follow yaw angle threshold in degrees. |
| `fn CameraDataRef::target_height(self) -> f32` | Vertical target offset height in world units. |
| `fn CameraDataRef::target_height_interp_rate(self) -> f32` | Interpolation rate for vertical target height changes. |
| `fn CameraDataRef::distance_interp_rate(self) -> f32` | Interpolation rate for follow distance changes. |
| `fn CameraDataRef::default_fov_deg(self) -> f32` | Standard vertical field of view in degrees. |
| `fn CameraDataRef::narrow_fov_deg(self) -> f32` | Narrow vertical field of view in degrees used for zoomed framing. |
| `fn CameraDataRef::flight_lockon_fov_deg(self) -> f32` | Vertical field of view in degrees during flight-unit lock-on. |
| `fn CameraDataRef::talk_dist(self) -> f32` | Camera distance in world units during dialogue talk framing. |
| `fn CameraDataRef::talk_pos_interp(self) -> f32` | Eye position interpolation factor during dialogue talk framing. |
| `fn CameraDataRef::talk_view_interp(self) -> f32` | Look-at target interpolation factor during dialogue talk framing. |
| `fn CameraDataRef::talk_path_target_rate(self) -> f32` | Target blend ratio along the path during path-based talk framing. |
| `fn CameraDataRef::talk_path_target_interp(self) -> f32` | Interpolation factor for path-based talk target framing. |
| `fn CameraDataRef::talk_path_fov_deg(self) -> f32` | Vertical field of view in degrees during path-based talk framing. |
| `fn CameraDataRef::talk_path_dist(self) -> f32` | Camera distance in world units during path-based talk framing. |
| `fn CameraDataRef::enemy_count_near_radius(self) -> f32` | Near enemy-count check radius in world units. |
| `fn CameraDataRef::enemy_count_mid_radius(self) -> f32` | Mid-range enemy-count check radius in world units. |
| `fn CameraDataRef::enemy_count_far_radius(self) -> f32` | Far enemy-count check radius in world units. |
| `fn CameraDataRef::enemy_count_near_cam_distance(self) -> f32` | Camera follow distance for the near enemy-count band. |
| `fn CameraDataRef::enemy_count_mid_cam_distance(self) -> f32` | Camera follow distance for the mid-range enemy-count band. |
| `fn CameraDataRef::enemy_count_far_cam_distance(self) -> f32` | Camera follow distance for the far enemy-count band. |
| `fn CameraDataRef::battle_height_near(self) -> f32` | Combat vertical height offset for the near distance band. |
| `fn CameraDataRef::battle_height_middle(self) -> f32` | Combat vertical height offset for the middle distance band. |
| `fn CameraDataRef::battle_height_far(self) -> f32` | Combat vertical height offset for the far distance band. |
| `struct CameraDataMut` | Write view of camera distance, field of view, dialogue, and combat framing parameters. |
| `fn CameraDataMut::as_ref(&self) -> CameraDataRef<'_>` | A read view that cannot outlive this write view. |
| `fn CameraDataMut::set_default_distance(&mut self, distance: f32) -> bool` | Sets the base follow distance in world units; ignores non-finite values. |
| `fn CameraDataMut::set_active_distance(&mut self, distance: f32) -> bool` | Sets the active follow distance in world units; ignores non-finite values. |
| `fn CameraDataMut::set_default_fov_deg(&mut self, fov_deg: f32) -> bool` | Sets the standard vertical field of view in degrees; false when outside (0, 180). |
| `fn CameraDataMut::set_narrow_fov_deg(&mut self, fov_deg: f32) -> bool` | Sets the narrow vertical field of view in degrees; false when outside (0, 180). |
| `fn CameraDataMut::set_flight_lockon_fov_deg(&mut self, fov_deg: f32) -> bool` | Sets the flight-unit lock-on vertical field of view in degrees; false when outside (0, 180). |
| `fn CameraDataMut::set_talk_dist(&mut self, dist: f32) -> bool` | Sets the dialogue talk framing distance in world units; ignores non-finite values. |
| `fn CameraDataMut::set_talk_pos_interp(&mut self, interp: f32) -> bool` | Sets the dialogue talk eye position interpolation factor; ignores non-finite values. |
| `fn CameraDataMut::set_talk_view_interp(&mut self, interp: f32) -> bool` | Sets the dialogue talk target interpolation factor; ignores non-finite values. |
| `fn CameraDataMut::set_talk_path_fov_deg(&mut self, fov_deg: f32) -> bool` | Sets the path-based talk vertical field of view in degrees; false when outside (0, 180). |
| `fn CameraDataMut::set_talk_path_dist(&mut self, dist: f32) -> bool` | Sets the path-based talk framing distance in world units; ignores non-finite values. |
| `fn CameraDataMut::set_enemy_count_radii(&mut self, near: f32, mid: f32, far: f32) -> bool` | Sets the near, mid, and far enemy-count check radii; ignores non-finite values. |
| `fn CameraDataMut::set_enemy_count_cam_distances(&mut self, near: f32, mid: f32, far: f32) -> bool` | Sets the near, mid, and far enemy-count camera distances; ignores non-finite values. |
| `fn CameraDataMut::set_battle_heights(&mut self, near: f32, middle: f32, far: f32) -> bool` | Sets the near, middle, and far combat vertical height offsets; ignores non-finite values. |

## `nierbindings::gameext::camera::ccameragameext`

The camera.

Source: [ccameragameext.rs](../../../../nams/nierbindings/src/gameext/camera/ccameragameext.rs)

| Item | What it does |
| --- | --- |
| `fn camera_vertical_turn_speed() -> f32` | How fast the camera turns up and down, from the camera options: 0.1 at setting 0 up to 1 at setting 10, then 0.2 more for every step above. |
| `fn camera_horizontal_turn_speed() -> f32` | How fast the camera turns sideways, from the camera options: 0.1 at setting 0 up to 1 at setting 10, then 0.2 more for every step above. While hacking, a setting below 4 counts as 4. |
| `fn camera_standard_distance_scale() -> f32` | Standard camera distance multiplier derived from the camera distance option (clamped during hacking). |
| `fn camera_combat_distance_scale() -> f32` | Combat camera distance multiplier derived from the combat camera distance option (clamped during hacking). |
| `fn camera_pursuit_speed_scale() -> f32` | Follow camera pursuit speed multiplier derived from the pursuit speed option. |
| `fn camera_auto_enemy_tracking_enabled() -> bool` | Whether automatic enemy camera tracking is enabled in user camera settings. |
| `fn camera_vertical_auto_adjust_scale() -> f32` | Vertical auto-adjust camera speed multiplier derived from user camera settings. |
| `fn camera_horizontal_auto_adjust_scale() -> f32` | Horizontal auto-adjust camera speed multiplier derived from user camera settings. |
| `fn camera_zoom_speed_scale() -> f32` | Camera zoom speed multiplier derived from user camera settings. |
| `fn calc_inverse_view_proj()` | Calculates the inverse_view_projection from camera position, target point and up vector |
| `fn calc_inverse_view_proj_ex(_scene: &mut Scene<'_>, save_previous_matrix: bool, update_sub_camera: bool)` | Calculates the inverse view-projection matrix from camera position, target point and up vector, optionally saving the previous matrix and updating the sub-camera. |
| `fn reset_camera()` | Turns the camera behind the unit it follows in its next update: pitch 0, yaw that unit's yaw + π, shown the next 4 frames without easing. Does nothing when the camera follows no unit. |
| `fn AutoLockonStruct::get_enemy_handles(&self) -> Vec<EntityHandle>` | Returns the entity handle of every node in the "fight" list — the auto-lockon targets (enemies, plus the players registered for lock-on). Walks the intrusive linked list from `fight_list_start` to `fight_list_end`. |
| `fn AutoLockonStruct::prevent_last_enemy_death(&mut self, em: &mut EmBase, same_enabled_type_only: bool)` | Keeps `em` alive at 1 health when no other enemy in the lock-on list is alive, enabled and not suspended. With `same_enabled_type_only` only enemies with `em`'s `enabled_type` count. Does nothing when the list's lock is not initialized. |
| `fn AutoLockonStruct::reset_bonus_timer(&mut self)` | Sets the lock-on bonus timer back to 180. |
| `fn AutoLockonStruct::request_disable_input_popup(&mut self, kind: i32)` | Asks for the HUD's popup that a command was refused, with its sound: what the game asks for when a stop flag (`GAME_STOP_PL_*`) refuses a press, with `kind` 1, on this list (`auto_lockon_list`). |
| `fn AutoLockonStruct::find_nearest_entity_within_range(&self, ref_entity: &Entity, max_dist: f32) -> Option<&Entity>` | Nearest tracked lock-on entity within `max_dist` world units of `ref_entity`; `None` when uninitialized, `max_dist` is invalid, or none lies in range. |
| `fn AutoLockonStruct::find_nearest_entity_in_local_space(&self, ref_entity: &Entity) -> Option<&Entity>` | Nearest tracked lock-on entity in the local coordinate space of `ref_entity`, or `None` when uninitialized or none matches. |
| `fn AutoLockonStruct::is_lockon_disable_expired(&self) -> bool` | Whether the lock-on disable timer has expired on this lock-on list. |
| `fn AutoLockonStruct::count_enemies_in_radius(&self, _token: &impl CanPlay, mut pos: cVec3, radius: f32, exclude_friendly_and_npc: bool, exclude_animals: bool, include_untargetable: bool, filter_obj_id: Option<eObj>, require_hostile_check: bool) -> u32` | Counts living enemies in the lock-on list within `radius` meters of `pos`, filtered by the given flags and optional `filter_obj_id`. |
| `fn AutoLockonStruct::find_best_target_in_cone_excluding(&self, _token: &impl CanPlay, mut search_dir: cVec3, mut origin: cVec3, max_distance: f32, max_cone_angle_rad: f32, target_list_mode: u32, excluded: &[EntityHandle], check_line_of_sight: bool) -> Option<EntityHandle>` | Finds the tightest-angle target in the lock-on cone from `origin` along `search_dir`, skipping handles in `excluded`. |
| `fn AutoLockonStruct::find_entity_by_obj_id(&self, _token: &impl CanPlay, obj_id: eObj, exclude: Option<EntityHandle>) -> Option<EntityHandle>` | Finds the first entity in the enemy lock-on list matching `obj_id`, optionally skipping `exclude`. |
| `fn AutoLockonStruct::show_damage_number_at_position(&mut self, _scene: &mut Scene<'_>, damage: i32, target: Option<&mut Entity>, mut position: cVec3, is_critical: bool)` | Displays a floating damage number of `damage` at `position`, optionally linked to `target` and styled as critical. |
| `fn AutoLockonStruct::show_damage_number(&mut self, _scene: &mut Scene<'_>, damage: i32, target: Option<&mut Entity>, bone_id: i32, mut lockon_offset: cVec3, is_critical: bool)` | Displays a floating damage number of `damage` on `target` at `bone_id` with `lockon_offset`, optionally styled as critical. |
| `fn AutoLockonStruct::can_lock_on_to(&self, _token: &impl CanPlay, obj_id: eObj) -> bool` | Whether `obj_id` is eligible for extended lock-on targeting. |
| `fn AutoLockonStruct::find_nearest_fight_list_enemy(&self, _token: &impl CanPlay, mut pos: cVec3, radius: f32, exclude: Option<EntityHandle>, include_untargetable: bool) -> Option<EntityHandle>` | Finds the nearest enemy in the fight list within `radius` world units of `pos`, optionally skipping `exclude`. |
| `fn AutoLockonStruct::raise_combat_alert_timer(&mut self, frames: i32)` | Raises the combat alert timer to at least `frames` frames. |
| `fn AutoLockonStruct::disable_temporarily(&mut self, duration_secs: f32)` | Disables auto-lockon searches for `duration_secs` seconds, clamped at zero. |
| `fn CameraInterpParams::fov_override(&self) -> f32` | Field-of-view override in degrees, or negative when inactive. |
| `fn CameraInterpParams::interp_rate_override(&self) -> f32` | Interpolation rate override, or negative when inactive. |
| `fn CameraInterpParams::follow_lead_enabled(&self) -> f32` | Follow-lead enable factor. |
| `fn CameraInterpParams::follow_lead_scale(&self) -> f32` | Follow-lead distance scale factor. |
| `fn CameraInterpParams::follow_lead_moving_lerp(&self) -> f32` | Follow-lead interpolation rate while moving. |
| `fn CameraInterpParams::follow_lead_idle_lerp(&self) -> f32` | Follow-lead interpolation rate while idle. |
| `fn CameraInterpParams::follow_offset(&self) -> cVec3` | Follow camera target offset vector. |
| `fn CameraInterpParams::collision_base_offset(&self) -> cVec3` | Base offset vector used for camera collision sweeps. |
| `fn CameraInterpParams::distance_override(&self) -> f32` | Orbit distance override, or negative when inactive. |
| `fn CameraData::default_distance(&self) -> f32` | Default follow orbit distance in world units. |
| `fn CameraData::active_distance(&self) -> f32` | Active follow orbit distance in world units. |
| `fn CameraData::target_height(&self) -> f32` | Target look-at height offset above the followed entity. |
| `fn CameraData::target_height_interp_rate(&self) -> f32` | Interpolation rate for follow target height changes. |
| `fn CameraData::distance_interp_rate(&self) -> f32` | Interpolation rate for orbit distance changes. |
| `fn CameraData::default_fov_deg(&self) -> f32` | Default vertical field of view in degrees. |
| `fn CameraData::narrow_fov_deg(&self) -> f32` | Narrow/zoomed vertical field of view in degrees. |
| `fn CameraData::flight_lockon_fov_deg(&self) -> f32` | Flight lock-on vertical field of view in degrees. |
| `fn CameraData::auto_follow_angle_threshold_deg(&self) -> f32` | Auto-follow angle threshold in degrees. |
| `fn CameraData::talk_distance(&self) -> f32` | Dialogue camera distance in world units. |
| `fn CameraData::battle_heights(&self) -> (f32, f32, f32)` | Battle target height offsets for near, middle, and far enemy counts. |
| `fn CameraData::battle_distances(&self) -> (f32, f32, f32)` | Battle camera distances for near, middle, and far enemy counts. |
| `fn CameraDataBlock::is_applied(&self) -> bool` | Whether this camera data block has been applied to the active camera. |
| `fn CameraDataBlock::data(&self) -> &CameraData` | Camera tuning parameters held in this block. |
| `fn CameraDataBlock::data_mut(&mut self) -> &mut CameraData` | Mutable camera tuning parameters held in this block. |
| `fn CameraParam12Values::distance(&self) -> f32` | Follow orbit distance in world units. |
| `fn CameraParam12Values::pitch_deg(&self) -> f32` | Camera pitch angle in degrees. |
| `fn CameraParam12Values::target_height(&self) -> f32` | Target look-at height offset in world units. |
| `fn CameraParam12Values::fov_deg(&self) -> f32` | Vertical field of view in degrees. |
| `fn CameraParam12Values::interp_rate(&self) -> f32` | Base camera interpolation rate. |
| `fn CameraParam12Entry::key_crc(&self) -> u32` | CRC-32 hash of this camera parameter preset key, or `0` when empty. |
| `fn CameraParam12Entry::values(&self) -> &CameraParam12Values` | Camera tuning values bound to this preset key. |
| `fn CameraOffsetByNumEntry::min_enemy_count(&self) -> f32` | Minimum nearby enemy count threshold for this offset tier. |
| `fn CameraOffsetByNumEntry::distance_offset(&self) -> f32` | Additional orbit distance applied at this tier. |
| `fn CameraOffsetByNumEntry::height_offset(&self) -> f32` | Additional look-at height offset applied at this tier. |
| `fn CCameraParams::entries(&self) -> &[CameraParam12Entry]` | Named per-action camera parameter entries loaded from parameter data. |
| `fn CCameraParams::offset_by_num(&self) -> &[CameraOffsetByNumEntry]` | Enemy-count camera distance and height offset tiers. |
| `fn CCameraParams::default_fovy(&self) -> f32` | Default vertical field of view in degrees. |
| `fn CCameraParams::zoom_fovy(&self) -> f32` | Zoomed vertical field of view in degrees. |
| `fn CCameraParams::talk_fovy(&self) -> f32` | Dialogue vertical field of view in degrees. |
| `fn CCameraParams::default_height(&self) -> f32` | Default look-at height offset in world units. |
| `fn CameraRequest::override_flags(&self) -> u32` | Bitmask of override fields populated on this camera request. |
| `fn CameraRequest::position(&self) -> cVec3` | Requested camera eye position in world units. |
| `fn CameraRequest::target(&self) -> cVec3` | Requested camera look-at target in world units. |
| `fn CameraRequest::up(&self) -> cVec3` | Requested camera up vector. |
| `fn CameraRequest::rotation(&self) -> cVec3` | Requested camera rotation angles in radians. |
| `fn CameraRequest::distance(&self) -> f32` | Requested orbit distance in world units. |
| `fn CameraRequest::fovy_rad(&self) -> f32` | Requested vertical field of view in radians. |
| `fn CameraRequest::offset(&self) -> cVec3` | Requested target offset vector in world units. |
| `fn CameraRequest::set_position(&mut self, mut pos: cVec3)` | Sets the requested eye position, ignoring non-finite vectors. |
| `fn CameraRequest::set_target(&mut self, mut target: cVec3)` | Sets the requested look-at target, ignoring non-finite vectors. |
| `fn CameraRequest::set_target_overwrite(&mut self, mut target: cVec3)` | Sets an overwriting look-at target, ignoring non-finite vectors. |
| `fn CameraRequest::set_up(&mut self, mut up: cVec3)` | Sets the requested camera up vector, ignoring non-finite vectors. |
| `fn CameraRequest::set_offset(&mut self, mut offset: cVec3)` | Sets the requested camera target offset, ignoring non-finite vectors. |
| `fn CameraRequest::set_rotation_x(&mut self, angle_x: f32)` | Sets the requested pitch angle in radians, ignoring non-finite values. |
| `fn CameraRequest::set_rotation_y(&mut self, angle_y: f32)` | Sets the requested yaw angle in radians, ignoring non-finite values. |
| `fn CameraRequest::set_rotation_z(&mut self, angle_z: f32)` | Sets the requested roll angle in radians, ignoring non-finite values. |
| `fn CameraRequest::set_distance(&mut self, distance: f32)` | Sets the requested orbit distance in world units, ignoring non-finite values. |
| `fn CameraRequest::set_fovy_rad(&mut self, fovy_rad: f32)` | Sets the requested vertical field of view in radians, ignoring non-finite values. |
| `fn auto_lockon_list() -> &'static mut AutoLockonStruct` | The lock-on list: the enemies and registered players the auto lock-on picks targets from. |
| `fn camera() -> &'static mut cCameraGame` | The single global game camera, which follows one actor (see `cCameraGame::followed_actor`). |
| `fn cCameraGame::begin_talk_camera(&mut self, target: Option<&mut Entity>)` | Starts the talk camera aimed at `target`, or no-ops when `target` is `None`. |
| `fn cCameraGame::end_talk_camera(&mut self)` | Ends an active talk camera session. |
| `fn cCameraGame::camera_data(&self) -> &CameraData` | Active follow camera parameter table loaded for the followed entity. |
| `fn cCameraGame::camera_data_mut(&mut self) -> &mut CameraData` | Mutable follow camera parameter table loaded for the followed entity. |
| `fn cCameraGame::eye(&self) -> cVec3` | The eye position in world units from the camera's own position-target-up data, without the timed view offsets that are added on top of it. |
| `fn cCameraGame::followed_actor(&self) -> Option<&'static Behavior>` | The actor this camera follows. It is an object of its own, not part of the camera. |
| `fn cCameraGame::followed_actor_mut(&mut self) -> Option<&'static mut Behavior>` | Mutable `Self::followed_actor`. |
| `fn cCameraGame::boss_camera_limit_active(&self) -> bool` | Whether a boss fight limits how far the camera turns: its pitch or its yaw limit is on and that limit's timer still runs. |
| `fn cCameraGame::is_top_down_view(&self) -> bool` | Whether the camera is currently in top-down view mode. |
| `fn cCameraGame::is_shooting_top_fixed(&self) -> bool` | Whether the camera is currently in fixed top-down shooting mode. |
| `fn cCameraGame::look_target(&self) -> cVec3` | The look-at point in world units from the camera's own position-target-up data, without the timed view offsets that are added on top of it. |
| `fn cCameraGame::request_collision_avoidance(&mut self)` | Asks the camera's next update to run its collision pass once, which moves the eye in front of level geometry between the target and the eye; that update clears the request also on the paths that skip the pass. |
| `fn cCameraGame::set_target(&mut self, entity: &mut Entity)` | Sets the camera target to follow `entity`. |
| `fn cCameraGame::reset_to_default(&mut self)` | Resets the camera to default mode (clears manual lockon, restores follow-cam state). |
| `fn cCameraGame::set_params_for_obj(&mut self, obj_id: eObj)` | Loads camera tuning parameters (distance, fov etc.) for the specified `obj_id`. Used when the controlled entity changes type (e.g. player → hijacked machine). |
| `fn cCameraGame::set_camera_mode(&mut self, mode: i32)` | Sets the active camera mode (raw mode id). |
| `fn cCameraGame::update_orbit_viewer(&mut self)` | Runs one frame of orbit control: ticks the camera shakes once per frame, turns the eye around the fixed target with the right stick, or the mouse while its right button is held, keeping the pitch between −1.51 and 0 radians, and commits the view. |
| `fn cCameraGame::interp_speed_override(&self) -> Option<f32>` | The per-frame blend factor toward the camera goal, forced while its timer runs. |
| `fn cCameraGame::set_interp_speed_override(&mut self, speed: f32, seconds: f32, apply_to_source: bool)` | Sets the goal blend to `speed` for `seconds` seconds; `apply_to_source` sets the eye's too. |
| `fn cCameraGame::set_path_camera_interp_rate(&mut self, rate: f32, seconds: f32)` | Sets the HAP path camera's turn and shift blend to `rate` per frame for `seconds` seconds. |
| `fn cCameraGame::spectate_target(&self) -> Option<EntityHandle>` | The entity the camera follows in place of its normal target, while that order's timer runs. |
| `fn cCameraGame::set_spectate_target(&mut self, entity: &mut Entity, seconds: f32)` | Follows `entity` for `seconds` seconds, except while hacking or once `entity` is gone. |
| `fn cCameraGame::base_matrix_override(&self) -> Option<&Matrix4x4f>` | The world matrix the camera offsets are built in, forced while its timer runs. |
| `fn cCameraGame::set_base_matrix_override(&mut self, mut matrix: Matrix4x4f, seconds: f32)` | Builds the camera offsets in `matrix` for `seconds` seconds; some readers drop its scale. |
| `fn cCameraGame::position_override(&self) -> Option<cVec3>` | The forced eye position in world units while its timer runs. |
| `fn cCameraGame::set_position_override(&mut self, mut position: cVec3, seconds: f32)` | Forces the eye to `position` (world units) for `seconds` seconds, not during events. |
| `fn cCameraGame::target_override(&self) -> Option<cVec3>` | The forced look-at point in world units while its timer runs. |
| `fn cCameraGame::set_target_override(&mut self, mut target: cVec3, seconds: f32)` | Forces the look-at point to `target` (world units) for `seconds` seconds, not during events. |
| `fn cCameraGame::up_override(&self) -> Option<cVec3>` | The forced up direction while its timer runs; only the HAP path camera reads it. |
| `fn cCameraGame::set_up_override(&mut self, mut up: cVec3, seconds: f32)` | Forces the HAP path camera's up direction to `up` for `seconds` seconds, not during events. |
| `fn cCameraGame::fov_override(&self) -> Option<f32>` | The forced field of view in radians while its timer runs. |
| `fn cCameraGame::set_fov_override(&mut self, fov_rad: f32, seconds: f32)` | Forces the field of view to `fov_rad` radians for `seconds` seconds. |
| `fn cCameraGame::distance_override(&self) -> Option<f32>` | The forced orbit distance in world units while its timer runs, not the live distance. |
| `fn cCameraGame::set_distance_override(&mut self, distance: f32, seconds: f32)` | Forces the orbit distance to `distance` world units for `seconds` seconds. |
| `fn cCameraGame::view_angles_override(&self) -> Option<(f32, f32)>` | The forced pitch and yaw in radians while their timer runs; the setter takes degrees. |
| `fn cCameraGame::set_view_angles_override(&mut self, pitch_deg: f32, yaw_deg: f32, seconds: f32)` | Forces pitch and yaw, given in degrees and stored in radians, for `seconds` seconds. |
| `fn cCameraGame::set_pitch_override(&mut self, pitch_rad: f32, seconds: f32)` | Forces only the pitch to `pitch_rad` radians for `seconds` seconds in most camera modes. |
| `fn cCameraGame::set_pitch_min(&mut self, min_deg: f32, seconds: f32)` | Keeps the pitch at or above `min_deg` degrees for `seconds` seconds. |
| `fn cCameraGame::view_offset_add(&self) -> Option<cVec3>` | The offset in world units the follow camera adds to its view offset while its timer runs. |
| `fn cCameraGame::set_view_offset_add(&mut self, mut offset: cVec3, seconds: f32)` | Adds `offset` in world units to the follow camera's view offset for `seconds` seconds. |
| `fn cCameraGame::target_offset_override(&self) -> Option<cVec3>` | The follow camera's forced view offset in world units while its timer runs. |
| `fn cCameraGame::set_target_offset_override(&mut self, mut offset: cVec3, seconds: f32)` | Sets the follow camera's view offset to `offset` for `seconds` seconds, over any added one. |
| `fn cCameraGame::reset_camera_shake(&mut self)` | Resets active camera shake axes and shake state on this camera. |
| `fn cCameraGame::reset_follow_params_and_fov(&mut self)` | Resets follow camera parameters and field of view back to their defaults. |
| `fn cCameraGame::copy_cam_params(&mut self)` | Copies active camera parameters into this camera's runtime working state. |
| `fn cCameraGame::set_lockon_follow_rate_scale(&mut self, rate_scale: f32)` | Sets the lock-on camera follow rate scale factor, ignoring non-finite values. |
| `fn cCameraGame::reset_slide_offsets(&mut self)` | Resets camera slide offset timers and offset vectors to zero. |
| `fn cCameraGame::request_hap_offset_camera(&mut self, mut position: cVec3)` | Requests a HAP camera position offset toward `position`. |
| `fn cCameraApp::view_state(&self) -> &UsedInCharacterController` | The view the camera is drawn with: eye position, look-at target and up vector (shake, sway and roll included once the camera has committed its view), view angles and orbit distance. |
| `fn cCameraApp::view_state_mut(&mut self) -> &mut UsedInCharacterController` | The editable view state of this camera: eye position, look-at target, up vector, view angles and orbit distance. Changes only become visible after `commit_cam_block`. |
| `fn cCameraApp::sync_viewangles(&mut self)` | Recomputes the view angles (pitch and yaw from the eye→target direction, roll from the up vector) after the eye or target moved. |
| `fn cCameraApp::sync_viewangles_and_distance(&mut self)` | Same as `sync_viewangles`, and additionally recomputes the orbit distance from the eye→target length. |
| `fn cCameraApp::update_source_from_viewangles(&mut self)` | Moves the eye so it sits at the current orbit distance from the target, along the current view angles. The target stays fixed. |
| `fn cCameraApp::update_target_from_viewangles(&mut self)` | Moves the look-at target to match the current view angles. The eye stays fixed. |
| `fn cCameraApp::update_up_from_viewangles(&mut self)` | Rebuilds the up vector from the current view angles, applying roll. |
| `fn cCameraApp::commit_cam_block(&mut self)` | Pushes the edited eye/target/up into the live camera, so the next rendered frame uses them. |
| `fn cCameraApp::commit_cam_block_with_up(&mut self, up: &mut cVec3)` | Like `commit_cam_block`, but publishes `up` as the camera's up vector instead of the view state's own one. |
| `fn cCameraApp::apply_up_vector_rotations(&mut self)` | Tilts the up vector by the camera-shake rotation and the configured camera roll, then re-syncs the view angles. |
| `fn cCameraShakeAxis::vtick(&mut self)` | Advances this shake axis' animation by one frame, dispatched through the virtual table so subclassed axes run their own update. |
| `fn cCameraBase::instance(&self) -> Option<&cCameraInstance>` | The camera instance that holds this camera's view and projection matrices, `None` when none is attached. |
| `fn cCameraBase::instance_mut(&mut self) -> Option<&mut cCameraInstance>` | Mutable `instance`: the camera instance with this camera's matrices, `None` when none is attached. |
| `fn cCameraBase::field_of_view(&mut self) -> Option<f32>` | The vertical field of view of the camera instance in radians, `None` when no instance is attached. |
| `fn cCameraBase::aspect_ratio(&mut self) -> Option<f32>` | The width-to-height aspect ratio the camera instance's projection uses, `None` when no instance is attached. |
| `fn cCameraBase::world_to_screen(&self, mut world_pos: cVec3) -> cVec4` | Projects `world_pos` onto the camera's viewport: x and y in viewport pixels from the top left, z the projected depth 0..1, w the distance in front of the camera along its view axis in world units; (0, 0, 0, 1) when the depth falls outside 0..1. |
| `fn cCameraBase::try_world_to_screen(&mut self, mut world_pos: cVec3) -> Option<cVec4>` | Projects `world_pos` onto the camera's viewport, returning `None` when non-finite or when projected depth falls outside `0..=1`. |
| `fn cCameraBase::is_in_viewport(&mut self, world_pos: cVec3) -> bool` | Whether `world_pos` projects within the viewport bounds (`0..=width`, `0..=height`) in front of the camera. |
| `fn cCameraBase::is_on_screen(&self, pos: cVec3, margin: f32) -> bool` | Whether `pos` projects onto the screen, widened by `margin` (a fraction of the screen size) on every side. |
| `fn cCameraBase::is_behind(&self, pos: cVec3) -> bool` | Whether `pos` lies behind the camera plane. |
| `fn cCameraBase::screen_to_world(&self, mut screen_pos: cVec3) -> Option<cVec4>` | Unprojects `screen_pos` (viewport X/Y and depth Z) into world space, returning `None` when no camera instance is attached. |
| `fn cCameraBase::update_view_matrices(&mut self, save_previous_matrix: bool, update_sub_camera: bool)` | Recomputes this camera's view, inverse-view, and view-projection matrices from its eye, target, and up vectors. |

## `nierbindings::gameext::camera::frame_capture`

Screen capture into the full-frame capture texture.

Source: [frame_capture.rs](../../../../nams/nierbindings/src/gameext/camera/frame_capture.rs)

| Item | What it does |
| --- | --- |
| `fn presentation_texture() -> Option<ID3D11Texture2D>` | The texture set on this thread by an enclosing `with_presentation_texture`, `None` outside one. |
| `fn with_presentation_texture<R>(texture: &ID3D11Texture2D, draw: impl FnOnce() -> R) -> R` | Runs `draw` with `texture` as this thread's presentation texture and puts the previous one back afterwards, also when `draw` panics. |
| `fn cGraphicsRenderContext::capture_screen_to(&mut self, target: &mut cTargetTexture, keep_previous: bool)` | Copies the current render target into `target`, scaled through a scratch texture when the sizes differ, where `keep_previous` adds a second draw of the scaled copy with blend mode 1; does nothing before the fullscreen quad exists. |
| `fn render_context() -> &'static mut cGraphicsRenderContext` | The render context of the graphics globals, through which screen captures and texture draws are issued to the D3D11 context. |
| `fn capture_screen_to_full(ctx: &mut cGraphicsRenderContext)` | Copies the current render target into the global capture texture with `capture_screen_to`; does nothing while this thread has a presentation texture set. |
| `fn captured_full_rgba(device: &ID3D11Device, context: &ID3D11DeviceContext) -> Option<TexturePreview>` | Reads back the top mip of this thread's presentation texture, or else of the global capture texture `capture_screen_to_full` writes, as RGBA pixels; `None` when there is no texture, it is empty or its format is not supported. |

## `nierbindings::gameext::camera::screen`

A world position on the screen.

Source: [screen.rs](../../../../nams/nierbindings/src/gameext/camera/screen.rs)

| Item | What it does |
| --- | --- |
| `const MIN_ASPECT_RATIO_5_TO_4` | Minimum supported display aspect ratio (5:4). |
| `fn side_black_margin() -> f32` | Top black-bar margin in pixels for narrow displays. |
| `fn screen_active_bottom() -> f32` | Bottom edge of the active vertical region in pixels for narrow displays. |
| `trait W2S` | Projection of a `Behavior`'s position onto the screen. |

## `nierbindings::gameext::camera::screen_size`

The virtual screen the UI is laid out on.

Source: [screen_size.rs](../../../../nams/nierbindings/src/gameext/camera/screen_size.rs)

| Item | What it does |
| --- | --- |
| `fn screen_width(_ui: &impl CanTouchUi) -> i32` | Current virtual UI screen width in UI units. |
| `fn virtual_screen_size(_ui: &impl CanTouchUi) -> Option<(i32, i32)>` | Width and height of the virtual screen in UI units: 1600 by 900 at 16:9, the width grown for a wider display and the height for a narrower one, narrower than 5:4 counting as 5:4; `None` before the graphics start. |
