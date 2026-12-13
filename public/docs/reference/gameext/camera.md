# `nierbindings::gameext::camera`

_Generated from the comments in the source._

## `nierbindings::gameext::camera::camera_instance`

Source: [camera_instance.rs](../../../../nams/nierbindings/src/gameext/camera/camera_instance.rs)

| Item | What it does |
| --- | --- |
| `fn cCameraInstance::near(&self) -> f32` | Distance from the camera to the near clip plane in world units, one of the values the projection matrix is built from. |
| `fn cCameraInstance::far(&self) -> f32` | Distance from the camera to the far clip plane in world units, one of the values the projection matrix is built from. |
| `fn cCameraInstance::view(&self) -> &Matrix4x4f` | World-to-view matrix, a right-handed look-at from the eye to the target, rebuilt at every matrix update. |
| `fn cCameraInstance::view_inverse(&self) -> &Matrix4x4f` | Inverse of the view matrix, the camera's placement in the world; its last row is the eye position. |
| `fn cCameraInstance::projection(&self) -> &Matrix4x4f` | Perspective projection matrix built from the vertical field of view, the aspect ratio and the near and far planes. |
| `fn cCameraInstance::old_view_proj(&self) -> &Matrix4x4f` | The view-projection matrix of the update before the latest one, copied when that update keeps the previous matrix. |
| `fn cCameraInstance::position(&self) -> cVec4` | The eye position in world units, read from the last row of the inverse view matrix. |
| `fn cCameraInstance::right(&self) -> cVec3` | The direction to the right of the view in world space, of length 1. |
| `fn cCameraInstance::up(&self) -> cVec3` | The up direction of the view in world space, of length 1. |
| `fn cCameraInstance::forward(&self) -> cVec3` | The direction the view looks along in world space, of length 1. |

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
| `struct CameraMut` | Write view of the camera, valid while the scene token is borrowed exclusively. |
| `fn CameraMut::of(_scene: &'t mut Scene<'_>) -> Self` | Borrows the camera for changes on the scene thread. |
| `fn CameraMut::as_ref(&self) -> CameraRef<'_>` | A read view that cannot outlive this write view. |
| `fn CameraMut::freeze(&mut self, seconds: f32)` | Holds the camera where it is for `seconds` seconds; 0 ends a freeze. |
| `fn CameraMut::set_pitch_max(&mut self, max_deg: f32, seconds: f32)` | Keeps the pitch at or below `max_deg` degrees for `seconds` seconds. |
| `fn CameraMut::look_at(&mut self, mut position: cVec3, max_angle: f32, rate: f32, max_step: f32) -> bool` | Turns the follow camera toward `position` (world units) by `rate` of the remaining angle, at most `max_step` radians per frame, while the point lies within `max_angle` radians of the view and neither input nor a turn-behind turns the camera. Acts in the next camera update only, so call it every frame; false when a value is not finite. |
| `fn CameraMut::turn_behind(&mut self, frames: f32, yaw_offset: f32, rate: f32, max_pitch_step: f32, max_yaw_step: f32) -> bool` | Turns the camera behind the actor it follows, plus `yaw_offset` radians, and level for `frames` frames at 60 fps, each frame by `rate` of the rest and at most `max_pitch_step` and `max_yaw_step` radians; the camera input waits meanwhile. Does nothing when the camera follows no actor; false when a value is not finite. |
| `fn CameraMut::reset_behind(&mut self)` | Turns the camera behind the actor it follows in its next update: pitch 0, yaw that actor's yaw + π, shown the next 4 frames without easing. Does nothing when the camera follows no actor. |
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

## `nierbindings::gameext::camera::ccameragameext`

The camera.

Source: [ccameragameext.rs](../../../../nams/nierbindings/src/gameext/camera/ccameragameext.rs)

| Item | What it does |
| --- | --- |
| `fn camera_vertical_turn_speed() -> f32` | How fast the camera turns up and down, from the camera options: 0.1 at setting 0 up to 1 at setting 10, then 0.2 more for every step above. |
| `fn camera_horizontal_turn_speed() -> f32` | How fast the camera turns sideways, from the camera options: 0.1 at setting 0 up to 1 at setting 10, then 0.2 more for every step above. While hacking, a setting below 4 counts as 4. |
| `fn calc_inverse_view_proj()` | Calculates the inverse_view_projection from camera position, target point and up vector |
| `fn reset_camera()` | Turns the camera behind the unit it follows in its next update: pitch 0, yaw that unit's yaw + π, shown the next 4 frames without easing. Does nothing when the camera follows no unit. |
| `fn AutoLockonStruct::get_enemy_handles(&self) -> Vec<EntityHandle>` | Returns the entity handle of every node in the "fight" list — the auto-lockon targets (enemies, plus the players registered for lock-on). Walks the intrusive linked list from `fight_list_start` to `fight_list_end`. |
| `fn AutoLockonStruct::prevent_last_enemy_death(&mut self, em: &mut EmBase, same_enabled_type_only: bool)` | Keeps `em` alive at 1 health when no other enemy in the lock-on list is alive, enabled and not suspended. With `same_enabled_type_only` only enemies with `em`'s `enabled_type` count. Does nothing when the list's lock is not initialized. |
| `fn AutoLockonStruct::reset_bonus_timer(&mut self)` | Sets the lock-on bonus timer back to 180. |
| `fn AutoLockonStruct::request_disable_input_popup(&mut self, kind: i32)` | Asks for the HUD's popup that a command was refused, with its sound: what the game asks for when a stop flag (`GAME_STOP_PL_*`) refuses a press, with `kind` 1, on this list (`auto_lockon_list`). |
| `fn auto_lockon_list() -> &'static mut AutoLockonStruct` | The lock-on list: the enemies and registered players the auto lock-on picks targets from. |
| `fn camera() -> &'static mut cCameraGame` | The single global game camera, which follows one actor (see `cCameraGame::followed_actor`). |
| `fn cCameraGame::eye(&self) -> cVec3` | The eye position in world units from the camera's own position-target-up data, without the timed view offsets that are added on top of it. |
| `fn cCameraGame::followed_actor(&self) -> Option<&'static Behavior>` | The actor this camera follows. It is an object of its own, not part of the camera. |
| `fn cCameraGame::followed_actor_mut(&mut self) -> Option<&'static mut Behavior>` | Mutable `Self::followed_actor`. |
| `fn cCameraGame::boss_camera_limit_active(&self) -> bool` | Whether a boss fight limits how far the camera turns: its pitch or its yaw limit is on and that limit's timer still runs. |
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
| `fn cCameraBase::world_to_screen(&self, world_pos: cVec3) -> cVec4` | Projects `world_pos` onto the camera's viewport: x and y in viewport pixels from the top left, z the projected depth 0..1, w the distance in front of the camera along its view axis in world units; (0, 0, 0, 1) when the depth falls outside 0..1. |
| `fn cCameraBase::is_on_screen(&self, pos: cVec3, margin: f32) -> bool` | Whether `pos` projects onto the screen, widened by `margin` (a fraction of the screen size) on every side. |
| `fn cCameraBase::is_behind(&self, pos: cVec3) -> bool` | Whether `pos` lies behind the camera plane. |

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
| `trait W2S` | Projection of a `Behavior`'s position onto the screen. |

## `nierbindings::gameext::camera::screen_size`

The virtual screen the UI is laid out on.

Source: [screen_size.rs](../../../../nams/nierbindings/src/gameext/camera/screen_size.rs)

| Item | What it does |
| --- | --- |
| `fn virtual_screen_size(_ui: &impl CanTouchUi) -> Option<(i32, i32)>` | Width and height of the virtual screen in UI units: 1600 by 900 at 16:9, the width grown for a wider display and the height for a narrower one, narrower than 5:4 counting as 5:4; `None` before the graphics start. |
