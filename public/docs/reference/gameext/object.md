# `nierbindings::gameext::object`

_Generated from the comments in the source._

## `nierbindings::gameext::object::act_event`

Act events: how an object makes the player react.

Source: [act_event.rs](../../../../nams/nierbindings/src/gameext/object/act_event.rs)

| Item | What it does |
| --- | --- |
| `struct CustomActEvent` | An act event type of a plugin's own. |
| `const fn CustomActEvent::new(event_type: u32, start: fn(EntityHandle)) -> Self` | `start` runs with the object that queued the event when the tick picks it. In a `const`, a vanilla type's number or one outside `0..320` fails the build; at run time it panics. |
| `fn CustomActEvent::push(&self, source: EntityHandle) -> bool` | Queues this event with `source` as the object that wants the player to react; `false` when `source` is gone, or another image published a different event under this number. |
| `fn CustomActEvent::start(&'static self, source: EntityHandle)` | Starts this event's action for `source`. |
| `fn publish_act_events() -> Vec<ActEventType>` | Publishes every `CustomActEvent` submitted in this image (NAMS or a plugin) to the shared registry and returns the types it refused, those another event already holds. |
| `fn custom_act_event(event_type: ActEventType) -> Option<&'static CustomActEvent>` | The custom act event published under `event_type`, from whichever image published it; `None` when none is. |
| `fn act_event_manager() -> &'static mut ActEventManager` | The act event manager, the one global queue act events go through. |
| `fn ActEventManager::push_event(&mut self, event_type: ActEventType, source: &mut Entity)` | Queues `event_type` from `source`; safe from the behavior lanes, the manager locks. |
| `fn ActEventManager::push_event_at(&mut self, event_type: ActEventType, source: &mut Entity, mut position: cVec3, mut rotation: cVec3, event_param: u32)` | Queues `event_type` from `source` at world `position` and `rotation` with `event_param`. |
| `fn ActEventManager::ignore_categories(&mut self, category_bits: u32)` | Marks the act-event categories given by `category_bits` as ignored for the current frame. |
| `fn ActEventManager::is_category_ignored(&self, category: u32) -> bool` | Whether act-event `category` (`0..32`) is ignored or all categories are suppressed. |
| `fn ActEventManager::events(&self) -> impl Iterator<Item = &ActEvent> + '_` | The events queued since the last tick, in queue order. |
| `fn ActEventManager::blocked() -> bool` | Whether a cutscene event or a caption makes the tick drop every queued event. |
| `fn ActEventManager::lowest_type(&self) -> Option<ActEventType>` | The lowest queued event type; the tick runs at most one event, always of the lowest type it looks at. |
| `fn ActEventManager::nearest_source(&self, event_type: ActEventType, pos: cVec3) -> Option<EntityHandle>` | The source the tick picks among the queued `event_type` events: a later one replaces the pick only when both main bones resolve and its bone is strictly nearer to `pos`. |
| `fn ActEventManager::considers(&self, event_type: ActEventType) -> bool` | Whether this frame's tick looks at `event_type`: while suppressed only types below 9, otherwise types whose category (type / 10) is not ignored. Valid once the tick ran. |

## `nierbindings::gameext::object::babext`

`BehaviorAppBase`: an object that acts.

Source: [babext.rs](../../../../nams/nierbindings/src/gameext/object/babext.rs)

| Item | What it does |
| --- | --- |
| `fn BehaviorAppBase::on_interact(&mut self)` | Runs this actor's talk or interact handler. |
| `fn BehaviorAppBase::health(&self) -> i32` | The stored health in hit points; a playable character's update copies its own health record into it. |
| `fn BehaviorAppBase::set_health(&mut self, health: i32)` | Sets the stored health to `health` hit points, unclamped and with no death handling; a playable character's update overwrites it from its own health record. |
| `fn BehaviorAppBase::max_health(&self) -> i32` | The stored maximum health in hit points; the player's virtual maximum adds its bonus to it. |
| `fn BehaviorAppBase::set_max_health(&mut self, max_health: i32)` | Sets the stored maximum health in hit points; current health is neither clamped nor changed. |
| `fn BehaviorAppBase::init_health(&mut self, health: i32)` | Sets both the stored maximum and the current health to `health` hit points. |
| `fn BehaviorAppBase::hurt(&mut self, damage: i32, keep_alive: bool)` | Takes `damage` hit points off health, clamped at 0, or at 1 with `keep_alive` even when health was already 0; changes health only, with no death or state handling. |
| `fn BehaviorAppBase::heal(&mut self, amount: i32)` | Adds `amount` hit points to health, capped at the virtual maximum (the player's includes its bonus); `amount <= 0` does nothing, and an actor at 0 health is raised too. |
| `fn BehaviorAppBase::is_dead_or_gone(&self) -> bool` | Whether health is 0 or below or the entity is gone, per class: an enemy reports false while its float timer is positive, and a hacking enemy returns its own flag. |
| `fn BehaviorAppBase::set_level(&mut self, level: i32) -> bool` | Applies `level` and returns whether it did: the player only up to the last level of its experience table, an enemy always (clamped to 1..=99), any other actor never. |
| `fn BehaviorAppBase::request_motion_camera(&mut self, suppress: bool)` |  |
| `fn BehaviorAppBase::make_particle_target_info(&mut self, info: &mut ParticleTargetInfo, mode: u32) -> bool` |  |
| `fn BehaviorAppBase::emit_sound_as(&mut self, name: impl AsCStrSafe, source_type: SoundSourceType) -> u32` | `emit_sound_simple` with the character suffix and `SE_CharaType` of `source_type` instead of the type derived from this object. |
| `fn BehaviorInstance::setup_instance(&mut self, index: u32, position: &mut cVec3, rotation: &mut cVec3, scale: &mut cVec3)` | Places instance `index` and marks its model info dirty. |
| `fn BehaviorInstance::get_instances_mut(&mut self) -> &mut [BehaviorInstanceInstance]` | The placed instances of this behavior's model for changes, as many as its instance count; empty while no instance array is allocated. |
| `fn BehaviorInstance::get_instances(&self) -> &[BehaviorInstanceInstance]` | The placed instances of this behavior's model, as many as its instance count; empty while no instance array is allocated. |
| `fn BehaviorInstance::fade_alpha(&self) -> f32` | Target fade alpha of this instanced prop group. |
| `fn BehaviorInstance::applied_fade_alpha(&self) -> f32` | Last fade alpha applied to this instanced prop group. |
| `fn BehaviorInstance::current_camera_alpha(&self) -> f32` | Current camera-proximity fade alpha of this instanced prop group. |
| `fn BehaviorInstance::room_id(&self) -> i32` | Room identifier associated with this instanced prop group. |
| `fn BehaviorTowerControl::elevator_handle(&self) -> Option<EntityHandle>` | Linked tower elevator entity handle, or `None` when unset. |
| `fn BehaviorTowerControl::linked_handles(&self) -> impl Iterator<Item = EntityHandle> + '_` | Non-zero entity handles controlled by this tower controller. |
| `fn BehaviorStgBg::attach_local_offset(&self) -> cVec3` | Local attachment offset relative to the parent entity. |
| `fn BehaviorStgBg::parent_entity_handle(&self) -> Option<EntityHandle>` | Parent entity handle this stage background attaches to, or `None` when unset. |
| `fn BehaviorStgBg::is_stage_fx_active(&self) -> bool` | Whether this stage background's effect socket is currently active. |
| `fn EmParts::owner_handle(&self) -> Option<EntityHandle>` | Owning entity handle this part attaches to, or `None` when unset. |
| `fn EmParts::is_single_bone_attach_enabled(&self) -> bool` | Whether single-bone attachment to the owner is enabled. |
| `fn EmParts::attach_owner_bone_id(&self) -> i32` | Bone id on the owner to which this part attaches. |
| `fn EmParts::attach_self_bone_id(&self) -> i32` | Bone id on this part aligned to the owner attachment bone. |
| `fn EmParts::is_tick_anim_enabled(&self) -> bool` | Whether animation manager ticking is enabled on this part. |
| `fn EmParts::set_owner_entity(&mut self, entity: Option<&mut Entity>)` | Assigns `entity` as this part's owner entity, or does nothing when `None`. |
| `fn EmParts::sync_bones_to_owner(&mut self)` | Copies bone transforms from this part's owner entity onto this part. |
| `fn EmParts::sync_bones_and_reset_model(&mut self)` | Synchronizes bones to the owner entity and resets this part's model work state. |
| `fn EmParts::set_single_bone_attach(&mut self, attach_owner_bone_id: i32, attach_self_bone_id: i32)` | Enables single-bone attachment aligning `attach_self_bone_id` to `attach_owner_bone_id` on the owner. |
| `fn BehaviorAppBase::set_talk_enabled(&mut self, enabled: bool)` | Clears or sets the actor's talk-disabled flag; the actor's init sets it, so talking starts disabled. |
| `fn BehaviorAppBase::is_talk_disabled(&self) -> bool` | Whether talking interaction is currently disabled on this actor. |
| `fn BehaviorAppBase::is_talking(&self) -> bool` | Whether this actor is currently in a talking dialogue state. |
| `fn BehaviorAppBase::anim_speed_rate(&self) -> f32` | Animation playback speed multiplier of this actor. |
| `fn BehaviorAppBase::set_anim_speed_rate(&mut self, rate: f32)` | Sets the animation playback speed multiplier of this actor, clamped at zero. |
| `fn BehaviorAppBase::push_direction(&self) -> cVec3` | Current push impulse direction vector. |
| `fn BehaviorAppBase::push_speed(&self) -> f32` | Current push impulse speed magnitude. |
| `fn BehaviorAppBase::push_damping(&self) -> f32` | Damping factor reducing the push speed each frame. |
| `fn BehaviorAppBase::set_push(&mut self, direction: cVec3, speed: f32, damping: f32)` | Applies an external push velocity along `direction` with `speed` and per-frame `damping`. |
| `fn BehaviorAppBase::icon_type(&self) -> IconType` | Overhead icon category displayed for this actor. |
| `fn BehaviorAppBase::icon_priority(&self) -> i32` | Overhead icon display priority for this actor. |
| `fn BehaviorAppBase::is_path_in_progress(&self) -> bool` | Whether a scripted path movement is currently running on this actor. |
| `fn BehaviorAppBase::route_move_speed(&self) -> f32` | Movement speed used while following a scripted route. |
| `fn BehaviorAppBase::notice_area_flags(&self) -> NoticeAreaFlags` | Notice area bitflags currently overlapping this actor. |
| `fn BehaviorAppBase::wait_flags(&self) -> WAIT_FLAGS` | Active wait state flags on this actor. |
| `fn BehaviorAppBase::floor_collision_attribute(&self) -> u32` | Collision surface attribute of the floor beneath this actor. |
| `fn BehaviorAppBase::is_lockon_in_screen(&self) -> bool` | Whether this actor's lock-on target point is within screen bounds. |
| `fn BehaviorAppBase::prev_anim_state(&self) -> AnimationState` | Previous animation state before the latest state transition. |
| `fn BehaviorAppBase::substate(&self) -> u32` | Current substate counter inside the active animation state. |
| `fn BehaviorAppBase::is_npc(&self) -> bool` | False for every class but `Pl0000`, which answers from two of its object flags; the `NPC` class answers false too. |
| `fn BehaviorAppBase::rotate_towards(&mut self, mut target: cVec3, rate: f32, min_angle: f32)` | Rotates the actor toward `target` (a world position) at `rate`, clamped to `min_angle`. |
| `unsafe fn BehaviorAppBase::rotate_conditionally(&mut self, target: *mut cVec3, rate: f32, min_angle: f32)` | Rotates the actor toward `target` (a world position) at `rate`, clamped to `min_angle`. Safety: `target` must point to a readable `cVec3` valid for the duration of the call. |
| `fn BehaviorAppBase::vfunc_0x3e0(&mut self)` |  |
| `fn BehaviorAppBase::go_to_neutral_state(&mut self)` |  |
| `fn BehaviorAppBase::is_player_controlled(&self) -> bool` | Returns true if the pl0000 is controlled by the KBM / Controller and not an AI buddy |
| `fn BehaviorAppBase::get_rtti_ptr(&mut self) -> *mut i64` | Returns the RTTI class-info pointer used to test class membership. |
| `fn BehaviorAppBase::clear_path_request(&mut self)` | Clears any active waypoint path request and resets path tracking counters on this actor. |
| `fn BehaviorAppBase::clear_route_request(&mut self)` | Clears any active route-follow request flag on this actor. |
| `fn BehaviorAppBase::has_seq_flag(&self, bit: u8) -> bool` | Whether animation sequence behavior flag `bit` (`0..64`) is set on this actor. |
| `fn BehaviorAppBase::first_non_zero_seq_flag_arg(&self, slot: u32) -> i32` | First non-zero argument stored in animation sequence flag slot `slot` (`0..4`), or 0 when none is set. |
| `fn BehaviorAppBase::seq_flags_0(&self) -> u32` | Lower 32 animation sequence behavior flag bits on this actor. |
| `fn BehaviorAppBase::seq_flags_1(&self) -> u32` | Upper 32 animation sequence behavior flag bits on this actor. |
| `fn BehaviorAppBase::talking_frames(&self) -> i32` | Elapsed talking dialogue frame counter on this actor. |
| `fn BehaviorAppBase::is_npc_flag(&self) -> bool` | Whether this actor reports its NPC behavior flag through its class implementation. |
| `fn BehaviorAppBase::do_drops(&mut self, _scene: &mut Scene<'_>) -> bool` | Triggers this actor's item drop table roll and returns whether drops were spawned. |
| `fn BehaviorAppBase::clear_move_request(&mut self)` | Clears any pending movement request and resets the requested move target on this actor. |
| `fn BehaviorAppBase::clear_turn_request(&mut self)` | Clears any pending turn request and resets the requested turn target on this actor. |
| `fn BehaviorAppBase::has_motion(&mut self, name: &CStr) -> bool` | Whether this actor's animation manager contains a motion clip named `name`. |

## `nierbindings::gameext::object::behavior_extension_info`

The map of a behavior's extensions.

Source: [behavior_extension_info.rs](../../../../nams/nierbindings/src/gameext/object/behavior_extension_info.rs)

| Item | What it does |
| --- | --- |
| `fn BehaviorExtensionInfo::get_ex_lockon_mut(&mut self) -> Option<&mut ExLockOn>` | The lock-on extension of this behavior, `None` when it carries none. |
| `const fn BehaviorExtension::has_owner(&self) -> bool` | Whether this extension points to a behavior's extension map, which attaching sets; the owner itself can still be missing, which `Self::owner` checks. |

## `nierbindings::gameext::object::behaviorext`

`Behavior`: an object that runs.

Source: [behaviorext.rs](../../../../nams/nierbindings/src/gameext/object/behaviorext.rs)

| Item | What it does |
| --- | --- |
| `fn Behavior::on_access(&mut self)` | Runs this behavior's access interaction handler. |
| `fn Behavior::on_hacking_clear(&mut self)` | Tells the behavior that a hack on it finished with a clear instead of a success. |
| `fn Behavior::on_hacking_failed(&mut self, is_target: u32)` | Tells the behavior that a hack failed; `is_target` is 1 on the hacked object and 0 on the hacker. |
| `fn Behavior::set_collision_enabled(&mut self, enabled: bool)` | Switches the behavior's loaded collision on or off, the same for every actor class; nothing happens while none is loaded. |
| `fn Behavior::load_collision(&mut self, register: bool) -> bool` | Loads the `col` file of the object's archive as the behavior's collision and returns true, false when the archive has none; when the model carries the collision flag, `register` true registers the collision and false only recomputes its bounds. |
| `fn Behavior::release_collision(&mut self)` | Marks the behavior's collision data for unloading and drops it, so `Self::has_collision` turns false; nothing happens while none is held. |
| `fn Behavior::has_collision(&self) -> bool` | Whether the behavior holds collision data. |
| `fn Behavior::set_submesh_collision(&mut self, name: impl CStrArg, enabled: bool) -> bool` | Enables or disables a named collision submesh on this behavior, returning `false` when no matching submesh or collision object exists. |
| `fn Behavior::is_suspended(&mut self) -> bool` | Whether the behavior's suspend flag is set; the hit sweep skips the body of a suspended behavior. |
| `fn Behavior::v_update(&mut self)` | Runs the update pass of the behavior's class once. |
| `fn Behavior::tick_anim_manager(&mut self)` | Advances the animation manager by one frame: the clips move on, the seq tracks run and the pose is applied. Nothing happens before the manager's clips are bound. |
| `fn Behavior::is_event_driven(&self) -> bool` | Whether the update loop has stopped running this behavior's own update. While set, each frame only refreshes the model: the animation manager is ticked once, if slot 0 holds a clip, and the model follows the pose. A cutscene puts its actors in this mode. |
| `fn Behavior::set_event_driven(&mut self, event_driven: bool)` | Switches the update mode `Self::is_event_driven` reports. |
| `fn Behavior::get_health(&self) -> i32` | The stored health in hit points for every actor class built on `BehaviorAppBase`; 0 for a plain `Behavior`. |
| `fn Behavior::is_alive(&self) -> bool` | For every actor class built on `BehaviorAppBase`, whether the behavior has an entity that is neither cleared nor waiting for assets and its health is above 0. |
| `fn Behavior::init_model_work(&mut self, model_data: &mut cModelData, instance_count: i32, unique_model_data: u32) -> bool` | Builds the mesh, bone and extended model work for `model_data` on this behavior. `instance_count` is 1 for a single model, or 1 + the number of layout instances. |
| `fn Behavior::set_animation_state(&mut self, new_anim_state: AnimationState, substate: u32, param_4: i32, variant: i32)` | Sets the `AnimationState` of the player to `new_anim_state` |
| `fn Behavior::from_layout_scene_id(scene_id: u32) -> Option<&'static mut Behavior>` | Resolves a `Behavior` from a layout scene id via `app_EntityLayout_get_by_scene_id` index. |
| `fn Behavior::tint_by_layout_scene_id(scene_id: u32, argb: u32)` | Tints the entity identified by `scene_id`. ARGB is 0xAARRGGBB. |
| `fn Behavior::pos_by_layout_scene_id(scene_id: u32) -> Option<[f32; 3]>` | World position of the entity identified by `scene_id`. |
| `fn Behavior::color_mesh_by_layout_scene_id(scene_id: u32, mesh_name: &str, argb: u32)` | Sets mesh color by name on the entity identified by `scene_id`. ARGB is 0xAARRGGBB. |
| `fn Behavior::set_visible(&mut self, visible: bool)` |  |
| `fn Behavior::get_state(&self) -> AnimationState` | Returns the `AnimationState` the `Behavior` has, e.g. `AnimationState::Jump` |
| `fn Behavior::get_animationstate(&self) -> AnimationState` | The behavior's animation state, the same value `Self::get_state` returns. |
| `fn Behavior::get_physics_manager(&self) -> Option<&PhysicsManager>` | The behavior's cloth physics manager, `None` while it has none. |
| `fn Behavior::get_physics_manager_mut(&mut self) -> Option<&mut PhysicsManager>` | The behavior's cloth physics manager for changes, `None` while it has none. |
| `fn Behavior::set_suspend(&mut self, suspend: bool)` |  |
| `fn Behavior::tick_physics(&mut self)` | Ticks the physics manager if active, using the behavior's time scale. |
| `fn Behavior::get_animation_manager_mut(&mut self) -> Option<&mut AnimationManager>` | The animation manager the behavior's entity holds, `None` without an entity or a manager. |
| `fn Behavior::signal_state(&mut self, state: &mut State) -> bool` | Sends a pre-built `State` signal to this behavior. |
| `fn Behavior::signal_by_crc(&mut self, crc: u32) -> bool` | Builds a transient `State` from `crc` and fires it at this behavior |
| `fn Behavior::signal(&mut self, name: impl Into<SignalName>) -> bool` | Fires the named event at this behavior, the one `event_trigger` in a script waits for |
| `fn Behavior::set_layout_user_slot_bit(&mut self, slot: i16, set: bool)` | Sets or clears layout user slot bit `slot`. |
| `fn Behavior::register_alias(&mut self, name: &str)` | Registers this behavior under `name`, replacing its previous alias. |
| `fn Behavior::get_hp_rate(&mut self) -> f32` | `get_hp_rate` vtable slot — current HP as a 0..1 fraction (overridden per behavior, e.g. `Em5000`). |
| `fn Behavior::play_hit_effect_and_sound(&mut self, socket: Option<&mut ParticleSocket>, hit: &mut cDmgHitWk, mut hit_pos: cVec4, mut normal: cVec4, surface_type: i32, flags: u32)` | Plays the hit particle on `socket` and the hit sound for `hit`. |
| `fn Behavior::emit_sound_at_pos(&mut self, name: &CStr, mut pos: cVec4, source: Option<&mut BehaviorAppBase>, bone_id: u32, flags: SoundEventFlags, param: u32) -> u32` | Emits sound event `name` at world position `pos`, returning the sound handle or 0. |
| `fn Behavior::emit_sound_global(&mut self, name: &CStr, flags: SoundEventFlags) -> u32` | Emits global sound event `name` with `flags`, returning the sound handle or 0. |
| `fn Behavior::get_max_health(&self) -> i32` | Maximum health in hit points reported by this behavior's class; 0 for a plain `Behavior`. |
| `fn Behavior::main_bone_id(&self) -> i32` | Main interaction bone identifier reported by this behavior's class. |
| `fn Behavior::push_access_event(&mut self, event_type: i32, arg2: i32, arg3: i32, range: f32)` | Evaluates player proximity and queues an access act event for this behavior. |
| `fn Behavior::build_access_box(&mut self, out_box: &mut PrimAtHexahedronHigh, mut offset: cVec4, height: f32, half_x: f32, half_z: f32)` | Builds this behavior's access interaction hexahedron into `out_box`. |
| `fn Behavior::access_icon_type(&mut self) -> i32` | Lock state or access icon type reported by this behavior's class. |
| `fn Behavior::access_animation_state(&mut self) -> AnimationState` | Player animation state associated with accessing this behavior. |
| `fn Behavior::set_camera_alpha(&mut self, alpha: f32) -> bool` | Sets this behavior's camera-proximity fade alpha, returning `false` when no model info is attached. |
| `fn Behavior::detach_sound_sources(&mut self)` | Detaches any active sound sources associated with this behavior. |
| `fn Behavior::has_layout_user_slot_bit(&self, slot: i16) -> bool` | Whether layout user slot bit `slot` (`0..256`) is set on this behavior. |
| `fn Behavior::scene_prop_index(&self) -> u32` | Scene prop index of this behavior's loaded collision data, or 0 when none is attached. |
| `fn Behavior::spawn_hit_effect_on_socket(&mut self, socket: Option<&mut ParticleSocket>, mut container: EffectContainerId, est_id: i32, mut pos: cVec3, mut dir: cVec3, flags: u32, roll: f32)` | Spawns hit effect `est_id` from `container` at `pos` oriented along `dir` with `roll` onto `socket`. |
| `fn Behavior::spawn_hit_effect_on_socket_by_id(&mut self, socket: Option<&mut ParticleSocket>, source_id: i32, est_id: i32, mut pos: cVec3, mut dir: cVec3, flags: u32, roll: f32)` | Spawns hit effect `est_id` from effect source `source_id` at `pos` oriented along `dir` with `roll` onto `socket`. |
| `fn Behavior::set_saved_scene_int_property(&mut self, _token: &impl CanPlay, path: &CStr, value: i32) -> bool` | Writes saved scene integer property `path` to `value` for this behavior, returning whether the node was updated. |
| `const fn ModelInfoExt::set_visibility(&mut self, visible: bool) -> bool` |  |
| `const fn cBone::get_pos(&self) -> cVec3` |  |
| `const fn cBone::world_matrix(&self) -> Matrix4x4f` | World-space 4x4 transform matrix assembled from this bone's world axes and position. |
| `const fn cBone::set_world_matrix(&mut self, mat: Matrix4x4f)` | Writes `mat`'s four rows into this bone's world axes and position. |
| `fn cModelBoneInfo::bone_index(&self, bone_id: u16) -> Option<usize>` | The index into the bones of the bone with part number `bone_id`, as the model's bone index translation table resolves it. |
| `fn cModelBoneInfo::translated_bone_index(&self, bone_id: u16) -> Option<usize>` | The index the model's bone index translation table holds for part number `bone_id`, not checked against the number of bones; `None` when the table has no entry for it. |
| `fn cModelBoneInfo::bone_ids(&self) -> Vec<(u16, usize)>` | Every part number the bone index translation table resolves, with the index of its bone, in ascending part number order. Reads the table entries `Self::bone_index` reads for these part numbers and no others. |
| `fn cModelBoneInfo::update_bone_world_positions(&mut self, root_bone: &mut cBoneExt, mat_col: &Matrix4x4f)` | Recomputes world-space bone transforms from `root_bone` and `mat_col`. |
| `fn ModelInfoExt::set_world_transform_uniform_scale(&mut self, mut pos: cVec4, scale: f32) -> bool` | Sets this model info's world transform position and uniform scale, returning `false` when no `ModelInfo` is attached. |
| `fn ModelInfoExt::set_tint_color(&mut self, r: f32, g: f32, b: f32, a: f32) -> bool` | Sets this model info's RGBA tint color and enables tinting, returning `false` when no `ModelInfo` is attached. |
| `fn ModelInfoExt::mark_dirty(&mut self) -> bool` | Marks the attached `ModelInfo` dirty for transform/render refresh, returning `false` when detached. |
| `fn ModelInfoExt::set_active_bone_index(&mut self, bone_number: i32) -> bool` | Sets the active bone index on the attached `ModelInfo`, returning `false` when detached or out of range. |
| `fn ModelInfoExt::get_bone(&self, bone_id: u16) -> Option<&cBoneExt>` | The bone with part number `bone_id`, `None` when the model's bone table does not resolve that part number. |
| `fn ModelInfoExt::get_bone_mut(&mut self, bone_id: u16) -> Option<&mut cBoneExt>` | The bone with part number `bone_id` for changes, `None` when the model's bone table does not resolve that part number. |
| `fn Behavior::state_equals(&self, state: AnimationState) -> bool` | Whether the behavior's animation state is `state`. |
| `fn StateMachineNodeArray::has_state(&self, state_id: i32) -> bool` | Whether this state machine node array currently contains an active node with `state_id`. |
| `fn StateMachineNodeArray::exit_and_tick_all_nodes(&mut self, ctx: &mut StateMachineContext) -> bool` | Runs exit transitions and ticks all active nodes using `ctx`, returning `false` when the holder or node array is null. |

## `nierbindings::gameext::object::bulletext`

`BehaviorBullet`: a projectile.

Source: [bulletext.rs](../../../../nams/nierbindings/src/gameext/object/bulletext.rs)

| Item | What it does |
| --- | --- |
| `fn BehaviorBullet::vt_post_init_recalc(&mut self)` | The post-init recalculation, called after bullet fields are written directly. |
| `fn BehaviorBullet::set_homing_target(&mut self, target: &mut Entity, homing_time: f32, turn_rate: f32, max_turn_angle: f32, homing_delay: f32)` | Homes on `target` for `homing_time` ticks after `homing_delay` ticks (ticks at time scale 1.0, clamped at zero), turning `turn_rate` of the remaining angle but at most `max_turn_angle` radians per flight step; does nothing when `target` has no behavior or no lock-on extension. |
| `fn BehaviorBullet::set_homing_position(&mut self, position: &cVec3, homing_time: f32, turn_rate: f32, max_turn_angle: f32, homing_delay: f32)` | Homes on the world point `position` for `homing_time` ticks after `homing_delay` ticks (ticks at time scale 1.0, clamped at zero), turning `turn_rate` of the remaining angle but at most `max_turn_angle` radians per flight step; clears the target handle, and a `homing_time` of zero only stores the point. |
| `fn BehaviorBullet::set_homing_target_via_position(&mut self, target: &mut Entity, position: &cVec3, position_time: f32, homing_time: f32, turn_rate: f32, max_turn_angle: f32, homing_delay: f32)` | Homes for `homing_time` ticks after `homing_delay` ticks, aiming at `position` while `position_time` ticks run down and at `target` after that (ticks at time scale 1.0, clamped at zero), turning `turn_rate` of the remaining angle but at most `max_turn_angle` radians per flight step; does nothing, the point included, when `target` has no behavior or no lock-on extension. |
| `fn BehaviorBullet::target_position(&self) -> cVec3` | World position the bullet homes on while it tracks no lock-on target; for `TARGETED_MORTAR_SHOT`, `LOBBED_BOMB` and `LOCKON_STRIKE_SHOT` bullets also the point it flies to. |
| `fn BehaviorBullet::set_target_position(&mut self, position: cVec3)` | Sets the world position the bullet homes on while it tracks no lock-on target; for `TARGETED_MORTAR_SHOT`, `LOBBED_BOMB` and `LOCKON_STRIKE_SHOT` bullets also the point it flies to. |
| `fn BehaviorBullet::bullet_type(&self) -> BulletType` | Projectile behavior variant driving this bullet's update dispatch. |
| `fn BehaviorBullet::initial_position(&self) -> cVec3` | World position recorded when this bullet began its trajectory or current phase. |
| `fn BehaviorBullet::homing_time(&self) -> f32` | Remaining homing time in ticks at time scale 1.0; the bullet steers only while it is above zero. |
| `fn BehaviorBullet::set_homing_time(&mut self, ticks: f32)` | Sets the remaining homing time in ticks at time scale 1.0, clamped at zero; the homing cutoff time is left unchanged. |
| `fn BehaviorBullet::homing_position_time(&self) -> f32` | Remaining ticks at time scale 1.0 the bullet aims at its target position instead of its target; non-zero only after `set_homing_target_via_position`. |
| `fn BehaviorBullet::homing_cutoff_time(&self) -> f32` | Homing ends once the remaining homing time is below this value, in ticks at time scale 1.0; only checked while the bullet is inside the homing stop distance. |
| `fn BehaviorBullet::homing_delay(&self) -> f32` | Remaining ticks at time scale 1.0 before the bullet starts to steer; the homing time does not count down while it runs. |
| `fn BehaviorBullet::set_homing_delay(&mut self, ticks: f32)` | Sets the ticks at time scale 1.0 before the bullet starts to steer, clamped at zero; the homing time does not count down while it runs. |
| `fn BehaviorBullet::homing_turn_rate(&self) -> f32` | Fraction (0 to 1) of the angle to the aim point the bullet turns per flight step, not scaled by the time scale; `HACKING_HOMING_SHOT` bullets raise it every update up to 1.0. |
| `fn BehaviorBullet::set_homing_turn_rate(&mut self, rate: f32)` | Sets the fraction (0 to 1) of the angle to the aim point the bullet turns per flight step, not scaled by the time scale; `HACKING_HOMING_SHOT` bullets raise it every update up to 1.0. |
| `fn BehaviorBullet::homing_max_turn_angle(&self) -> f32` | Largest turn in radians the bullet makes per flight step while homing; `BulletType::TYPE_0x2b` bullets raise it every update up to pi. |
| `fn BehaviorBullet::set_homing_max_turn_angle(&mut self, radians: f32)` | Sets the largest turn in radians the bullet makes per flight step while homing; `BulletType::TYPE_0x2b` bullets raise it every update up to pi. |
| `fn BehaviorBullet::homing_stop_distance(&self) -> f32` | Distance in world units to the aim point below which the bullet stops steering; inside it homing ends as soon as the homing time drops below the homing cutoff time. |
| `fn BehaviorBullet::set_homing_stop_distance(&mut self, distance: f32)` | Sets the distance in world units to the aim point below which the bullet stops steering; inside it homing ends as soon as the homing time drops below the homing cutoff time. |
| `fn BehaviorBullet::speed_scale(&self) -> f32` | Multiplier on the bullet's per-tick movement, 1.0 at normal speed; `BulletType::TYPE_0x2b` bullets move without reading it. |
| `fn BehaviorBullet::set_speed_scale(&mut self, scale: f32)` | Sets the multiplier on the bullet's per-tick movement; `BulletType::TYPE_0x2b` bullets move without reading it. |
| `fn BehaviorBullet::shooter_handle(&self) -> EntityHandle` | Handle of the entity that fired this bullet. |
| `fn BehaviorBullet::homing_target_handle(&self) -> EntityHandle` | Handle of the homing target entity tracked by this bullet. |
| `fn BehaviorBullet::homing_target_behavior(&self) -> Option<&Behavior>` | Live behavior of the homing target tracked by this bullet, or `None` when unset or gone. |
| `fn BehaviorBullet::first_hit_entity(&self) -> EntityHandle` | Handle of the first entity struck by this bullet. |
| `fn BehaviorBullet::parent_bullet_handle(&self) -> EntityHandle` | Handle of the parent bullet that spawned this child projectile. |
| `fn BehaviorBullet::damage(&self) -> i32` | Base damage in hit points dealt by this bullet. |
| `fn BehaviorBullet::set_damage(&mut self, damage: i32)` | Sets the base damage in hit points dealt by this bullet. |
| `fn BehaviorBullet::damage_scale(&self) -> f32` | Damage scale multiplier of this bullet. |
| `fn BehaviorBullet::set_damage_scale(&mut self, scale: f32)` | Sets the damage scale multiplier of this bullet. |
| `fn BehaviorBullet::stun_damage(&self) -> i32` | Stun gauge damage dealt by this bullet. |
| `fn BehaviorBullet::set_stun_damage(&mut self, stun: i32)` | Sets the stun gauge damage dealt by this bullet. |
| `fn BehaviorBullet::hit_radius(&self) -> f32` | Collision hit radius of this bullet in world units. |
| `fn BehaviorBullet::set_hit_radius(&mut self, radius: f32)` | Sets the collision hit radius in world units, clamped at zero. |
| `fn BehaviorBullet::explosion_radius(&self) -> f32` | Explosion blast radius of this bullet in world units. |
| `fn BehaviorBullet::set_explosion_radius(&mut self, radius: f32)` | Sets the explosion blast radius in world units, clamped at zero. |
| `fn BehaviorBullet::knockback_param(&self) -> f32` | Knockback impulse parameter carried by this bullet. |
| `fn BehaviorBullet::world_velocity(&self) -> cVec3` | World-space velocity vector of this bullet. |
| `fn BehaviorBullet::set_world_velocity(&mut self, velocity: cVec3)` | Sets the world-space velocity vector of this bullet. |
| `fn BehaviorBullet::elapsed_time(&self) -> f32` | Elapsed flight time of this bullet in seconds. |
| `fn BehaviorBullet::despawn_delay_timer(&self) -> f32` | Remaining despawn delay timer in seconds. |
| `fn BehaviorBullet::set_despawn_delay_timer(&mut self, seconds: f32)` | Sets the despawn delay timer in seconds, clamped at zero. |
| `fn BehaviorBullet::is_hitbox_active(&self) -> bool` | Whether this bullet's attack hitbox is active. |
| `fn BehaviorBullet::is_hitbox_disabled(&self) -> bool` | Whether this bullet's attack hitbox is explicitly disabled. |
| `fn BehaviorBullet::set_hitbox_disabled(&mut self, disabled: bool)` | Disables or re-enables this bullet's attack hitbox. |
| `fn BehaviorBullet::bullet_hp(&self) -> i32` | Health points of a destructible bullet or energy orb. |
| `fn BehaviorBullet::set_bullet_hp(&mut self, hp: i32)` | Sets the health points of a destructible bullet or energy orb. |
| `fn BehaviorBullet::pierces_on_hit(&self) -> bool` | Whether this bullet pierces targets instead of stopping on contact. |
| `fn BehaviorBullet::set_pierce_on_hit(&mut self, pierce: bool)` | Enables or disables piercing through targets on contact. |
| `fn BehaviorBullet::ricochet_count(&self) -> i32` | Remaining ricochet bounce count. |
| `fn BehaviorBullet::set_ricochet_count(&mut self, count: i32)` | Sets the remaining ricochet bounce count, clamped at zero. |
| `fn BehaviorBullet::suppresses_impact_sound(&self) -> bool` | Whether impact sound effects are suppressed for this bullet. |
| `fn BehaviorBullet::set_suppress_impact_sound(&mut self, suppress: bool)` | Enables or disables suppressing impact sound effects. |
| `fn BehaviorBullet::has_collision_hit(&self) -> bool` | Whether this bullet recorded a terrain or world collision hit. |
| `fn BehaviorBullet::speed_damp_enabled(&self) -> bool` | Whether speed damping is active on this bullet. |
| `fn BehaviorBullet::set_speed_damp(&mut self, enabled: bool, rate: f32, factor: f32)` | Configures speed damping with `enabled`, `rate`, and target `factor`. |
| `fn BehaviorBullet::offscreen_cull_enabled(&self) -> bool` | Whether offscreen culling is enabled for this bullet. |
| `fn BehaviorBullet::set_offscreen_cull_enabled(&mut self, enabled: bool)` | Enables or disables offscreen culling for this bullet. |
| `fn BehaviorBullet::setup(&mut self, _scene: &mut Scene<'_>, shooter: &mut Entity, mut container: EffectContainerId, effect_id: i32, lifetime: f32, use_player_displacement: bool)` | Initializes shooter ownership, lifetime, and particle effect for this bullet, ignoring non-finite lifetimes. |
| `fn BehaviorBullet::set_scale_with_root_motion(&mut self, mut scale: cVec3)` | Sets the bullet's model scale and synchronizes its animation manager root-motion scale to `scale.x`. |
| `fn BehaviorBullet::attach_anchor0_to_bone(&mut self, entity: &mut Entity, bone_id: i32, mut offset: cVec3)` | Anchors this bullet's primary beam endpoint to `bone_id` on `entity` with local `offset`, ignoring non-finite offsets. |
| `fn BehaviorBullet::attach_anchor1_to_bone(&mut self, entity: &mut Entity, bone_id: i32, mut offset: cVec3)` | Anchors this bullet's secondary beam endpoint to `bone_id` on `entity` with local `offset`, ignoring non-finite offsets. |
| `fn BehaviorBullet::set_anchor1_world_pos(&mut self, mut world_pos: cVec3)` | Detaches the secondary beam endpoint from any entity and sets its world position, ignoring non-finite positions. |
| `fn BehaviorBullet::set_effect_by_container(&mut self, _scene: &mut Scene<'_>, mut container: EffectContainerId, effect_id: i32)` | Replaces this bullet's active trail effect with `effect_id` from `container`, fading out the previous effect. |
| `fn BehaviorBullet::set_hit_effect(&mut self, effect_obj: eObj, effect_id: u32)` | Sets the object bank and effect id played when this bullet hits a target. |
| `fn BehaviorBullet::set_explode_effect(&mut self, effect_obj: eObj, effect_id: i32)` | Sets the object bank and effect id played when this bullet explodes. |
| `fn BehaviorBullet::set_impact_sound(&mut self, sound_name: &str) -> bool` | Sets the impact sound event name on this bullet; false when `sound_name` exceeds 63 bytes or contains NUL. |

## `nierbindings::gameext::object::chactercontroller_ext`

`CharacterController`: the input a character acts on.

Source: [chactercontroller_ext.rs](../../../../nams/nierbindings/src/gameext/object/chactercontroller_ext.rs)

| Item | What it does |
| --- | --- |
| `fn MappedControllerInputs::pressed(&self, input: InputIndex) -> bool` | Whether `input` was pressed this frame. |
| `fn MappedControllerInputs::held(&self, input: InputIndex) -> bool` | Whether `input` is held. |
| `fn GamepadHandler::owner(&self) -> Option<&BehaviorAppBase>` | The character this gamepad handler belongs to. |
| `fn MouseHandler::owner(&self) -> Option<&BehaviorAppBase>` | The character this mouse handler belongs to. |
| `fn KeyboardHandler::key_state(&self) -> &KeyboardMousePhysical` | The keyboard state this handler reads. |
| `fn CharacterController::new() -> Self` | Makes a new character controller calling its ctor (`CharacterController_ctor`) |
| `fn CharacterController::character(&self) -> Option<&BehaviorAppBase>` | The character this input belongs to. |
| `fn CharacterController::set_controlled_player(&mut self, pl0000: &mut Pl0000)` | Sets the controller player of the `CharacterController` |
| `fn CharacterController::is_shooting(&self) -> bool` | Whether the play pressed the inputs to be shooting |
| `fn CharacterController::pod_program_held(&self) -> bool` | Whether the pod-program button is held while the player may act. While the flag that blocks pod programs is set, a held button asks for the "input disabled" popup instead and counts as not held. |
| `fn CharacterController::camera_reset_pressed(&self) -> bool` | Whether the camera reset is pressed: the third mouse button, the reset-camera key or the gamepad's reset-camera button, each only while that input device is enabled. |
| `fn CharacterController::camera_turned_by_mouse(&self) -> bool` | Whether the mouse turns the camera this frame: the mouse is enabled and has moved the camera. `Self::camera_turn_input` is the mouse movement then. |
| `fn CharacterController::camera_turn_input(&self) -> CamMovementDelta` | How far this frame's input asks the camera to turn: the mouse movement while the mouse moves the camera, else the camera keys while they do, else the right stick. Zero when no input device is enabled. |
| `fn CharacterController::gamepad_enabled(&self) -> bool` | Whether this character takes gamepad input. |
| `fn CharacterController::mouse_enabled(&self) -> bool` | Whether mouse input is on; pre-update copies keyboard-and-mouse use into it when player-controlled. |
| `fn CharacterController::keyboard_enabled(&self) -> bool` | Whether keyboard input is on; pre-update copies keyboard-and-mouse use into it when player-controlled. |
| `fn CharacterController::attack_buttons_swapped(&self) -> bool` | Whether a status abnormality swaps light/interact and heavy/jump; player pre-update rewrites it. |
| `fn CharacterController::move_direction_reversed(&self) -> bool` | Whether a status abnormality reverses the movement direction; player pre-update rewrites it. |
| `fn CharacterController::gamepad_camera_basis(&self) -> Option<Matrix4x4f>` | 4x4 basis turning stick input into a world direction; `None` while gamepad input is off (unwritten). |
| `fn CharacterController::interact_held(&self) -> bool` | Whether interact is held, with swapped buttons honoured; the raw bit is 0, 1 or 8, tested non-zero. |
| `fn CharacterController::lock_on_switch_pressed(&self) -> bool` | Whether a lock-on target switch either way was pressed this frame, on keyboard or gamepad. |
| `fn CharacterController::self_destruct_held_seconds(&self) -> f32` | Seconds of scaled time self-destruct is held: the keyboard's while above 0, else the gamepad's. |
| `fn CharacterController::interact_buffered(&self) -> bool` | Whether the interact action is currently buffered. |
| `fn CharacterController::light_attack_buffered(&self) -> bool` | Whether the light-attack action is currently buffered. |
| `fn CharacterController::heavy_attack_buffered(&self) -> bool` | Whether the heavy-attack action is currently buffered. |
| `fn CharacterController::jump_buffered(&self) -> bool` | Whether the jump action is currently buffered. |
| `fn CharacterController::pod_program_buffered(&self) -> bool` | Whether the pod-program action is currently buffered. |
| `fn CharacterController::camera_reset_held(&self) -> bool` | Whether the camera-reset button is held on any enabled input device. |
| `fn CharacterController::lock_on_held(&self) -> bool` | Whether the lock-on button is held on any enabled input device. |
| `fn CharacterController::self_destruct_held(&self) -> bool` | Whether the self-destruct button combination is currently held. |
| `fn CharacterController::lock_on_switch_left_pressed(&self) -> bool` | Whether lock-on target switch left was pressed this frame. |
| `fn CharacterController::lock_on_switch_right_pressed(&self) -> bool` | Whether lock-on target switch right was pressed this frame. |
| `fn CharacterController::set_press_buffer_frames(&mut self, frames: i32)` | Sets the press buffer window in frames (at least 0) until the next input update resets it to 20. |
| `fn CharacterController::dash_buffered(&mut self) -> bool` | Whether a dash press is buffered and permitted; clears the dash buffer and requests the disabled-input popup when blocked. |
| `fn CharacterController::shoot_buffered(&mut self) -> bool` | Whether a pod-fire press is buffered and permitted; clears the fire buffer and requests the disabled-input popup when blocked. |
| `fn CharacterController::lock_on_buffered(&mut self) -> bool` | Whether a lock-on press is buffered and permitted; clears the lock-on buffer and requests the disabled-input popup when blocked. |
| `fn CharacterController::switch_weapon_set_pressed(&mut self) -> bool` | Whether weapon-set switch was pressed this frame while permitted and camera reset is not held. |
| `fn CharacterController::use_item_pressed(&mut self) -> bool` | Whether quick-item use was pressed this frame while permitted and camera reset is not held. |
| `fn CharacterController::light_attack_pressed(&mut self) -> bool` | Whether light attack was pressed this frame while permitted, honouring swapped attack buttons. |
| `fn CharacterController::heavy_attack_pressed(&mut self) -> bool` | Whether heavy attack was pressed this frame while permitted, honouring swapped attack buttons. |
| `fn CharacterController::light_attack_held(&mut self) -> bool` | Whether light attack is held this frame while permitted, honouring swapped attack buttons. |
| `fn CharacterController::heavy_attack_held(&mut self) -> bool` | Whether heavy attack is held this frame while permitted, honouring swapped attack buttons. |
| `fn CharacterController::clear_input_buffers(&mut self)` | Clears all buffered action counters across mouse, keyboard, gamepad, and combined input buffers. |
| `fn CharacterController::press_action(&mut self, action: CCFlags, buffer: Option<InputBuffer>)` | Marks `action` as pressed this frame and held, and arms its input buffer with the press window. |
| `fn CharacterController::press_raw_bit(&mut self, bit: u32)` | Marks a raw bit as pressed only, for bits that are never held (weapon switch, pod cycle). |
| `fn CharacterController::hold_action(&mut self, action: CCFlags)` | Marks `action` as held for this frame. |
| `fn CharacterController::clear_action(&mut self, action: CCFlags, buffer: Option<InputBuffer>)` | Clears `action` from held, pressed and its input buffer. |
| `fn CharacterController::buffered_frames(&self, buffer: InputBuffer) -> i32` | Remaining frames in the input buffer for `buffer`. |
| `fn CharacterController::clamp_buffer(&mut self, buffer: InputBuffer, max_frames: i32)` | Clamps the remaining input buffer for `buffer` to at most `max_frames`. |
| `fn CharacterController::held_actions(&self) -> CCFlags` | Bitmask of actions held this frame. |
| `fn CharacterController::pressed_actions(&self) -> CCFlags` | Bitmask of actions newly pressed this frame. |
| `fn CharacterController::is_action_held(&self, action: CCFlags) -> bool` | Whether every bit in `action` is held this frame. |
| `fn CharacterController::is_action_pressed(&self, action: CCFlags) -> bool` | Whether every bit in `action` was pressed this frame. |
| `fn CharacterController::move_magnitude(&self) -> f32` | Analog movement input magnitude from 0 to 1, returning zero while movement input is suppressed. |
| `fn CharacterController::move_magnitude_sq(&self) -> f32` | Squared analog movement input magnitude, returning zero while movement input is suppressed. |
| `fn CharacterController::move_yaw(&self) -> f32` | World-space movement yaw angle in radians, flipped by pi when movement direction is reversed. |
| `fn CharacterController::move_angle(&self) -> f32` | Active input device movement angle in radians, flipped by pi when movement direction is reversed. |
| `fn CharacterController::turn_magnitude(&self) -> f32` | Camera turn input magnitude from the active input device. |
| `fn CharacterController::turn_magnitude_sq(&self) -> f32` | Squared camera turn input magnitude from the active input device. |
| `fn CharacterController::turn_angle(&self) -> f32` | Camera turn input angle in radians from the active input device. |
| `fn CharacterController::turn_yaw(&self) -> f32` | Camera turn yaw angle in radians from the active input device. |
| `fn CharacterController::is_lock_on_device_buffered(&self) -> bool` | Whether a lock-on press is currently buffered on an enabled keyboard or gamepad device. |
| `fn CharacterController::clear_lock_on_device_press(&mut self)` | Clears the pending lock-on press state on enabled keyboard and gamepad devices. |
| `fn CharacterController::camera_yaw(&self) -> f32` | Camera yaw angle in radians sampled for movement direction. |
| `enum InputBuffer` | A slot in `BasicInputs`, the per-action input buffer. |

## `nierbindings::gameext::object::cmodelext`

`cModel`: a model standing in the world.

Source: [cmodelext.rs](../../../../nams/nierbindings/src/gameext/object/cmodelext.rs)

| Item | What it does |
| --- | --- |
| `fn get_grid_nr(x: i32, z: i32, lowres: bool) -> u32` |  |
| `fn cModel::update_physics(&mut self)` | `cModel::UpdatePhysics` vtable slot — recomputes the physics/transform state. |
| `const fn cModel::get_pos(&self) -> Hw::cVec3` | Gets the position of the `cModel` |
| `fn cModel::main_bone(&mut self) -> &mut cBoneExt` | The model's main bone; models without one hand back their own transform in its place. |
| `const fn cModel::get_rot(&self) -> f32` | Gets the rotation on the Y plane of the `cModel` |
| `const fn cModel::get_rot_full(&self) -> cVec3` | Gets the rotation on the Y plane of the `cModel` |
| `const fn cModel::get_scale(&self) -> Hw::cVec3` | The model's scale per axis. |
| `const fn cModel::set_pos(&mut self, pos: Hw::cVec3)` | Sets the world position of the `cModel`; call `Self::update_physics` afterwards when writing after `vPostUpdate` so bones and collision refresh in the same frame. |
| `const fn cModel::set_rot(&mut self, rot: f32)` | Sets the rotation on the Y plane of the `cModel` |
| `const fn cModel::set_rot_full(&mut self, rot: Hw::cVec3)` | Sets the rotation of the `cModel` |
| `const fn cModel::set_scale(&mut self, scale: Hw::cVec3)` | Sets the scale of the `cModel` |
| `fn cModel::face(&mut self, direction: cVec3)` | Turns the model to look along `direction` in the ground plane. |
| `fn cModel::local_to_world(&self, offset: cVec3) -> cVec3` | `offset` (x right, y up, z forward) placed in the world at this model's position and yaw. |
| `fn cModel::in_forward_cone(&self, pos: cVec3, angle_deg: f32, range: f32, near_radius: f32) -> bool` | Whether `pos` lies in the cone ahead of the model: at most `range` along the facing (0 = unlimited) and no further sideways than `angle_deg` opens plus `near_radius`. |
| `const fn cMesh2::get_color(&self) -> cVec4` |  |
| `const fn cMesh2::set_color(&mut self, color: cVec4)` |  |
| `fn cMesh2::is_visible(&self) -> bool` | Whether this mesh is marked visible. |
| `fn cMesh2::set_visible(&mut self, visible: bool)` | Shows or hides this mesh. |
| `const fn ModelInfo::get_tint(&self) -> cVec4` |  |
| `fn ModelInfo::set_tint(&mut self, tint: cVec4)` |  |
| `fn cModel::set_tint(&mut self, tint: cVec4) -> bool` |  |
| `fn cModel::get_tint(&self) -> Option<cVec4>` |  |
| `fn cModel::alpha(&self) -> Option<f32>` | Current tint alpha of this model, or `None` when no `ModelInfo` is attached. |
| `fn cModel::set_alpha(&mut self, alpha: f32) -> bool` | Sets this model's tint alpha without modifying RGB tint channels, returning `false` when no `ModelInfo` is attached. |
| `fn cModel::angle_to(&self, mut target_pos: cVec3) -> f32` | Signed yaw angle in radians from this model's facing toward `target_pos`. |
| `fn cModel::is_point_in_front_hemisphere(&self, mut point: cVec3) -> bool` | Whether `point` lies strictly in front of this model's horizontal facing hemisphere. |
| `fn cModel::is_buddy_in_front_hemisphere(&self, _scene: &Scene<'_>) -> bool` | Whether the played character's active buddy (or Pascal fallback) lies in this model's front hemisphere. |
| `fn cModel::is_facing_high_ledge(&self, _token: &impl CanPlay) -> bool` | Whether a probe 1 m forward and 2 m up finds a drop greater than 10 m ahead of this model. |
| `fn cModel::store_position_layout_state(&mut self, _scene: &mut Scene<'_>)` | Saves this model's current XYZ position into its layout state properties (`trans_X`/`Y`/`Z`). |
| `fn cModel::offset_position(&mut self, offset: cVec3)` | Adds `offset` to this model's world position. |
| `fn cMesh2Info::meshes(&self) -> &[cMesh2]` | The model's meshes, empty while it has none. |
| `fn cMesh2Info::meshes_mut(&mut self) -> &mut [cMesh2]` | The model's meshes for changes, empty while it has none. |
| `fn cMesh2Info::set_all_visible(&mut self, visible: bool)` | Shows or hides every mesh of the model. |
| `fn cMesh2Info::set_mesh_visible(&mut self, name: &str, visible: bool)` | Shows or hides the first mesh named exactly `name`; nothing happens without model data or when no mesh has that name. |
| `fn cMesh2Info::set_meshes_matching_visible(&mut self, substr: &str, visible: bool)` | Shows or hides every mesh whose name contains `substr` as a substring. |
| `fn cMesh2Info::hide_meshes(&mut self, names: &[&str])` | Hides the first mesh of each name in `names`, skipping names the model lacks. |
| `fn cMesh2Info::show_meshes(&mut self, names: &[&str])` | Shows the first mesh of each name in `names`, skipping names the model lacks. |
| `fn cMesh2Info::set_mesh_color(&mut self, name: &str, color: cVec4) -> bool` |  |
| `fn cMesh2Info::is_frustum_culling_enabled(&self) -> bool` | Whether frustum culling is enabled on this mesh info. |
| `fn cMesh2Info::set_frustum_culling(&mut self, enabled: bool)` | Enables or disables frustum culling on this mesh info. |
| `fn cMesh2Info::set_mesh_visible_at(&mut self, index: usize, visible: bool) -> bool` | Shows or hides the mesh at `index`, returning `false` when `index` is out of range. |
| `fn cMesh2Info::hide_meshes_at(&mut self, indices: &[usize])` | Hides the mesh at each index in `indices`, skipping out-of-range indices. |
| `fn cMesh2Info::show_meshes_at(&mut self, indices: &[usize])` | Shows the mesh at each index in `indices`, skipping out-of-range indices. |
| `fn cMesh2Info::copy_mesh_visibility_from(&mut self, src: &cMesh2Info)` | Copies per-mesh visibility flags pairwise from `src` into this mesh info. |
| `fn cMesh2Info::set_all_materials_cast_shadow(&mut self, enable: bool)` | Enables or disables shadow casting across all material draw records of this mesh info. |
| `fn cModelData::get_mesh_index_by_name(&self, name: &str) -> i32` | Index of the first mesh named exactly `name`, case included; -1 when no mesh has that name. |
| `fn cModelData::enlighten_systems(&self) -> &[cModelEnlightenSystemRef]` | The Enlighten systems this WMB references, by GUID. |
| `fn GuidWords::to_guid(&self) -> Geo_GeoGuid` | WMB stores the GUID as four words; the Enlighten meta compares `(w0<<32\|w1, w2<<32\|w3)`. |
| `fn ModelInfoRef::set_alpha(&mut self, alpha: f32) -> bool` | Sets the tint alpha on this model info. |

## `nierbindings::gameext::object::cobjext`

`cObj`: what every object in the world is before it is anything specific.

Source: [cobjext.rs](../../../../nams/nierbindings/src/gameext/object/cobjext.rs)

| Item | What it does |
| --- | --- |
| `trait IscObjChild` |  |
| `const fn derives_from(class: Option<(u32, u32)>, base: Option<(u32, u32)>) -> bool` | Whether `class` lies in `base`'s part of the class tree. Without a place for either, nothing is known, and the answer is `true`. |
| `fn cObj::lerp_turn_towards(&mut self, target_angle_rad: f32, rate: f32, max_step: f32)` | Turns the yaw toward `target_angle_rad` by `rate` times the time scale of the remaining angle (at most all of it), but at most `max_step` times the time scale radians; with a full step and `max_step` of π or more it sets the yaw outright. |
| `fn cObj::apply_object_params(&mut self, object_param_bxm: *mut ())` | Applies a parsed `ObjectParam.bxm` blob to this object. |
| `fn cObj::set_anim_blend_point(&mut self, slot: u32, blend_x: f32, blend_y: f32, blend_z: f32)` | Sets the 3D animation blend-space coordinates on blend slot `slot`, ignoring non-finite values. |
| `const fn cObj::is_model_visible(&self) -> bool` | Whether the model may be shown, decided from the object's state flags alone. |
| `fn cObj::apply_model_visibility(&mut self, visible: bool)` | Pushes a visibility decision down to the mesh work and the model info. |
| `fn cObj::set_hidden(&mut self, hidden: bool)` | Sets or clears `IS_HIDDEN` and pushes the resulting visibility to the model. |
| `fn cObj::clear_layout_user_slot_bits(&mut self)` | Clears all 256 layout user slot bits. |
| `fn cObj::entity_or_default(&mut self) -> &mut Entity` | Entity record attached to this object, or the global fallback entry when detached. |
| `fn cObj::meta_param_values(&mut self) -> Option<&mut MetaParamValues>` | Meta parameter table for this object's scene state identifier, if assigned. |
| `fn cObj::get_time_scale(&self) -> f32` | gets local time scale or the global one as fallback |
| `fn cObj::set_time_scale(&mut self, scale: f32)` | Sets the object's own time scale, the factor a hit stop sets too: 1 is normal speed and 0 holds the object and every effect that runs on it. The time scale manager multiplies it with the object's base scale and its category every frame. An object without an entity info has no scale of its own and is left alone. |
| `fn cObj::get_scaled_frametime(&self) -> f32` | returns `get_time_scale` * 0.016666668 |
| `fn cObj::emit_core_effect(&mut self, effect_id: i64)` | Plays core effect `effect_id` (an EstId of `core.eff`) on this object. |
| `fn cObj::emit_particle(&mut self, effect_id: i32, info: &mut ParticleTargetInfo)` | Emits `effect_id` from this object's own effect bank using `info`, defaulting target 0 to this object when unset. |
| `fn cObj::replace_socket_particle(&mut self, socket: &mut ParticleSocket, effect_id: i32)` | Fades out existing effects on `socket` and emits `effect_id` from this object's effect bank onto `socket`. |
| `fn cObj::emit_particle_at(&mut self, effect_no: i32, mut offset: cVec3, info: &mut ParticleTargetInfo)` | Emits `effect_no` from this object's effect bank at world `offset` using `info`. |
| `fn cObj::emit_particle_at_pos(&mut self, effect_no: i32, mut offset: cVec3)` | Emits `effect_no` from this object's effect bank at world `offset` with default target info. |
| `fn cObj::emit_effect_simple(&mut self, effect_no: i32)` | Emits `effect_no` from this object's effect bank at its transform with default settings. |
| `fn cObj::replace_socket_particle_with_tag(&mut self, socket: &mut ParticleSocket, tag: i32)` | Fades out existing effects on `socket` and emits effect `tag` tagged with `tag` onto `socket`. |
| `fn cObj::has_effect_sst(&self, sst_id: i32) -> bool` | Whether this object's effect bank contains an effect entry matching `sst_id`. |
| `fn cObj::effect_owner_obj_id(&self) -> eObj` | Object identifier whose effect archive owns particles emitted for this object. |
| `fn cObj::is_heavy_or_boss_enemy(&self) -> bool` | Whether this object belongs to the heavy or boss enemy object set. |
| `fn cObj::room_id(&self, _scene: &Scene<'_>) -> i32` | Room identifier resolved from this object's map grid cell. |
| `fn cObj::read_saved_scene_float_property(&self, _token: &impl CanPlay, prop_name: &str) -> Option<f32>` | Reads a saved scene float property named `prop_name` for this object, or `None` when absent. |
| `fn cObj::read_saved_scene_int_property(&self, _token: &impl CanPlay, path: &CStr) -> Option<i32>` | Reads a saved scene integer property named `path` for this object, or `None` when absent. |
| `fn cObj::has_saved_scene_id(&self, _token: &impl CanPlay) -> bool` | Whether this object's layout scene id is recorded in the saved layout scene id list. |
| `fn cObj::mark_scene_id_as_saved(&mut self, _token: &impl CanPlay) -> bool` | Marks this object's layout scene id as saved in the persistent scene id list. |
| `fn cObj::record_layout_save_bit(&mut self, _token: &impl CanPlay) -> bool` | Records this object's layout save bit in the persistent layout scene id set. |
| `fn cObj::set_saved_layout_user_slot_bit(&mut self, _token: &impl CanPlay, slot: u32, value: bool) -> bool` | Sets or clears persistent layout user slot bit `slot` (`0..4`) on this object's layout entry. |
| `fn cObj::query_saved_layout_user_slot_bit(&self, _token: &impl CanPlay, slot: i32) -> bool` | Whether persistent layout user slot bit `slot` (`0..4`) is set on this object's layout entry. |
| `fn cObj::emit_sound_simple(&self, name: impl AsCStrSafe) -> u32` | Emits a sound on this player. `name` must be a null-terminated byte string (e.g. `b"pl0100_avoidance\0"`). returns the sound handle or 0 |
| `fn cObj::emit_sound(&self, name: impl AsCStrSafe, bab: &cObj, bone_idx: i32, sound_flags: u32, material_flags: u32) -> u32` | Emits a sound on this player. `name` must be a null-terminated byte string (e.g. `b"pl0100_avoidance\0"`). returns the sound handle or 0 |
| `fn cObj::v_awake(&mut self)` |  |
| `fn cObj::downcast<E: IscObjChild>(&self) -> Option<&E>` | `Some(self as E)` when this object's class is `E` or derives from it, decided by `Self::is_a`. On a receiver typed more precisely than `cObj` the trait method `IscObjChild::downcast` is picked instead and also checks at compile time that `E` lies below the receiver's class. |
| `fn cObj::is_a<E: IscObjChild>(&self) -> bool` | Whether this object's class is `E` or derives from it. Both classes' places in the inheritance tree are known: `E`'s at compile time, the object's from its vtable through the table `resolve_bindings` built, so the test is two comparisons. An object on a vtable the bindings do not know falls back to walking the class descriptor chain. |
| `fn cObj::class_node_of<E: IscObjChild>() -> *const *const ()` | Class descriptor of a Rust-side class type, the target for `Self::is_instance_of`. |
| `fn cObj::class_node(&self) -> *const *const ()` | Class descriptor of this object's runtime class. |
| `fn cObj::is_instance_of(&self, target: *const *const ()) -> bool` | Whether this object's class is `target` or derives from it. Each class descriptor links to its parent, so this walks up the chain until it hits `target` or the root. |
| `fn cObj::terminate(&mut self)` | Makes a `cObj` instance disappear instantly and without effects |
| `fn cObj::is_terminated(&self) -> bool` | Whether `terminate` already ran: the object waits to be removed and its animation manager is already freed, so it must not be updated again. |
| `const fn cObj::get_handle(&self) -> EntityHandle` | Gets the `EntityHandle` of the `cObj` |
| `const fn cObj::get_entity(&self) -> &Entity` | Returns the `Entity` of this `cObj`. |
| `fn cObj::get_entity_mut(&mut self) -> &mut Entity` | Returns a mutable reference to the `Entity` of this `cObj`. |
| `fn cObj::downcast_mut<E: IscObjChild>(&mut self) -> Option<&mut E>` | Mutable `Self::downcast`. |
| `const fn cObj::get_asset_paths(&self) -> Option<(ObjFilePath, ObjFilePath)>` | Paths of this object's `.dat` and `.dtt` below the data root, `None` for an id outside every category. |
| `fn cObj::entity_layout(&self) -> Option<&EntityLayout>` | The `EntityLayout` that spawned this object when it came from a layout (`scene_state_id >= 0x80`). |
| `fn cObj::entity_layout_mut(&mut self) -> Option<&mut EntityLayout>` | Mutable `EntityLayout` when this object came from a layout (`scene_state_id >= 0x80`). |
| `struct ObjFilePath` | Path of an object's archive below the data root, `xx\xx0000.dat` or `.dtt`, kept with its terminating nul so it can be handed on as a C string without copying. |
| `const fn ObjFilePath::as_bytes_with_nul(&self) -> &[u8; 14]` | The 13 path bytes followed by their nul. |
| `fn ObjFilePath::as_str(&self) -> &str` | The path as text, without the nul. |
| `fn ObjFilePath::as_c_str(&self) -> &CStr` | The path as a C string, without copying. |
| `const fn eObj::from_object_name(name: &str) -> eObj` | Object the first six characters of `name` stand for. Whatever follows belongs to the caller, as in a layout element's `bga200_r120_m000_`. |
| `const fn eObj::from_object_name_buffer(name: &[c_char]) -> eObj` | `Self::from_object_name` over a fixed name buffer, such as a layout element's. |
| `fn eObj::is_bgd(self) -> bool` | Whether this is a `bgd` object, the background class that carries layout instances. |
| `const fn eObj::is_pl(self) -> bool` | Whether this is a `pl` (player character) object id (`(raw & 0xf0000) == 0x10000`). |
| `fn eObj::always_shows_damage_numbers(self) -> bool` | Whether this object id always displays floating damage numbers regardless of distance. |
| `const fn eObj::prefix(self) -> Option<&'static str>` | Two-letter name prefix of this object's category, `None` for an id outside every category. |
| `const fn eObj::is_added_category(self) -> bool` | Whether this object's category is one added outside the built-in object categories. |
| `const fn eObj::from_prefix(prefix: [u8; 2], suffix: u16) -> eObj` | Object `suffix` of the category named by the two-letter `prefix`, matched without regard to case, as a layout prefix entry names it. |
| `const fn eObj::name_bytes(self) -> Option<[u8; 7]>` | Six-character name of this object, `xx0000`, followed by a nul; `None` for an id outside every category. |
| `const fn eObj::file_path(self, dtt: bool) -> Option<ObjFilePath>` | Path of this object's `.dat`, or with `dtt` its `.dtt`, below the data root. |
| `fn eObj::to_name(self) -> String` | Six-character name of this object, `xx0000` with lowercase hex digits; the prefix reads `??` for an id outside every category. |
| `const fn eObj::from_name(name: &str) -> Option<eObj>` | The object id a six-character name `xx0000` stands for, the prefix in any case; `None` for another length, an unknown prefix or a character that is no hex digit. |

## `nierbindings::gameext::object::floor_surface`

The floor under an actor.

Source: [floor_surface.rs](../../../../nams/nierbindings/src/gameext/object/floor_surface.rs)

| Item | What it does |
| --- | --- |
| `enum FloorSurface` | Surface type of a floor. |
| `const fn FloorSurface::from_raw(raw: u8) -> Self` | The surface for a raw surface type, the top byte of a floor attribute. |
| `enum FloorSlope` | Slope marking of a floor mesh, read by playable characters. |
| `fn BehaviorAppBase::floor_attribute(&self) -> u32` | Raw collision attribute of the floor under this actor as left by its last update, 0 for no floor; kept only for playable characters, enemies and animals. |
| `fn BehaviorAppBase::floor_surface(&self) -> Option<FloorSurface>` | Surface type of the floor under this actor; `None` when its last ground check found no floor outside water, and always for actors other than playable characters, enemies and animals. |
| `fn BehaviorAppBase::floor_layers(&self) -> u8` | Collision layer bits of the floor mesh under this actor, the bits ray and sweep queries pick meshes by; 0 for no floor. |
| `fn BehaviorAppBase::floor_slope(&self) -> FloorSlope` | Slope marking of the floor mesh under this actor. |

## `nierbindings::gameext::object::NPC`

`NPC`: a character that is neither player nor enemy.

Source: [NPC.rs](../../../../nams/nierbindings/src/gameext/object/NPC.rs)

| Item | What it does |
| --- | --- |
| `struct NpcManagerRef` | Read view of the NPC manager tracking active NPC handles, main NPC, and partner NPC. |
| `fn NpcManagerRef::of(_scene: &'t Scene<'_>) -> Option<Self>` | Borrows the NPC manager on the scene thread; `None` before allocation or after shutdown. |
| `fn NpcManagerRef::len(self) -> usize` | Number of NPC handles registered with the manager, at most 256. |
| `fn NpcManagerRef::is_empty(self) -> bool` | Whether no NPC handles are currently registered. |
| `fn NpcManagerRef::handles(self) -> impl Iterator<Item = EntityHandle> + 't` | Handles of all NPCs registered with the manager. |
| `fn NpcManagerRef::npcs(self) -> impl Iterator<Item = &'t NPC> + 't` | Live `NPC` behaviors resolved from the registered handles. |
| `fn NpcManagerRef::main_npc_handle(self) -> Option<EntityHandle>` | Registered main NPC handle, or `None` when unset. |
| `fn NpcManagerRef::main_npc(self) -> Option<&'t NPC>` | Live behavior of the registered main NPC, or `None` when unset or gone. |
| `fn NpcManagerRef::partner_npc_handle(self) -> Option<EntityHandle>` | Registered partner NPC handle, or `None` when unset. |
| `fn NpcManagerRef::partner_npc(self) -> Option<&'t NPC>` | Live behavior of the registered partner NPC, or `None` when unset or gone. |
| `fn NpcManagerRef::main_npc_state(self) -> i32` | Stored state value tracked for the main NPC. |
| `fn NpcManagerRef::partner_npc_state(self) -> i32` | Stored state value tracked for the partner NPC. |
| `struct NpcManagerMut` | Write view of the NPC manager tracking active NPC handles, main NPC, and partner NPC. |
| `fn NpcManagerMut::of(_scene: &'t mut Scene<'_>) -> Option<Self>` | Borrows the NPC manager for mutation on the scene thread; `None` before allocation or after shutdown. |
| `fn NpcManagerMut::as_ref(&self) -> NpcManagerRef<'_>` | A read view that cannot outlive this write view. |
| `fn NpcManagerMut::as_mut_ptr(&mut self) -> *mut NPCManagerImplement` | Raw mutable pointer to the underlying `NPCManagerImplement`. |
| `fn active_follow_npc<'t>(_scene: &'t Scene<'_>) -> Option<&'t NPC>` | Active followable companion NPC (`pl1020`) linked to the controlled player, or `None` when none is active. |
| `fn NPC::die_devola(&mut self)` |  |
| `fn NPC::target_enemy(&self) -> Option<&EmBase>` | The enemy this NPC fights, `None` when its target is empty or not an `EmBase`; the stored target can be any entity, since a hit stores the attacker. |
| `fn NPC::set_target(&mut self, mut target: EntityHandle, cooldown_secs: f32)` | Makes `target` this NPC's target and, only when it differs from the current one, sets the retarget cooldown to `cooldown_secs` seconds clamped at zero; does nothing while the target is locked or `target` does not resolve, so it cannot clear the target, and only an `EmBase` target is fought. |
| `fn NPC::retarget_cooldown(&self) -> f32` | Seconds left before this NPC re-evaluates its target, counted down by the time scale at 60 ticks per second even while the target is locked; while above zero the target is neither dropped nor auto-picked, even beyond 20 m. |
| `fn NPC::set_retarget_cooldown(&mut self, secs: f32)` | Sets the seconds, clamped at zero, before this NPC re-evaluates its target; until then it keeps its target at any distance and picks no new one. |
| `fn NPC::target_locked(&self) -> bool` | Whether this NPC's target is locked against `set_target` and the per-frame target update; the warp and bezier jump states still clear a locked target. |
| `fn NPC::set_target_locked(&mut self, locked: bool)` | Locks or releases this NPC's target; the warp and bezier jump states still clear a locked target, and entering or leaving the attack and escape states overwrites the lock. |
| `fn NPC::auto_target(&self) -> bool` | Whether this NPC picks the nearest visible enemy within 20 m on its own, which spawn turns on for pl1001 and off for every other NPC; the search runs only while the retarget cooldown is zero and the target is not locked, and can switch away from a target still in range. |
| `fn NPC::set_auto_target(&mut self, on: bool)` | Turns picking the nearest visible enemy within 20 m on or off until the next spawn; the search runs only while the retarget cooldown is zero and the target is not locked. |
| `fn NPC::warp_requested(&self) -> bool` | Whether this NPC asked this frame to warp back to the player after falling over 5 seconds, staying stuck far away or standing in a trigger action; recomputed every update, false while an unknown NPC flag is set, and the follow and close states also warp without it. |
| `fn NPC::warp_position(&self) -> cVec3` | World position the next warp drops this NPC 10 m above, written by each path that requests a warp; a trigger with no played character sets the origin, a fall-out with no player leaves it unchanged. |
| `fn NPC::warp_stall_distance(&self) -> f32` | Most world units this NPC may move in one frame, 40 m or more from the player, and still count as stuck; spawn sets 1. |
| `fn NPC::set_warp_stall_distance(&mut self, distance: f32)` | Sets the most world units per frame this NPC, 40 m or more from the player, may move and still count as stuck; spawn resets it to 1. |
| `fn NPC::warp_stall_time(&self) -> f32` | Seconds a stuck NPC 40 m or more from the player waits before it warps; spawn sets 5 and zeroes the countdown with it. |
| `fn NPC::set_warp_stall_time(&mut self, secs: f32)` | Sets the seconds, clamped at zero, a stuck NPC 40 m or more from the player waits before it warps; the countdown takes it at its next reload, and spawn resets it to 5. |
| `fn NPC::warp_stall_timer(&self) -> f32` | Seconds left before a stuck NPC 40 m or more from the player warps, counted down by the time scale at 60 ticks per second; after firing it stays at zero until the NPC comes within 40 m or moves more than the stall distance in one frame. |
| `fn NPC::fall_time(&self) -> f32` | Seconds this NPC has been falling, always 0 for pl1001; past 5 seconds it warps back to the player, checked only on frames with no trigger action at its position and an unknown NPC flag clear. |
| `fn NPC::current_set_type(&self) -> i32` | Layout set type of this NPC: 0 follow, 1 idle, other values per NPC type; pl1000 and pl1001 keep follow and idle in another field, so for them it shows neither. |
| `fn NPC::teleport(&mut self, mut position: cVec3, mut rotation: cVec3)` | Puts this NPC at the world `position` with the euler `rotation` in radians, resets its matrices, animation, physics and velocity and releases its layout-parent pin; a rotation with a non-zero x or z goes into the model matrix and leaves the euler rotation at zero. |
| `fn NPC::teleport_and_reset_waypoint(&mut self, position: cVec3) -> bool` | Teleports this NPC to `position`, zeroes velocity, clears its target handle, and resets waypoint path state; false when `position` is not finite. |
| `fn NPC::is_in_state(&self, state: ENpcState) -> bool` | Whether `state` is among the states this NPC's state machine holds, the test it runs on itself; false before spawn builds the state machine. |
| `fn NPC::follow(&mut self, _scene: &mut Scene<'_>)` | Switches this NPC to its follow set type, after which idle hands it to following or supporting the played character, pl1000 and pl1001 through their own idle flag and states; also clears its x and z rotation and stores pl1000, pl1001 and pl1020 with the played character, the first two as `buddy_pascal`. |
| `fn NPC::stay(&mut self)` | Switches this NPC to its idle set type, after which following hands it to idle and idle to its stand state, pl1000 and pl1001 through their own idle flag and states. |
| `fn NPC::is_partner_controlled(&self) -> bool` | Whether this NPC (`pl1000` or `pl1001`) is currently in partner-controlled mode. |
| `fn NPC::is_pl1020_active_followable(&self) -> bool` | Whether this NPC is an active followable `pl1020` companion not currently in state 14. |
| `fn NPC::show_model(&mut self)` | Enables model display visibility for this NPC and propagates visibility flags to its model info. |
| `fn NPC::request_move(&mut self, target_pos: cVec3, move_param: i32) -> bool` | Requests this NPC to move toward `target_pos` with movement parameter `move_param`, switching idle set type if needed; false when `target_pos` is not finite. |
| `fn NPC::request_path(&mut self, path_param: i32)` | Requests a waypoint path move with `path_param`, switching idle set type if needed. |
| `fn NPC::request_route(&mut self, _scene: &mut Scene<'_>, mut puid: Puid, route_param: i32)` | Requests this NPC to follow the route action identified by `puid` with `route_param`. |
| `fn NPC::request_turn(&mut self, _scene: &mut Scene<'_>, mut puid: Puid)` | Requests this NPC to turn toward the target entity or action identified by `puid`. |
| `fn NPC::is_grounded(&self) -> bool` | Whether this NPC is currently grounded on walkable geometry. |
| `fn NPC::local_velocity(&self) -> cVec3` | Current local-space movement velocity vector of this NPC. |
| `fn NPC::is_gravity_disabled(&self) -> bool` | Whether gravity simulation is currently disabled on this NPC. |
| `fn NPC::set_gravity_disabled(&mut self, disabled: bool)` | Enables or disables gravity simulation on this NPC. |
| `fn NPC::camera_fade_alpha(&self) -> f32` | Current camera-proximity fade alpha of this NPC (0.0..=1.0). |
| `fn NPC::initial_spawn_pos(&self) -> cVec3` | Initial world position recorded when this NPC first spawned. |
| `fn NPC::initial_spawn_rot(&self) -> cVec3` | Initial euler rotation recorded when this NPC first spawned. |
| `fn NPC::is_connect_walk_active(&self) -> bool` | Whether a scripted connect-walk transition is currently active on this NPC. |
| `fn NPC::connect_walk_target_pos(&self) -> cVec3` | World-space destination of the active connect-walk transition. |
| `fn NPC::head_look_at(&self) -> &BoneLookAtController` | Embedded head look-at controller of this NPC. |
| `fn NPC::head_look_at_mut(&mut self) -> &mut BoneLookAtController` | Mutable embedded head look-at controller of this NPC. |
| `fn NPC::is_hacking_enabled(&self) -> bool` | Whether hacking interaction is enabled on this NPC. |
| `fn NPC::scanner_highlight_remaining(&self) -> f32` | Remaining scanner highlight duration on this NPC in seconds. |
| `fn NPC::trigger_scanner_highlight(&mut self, secs: f32)` | Triggers or extends the scanner highlight glow on this NPC for `secs` seconds, clamped at zero. |
| `fn NPC::lockon_targetable_override(&self) -> bool` | Whether the lock-on targetable override flag is set on this NPC. |
| `fn NPC::set_lockon_targetable_override(&mut self, targetable: bool)` | Sets the lock-on targetable override applied each update when talk is enabled. |
| `fn NPC::is_connect_walk_done(&self) -> bool` | Whether the scripted connect-walk transition has finished on this NPC. |
| `fn NPC::is_ground_snap_disabled(&self) -> bool` | Whether ground snapping is disabled on this NPC. |
| `fn NPC::set_ground_snap_disabled(&mut self, disabled: bool)` | Enables or disables ground snapping on this NPC. |
| `fn NPC::gravity_accel(&self) -> f32` | Gravity acceleration applied to this NPC. |
| `fn NPC::set_gravity_accel(&mut self, accel: f32)` | Sets the gravity acceleration applied to this NPC. |
| `fn NPC::is_riding_elevator(&self) -> bool` | Whether this NPC is currently riding an elevator. |
| `fn NPC::elevator_entity_handle(&self) -> Option<EntityHandle>` | Handle of the elevator entity this NPC is riding, or `None` when unset. |
| `fn NPC::bone_attachment(&self) -> &BoneAttachment` | Embedded bone attachment state of this NPC. |
| `fn NPC::bone_attachment_mut(&mut self) -> &mut BoneAttachment` | Mutable embedded bone attachment state of this NPC. |
| `fn BoneAttachment::owner_handle(&self) -> Option<EntityHandle>` | Handle of the owning entity using this bone attachment, or `None` when unset. |
| `fn BoneAttachment::target_handle(&self) -> Option<EntityHandle>` | Handle of the target entity this bone attachment follows, or `None` when unset. |
| `fn BoneAttachment::target_entity(&self) -> Option<&Entity>` | Live target entity resolved from `Self::target_handle`, or `None` when unset or gone. |
| `fn BoneAttachment::target_entity_mut(&mut self) -> Option<&mut Entity>` | Mutable `Self::target_entity`. |
| `fn BoneAttachment::bone_idx(&self) -> i32` | Bone index on the target entity used for attachment. |
| `fn BoneAttachment::is_disabled(&self) -> bool` | Whether this bone attachment is currently disabled. |
| `fn BoneAttachment::copy_from(&mut self, other: &BoneAttachment)` | Copies bone attachment target, bone index, offset, and disable flags from `other`. |
| `fn BoneAttachment::reset(&mut self)` | Resets this bone attachment's transform matrices, displacement, and target handle. |
| `fn BoneAttachment::attach_to_entity_bone(&mut self, entity: &mut Entity, bone_id: i32)` | Attaches this bone attachment to `bone_id` on `entity`. |
| `fn BoneAttachment::register_owner(&mut self, owner: &mut Entity) -> bool` | Registers `owner` as the owning entity for this bone attachment, returning whether registration succeeded. |

## `nierbindings::gameext::object::state_machine`

Behavior state machines.

Source: [state_machine.rs](../../../../nams/nierbindings/src/gameext/object/state_machine.rs)

| Item | What it does |
| --- | --- |
| `fn StateMachineContext::downcast_mut<T: IsStateMachineContextChildClass + VTClass>(&mut self) -> Option<&mut T>` | This context as `T` when its class is `T` or derives from it. |
| `fn StateMachineContextNPC::npc(&self) -> Option<&'static mut NPC>` | The NPC this context belongs to, `None` while it holds none. |
| `fn StateMachineNode::propagate_update_to_children(&mut self, context: &mut StateMachineContext) -> i32` | Ticks this node's first child and its next sibling, adds the frame time of `context` to the node's time in its state and returns 1. |
| `fn FlightStateNPC::remove_npc_and_flight_unit(&mut self, context: &mut StateMachineContext)` | Removes the flight unit this state spawned and the NPC of `context` from the world. |

## `nierbindings::gameext::object::talk`

Talks with actors.

Source: [talk.rs](../../../../nams/nierbindings/src/gameext/object/talk.rs)

| Item | What it does |
| --- | --- |
| `fn EntityHandle::start_talk(self, _scene: &mut Scene<'_>) -> bool` | Runs this entity's talk handler as the interact button next to it does, which sends its talk signal so its scripts can start the talk; false when the entity is gone or is not an actor. |

## `nierbindings::gameext::object::wetness`

Wetness of characters and the wet object manager.

Source: [wetness.rs](../../../../nams/nierbindings/src/gameext/object/wetness.rs)

| Item | What it does |
| --- | --- |
| `const MAX_WET_LEVEL` | Highest wet level: all eight wet zones of a model are wet. |
| `const WET_SLOT_COUNT` | Number of character slots the wet object manager keeps. |
| `fn cModel::wet_level(&self) -> u8` | Wet level of this model: 0 when dry, each step up to 8 wets one more of its eight zones from the feet up. |
| `struct WetObjectsRef` | Read view of the wet object manager, valid while the scene token is borrowed. |
| `fn WetObjectsRef::of(_scene: &'t Scene<'_>) -> Self` | Borrows the wet object manager for reading on the scene thread. |
| `fn WetObjectsRef::character(self, slot: usize) -> Option<EntityHandle>` | Character in `slot` (0 or 1): playable characters take the first free slot as they awake and free it as they unload; `None` when empty or gone. |
| `fn WetObjectsRef::slot_of(self, handle: EntityHandle) -> Option<usize>` | Slot (0 or 1) holding the character `handle` points to; `None` when neither slot holds it. |
| `fn WetObjectsRef::query_water_volume(self, world_pos: cVec3) -> Option<(i32, cVec3)>` | Queries whether `world_pos` lies inside a water volume, returning `(volume_kind, surface_pos)` or `None` when outside water. |
| `fn WetObjectsRef::is_inside_sound_zone(self, world_pos: cVec3) -> bool` | Whether `world_pos` lies inside any tracked wet sound zone volume. |
| `struct WetObjectsMut` | Write view of the wet object manager, valid while the scene token is borrowed exclusively. |
| `fn WetObjectsMut::of(_scene: &'t mut Scene<'_>) -> Self` | Borrows the wet object manager for changes on the scene thread. |
| `fn WetObjectsMut::as_ref(&self) -> WetObjectsRef<'_>` | A read view that cannot outlive this write view. |
| `fn WetObjectsMut::set_wet_level(&mut self, slot: usize, level: u8) -> bool` | Sets the wet level (0 to 8) of the character in `slot` for ten frames, then it falls to 0 unless set again; slot 1 waits while slot 0 still counts down; false for a level above 8 or a slot without a loaded character. |
| `fn WetObjectsMut::unregister(&mut self, entity: &mut Entity)` | Removes `entity` from the wet object manager's tracked entity slots. |
| `fn WetObjectsMut::register_wet_entity(&mut self, entity: &mut Entity)` | Registers `entity` in the wet object manager's tracked wet entity list. |
| `fn WetObjectsMut::register_wet_zone_entity(&mut self, entity: &mut Entity)` | Registers `entity` as a wet zone volume in the wet object manager. |
