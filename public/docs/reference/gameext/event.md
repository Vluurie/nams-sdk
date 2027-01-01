# `nierbindings::gameext::event`

_Generated from the comments in the source._

## `nierbindings::gameext::event`

Cutscene event playback, work slots, scene data, and sequence track wrappers.

Source: [mod.rs](../../../../nams/nierbindings/src/gameext/event/mod.rs)

| Item | What it does |
| --- | --- |
| `const fn DataId::from_parts(asset_type: DataIdType, event_no: i32, phase: i32) -> Self` | Builds a raw event identifier from its three components. |
| `const fn DataId::empty() -> Self` | Empty event identifier with zeroed event and phase numbers. |
| `const fn DataId::invalid() -> Self` | Invalid sentinel event identifier. |
| `const fn DataId::copied(&self) -> Self` | Copies the event identifier fields by value. |
| `fn DataId::classify_gameplay_event(&self) -> bool` | Whether this identifier classifies as a gameplay event. |
| `fn DataId::is_soft_event(&self) -> bool` | Whether this identifier references a room or phase event. |
| `fn DataId::is_filter_override_event(&self) -> bool` | Whether this identifier triggers a graphic filter override. |
| `fn DataId::effect_container_id(&self) -> EffectContainerId` | Maps this event identifier to its effect container identifier. |
| `trait ProgressFlagsExt` | Extension helpers for `ProgressFlags`. |
| `const fn CameraFrame::copied(&self) -> Self` | Copies all camera frame components by value. |
| `trait WorkFlagsExt` | Extension helpers for `WorkFlags`. |
| `trait PlayModeExt` | Extension helpers for `PlayMode`. |
| `struct EventId` | Identifier of a standalone, room, or phase cutscene event. |
| `const fn EventId::event(event_no: i32) -> Self` | Standalone event identifier (`evXXXX`). |
| `const fn EventId::room_event(room: i32, event_no: i32) -> Self` | Room-scoped event identifier (`rXXXevXXXX`). |
| `const fn EventId::phase_event(phase: i32, event_no: i32) -> Self` | Phase-scoped event identifier (`pXXXevXXXX`). |
| `const fn EventId::none() -> Self` | Empty sentinel event identifier. |
| `fn EventId::init(asset_type: DataIdType, event_no: i32, phase: i32) -> Self` | Builds an `EventId` by running `Event::DataId::Init`. |
| `const fn EventId::from_raw(raw: &DataId) -> Self` | Wraps a raw `DataId`. |
| `const fn EventId::to_raw(self) -> DataId` | Converts back into a raw `DataId`. |
| `const fn EventId::asset_type(self) -> DataIdType` | Asset kind of this identifier. |
| `const fn EventId::event_no(self) -> i32` | Numeric event number. |
| `const fn EventId::phase(self) -> i32` | Owning phase or room identifier, or `-1` for standalone events. |
| `fn EventId::is_valid(self) -> bool` | Whether this identifier refers to a concrete event rather than the empty sentinel. |
| `fn EventId::is_gameplay_event(self) -> bool` | Whether this identifier classifies as a gameplay event. |
| `fn EventId::default_cut_frame_rate(self) -> u8` | Default authored cut frame rate for this event. |
| `fn EventId::format_debug_path(self, root_path: &str, suffix: &str) -> Option<String>` | Formats a debug asset path with `root_path` and `suffix`. |
| `fn EventId::load(self, _scene: &mut Scene<'_>) -> bool` | Requests asynchronous loading of this event. |
| `fn EventId::load_sub_event(self, _scene: &mut Scene<'_>) -> bool` | Requests asynchronous loading of this event as a sub-event. |
| `fn EventId::play(self, _scene: &mut Scene<'_>) -> bool` | Starts playback of this event. |
| `fn EventId::release(self, _scene: &mut Scene<'_>)` | Releases this event's work slot and loaded data. |
| `fn EventId::set_next_event(self, next: EventId, _scene: &mut Scene<'_>) -> bool` | Chains `next` to start automatically when this event finishes. |
| `fn EventId::jump_to_cut(self, cut_idx: i32, frame: f32, _scene: &mut Scene<'_>)` | Seeks an active playback of this event to `cut_idx` and `frame`. |
| `fn EventId::is_loading(self, _scene: &Scene<'_>) -> bool` | Whether this event is currently loading. |
| `fn EventId::is_loaded_or_running(self, _scene: &Scene<'_>) -> bool` | Whether this event is loaded or running. |
| `fn EventId::is_fully_ready(self, _scene: &Scene<'_>) -> bool` | Whether all files and actors for this event are ready for playback. |
| `fn EventId::is_running(self, _scene: &Scene<'_>) -> bool` | Whether this event is currently running. |
| `fn EventId::is_finished(self, _scene: &Scene<'_>) -> bool` | Whether this event has reached its end condition. |
| `fn EventId::is_completed(self, _scene: &Scene<'_>) -> bool` | Whether this event has completed playback and teardown. |
| `fn EventId::has_pending_next_event(self, _scene: &Scene<'_>) -> bool` | Whether a follow-up event is queued to chain after this event. |
| `fn EventId::current_cut(self, _scene: &Scene<'_>) -> i32` | Current cut index of this running event, or negative when inactive. |
| `fn EventId::current_cut_frame(self, _scene: &Scene<'_>) -> f32` | Current frame within the active cut. |
| `fn EventId::current_frame(self, _scene: &Scene<'_>) -> f32` | Current cumulative playback frame of this event. |
| `fn EventId::total_frames(self, _scene: &Scene<'_>) -> i32` | Total frame count across all cuts of this event. |
| `fn EventId::movie_handle(self, _scene: &Scene<'_>) -> Option<MovieHandle>` | Associated movie handle for this event, if any. |
| `fn EventId::scene_data<'t>(self, _scene: &'t Scene<'_>) -> Option<SceneDataRef<'t>>` | Parsed scene data for this event, if loaded. |
| `fn EventId::scene_data_mut<'t>(self, _scene: &'t mut Scene<'_>) -> Option<SceneDataMut<'t>>` | Mutable parsed scene data for this event, if loaded. |
| `fn EventId::play_work<'t>(self, debug_count: i32, _scene: &'t Scene<'_>) -> Option<PlayWorkRef<'t>>` | Active playback work for this event matching `debug_count`. |
| `fn EventId::play_work_mut<'t>(self, debug_count: i32, _scene: &'t mut Scene<'_>) -> Option<PlayWorkMut<'t>>` | Mutable active playback work for this event matching `debug_count`. |
| `fn EventId::find_actor_behavior<'t>(self, obj_id: eObj, sub_no: i32, _scene: &'t Scene<'_>) -> Option<&'t Behavior>` | Looks up a live actor `Behavior` bound to this running event. |
| `fn EventId::find_actor_behavior_mut<'t>(self, obj_id: eObj, sub_no: i32, _scene: &'t mut Scene<'_>) -> Option<&'t mut Behavior>` | Looks up a mutable live actor `Behavior` bound to this running event. |
| `struct EventSystemRef` | Read-only view of the cutscene event system, scoped to the scene thread. |
| `fn EventSystemRef::of(_scene: &'t Scene<'_>) -> Self` | Borrows the event system for read-only inspection on the scene thread. |
| `fn EventSystemRef::is_system_active(&self) -> bool` | Whether the event subsystem is currently active. |
| `fn EventSystemRef::is_stopped(&self) -> bool` | Whether global event playback is currently paused/stopped. |
| `fn EventSystemRef::are_all_idle(&self) -> bool` | Whether every event work slot is empty and idle. |
| `fn EventSystemRef::is_any_skip_disabled(&self) -> bool` | Whether any running event work currently disables cutscene skipping. |
| `fn EventSystemRef::has_active_non_sub_event(&self) -> bool` | Whether a running primary (non-sub-event) cutscene is active. |
| `fn EventSystemRef::running_count(&self) -> usize` | Number of currently running event works. |
| `fn EventSystemRef::running_id(&self, index: usize) -> Option<EventId>` | Event identifier of the running work at `index`. |
| `fn EventSystemRef::running_ids(&self) -> Vec<EventId>` | Identifiers of all currently running events. |
| `fn EventSystemRef::filter_mode(&self) -> FILTER_MODE` | Graphic filter mode requested by active cutscenes. |
| `fn EventSystemRef::frame_step(&self) -> i32` | Base timeline frame step for the current frame. |
| `fn EventSystemRef::debug_mode_flags(&self) -> i32` | Active debug mode flag bits. |
| `fn EventSystemRef::effect_isolate_ref_count(&self) -> i32` | Reference count of active effect isolation scopes. |
| `fn EventSystemRef::effect_unisolate_ref_count(&self) -> i32` | Reference count of active effect un-isolation scopes. |
| `fn EventSystemRef::category_ref_counts(&self) -> [i32; 4]` | Active per-category event reference counts. |
| `fn EventSystemRef::default_actor_spawn_param(&self) -> &'t ActorSpawnParam` | Default spawn parameter template for event actors. |
| `fn EventSystemRef::movie_pause_queue(&self) -> &'t [MoviePauseRequest; 4]` | Pending delayed movie pause requests. |
| `fn EventSystemRef::registry(&self) -> EventWorkRegistryRef<'t>` | Read-only view of the global event work registry. |
| `fn EventSystemRef::active_work(&self) -> Option<EventWorkRef<'t>>` | Currently focused active event work, if any. |
| `fn EventSystemRef::work(&self, index: usize) -> Option<EventWorkRef<'t>>` | Event work slot at `index` in `0..8`. |
| `fn EventSystemRef::works(&self) -> impl Iterator<Item = EventWorkRef<'t>> + 't` | Iterates over all eight event work slots. |
| `fn EventSystemRef::active_works(&self) -> impl Iterator<Item = EventWorkRef<'t>> + 't` | Iterates over currently active event work slots. |
| `fn EventSystemRef::loading_queue(&self) -> Vec<EventWorkRef<'t>>` | Work slots currently queued for asynchronous loading. |
| `struct EventSystemMut` | Mutable view of the cutscene event system, scoped to the scene thread. |
| `fn EventSystemMut::of(_scene: &'t mut Scene<'_>) -> Self` | Borrows the event system for mutation on the scene thread. |
| `fn EventSystemMut::as_ref(&self) -> EventSystemRef<'_>` | Read-only view of the event system. |
| `fn EventSystemMut::registry_mut(&mut self) -> EventWorkRegistryMut<'_>` | Mutable view of the global event work registry. |
| `fn EventSystemMut::active_work_mut(&mut self) -> Option<EventWorkMut<'_>>` | Mutable view of the currently focused active event work, if any. |
| `fn EventSystemMut::work_mut(&mut self, index: usize) -> Option<EventWorkMut<'_>>` | Mutable view of the event work slot at `index` in `0..8`. |
| `fn EventSystemMut::set_stopped(&mut self, stop: bool)` | Pauses or resumes global cutscene event playback. |
| `fn EventSystemMut::request_skip(&mut self, force: bool)` | Requests skipping all running event works; `force` ignores skip-disabled flags. |
| `fn EventSystemMut::request_event_skip(&mut self)` | Triggers the standard user skip flow for the active event. |
| `fn EventSystemMut::stop_all(&mut self)` | Gracefully stops all active event works. |
| `fn EventSystemMut::force_stop_all(&mut self)` | Immediately force-stops all active event works. |
| `fn EventSystemMut::stop_vibration(&mut self)` | Stops active cutscene controller vibration. |
| `fn EventSystemMut::set_dual_motor_vibration(&mut self, low_freq: f32, high_freq: f32, duration: i32)` | Starts dual-motor controller vibration for `duration` frames. |
| `fn EventSystemMut::set_player_input(&mut self, enable: bool)` | Enables or disables player input from cutscene control logic. |
| `fn EventSystemMut::set_controlled_player_suspended(&mut self, suspended: bool)` | Suspends or resumes the controlled player entity. |
| `fn ease(ease_type: EaseType, t: f32, power: f32, bias: f32) -> f32` | Evaluates an event timeline easing curve for normalized time `t`. |
| `fn ease_in_cosine(t: f32, strength: f32) -> f32` | Evaluates the cosine ease-in curve at `t` with curve `strength`. |
| `fn ease_out_sine(t: f32, strength: f32) -> f32` | Evaluates the sine ease-out curve at `t` with curve `strength`. |
| `fn eval_cardinal_spline(p0: f32, p1: f32, p2: f32, p3: f32, tension: f32, t: f32) -> f32` | Evaluates a 1D cardinal spline across `(p0, p1, p2, p3)` at `t` with `tension`. |

## `nierbindings::gameext::event::play_work`

Runtime cutscene playback work and all fifteen active track modules.

Source: [play_work.rs](../../../../nams/nierbindings/src/gameext/event/play_work.rs)

| Item | What it does |
| --- | --- |
| `unsafe fn CameraModule::alloc_slots(&mut self, count: i32) -> bool` | Allocates and constructs `count` camera slots with the heap element-count header. Safety: Any previously allocated slots must already be freed. |
| `unsafe fn CameraModule::free_slots(&mut self)` | Destroys all constructed camera slots and releases the backing cookie allocation. Safety: `self.slots` must be null or allocated by `alloc_slots`. |
| `unsafe fn PlayWork::setup_progress(&mut self, param: &mut PlayWorkSetupParam) -> bool` | Initializes the progress module for this playback work. Safety: `param` must point to a valid setup record matching this playback work. |
| `unsafe fn PlayWork::setup_effect(&mut self, param: &mut PlayWorkSetupParam) -> bool` | Initializes the effect module for this playback work. Safety: `param` must point to a valid setup record matching this playback work. |
| `fn PlayWork::bind_module_owner(&mut self, scene_data: &mut SceneData)` | Binds module owner pointers and holder pointers to `scene_data`. |
| `unsafe fn PlayWork::assign_camera_slot_owners(&mut self)` | Assigns this playback work as owner of each allocated camera slot. Safety: `self.camera.slots` must hold `self.camera.slotCount` initialized slots. |
| `unsafe fn DynArray_ActorSlot::clear_and_free(&mut self)` | Clears slot entries and frees heap storage when owned. Safety: No active reference may remain into `self.items` while clearing. |
| `struct PlayWorkRef` | Borrowed read-only view of a live `PlayWork`. |
| `fn PlayWorkRef::id(&self) -> EventId` | Event identifier being played. |
| `fn PlayWorkRef::debug_count(&self) -> i32` | Debug counter associated with this playback work. |
| `fn PlayWorkRef::play_mode(&self) -> PlayMode` | Active playback mode. |
| `fn PlayWorkRef::cleanup_flags(&self) -> u32` | Cleanup flags set for playback teardown. |
| `fn PlayWorkRef::scene_data(&self) -> Option<SceneDataRef<'t>>` | Parsed scene data bound to this playback work. |
| `fn PlayWorkRef::state(&self) -> StateModuleRef<'t>` | State and world-transform module. |
| `fn PlayWorkRef::progress(&self) -> ProgressModuleRef<'t>` | Timeline progress and movie-sync module. |
| `fn PlayWorkRef::actor(&self) -> ActorModuleRef<'t>` | Primary actor slot module. |
| `fn PlayWorkRef::attach_actor(&self) -> AttachActorModuleRef<'t>` | Attached child actor slot module. |
| `fn PlayWorkRef::control(&self) -> ControlModuleRef<'t>` | Control track runtime module. |
| `fn PlayWorkRef::move_module(&self) -> MoveModuleRef<'t>` | Actor motion and position interpolation module. |
| `fn PlayWorkRef::camera(&self) -> CameraModuleRef<'t>` | Camera runtime module. |
| `fn PlayWorkRef::effect(&self) -> EffectModuleRef<'t>` | Effect runtime module. |
| `fn PlayWorkRef::graphic(&self) -> GraphicModuleRef<'t>` | Graphic filter, focus, and fade module. |
| `fn PlayWorkRef::model_control(&self) -> ModelControlModuleRef<'t>` | Model control module. |
| `fn PlayWorkRef::scr(&self) -> ScrModuleRef<'t>` | Map mesh and layer control module. |
| `fn PlayWorkRef::se(&self) -> SeModuleRef<'t>` | Sound effect runtime module. |
| `fn PlayWorkRef::bgm(&self) -> BgmModuleRef<'t>` | BGM runtime module. |
| `fn PlayWorkRef::ui(&self) -> UiModuleRef<'t>` | UI overlay runtime module. |
| `fn PlayWorkRef::vib(&self) -> VibModuleRef<'t>` | Controller vibration runtime module. |
| `fn PlayWorkRef::debug_control(&self) -> DebugControlRef<'t>` | Debug playback control module. |
| `struct PlayWorkMut` | Borrowed mutable view of a live `PlayWork`. |
| `fn PlayWorkMut::as_ref(&self) -> PlayWorkRef<'_>` | Read-only view of this playback work. |
| `fn PlayWorkMut::scene_data_mut(&mut self) -> Option<SceneDataMut<'_>>` | Mutable view of the bound scene data, if present. |
| `fn PlayWorkMut::state_mut(&mut self) -> StateModuleMut<'_>` | Mutable view of the state and world-transform module. |
| `fn PlayWorkMut::progress_mut(&mut self) -> ProgressModuleMut<'_>` | Mutable view of the timeline progress module. |
| `fn PlayWorkMut::actor_mut(&mut self) -> ActorModuleMut<'_>` | Mutable view of the primary actor module. |
| `fn PlayWorkMut::camera_mut(&mut self) -> CameraModuleMut<'_>` | Mutable view of the camera module. |
| `fn PlayWorkMut::graphic_mut(&mut self) -> GraphicModuleMut<'_>` | Mutable view of the graphic module. |
| `fn PlayWorkMut::debug_control_mut(&mut self) -> DebugControlMut<'_>` | Mutable view of the debug control module. |
| `struct StateModuleRef` | Read-only view of `StateModule`. |
| `fn StateModuleRef::flags(&self) -> u32` | Runtime state flags. |
| `fn StateModuleRef::progress_fps(&self) -> i8` | Active progress frame rate code. |
| `fn StateModuleRef::frame_step(&self) -> f32` | Timeline frame step applied per tick. |
| `fn StateModuleRef::category_index(&self) -> i32` | Category index registered for this event. |
| `fn StateModuleRef::world_ofs(&self) -> cVec3` | Active world offset applied to cutscene coordinates. |
| `fn StateModuleRef::world_rot(&self) -> cVec3` | Active world Euler rotation applied to cutscene coordinates. |
| `fn StateModuleRef::world_matrix(&self) -> &'t Matrix4x4f` | Composed world transform matrix for the current cut. |
| `fn StateModuleRef::settings(&self) -> Option<&'t StateSettings>` | Bound state settings, if initialized. |
| `struct StateModuleMut` | Mutable view of `StateModule`. |
| `fn StateModuleMut::as_ref(&self) -> StateModuleRef<'_>` | Read-only view of this state module. |
| `fn StateModuleMut::set_world_ofs(&mut self, ofs: cVec3)` | Updates the runtime world offset vector. |
| `fn StateModuleMut::set_world_rot(&mut self, rot: cVec3)` | Updates the runtime world Euler rotation vector. |
| `struct ProgressModuleRef` | Read-only view of `ProgressModule`. |
| `fn ProgressModuleRef::movie_handle(&self) -> Option<MovieHandle>` | Synchronized movie playback handle, if any. |
| `fn ProgressModuleRef::flags(&self) -> ProgressFlags` | Current timeline progress flags. |
| `fn ProgressModuleRef::current_cut(&self) -> i32` | Active cut index. |
| `fn ProgressModuleRef::current_cut_frame(&self) -> f32` | Frame position within the active cut. |
| `fn ProgressModuleRef::prev_cut(&self) -> i32` | Previous tick cut index. |
| `fn ProgressModuleRef::prev_cut_frame(&self) -> f32` | Previous tick frame position within `Self::prev_cut`. |
| `fn ProgressModuleRef::next_cut(&self) -> i32` | Next tick target cut index. |
| `fn ProgressModuleRef::next_cut_frame(&self) -> f32` | Next tick target frame within `Self::next_cut`. |
| `fn ProgressModuleRef::jump_cut(&self) -> i32` | Pending cut jump target index. |
| `fn ProgressModuleRef::jump_frame(&self) -> f32` | Pending cut jump target frame. |
| `fn ProgressModuleRef::asset_type(&self) -> DataIdType` | Asset kind of the playing event. |
| `fn ProgressModuleRef::play_speed(&self) -> f32` | Playback speed multiplier. |
| `fn ProgressModuleRef::time_scale_category(&self) -> i32` | Time-scale category index sampled during ticks. |
| `fn ProgressModuleRef::next_event_id(&self) -> EventId` | Chained next event identifier. |
| `fn ProgressModuleRef::locked_cut(&self) -> i32` | Locked cut index used in cut-only preview mode. |
| `fn ProgressModuleRef::movie_current_frame(&self) -> i32` | Current movie frame read during movie synchronization. |
| `fn ProgressModuleRef::movie_total_frames(&self) -> i32` | Total movie frames reported by the movie decoder. |
| `fn ProgressModuleRef::effective_frame_step(&self) -> i32` | Effective timeline step per tick taking playback rate into account. |
| `fn ProgressModuleRef::is_at_end(&self) -> (bool, i32)` | Whether the timeline has reached its final frame and the cut completion state code. |
| `struct ProgressModuleMut` | Mutable view of `ProgressModule`. |
| `fn ProgressModuleMut::as_ref(&self) -> ProgressModuleRef<'_>` | Read-only view of this progress module. |
| `fn ProgressModuleMut::set_play_speed(&mut self, speed: f32)` | Sets the playback speed multiplier. |
| `fn ProgressModuleMut::set_next_event_id(&mut self, id: EventId)` | Sets the chained next event identifier. |
| `fn ProgressModuleMut::request_skip(&mut self)` | Requests skipping the active cutscene playback. |
| `struct ActorSlotRef` | Read-only view of one bound `ActorSlot`. |
| `fn ActorSlotRef::actor_index(&self) -> i32` | Index into the event's actor list. |
| `fn ActorSlotRef::obj_id(&self) -> eObj` | Object identifier of the actor. |
| `fn ActorSlotRef::read_obj_id(&self) -> eObj` | Resource object identifier loaded for this actor. |
| `fn ActorSlotRef::spawn_param(&self) -> Option<&'t ActorSpawnParam>` | Spawn parameter record bound to this actor slot, if present. |
| `fn ActorSlotRef::entity(&self) -> Option<&'t Entity>` | Bound live entity, if currently spawned or attached. |
| `fn ActorSlotRef::last_mot_cut(&self) -> i32` | Cut index of the last motion applied to this actor. |
| `fn ActorSlotRef::flags(&self) -> ActorSlotFlags` | Runtime actor slot state flags. |
| `fn ActorSlotRef::initial_pos(&self) -> [f32; 3]` | Saved world position prior to entering event mode. |
| `fn ActorSlotRef::initial_rot(&self) -> [f32; 3]` | Saved Euler rotation prior to entering event mode. |
| `fn ActorSlotRef::saved_frustum_culling(&self) -> bool` | Saved frustum culling state prior to event override. |
| `fn ActorSlotRef::attach_parts(&self) -> &'t [AttachPart]` | Bone/part attachment pairs bound to this slot. |
| `struct ActorSlotMut` | Mutable view of one bound `ActorSlot`. |
| `fn ActorSlotMut::as_ref(&self) -> ActorSlotRef<'_>` | Read-only view of this actor slot. |
| `fn ActorSlotMut::entity_mut(&mut self) -> Option<&mut Entity>` | Mutable reference to the bound live entity, if present. |
| `struct ActorModuleRef` | Read-only view of `ActorModule`. |
| `fn ActorModuleRef::len(&self) -> usize` | Number of allocated actor slots. |
| `fn ActorModuleRef::is_empty(&self) -> bool` | Whether no actor slots are allocated. |
| `fn ActorModuleRef::slot(&self, index: usize) -> Option<ActorSlotRef<'t>>` | Actor slot at `index`. |
| `fn ActorModuleRef::slots(&self) -> impl Iterator<Item = ActorSlotRef<'t>> + 't` | Iterates over all primary actor slots. |
| `fn ActorModuleRef::lookup_behavior(&self, obj_id: eObj, sub_no: i32) -> Option<&'t Behavior>` | Looks up a live actor `Behavior` by `obj_id` and `sub_no`. |
| `struct ActorModuleMut` | Mutable view of `ActorModule`. |
| `fn ActorModuleMut::as_ref(&self) -> ActorModuleRef<'_>` | Read-only view of this actor module. |
| `fn ActorModuleMut::slot_mut(&mut self, index: usize) -> Option<ActorSlotMut<'_>>` | Mutable actor slot at `index`. |
| `fn ActorModuleMut::lookup_behavior_mut(&mut self, obj_id: eObj, sub_no: i32) -> Option<&mut Behavior>` | Looks up a mutable live actor `Behavior` by `obj_id` and `sub_no`. |
| `fn ActorModule::lookup_raw(&mut self, obj_id: eObj, sub_no: i32) -> *mut Behavior` | Looks up a live actor `Behavior` pointer by `obj_id` and `sub_no`. |
| `struct AttachActorModuleRef` | Read-only view of `AttachActorModule`. |
| `fn AttachActorModuleRef::len(&self) -> usize` | Number of allocated attached actor slots. |
| `fn AttachActorModuleRef::is_empty(&self) -> bool` | Whether no attached actor slots are allocated. |
| `fn AttachActorModuleRef::slot(&self, index: usize) -> Option<ActorSlotRef<'t>>` | Attached actor slot at `index`. |
| `fn AttachActorModuleRef::slots(&self) -> impl Iterator<Item = ActorSlotRef<'t>> + 't` | Iterates over all attached child actor slots. |
| `struct ControlModuleRef` | Read-only view of `ControlModule`. |
| `fn ControlModuleRef::skip_target_cut(&self) -> i32` | Cut index targeted by a skip request. |
| `fn ControlModuleRef::skip_target_frame(&self) -> f32` | Frame within `Self::skip_target_cut` targeted by a skip request. |
| `fn ControlModuleRef::skip_ends_event(&self) -> bool` | Whether skipping ends the cutscene immediately. |
| `fn ControlModuleRef::skip_setting_mode(&self) -> i32` | Active skip setting mode. |
| `fn ControlModuleRef::is_playable_active(&self) -> bool` | Whether playable cutscene mode is currently active. |
| `fn ControlModuleRef::is_waiting_branch(&self) -> bool` | Whether playback is currently waiting on a conditional branch. |
| `fn ControlModuleRef::is_branch_evaluated(&self) -> bool` | Whether the active branch condition has already been evaluated. |
| `fn ControlModuleRef::active_branch(&self) -> &'t BranchCondition` | Active branch condition descriptor. |
| `fn ControlModuleRef::prev_category_scales(&self) -> [f32; 8]` | Previous frame time-scale category multipliers. |
| `fn ControlModuleRef::curr_category_scales(&self) -> [f32; 8]` | Current frame time-scale category multipliers. |
| `struct MoveModuleRef` | Read-only view of `MoveModule`. |
| `fn MoveModuleRef::interp_count(&self) -> usize` | Number of per-actor interpolation state slots allocated. |
| `fn MoveModuleRef::interpolated_actor_mask(&self) -> [u32; 4]` | Bitmask of actor slots currently undergoing position interpolation. |
| `fn MoveModuleRef::has_motion_camera(&self) -> bool` | Whether a motion camera track is active. |
| `struct CameraSlotRef` | Read-only view of one runtime `CameraSlot`. |
| `fn CameraSlotRef::camera_index(&self) -> i32` | Camera channel index. |
| `fn CameraSlotRef::flags(&self) -> u32` | Runtime camera slot flags. |
| `fn CameraSlotRef::is_active(&self) -> bool` | Whether this camera channel is active. |
| `fn CameraSlotRef::default_key(&self) -> &'t CameraSeq` | Default fallback camera keyframe. |
| `fn CameraSlotRef::initial_pose(&self) -> &'t CameraFrame` | Initial camera frame captured when the event started. |
| `fn CameraSlotRef::saved_game_pose(&self) -> &'t CameraFrame` | Gameplay camera frame saved for return blending. |
| `fn CameraSlotRef::current_pose(&self) -> &'t CameraFrame` | Evaluated camera frame for the current tick. |
| `fn CameraSlotRef::active_key(&self) -> Option<&'t CameraSeq>` | Active camera keyframe, if any. |
| `fn CameraSlotRef::prev_key(&self) -> Option<&'t CameraSeq>` | Previous camera keyframe used for interpolation, if any. |
| `fn CameraSlotRef::shake_frame_tick(&self) -> i32` | Current camera shake integer tick counter. |
| `fn CameraSlotRef::shake_frame_frac(&self) -> f32` | Fractional accumulator for camera shake evaluation. |
| `fn CameraSlotRef::shake_speed(&self) -> f32` | Active camera shake speed parameter. |
| `struct CameraSlotMut` | Mutable view of one runtime `CameraSlot`. |
| `fn CameraSlotMut::as_ref(&self) -> CameraSlotRef<'_>` | Read-only view of this camera slot. |
| `fn CameraSlotMut::current_pose_mut(&mut self) -> &mut CameraFrame` | Mutable access to the current evaluated camera frame. |
| `struct CameraModuleRef` | Read-only view of `CameraModule`. |
| `fn CameraModuleRef::len(&self) -> usize` | Number of allocated camera slots. |
| `fn CameraModuleRef::is_empty(&self) -> bool` | Whether no camera slots are allocated. |
| `fn CameraModuleRef::slot(&self, index: usize) -> Option<CameraSlotRef<'t>>` | Camera slot at `index`. |
| `fn CameraModuleRef::slots(&self) -> impl Iterator<Item = CameraSlotRef<'t>> + 't` | Iterates over all camera slots. |
| `struct CameraModuleMut` | Mutable view of `CameraModule`. |
| `fn CameraModuleMut::as_ref(&self) -> CameraModuleRef<'_>` | Read-only view of this camera module. |
| `fn CameraModuleMut::slot_mut(&mut self, index: usize) -> Option<CameraSlotMut<'_>>` | Mutable camera slot at `index`. |
| `struct EffectModuleRef` | Read-only view of `EffectModule`. |
| `fn EffectModuleRef::flags(&self) -> u32` | Effect module state flags. |
| `fn EffectModuleRef::is_isolate_disabled(&self) -> bool` | Whether effect isolation has been disabled for this event. |
| `fn EffectModuleRef::cut_socket(&self) -> &'t ParticleSocket` | Per-cut effect socket. |
| `fn EffectModuleRef::sockets(&self) -> &'t [ParticleSocket; 32]` | Numbered effect sockets managed by the event. |
| `fn EffectModuleRef::one_shot_socket(&self) -> &'t ParticleSocket` | One-shot effect socket. |
| `struct GraphicModuleRef` | Read-only view of `GraphicModule`. |
| `fn GraphicModuleRef::filter_intensity(&self) -> f32` | Current GAD filter blend intensity. |
| `fn GraphicModuleRef::is_focus_active(&self) -> bool` | Whether depth-of-field focus override is active. |
| `fn GraphicModuleRef::is_fade_active(&self) -> bool` | Whether an event fade is active. |
| `fn GraphicModuleRef::keep_fade_on_end(&self) -> bool` | Whether the active fade persists after event end. |
| `struct GraphicModuleMut` | Mutable view of `GraphicModule`. |
| `fn GraphicModuleMut::as_ref(&self) -> GraphicModuleRef<'_>` | Read-only view of this graphic module. |
| `fn GraphicModuleMut::set_filter_intensity(&mut self, intensity: f32)` | Sets the GAD filter blend intensity. |
| `fn GraphicModuleMut::set_keep_fade_on_end(&mut self, keep: bool)` | Sets whether the active fade persists after event end. |
| `struct ModelControlModuleRef` | Read-only view of `ModelControlModule`. |
| `fn ModelControlModuleRef::has_holder(&self) -> bool` | Whether this module is bound to a model control data holder. |
| `struct ScrModuleRef` | Read-only view of `ScrModule`. |
| `fn ScrModuleRef::has_holder(&self) -> bool` | Whether this module is bound to a map control data holder. |
| `struct SeModuleRef` | Read-only view of `SeModule`. |
| `fn SeModuleRef::active_rtpc_fades(&self) -> &'t [ActiveRtpcFade]` | Active RTPC parameter fades on sound effects. |
| `fn SeModuleRef::wwise_event_ids(&self) -> &'t [u32]` | Active Wwise sound effect event identifiers. |
| `fn SeModuleRef::sync_cut(&self) -> i32` | Cut index last synchronized for sound playback. |
| `fn SeModuleRef::sync_frame(&self) -> f32` | Cut frame last synchronized for sound playback. |
| `fn SeModuleRef::sync_handle_id(&self) -> u32` | Active Wwise sync playing handle identifier. |
| `struct BgmModuleRef` | Read-only view of `BgmModule`. |
| `fn BgmModuleRef::active_rtpc_fades(&self) -> &'t [ActiveRtpcFade]` | Active RTPC parameter fades on BGM tracks. |
| `fn BgmModuleRef::wwise_event_ids(&self) -> &'t [u32]` | Active Wwise BGM event identifiers. |
| `fn BgmModuleRef::sync_cut(&self) -> i32` | Cut index last synchronized for BGM playback. |
| `fn BgmModuleRef::sync_frame(&self) -> f32` | Cut frame last synchronized for BGM playback. |
| `fn BgmModuleRef::sync_handle_id(&self) -> u32` | Active Wwise sync playing handle identifier. |
| `struct UiModuleRef` | Read-only view of `UiModule`. |
| `fn UiModuleRef::is_waiting_overlay(&self) -> bool` | Whether playback is currently waiting on an active UI overlay. |
| `fn UiModuleRef::wait_param(&self) -> &'t UiActParam` | UI action parameters being awaited. |
| `struct VibModuleRef` | Read-only view of `VibModule`. |
| `fn VibModuleRef::is_active(&self) -> bool` | Whether a vibration envelope or pattern is active. |
| `fn VibModuleRef::active_seq(&self) -> &'t VibSeq` | Currently executing vibration sequence keyframe. |
| `fn VibModuleRef::elapsed_frames(&self) -> f32` | Elapsed frames since the active vibration started. |
| `fn VibModuleRef::loop_count(&self) -> i32` | Completed vibration loop count. |
| `struct DebugControlRef` | Read-only view of `DebugControl`. |
| `fn DebugControlRef::flags(&self) -> u32` | Current debug control bitmask. |
| `fn DebugControlRef::prev_flags(&self) -> u32` | Previous tick debug control bitmask. |
| `struct DebugControlMut` | Mutable view of `DebugControl`. |
| `fn DebugControlMut::as_ref(&self) -> DebugControlRef<'_>` | Read-only view of this debug control module. |
| `fn DebugControlMut::set_flags(&mut self, flags: u32)` | Sets the debug control bitmask. |

## `nierbindings::gameext::event::read_unit`

Cutscene file read units and actor object preload lists.

Source: [read_unit.rs](../../../../nams/nierbindings/src/gameext/event/read_unit.rs)

| Item | What it does |
| --- | --- |
| `enum ReadUnitKind` | Concrete runtime class of a `ReadUnit`. |
| `struct ObjReadListRef` | Read-only view of an `ObjReadList`. |
| `fn ObjReadListRef::is_active(&self) -> bool` | Whether the object preload list is currently active. |
| `fn ObjReadListRef::entries(&self) -> &'t [ObjReadEntry]` | Actor object preload entries requested by the read unit. |
| `fn ObjReadListRef::capacity(&self) -> i32` | Allocated slot capacity of the list. |
| `fn ObjReadListRef::flags(&self) -> u32` | Internal preload status flags. |
| `struct ReadUnitRef` | Borrowed read-only view of a polymorphic `ReadUnit`. |
| `fn ReadUnitRef::kind(&self) -> ReadUnitKind` | Concrete class of this read unit determined via RTTI. |
| `fn ReadUnitRef::class_name(&self) -> &'static str` | RTTI class name of this read unit. |
| `fn ReadUnitRef::is_loading(&self) -> bool` | Whether this read unit is still loading resources. |
| `fn ReadUnitRef::is_ready(&self) -> bool` | Whether this read unit has finished loading and is ready for playback. |
| `fn ReadUnitRef::is_busy(&self) -> bool` | Whether this read unit has pending async I/O or release work. |
| `fn ReadUnitRef::scene_data(&self) -> Option<SceneDataRef<'t>>` | Parsed scene data owned by this read unit, if available. |
| `fn ReadUnitRef::debug_path(&self) -> Option<String>` | Debug path reported by this read unit, if non-empty. |
| `fn ReadUnitRef::as_norm(&self) -> Option<ReadUnitNormRef<'t>>` | Downcasts to `ReadUnitNormRef` when this read unit is `Event::ReadUnitNorm`. |
| `fn ReadUnitRef::as_external(&self) -> Option<ReadUnitExternalRef<'t>>` | Downcasts to `ReadUnitExternalRef` for phase or room external read units. |
| `fn ReadUnitRef::as_debug(&self) -> Option<ReadUnitDebugRef<'t>>` | Downcasts to `ReadUnitDebugRef` when this read unit is `Event::ReadUnitDebug`. |
| `struct ReadUnitMut` | Borrowed mutable view of a polymorphic `ReadUnit`. |
| `fn ReadUnitMut::as_ref(&self) -> ReadUnitRef<'_>` | Read-only view of this read unit. |
| `fn ReadUnitMut::scene_data_mut(&mut self) -> Option<SceneDataMut<'_>>` | Mutable view of the parsed scene data owned by this read unit, if available. |
| `fn ReadUnitMut::begin_load(&mut self)` | Starts asynchronous loading on this read unit. |
| `fn ReadUnitMut::unload(&mut self)` | Releases files and parsed data held by this read unit. |
| `fn ReadUnitMut::as_norm_mut(&mut self) -> Option<ReadUnitNormMut<'_>>` | Mutable downcast to `ReadUnitNormMut`. |
| `fn ReadUnitMut::as_external_mut(&mut self) -> Option<ReadUnitExternalMut<'_>>` | Mutable downcast to `ReadUnitExternalMut`. |
| `fn ReadUnitMut::as_debug_mut(&mut self) -> Option<ReadUnitDebugMut<'_>>` | Mutable downcast to `ReadUnitDebugMut`. |
| `struct ReadUnitNormRef` | Read-only view of `ReadUnitNorm`. |
| `fn ReadUnitNormRef::flags(&self) -> ReadUnitFlags` | Loader flags describing available `.evn`, `.evt`, `.eff`, and movie resources. |
| `fn ReadUnitNormRef::state(&self) -> ReadUnitNormState` | Current loader state machine stage. |
| `fn ReadUnitNormRef::step(&self) -> i32` | Sub-step within the current loader stage. |
| `fn ReadUnitNormRef::movie_node_id(&self) -> i32` | Movie node identifier assigned during loading. |
| `fn ReadUnitNormRef::movie_path(&self) -> String` | Movie file path configured for this event. |
| `fn ReadUnitNormRef::movie_params(&self) -> &'t MoviePlayParams` | Movie playback parameters prepared by this loader. |
| `fn ReadUnitNormRef::evn_file(&self) -> FileHandle` | File handle for the `.evn` archive. |
| `fn ReadUnitNormRef::evt_file(&self) -> FileHandle` | File handle for the `.evt` archive. |
| `fn ReadUnitNormRef::scene_data(&self) -> SceneDataRef<'t>` | Embedded parsed scene data. |
| `fn ReadUnitNormRef::obj_read_list(&self) -> ObjReadListRef<'t>` | Actor object preload list. |
| `struct ReadUnitNormMut` | Mutable view of `ReadUnitNorm`. |
| `fn ReadUnitNormMut::as_ref(&self) -> ReadUnitNormRef<'_>` | Read-only view of this standalone read unit. |
| `fn ReadUnitNormMut::set_movie_path(&mut self, path: &str)` | Updates the movie file path buffer. |
| `fn ReadUnitNormMut::movie_params_mut(&mut self) -> &mut MoviePlayParams` | Mutable reference to the movie playback parameters. |
| `fn ReadUnitNormMut::scene_data_mut(&mut self) -> SceneDataMut<'_>` | Mutable view of the embedded scene data. |
| `struct ReadUnitExternalRef` | Read-only view of [`ReadUnitExternal`] (phase or room loader). |
| `fn ReadUnitExternalRef::flags(&self) -> ReadUnitFlags` | Loader flags describing available external resources. |
| `fn ReadUnitExternalRef::state(&self) -> ReadUnitExternalState` | Current external loader stage. |
| `fn ReadUnitExternalRef::step(&self) -> i32` | Sub-step within the current loader stage. |
| `fn ReadUnitExternalRef::scene_data(&self) -> SceneDataRef<'t>` | Embedded parsed scene data. |
| `fn ReadUnitExternalRef::obj_read_list(&self) -> ObjReadListRef<'t>` | Actor object preload list. |
| `struct ReadUnitExternalMut` | Mutable view of `ReadUnitExternal`. |
| `fn ReadUnitExternalMut::as_ref(&self) -> ReadUnitExternalRef<'_>` | Read-only view of this external read unit. |
| `fn ReadUnitExternalMut::scene_data_mut(&mut self) -> SceneDataMut<'_>` | Mutable view of the embedded scene data. |
| `struct ReadUnitDebugRef` | Read-only view of `ReadUnitDebug`. |
| `fn ReadUnitDebugRef::flags(&self) -> ReadUnitFlags` | Loader flags describing available debug resources. |
| `fn ReadUnitDebugRef::state(&self) -> ReadUnitDebugState` | Current debug loader stage. |
| `fn ReadUnitDebugRef::step(&self) -> i32` | Sub-step within the current loader stage. |
| `fn ReadUnitDebugRef::debug_priority(&self) -> i32` | Debug load priority value. |
| `fn ReadUnitDebugRef::section_index(&self) -> i32` | Index of the debug section currently being loaded. |
| `fn ReadUnitDebugRef::section_step(&self) -> i32` | Step counter within the active debug section. |
| `fn ReadUnitDebugRef::section_sub_step(&self) -> i32` | Sub-step counter within the active debug section. |
| `fn ReadUnitDebugRef::movie_node_id(&self) -> i32` | Movie node identifier assigned during debug loading. |
| `fn ReadUnitDebugRef::status_message(&self) -> String` | Status message recorded by the debug loader. |
| `fn ReadUnitDebugRef::scene_data(&self) -> SceneDataRef<'t>` | Embedded parsed scene data. |
| `fn ReadUnitDebugRef::obj_read_list(&self) -> ObjReadListRef<'t>` | Actor object preload list. |
| `struct ReadUnitDebugMut` | Mutable view of `ReadUnitDebug`. |
| `fn ReadUnitDebugMut::as_ref(&self) -> ReadUnitDebugRef<'_>` | Read-only view of this debug read unit. |
| `fn ReadUnitDebugMut::scene_data_mut(&mut self) -> SceneDataMut<'_>` | Mutable view of the embedded scene data. |

## `nierbindings::gameext::event::scene_data`

Parsed cutscene scene data and typed track data holders.

Source: [scene_data.rs](../../../../nams/nierbindings/src/gameext/event/scene_data.rs)

| Item | What it does |
| --- | --- |
| `struct SceneDataRef` | Borrowed read-only view of parsed cutscene `SceneData`. |
| `fn SceneDataRef::id(&self) -> EventId` | Event identifier associated with this scene data. |
| `fn SceneDataRef::movie_handle(&self) -> Option<MovieHandle>` | Associated movie playback handle, if any. |
| `fn SceneDataRef::state_data(&self) -> StateDataRef<'t>` | State settings and per-cut world offsets. |
| `fn SceneDataRef::cut_data(&self) -> CutDataRef<'t>` | Cut length and cumulative frame table. |
| `fn SceneDataRef::actor_data(&self) -> ActorDataRef<'t>` | Actor list, attachment tables, and actor sequence entries. |
| `fn SceneDataRef::camera_data(&self) -> CameraDataRef<'t>` | Camera track entries and motion archive lookup. |
| `fn SceneDataRef::control_data(&self) -> ControlDataRef<'t>` | Control track entries. |
| `fn SceneDataRef::move_data(&self) -> MoveDataRef<'t>` | Actor movement and animation track entries. |
| `fn SceneDataRef::effect_data(&self) -> EffectDataRef<'t>` | Effect track entries. |
| `fn SceneDataRef::graphic_data(&self) -> GraphicDataRef<'t>` | Graphic track entries, GAD files, and color-table payload. |
| `fn SceneDataRef::model_control_data(&self) -> ModelControlDataRef<'t>` | Model control track entries. |
| `fn SceneDataRef::scr_data(&self) -> ScrDataRef<'t>` | Map mesh and layer control track entries. |
| `fn SceneDataRef::se_data(&self) -> SeDataRef<'t>` | Sound effect track entries and optional sound bank bytes. |
| `fn SceneDataRef::bgm_data(&self) -> BgmDataRef<'t>` | BGM track entries and optional sound bank bytes. |
| `fn SceneDataRef::ui_data(&self) -> UiDataRef<'t>` | UI overlay and subtitle track entries. |
| `fn SceneDataRef::vib_data(&self) -> VibDataRef<'t>` | Controller vibration track entries. |
| `fn SceneDataRef::is_launch_in_range(&self, seq: &SeqBase) -> bool` | Whether `seq` has a launch cut and frame inside the cut table bounds. |
| `fn SceneDataRef::clamp_launch(&self, seq: &SeqBase, frame_step: i32) -> Option<(i32, i32)>` | Clamps `seq` to a valid `(cut, frame)` pair for `frame_step`, or returns `None` when empty. |
| `struct SceneDataMut` | Borrowed mutable view of parsed cutscene `SceneData`. |
| `fn SceneDataMut::as_ref(&self) -> SceneDataRef<'_>` | Read-only view of this scene data. |
| `fn SceneDataMut::set_movie_handle(&mut self, handle: Option<MovieHandle>)` | Sets the associated movie handle identifier. |
| `fn SceneDataMut::state_data_mut(&mut self) -> StateDataMut<'_>` | Mutable view of state settings and per-cut world offsets. |
| `fn SceneDataMut::cut_data_mut(&mut self) -> CutDataMut<'_>` | Mutable view of cut length and cumulative frame tables. |
| `fn SceneDataMut::actor_data_mut(&mut self) -> ActorDataMut<'_>` | Mutable view of actor data and actor sequence entries. |
| `fn SceneDataMut::camera_data_mut(&mut self) -> CameraDataMut<'_>` | Mutable view of camera track entries. |
| `fn SceneDataMut::control_data_mut(&mut self) -> ControlDataMut<'_>` | Mutable view of control track entries. |
| `fn SceneDataMut::move_data_mut(&mut self) -> MoveDataMut<'_>` | Mutable view of movement track entries. |
| `fn SceneDataMut::effect_data_mut(&mut self) -> EffectDataMut<'_>` | Mutable view of effect track entries. |
| `fn SceneDataMut::graphic_data_mut(&mut self) -> GraphicDataMut<'_>` | Mutable view of graphic track entries. |
| `fn SceneDataMut::model_control_data_mut(&mut self) -> ModelControlDataMut<'_>` | Mutable view of model control track entries. |
| `fn SceneDataMut::scr_data_mut(&mut self) -> ScrDataMut<'_>` | Mutable view of map mesh and layer track entries. |
| `fn SceneDataMut::se_data_mut(&mut self) -> SeDataMut<'_>` | Mutable view of sound effect track entries. |
| `fn SceneDataMut::bgm_data_mut(&mut self) -> BgmDataMut<'_>` | Mutable view of BGM track entries. |
| `fn SceneDataMut::ui_data_mut(&mut self) -> UiDataMut<'_>` | Mutable view of UI track entries. |
| `fn SceneDataMut::vib_data_mut(&mut self) -> VibDataMut<'_>` | Mutable view of controller vibration track entries. |
| `fn SceneDataMut::resolve_launches(&mut self)` | Resolves actor slot indices across all sequence data holders. |
| `fn SceneDataMut::unload_effects_and_audio(&mut self)` | Unloads effect and audio banks owned by this scene data. |
| `fn SceneDataMut::unload(&mut self)` | Releases all parsed tables and resources held by this scene data. |
| `fn SceneData::holders_mut(&mut self) -> [&mut DataHolderBase; 14]` | Returns disjoint mutable references to all 14 data holders via RTTI `DerefMut`. |
| `fn SceneData::seq_holders_mut(&mut self) -> [&mut SeqDataHolder; 12]` | Returns disjoint mutable references to the 12 sequence data holders via RTTI `DerefMut`. |
| `struct StateDataRef` | Read-only view of `StateDataHolder`. |
| `fn StateDataRef::settings(&self) -> &'t StateSettings` | Scene playback rate and transition settings. |
| `fn StateDataRef::offsets(&self) -> &'t [OffsetData]` | Per-cut world position and rotation offsets. |
| `struct StateDataMut` | Mutable view of `StateDataHolder`. |
| `fn StateDataMut::as_ref(&self) -> StateDataRef<'_>` | Read-only view of this state data holder. |
| `fn StateDataMut::settings_mut(&mut self) -> &mut StateSettings` | Mutable scene playback rate and transition settings. |
| `fn StateDataMut::offsets_mut(&mut self) -> &mut [OffsetData]` | Mutable per-cut world position and rotation offsets. |
| `unsafe fn SoundParam::acquire_event_state_ref(&self) -> Option<u32>` | Acquires an event sound state reference when this parameter activates one. Safety: The audio subsystem must be initialized. |
| `fn SeqDataHolder::count(&mut self) -> i32` | Returns the number of sequence entries reported by this holder. |
| `fn CutDataHolder::cut_length(&self, cut_idx: i32) -> i32` | Returns the frame length of cut `cut_idx`, or `0` when out of bounds. |
| `fn CutDataHolder::cumulative_frame(&self, cut_idx: i32) -> i32` | Returns the cumulative starting frame of cut `cut_idx`, or `0` when out of bounds. |
| `struct CutDataRef` | Read-only view of `CutDataHolder`. |
| `fn CutDataRef::motion_rate(&self) -> i8` | Motion playback rate code. |
| `fn CutDataRef::play_rate(&self) -> i8` | Runtime playback rate code. |
| `fn CutDataRef::data_rate(&self) -> i8` | Authored timeline data rate code. |
| `fn CutDataRef::cut_frames(&self) -> &'t [i32]` | Frame length of each cut. |
| `fn CutDataRef::cumulative_frames(&self) -> &'t [i32]` | Cumulative starting frame of each cut. |
| `fn CutDataRef::total_frames(&self) -> i32` | Sum of all cut lengths in frames. |
| `struct CutDataMut` | Mutable view of `CutDataHolder`. |
| `fn CutDataMut::as_ref(&self) -> CutDataRef<'_>` | Read-only view of this cut data holder. |
| `fn CutDataMut::cut_frames_mut(&mut self) -> &mut [i32]` | Mutable slice of per-cut frame lengths. |
| `fn CutDataMut::rebuild_cumulative_frames(&mut self) -> bool` | Recomputes `CutDataRef::cumulative_frames` from `CutDataRef::cut_frames`. |
| `fn CutDataMut::convert_30fps_to_60fps(&mut self)` | Converts 30 fps authored cut timings to 60 fps. |
| `struct ActorDataRef` | Read-only view of `ActorDataHolder`. |
| `fn ActorDataRef::header_flag(&self) -> u32` | Sequence header flags. |
| `fn ActorDataRef::header_fps(&self) -> i8` | Sequence header FPS setting. |
| `fn ActorDataRef::entries(&self) -> &'t [ActorSeq]` | Actor timeline sequence entries. |
| `fn ActorDataRef::objects(&self) -> &'t [ActorObjEntry]` | Registered actor descriptors. |
| `fn ActorDataRef::attach_list(&self) -> &'t [AttachData]` | Parent-to-attachment group descriptors. |
| `fn ActorDataRef::attach_objs(&self) -> &'t [AttachObj]` | Attached child object descriptors. |
| `fn ActorDataRef::attach_parts(&self) -> &'t [AttachPart]` | Bone/part attachment pairs. |
| `fn ActorDataRef::selected_actor_index(&self) -> i32` | Currently selected actor index in editor mode. |
| `fn ActorDataRef::find_actor_index(&self, obj_id: eObj, sub_no: i32) -> Option<usize>` | Finds the actor index matching `obj_id` and `sub_no`. |
| `fn ActorDataRef::find_event_mot(&self, actor_idx: i32, mot_no: u32) -> Option<&'t MotHeader>` | Looks up a motion header inside the actor archive for `actor_idx` and `mot_no`. |
| `fn ActorDataHolder::find_actor_index(&mut self, obj_id: eObj, sub_no: i32) -> i32` | Returns the raw actor index matching `obj_id` and `sub_no`, or `-1` when absent. |
| `fn ActorDataHolder::find_event_mot(&mut self, actor_idx: i32, mot_no: u32) -> *mut MotHeader` | Returns a pointer to the motion header for `actor_idx` and `mot_no`, or null. |
| `fn CameraDataHolder::find_camera_mot(&mut self, camera_idx: u32, cut_no: u32) -> *mut MotHeader` | Looks up a camera motion header inside the camera archive. |
| `struct ActorDataMut` | Mutable view of `ActorDataHolder`. |
| `fn ActorDataMut::as_ref(&self) -> ActorDataRef<'_>` | Read-only view of this actor data holder. |
| `fn ActorDataMut::entries_mut(&mut self) -> &mut [ActorSeq]` | Mutable slice of actor timeline sequence entries. |
| `fn ActorDataMut::objects_mut(&mut self) -> &mut [ActorObjEntry]` | Mutable slice of actor object descriptors. |
| `struct CameraDataRef` | Read-only view of `CameraDataHolder`. |
| `fn CameraDataRef::header_flag(&self) -> u32` | Sequence header flags. |
| `fn CameraDataRef::header_fps(&self) -> i8` | Sequence header FPS setting. |
| `fn CameraDataRef::entries(&self) -> &'t [CameraSeq]` | Camera timeline sequence entries. |
| `fn CameraDataRef::camera_count(&self) -> i32` | Number of active camera channels referenced by this event. |
| `fn CameraDataRef::find_camera_mot(&self, camera_idx: u32, cut_no: u32) -> Option<&'t MotHeader>` | Looks up a camera motion header inside the camera archive. |
| `struct CameraDataMut` | Mutable view of `CameraDataHolder`. |
| `fn CameraDataMut::as_ref(&self) -> CameraDataRef<'_>` | Read-only view of this camera data holder. |
| `fn CameraDataMut::entries_mut(&mut self) -> &mut [CameraSeq]` | Mutable slice of camera timeline sequence entries. |
| `fn EffectDataRef::is_loaded(&self) -> bool` | Whether the event's effect bank has been loaded. |
| `fn GraphicDataRef::ctx_bytes(&self) -> Option<&'t [u8]>` | Raw color-grading context bytes, if present. |
| `fn GraphicDataRef::gad_count(&self) -> usize` | Number of GAD filter payloads loaded with this event. |
| `fn GraphicDataRef::gad_bytes(&self, index: usize) -> Option<&'t [u8]>` | Raw GAD filter bytes at `index`. |
| `fn GraphicDataRef::owns_files(&self) -> bool` | Whether this holder owns its GAD and CTX buffers. |
| `fn SeDataRef::bank_bytes(&self) -> Option<&'t [u8]>` | Raw event sound effect bank bytes, if loaded. |
| `fn SeDataRef::owns_bank(&self) -> bool` | Whether this holder owns its sound effect bank allocation. |
| `fn BgmDataRef::bank_bytes(&self) -> Option<&'t [u8]>` | Raw event BGM bank bytes, if loaded. |
| `fn BgmDataRef::owns_bank(&self) -> bool` | Whether this holder owns its BGM bank allocation. |

## `nierbindings::gameext::event::seq`

Safe sequence keyframe views and string helpers for event tracks.

Source: [seq.rs](../../../../nams/nierbindings/src/gameext/event/seq.rs)

| Item | What it does |
| --- | --- |
| `enum CameraSeqView` | Borrowed view of the active payload inside a `CameraSeq`. |
| `enum CameraSeqViewMut` | Mutable view of the active payload inside a `CameraSeq`. |
| `enum ControlSeqView` | Borrowed view of the active payload inside a `ControlSeq`. |
| `enum ControlSeqViewMut` | Mutable view of the active payload inside a `ControlSeq`. |
| `enum GraphicSeqView` | Borrowed view of the active payload inside a `GraphicSeq`. |
| `enum GraphicSeqViewMut` | Mutable view of the active payload inside a `GraphicSeq`. |
| `enum ModelControlSeqView` | Borrowed view of the active payload inside a `ModelControlSeq`. |
| `enum ModelControlSeqViewMut` | Mutable view of the active payload inside a `ModelControlSeq`. |
| `enum ScrSeqView` | Borrowed view of the active payload inside a `ScrSeq`. |
| `enum ScrSeqViewMut` | Mutable view of the active payload inside a `ScrSeq`. |
| `fn SeqBase::launch_frame_f32(&self) -> f32` | Fractional launch frame within `SeqBase::launchCutNo`. |
| `fn CameraSeq::view(&self) -> CameraSeqView<'_>` | Safe borrowed view of the union variant selected by `CameraSeq::camType`. |
| `fn CameraSeq::view_mut(&mut self) -> CameraSeqViewMut<'_>` | Safe mutable view of the union variant selected by `CameraSeq::camType`. |
| `fn ControlSeq::view(&self) -> ControlSeqView<'_>` | Safe borrowed view of the union variant selected by `ControlSeq::unionType`. |
| `fn ControlSeq::view_mut(&mut self) -> ControlSeqViewMut<'_>` | Safe mutable view of the union variant selected by `ControlSeq::unionType`. |
| `fn GraphicSeq::view(&self) -> GraphicSeqView<'_>` | Safe borrowed view of the union variant selected by `GraphicSeq::unionType`. |
| `fn GraphicSeq::view_mut(&mut self) -> GraphicSeqViewMut<'_>` | Safe mutable view of the union variant selected by `GraphicSeq::unionType`. |
| `fn ModelControlSeq::view(&self) -> ModelControlSeqView<'_>` | Safe borrowed view of the union variant selected by `ModelControlSeq::_type`. |
| `fn ModelControlSeq::view_mut(&mut self) -> ModelControlSeqViewMut<'_>` | Safe mutable view of the union variant selected by `ModelControlSeq::_type`. |
| `fn ScrSeq::view(&self) -> ScrSeqView<'_>` | Safe borrowed view of the union variant selected by `ScrSeq::_type`. |
| `fn ScrSeq::view_mut(&mut self) -> ScrSeqViewMut<'_>` | Safe mutable view of the union variant selected by `ScrSeq::_type`. |
| `fn ActorSpawnParam::identifier_str(&self) -> String` | Actor lookup identifier string. |
| `fn ActorSpawnParam::set_identifier(&mut self, value: &str)` | Writes the actor lookup identifier string. |
| `fn BranchCondition::name_str(&self) -> String` | Condition name string. |
| `fn BranchCondition::set_name(&mut self, value: &str)` | Writes the condition name string. |
| `fn ControlCustomParam::str_arg(&self, index: usize) -> Option<String>` | String argument at `index` in `0..4`. |
| `fn ControlCustomParam::set_str_arg(&mut self, index: usize, value: &str) -> bool` | Writes the string argument at `index` in `0..4`. |
| `fn BgmSeq::event_name(&self) -> String` | BGM event name string. |
| `fn BgmSeq::set_event_name(&mut self, value: &str)` | Writes the BGM event name string. |
| `fn SeSeq::event_name(&self) -> String` | Sound effect event name string. |
| `fn SeSeq::set_event_name(&mut self, value: &str)` | Writes the sound effect event name string. |
| `fn ScrSeqMeshVis::mesh_name_str(&self) -> String` | Map mesh name string. |
| `fn ScrSeqMeshVis::set_mesh_name(&mut self, value: &str)` | Writes the map mesh name string. |

## `nierbindings::gameext::event::work`

Cutscene work slots and the active event work registry.

Source: [work.rs](../../../../nams/nierbindings/src/gameext/event/work.rs)

| Item | What it does |
| --- | --- |
| `fn Work::matches_id(&self, id: &DataId) -> bool` | Whether this slot is active, unshadowed, and bound to `id`. |
| `fn Work::reset_empty(&mut self)` | Resets runtime lifecycle fields and world transforms to empty defaults. |
| `unsafe fn Work::find_active_mut(id: &DataId) -> Option<&'static mut Self>` | Finds the active unshadowed work slot matching `id`. Safety: Must run on the scene thread with no conflicting mutable borrow of the work table. |
| `unsafe fn Work::find_active_with_debug_count_mut(id: &DataId, debug_count: i32) -> Option<&'static mut Self>` | Finds the active unshadowed work slot matching `id` and `debug_count` compatibility. Safety: Must run on the scene thread with no conflicting mutable borrow of the work table. |
| `unsafe fn Work::find_active_state(id: &DataId) -> WorkState` | Returns the lifecycle state of the active unshadowed slot matching `id`, or `EMPTY`. Safety: Must run on the scene thread with no conflicting mutable borrow of the work table. |
| `struct EventWorkRef` | Borrowed read-only view of one cutscene `Work` slot. |
| `fn EventWorkRef::flags(&self) -> WorkFlags` | Current status flags on this slot. |
| `fn EventWorkRef::is_active(&self) -> bool` | Whether this work slot is allocated and active. |
| `fn EventWorkRef::id(&self) -> EventId` | Event identifier bound to this slot. |
| `fn EventWorkRef::debug_count(&self) -> i32` | Debug counter assigned to this slot. |
| `fn EventWorkRef::state(&self) -> WorkState` | Lifecycle state of this work slot. |
| `fn EventWorkRef::step(&self) -> i32` | Sub-step within the current lifecycle state. |
| `fn EventWorkRef::release_delay(&self) -> i32` | Countdown frames remaining before releasing this slot. |
| `fn EventWorkRef::world_ofs(&self) -> cVec3` | World position offset override for this slot. |
| `fn EventWorkRef::world_rot(&self) -> cVec3` | World Euler rotation override for this slot. |
| `fn EventWorkRef::play_mode(&self) -> PlayMode` | Playback mode selected for this slot. |
| `fn EventWorkRef::start_cut(&self) -> i32` | Starting cut index configured for this slot. |
| `fn EventWorkRef::read_unit(&self) -> Option<ReadUnitRef<'t>>` | Active file read unit owned by this slot, if allocated. |
| `fn EventWorkRef::play_work(&self) -> Option<PlayWorkRef<'t>>` | Active playback work owned by this slot, if running. |
| `fn EventWorkRef::scene_data(&self) -> Option<SceneDataRef<'t>>` | Parsed scene data from either the playback work or read unit. |
| `struct EventWorkMut` | Borrowed mutable view of one cutscene `Work` slot. |
| `fn EventWorkMut::as_ref(&self) -> EventWorkRef<'_>` | Read-only view of this work slot. |
| `fn EventWorkMut::set_flags(&mut self, flags: WorkFlags)` | Sets the work flags directly. |
| `fn EventWorkMut::set_world_offset(&mut self, ofs: cVec3, rot: cVec3)` | Enables and sets the world position and rotation offset override on this slot. |
| `fn EventWorkMut::clear_world_offset(&mut self)` | Clears the world offset override flag on this slot. |
| `fn EventWorkMut::set_play_mode(&mut self, mode: PlayMode)` | Sets the playback mode for this slot. |
| `fn EventWorkMut::set_start_cut(&mut self, cut: i32)` | Sets the initial cut index for playback startup. |
| `fn EventWorkMut::set_release_delay(&mut self, delay: i32)` | Sets the release delay frame counter. |
| `fn EventWorkMut::read_unit_mut(&mut self) -> Option<ReadUnitMut<'_>>` | Mutable view of the read unit owned by this slot, if allocated. |
| `fn EventWorkMut::play_work_mut(&mut self) -> Option<PlayWorkMut<'_>>` | Mutable view of the playback work owned by this slot, if running. |
| `fn EventWorkMut::release_and_reset(self)` | Releases resources held by this slot and resets it to empty. |
| `struct EventWorkRegistryRef` | Borrowed read-only view of the global `WorkRegistry`. |
| `fn EventWorkRegistryRef::is_event_active(&self) -> bool` | Whether any registered event is currently active. |
| `fn EventWorkRegistryRef::active_events(&self) -> [EventId; 2]` | Currently active primary and secondary event identifiers. |
| `fn EventWorkRegistryRef::pending_event(&self) -> EventId` | Pending chained event identifier. |
| `fn EventWorkRegistryRef::reserved_event(&self) -> EventId` | Secondary reserved event identifier slot. |
| `fn EventWorkRegistryRef::last_updated_event(&self) -> EventId` | Most recently updated event identifier. |
| `fn EventWorkRegistryRef::loaded_events(&self) -> [EventId; 8]` | Currently registered loaded event identifiers. |
| `fn EventWorkRegistryRef::tracked_entities(&self) -> &'t [EntityHandle]` | Live entity handles tracked across event transitions. |
| `fn EventWorkRegistryRef::saved_gad_room_id(&self) -> u32` | GAD room identifier saved before entering an event. |
| `fn EventWorkRegistryRef::saved_gad_filter_no(&self) -> HackingFilter` | GAD filter identifier saved before entering an event. |
| `struct EventWorkRegistryMut` | Borrowed mutable view of the global `WorkRegistry`. |
| `fn EventWorkRegistryMut::as_ref(&self) -> EventWorkRegistryRef<'_>` | Read-only view of this work registry. |
| `fn EventWorkRegistryMut::register_loaded_event(&mut self, id: EventId)` | Registers `id` as a loaded event in the registry. |
| `fn EventWorkRegistryMut::unregister_loaded_event(&mut self, id: EventId)` | Unregisters `id` from the loaded event list. |
| `fn EventWorkRegistryMut::reset_loaded_events(&mut self)` | Clears all entries in the loaded event list. |
| `fn EventWorkRegistryMut::set_last_updated_event(&mut self, id: EventId)` | Records `id` as the last updated event. |
| `fn EventWorkRegistryMut::set_next_event_with_fallback(&mut self, target: EventId, next: EventId)` | Chains `next` to play after `target` finishes, falling back to the pending slot. |
