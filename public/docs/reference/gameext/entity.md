# `nierbindings::gameext::entity`

_Generated from the comments in the source._

## `nierbindings::gameext::entity::entities`

The objects that exist right now.

Source: [entities.rs](../../../../nams/nierbindings/src/gameext/entity/entities.rs)

| Item | What it does |
| --- | --- |
| `fn get_all_entities<'a>() -> &'a mut [EntityManagerEntry]` | Gets a mutable reference to all entries in the entitymanager. Free slots have a null `entity`. |
| `fn get_all_behaviors_mut<T: IscObjChild + Send + Sync>() -> Vec<&'static mut T>` | Collects mutable references to all live behaviors matching `T` from the active entity list. |
| `fn get_player() -> Option<&'static mut Pl0000>` | The `Pl0000` behind the camera's cached entity handle (`cCameraGame.cache.handle`), or `None` when that handle points to no `Pl0000`. |
| `struct ControlledBehaviorRef` | Read view of the currently controlled `Behavior`, valid while the entity token is borrowed. |
| `fn ControlledBehaviorRef::get(token: &'t impl CanTouchEntities) -> Option<Self>` | Returns a read view of the controlled actor, covering `Pl0000`, remote-controlled machines, and hacking. |
| `fn ControlledBehaviorRef::as_behavior(self) -> &'t Behavior` | Borrows the underlying `Behavior` for the token lifetime. |
| `fn ControlledBehaviorRef::position(self) -> cVec3` | World position of the controlled actor. |
| `fn ControlledBehaviorRef::rotation(self) -> cVec3` | World rotation of the controlled actor. |
| `fn ControlledBehaviorRef::scale(self) -> cVec3` | Scale of the controlled actor. |
| `fn ControlledBehaviorRef::handle(self) -> Option<EntityHandle>` | Live entity handle of the controlled actor, if bound to an entity record. |
| `struct ControlledBehaviorMut` | Write view of the currently controlled `Behavior`, valid while the entity token is borrowed exclusively. |
| `fn ControlledBehaviorMut::get(token: &'t mut impl CanTouchEntities) -> Option<Self>` | Returns a write view of the controlled actor, covering `Pl0000`, remote-controlled machines, and hacking. |
| `fn ControlledBehaviorMut::as_ref(&self) -> ControlledBehaviorRef<'_>` | A read view that cannot outlive this write view. |
| `fn ControlledBehaviorMut::teleport(&mut self, dest: &cVec3, rotation: Option<&cVec3>) -> (cVec3, cVec3, cVec3)` | Moves the controlled actor to `dest`, returning `(before, after, rotation)`. |

## `nierbindings::gameext::entity::entity_loader`

A NAMS object brought into the world without a layout.

Source: [entity_loader.rs](../../../../nams/nierbindings/src/gameext/entity/entity_loader.rs)

| Item | What it does |
| --- | --- |
| `struct EntityLoader` | Generic loading state machine for game entities. Handles the full lifecycle: request load → wait → spawn → track → destroy. |
| `fn EntityLoader::new() -> Self` | A loader with an empty handle, no load running, object id 0 and its frame count at 0. |
| `fn EntityLoader::is_alive(&self) -> bool` | Returns true if the entity exists and its EntityInfo is still valid. |
| `fn EntityLoader::is_spawned(&self) -> bool` | Returns true if a handle has been assigned (entity was spawned). |
| `fn EntityLoader::needs_load(&self) -> bool` | Returns true if no load is in progress and no entity is spawned. |
| `fn EntityLoader::has_obj(&self) -> bool` | True if `load_obj_id` is non-zero (i.e. an eObj was resolved at some point). |
| `fn EntityLoader::start_loading(&mut self, obj_id: eObj)` | Requests the model data to be loaded via the object read manager. |
| `fn EntityLoader::is_loaded(&mut self) -> bool` | Returns true if the model data has finished loading. |
| `fn EntityLoader::is_timed_out(&self) -> bool` | Returns true if loading has exceeded the timeout threshold. |
| `fn EntityLoader::tick_load_frames(&mut self)` | Increments the frame counter during loading. |
| `fn EntityLoader::set_handle(&mut self, handle: EntityHandle)` | Assigns a spawned entity handle and marks loading as complete. |
| `fn EntityLoader::reset(&mut self)` | Decrements the ObjReadManager ref count and resets the handle to zero. |
| `fn EntityLoader::terminate(&mut self)` | Terminates the spawned entity (if alive) and resets. |

## `nierbindings::gameext::entity::entityhandleext`

`EntityHandle`: how a reference to an object survives across frames.

Source: [entityhandleext.rs](../../../../nams/nierbindings/src/gameext/entity/entityhandleext.rs)

| Item | What it does |
| --- | --- |
| `const fn new() -> EntityHandle` | Makes a empty `EntityHandle` |
| `fn EntityHandle::get_ex_lockon<'a>(mut self) -> Option<&'a mut ExLockOn>` | The lock-on extension of the entity this handle points to, `None` when the handle resolves to nothing, the entity has no behavior or the behavior carries no lock-on extension. |
| `fn EntityHandle::lockon_world_position(self) -> Option<cVec3>` | World position of the entity's lock-on point, falling back to its model matrix translation, or `None` when no behavior resolves. |
| `fn EntityHandle::get_ex_weapon_info<'a>(mut self) -> Option<&'a mut ExWeaponInfo>` | Weapon info extension of the entity this handle points to, or `None` when absent. |
| `fn EntityHandle::get_behavior<'a, T: IscObjChild>(self) -> Option<&'a T>` | Resolves this handle to a shared reference to its `T` behavior, if alive and matching RTTI. |
| `fn EntityHandle::get_behavior_mut<'a, T: VTClass + IscObjChild + 'static>(self) -> Option<&'a mut T>` | Resolves this handle to a mutable reference to its `T` behavior, if alive and matching RTTI. |
| `fn EntityHandle::behavior<T: IscObjChild>(self, _token: &impl CanTouchEntities) -> Option<&T>` | The `Behavior` this handle identifies, for as long as `token` is borrowed: several can be read side by side, and none outlives the callback that handed out the token. |
| `fn EntityHandle::with_behavior_mut<T: VTClass + IscObjChild + 'static, R>(self, _token: &mut impl CanTouchEntities, change: impl FnOnce(&mut T) -> R) -> Option<R>` | Changes the `Behavior` this handle identifies inside `change`; `None` when the handle points to no `T`. The token is borrowed mutably, so only one such change runs at a time. |
| `unsafe fn EntityHandle::new(handle: u32) -> Self` | A handle holding the raw value `handle` as it is, without any check. Safety: `handle` must be `0` or a valid entity-table handle value. |
| `fn EntityHandle::destroy_entity(&mut self)` | Destroys the entity this handle points to and resets the handle to zero. |
| `const fn EntityHandle::reset(&mut self)` | Clears this handle slot to zero without destroying the entity it points to. The entity keeps living; only this reference is dropped. |
| `fn EntityHandle::table_slot(&self) -> Option<NonNull<EntityManagerEntry>>` | The slot this handle indexes in the entity table, whatever the slot holds now: the handle's entity, a later one, or none. `None` for an empty handle and for an index outside the table. |
| `fn EntityHandle::get_entity<'a>(&self) -> Option<&'a Entity>` | Gets the `EntityInfo` of the entity that the `EntityHandle` is identifying, const version |
| `fn EntityHandle::get_entity_mut<'a>(&self) -> Option<&'a mut Entity>` | Gets the `EntityInfo` of the entity that the `EntityHandle` is identifying, mutable version |
| `fn EntityHandle::is_allocated(&self) -> bool` | Whether the entity table still holds this handle's entity, one being torn down included. False once the entity is freed, together with its behavior and model. |
| `fn EntityHandle::set_transparent(&self, transparent: bool)` | Sets or clears the transparency flags and updates model visibility |
| `fn EntityHandle::set_hidden(&self, hidden: bool)` | Sets or clears `IS_HIDDEN` on the entity behind this handle. |
| `fn EntityHandle::assign_particle_target(&self, pti: &mut crate::bindings::cModel::Behavior::ParticleTargetInfo, slot: u8)` | Assigns this entity as a particle target |
| `fn EntityHandle::emit_particle(&self, model_index: crate::bindings::app::Enums::eObj, particle: i32)` | Emits a particle effect on this entity handle |
| `fn EntityHandle::emit_particle_targeted(&self, target: &mut crate::bindings::Effect::EffectContainerId, particle: i32)` | Emits a particle effect on this entity handle via ParticleTargetInfo::Emit |
| `fn EntityHandle::request_hp_gauge(mut self, with_warning: bool)` | Shows the HP gauge above this entity. It hides once no request came for a while, so call it every frame it should stay. `with_warning` only matters for entities with a boss gauge. |
| `fn EntityHandle::clear_hp_gauge_timer(mut self, _scene: &mut Scene<'_>)` | Clears the active HP gauge display timer for this entity. |
| `const fn EntityHandle::is_none(self) -> bool` | Whether the handle is empty, its raw value 0. |
| `const fn EntityHandle::is_some(self) -> bool` | Whether the handle is not empty; its entity can still be gone, which `Self::get_entity` tells. |
| `fn BoneLookAtController::owner_handle(&self) -> Option<EntityHandle>` | Owner entity handle driven by this look-at controller, or `None` when unset. |
| `fn BoneLookAtController::head_bone_id(&self) -> i32` | Primary head bone index driven by this controller. |
| `fn BoneLookAtController::neck_bone_id(&self) -> i32` | Secondary neck bone index driven by this controller. |
| `fn BoneLookAtController::base_euler_offset(&self) -> cVec3` | Base euler angle offset applied by this look-at controller. |
| `fn BoneLookAtController::current_look_angles(&self) -> cVec3` | Current interpolated look angles of this controller in radians. |
| `fn BoneLookAtController::pitch_limits(&self) -> (f32, f32)` | Configured minimum and maximum pitch limits in radians. |
| `fn BoneLookAtController::yaw_limits(&self) -> (f32, f32)` | Configured minimum and maximum yaw limits in radians. |
| `fn BoneLookAtController::lerp_rate(&self) -> f32` | Angular interpolation rate used when steering toward a look target. |
| `fn BoneLookAtController::max_angular_speed(&self) -> f32` | Maximum angular speed per tick in radians. |
| `fn BoneLookAtController::init_bones(&mut self, entity: &mut Entity, bone_a: i32, bone_b: i32)` | Binds this look-at controller to `entity` with primary head `bone_a` and secondary neck `bone_b`. |
| `fn BoneLookAtController::clear_look_at(&mut self)` | Resets look-at angles to zero and clears the active bone rotation override on the owning skeleton. |
| `fn BoneLookAtController::set_look_limits(&mut self, base_euler_offset: cVec3, max_yaw_rad: f32, max_pitch_rad: f32, reset_current: bool)` | Sets symmetric yaw and pitch look limits in radians around `base_euler_offset`, ignoring non-finite inputs. |
| `fn BoneLookAtController::set_look_limits_asymmetric(&mut self, base_euler_offset: cVec3, max_yaw_rad: f32, max_pitch_rad: f32, min_yaw_rad: f32, min_pitch_rad: f32, reset_current: bool)` | Sets independent min/max yaw and pitch look limits in radians around `base_euler_offset`, ignoring non-finite inputs. |
| `fn BoneLookAtController::update_head_look_at(&mut self, target_pos: Option<cVec3>)` | Steps head and neck bone rotation toward `target_pos`, or returns smoothly to neutral when `None`. |

## `nierbindings::gameext::entity::entityinfoext`

`Entity`: the entity manager's record of an object.

Source: [entityinfoext.rs](../../../../nams/nierbindings/src/gameext/entity/entityinfoext.rs)

| Item | What it does |
| --- | --- |
| `fn Entity::is_not_terminated(&self) -> bool` |  |
| `fn Entity::destroy(&mut self)` | Flags the entity for removal: its behaviors are deactivated, hidden and unloaded, the animation manager is freed and the slot is cleared by the entity system. |
| `fn Entity::get_behavior_mut<T: IscObjChild>(&mut self) -> Option<&mut T>` | Gets the `Behavior` or childclass that the `EntityInfo` is pointing at, mutable version |
| `fn Entity::get_behavior<T: IscObjChild>(&self) -> Option<&T>` | Gets the `Behavior` or childclass that the `EntityInfo` is pointing at |
| `fn Entity::get_live_behavior<T: IscObjChild>(&self) -> Option<&T>` | Behavior `T` if this entity is neither marked for clearing nor awaiting assets. |
| `fn Entity::get_live_behavior_mut<T: IscObjChild>(&mut self) -> Option<&mut T>` | Mutable behavior `T` if this entity is neither marked for clearing nor awaiting assets. |
| `fn Entity::get_name(&self) -> &str` | The entity's stored name, read up to its first nul and at most 32 bytes; empty when it is not valid UTF-8. |
| `fn Entity::get_ex_lockon(&mut self) -> Option<&mut ExLockOn>` | The lock-on extension of the entity's behavior, `None` when it has no behavior or the behavior carries none; the entity's clear flag is not checked. |
| `fn Entity::get_handle(&self) -> EntityHandle` | The entity's own handle, the one that resolves back to it while it exists. |
| `fn Entity::try_get_location<'a>(&mut self) -> &'a mut cVec3` | World-space location of this entity, if it has one. |
| `fn Entity::behavior_ptr(&mut self) -> *mut Behavior` | Raw `*mut Behavior` for this entity. Does no downcast. |
| `fn Entity::start_hacking(&mut self, target: Option<&mut Entity>, not_encounter: bool) -> bool` | Starts this entity's hack into `target` and raises the hacking transition. |
| `fn Entity::update_time_scale(&mut self)` | Recomputes this entity's effective time scale from hitstop, base scale, and category scale. |
| `fn set_scene_fallback_time_scale(_scene: &mut Scene<'_>, scale: f32)` | Sets the fallback scene time-scale entry's time scale on the scene thread. |

## `nierbindings::gameext::entity::hit_stop`

Hit stop of an entity.

Source: [hit_stop.rs](../../../../nams/nierbindings/src/gameext/entity/hit_stop.rs)

| Item | What it does |
| --- | --- |
| `fn Entity::start_hit_stop(&mut self, frames: i32, scale: f32, delay: i32) -> bool` | Runs this entity and what shares its time scale at `scale` (at least 0) until `frames` frames pass, after `delay` frames at 1, then at 1; 0 and 0 end one; false if it has no time scale of its own or `scale` is not finite. |
| `fn Entity::hit_stop(&self) -> Option<(i32, f32, i32)>` | The running or waiting hit stop as (frames until it ends after the wait, time scale, frames left to wait), `None` when there is none. |

## `nierbindings::gameext::entity::layout`

Layout slots: the per-grid object placement state (`LayoutData`), the layout file views and the lookups the scripting side runs over them.

Source: [layout.rs](../../../../nams/nierbindings/src/gameext/entity/layout.rs)

| Item | What it does |
| --- | --- |
| `const LAYOUT_HANDLE_CAPACITY` | Entity handles one layout slot keeps; vanilla reserves room for this many. |
| `const LAYOUT_OBJ_ID_CAPACITY` | Object ids one layout slot keeps; vanilla reserves room for this many. |
| `type LayoutSceneState` | Handle → scene state binding of a spawned layout object. |
| `fn LayoutData::new_slot() -> Self` | A slot with the game's array vtables set and no buffers attached. |
| `fn LayoutData::init_buffers(&mut self, heap: &mut cHeapInfo)` | Attaches the handle and object-id buffers from `heap` when the slot has none and resets it to `Empty`; the per-slot part of `InitLayoutDatas`. |
| `fn LayoutData::release_buffers(&mut self)` | Returns the buffers to the allocator and empties the handle/scene-state map; the per-slot tail of `LayoutManager::ResetAll`. |
| `fn LayoutData::entity_handles(&self) -> &[EntityHandle]` | Handles of the entities this layout has spawned so far. |
| `fn LayoutData::obj_ids(&self) -> &[eObj]` | Object ids this layout requested from the object reader. |
| `fn LayoutData::push_obj_id(&mut self, obj_id: eObj) -> bool` | Records an object id; `false` when the buffer is full. |
| `fn LayoutData::push_handle(&mut self, handle: EntityHandle) -> bool` | Stores a spawned object's handle; `false` when the handle table is full. |
| `const fn LayoutData::is_resident(&self) -> bool` | Whether the slot holds a layout that is loading, loaded or staying resident. |
| `fn LayoutData::find_by_scene_state(&self, name_crc: crc) -> Option<&LayoutSceneState>` | The spawned object whose scene state name hashes to `name_crc`. |
| `fn LayoutData::scene_state_of(&self, handle: &EntityHandle) -> Option<&LayoutSceneState>` | The scene state bound to `handle`, found by a lower bound in the handle-sorted map, then an exact match. |
| `fn LayoutData::spawn_layouts(&mut self)` | Spawns the next batch of this layout's objects. |
| `fn LayoutData::delete_layouts(&mut self, incremental: bool)` | Destroys the spawned objects, all at once or a few per call from `delete_cursor` on. |
| `fn LayoutData::unload(&mut self)` | Counts the unload delay down and releases the layout file and object reads once it ran out. |
| `fn LayoutData::get_by_grid_nr<'a>(grid_nr: i32) -> Option<&'a mut LayoutData>` | The layout slot bound to `grid_nr`, if one is in the `Loading`, `Loaded`, or `Stay` state. |
| `fn LayoutData::bind_scene_state(&mut self, handle: EntityHandle, scene_state: &mut SceneState)` | Binds `scene_state` to `handle`, dropping whatever entry held that same name before. The map keeps its entries sorted by handle. |
| `struct LayoutSlotRef` | Read view of a resident layout slot, valid while the scene token is borrowed. |
| `fn LayoutSlotRef::by_grid(_scene: &'t Scene<'_>, grid_nr: i32) -> Option<Self>` | Borrows the resident layout slot bound to `grid_nr`, if any. |
| `fn LayoutSlotRef::state(self) -> LayoutState` | Current lifecycle state of this layout slot. |
| `fn LayoutSlotRef::grid_nr(self) -> i32` | Grid number bound to this layout slot. |
| `fn LayoutSlotRef::grid_pos(self) -> cVec3` | World-space grid origin stored on this layout slot. |
| `fn LayoutSlotRef::is_resident(self) -> bool` | Whether this layout slot is loading, loaded, or staying resident. |
| `fn LayoutSlotRef::spawned_count(self) -> i32` | Number of layout elements spawned by this slot so far. |
| `fn LayoutSlotRef::unload_requested(self) -> bool` | Whether an unload has been requested for this layout slot. |
| `fn LayoutSlotRef::entity_handles(self) -> &'t [EntityHandle]` | Handles of the entities spawned by this layout slot. |
| `fn LayoutSlotRef::obj_ids(self) -> &'t [eObj]` | Object ids requested for this layout slot. |
| `fn LayoutSlotRef::find_by_scene_state(self, name_crc: crc) -> Option<&'t LayoutSceneState>` | Spawned object entry whose scene state name hashes to `name_crc`. |
| `fn LayoutSlotRef::scene_state_of(self, handle: &EntityHandle) -> Option<&'t LayoutSceneState>` | Scene state entry bound to `handle`. |
| `struct LayoutSlotMut` | Write view of a resident layout slot, valid while the scene token is borrowed exclusively. |
| `fn LayoutSlotMut::by_grid(_scene: &'t mut Scene<'_>, grid_nr: i32) -> Option<Self>` | Borrows the resident layout slot bound to `grid_nr` for mutation, if any. |
| `fn LayoutSlotMut::as_ref(&self) -> LayoutSlotRef<'_>` | A read view that cannot outlive this write view. |
| `fn LayoutSlotMut::spawn_layouts(&mut self)` | Spawns the next batch of this layout's objects. |
| `fn LayoutSlotMut::delete_layouts(&mut self, incremental: bool)` | Destroys the spawned objects, all at once or incrementally. |
| `fn LayoutSlotMut::unload(&mut self)` | Advances the unload countdown and releases files when it completes. |
| `fn LayoutSlotMut::bind_scene_state(&mut self, handle: EntityHandle, scene_state: &mut SceneState)` | Binds `scene_state` to `handle`. |
| `fn LayoutSceneState::scene_state_crc(&self) -> crc` | Crc of the bound scene state name, zero when none is bound. |
| `fn LayoutFileHdr::prefix_entries(&self) -> &[LayoutPrefixEntry]` | Object prefix table: one entry per layout the file places. |
| `fn LayoutFileHdr::instance_transforms(&mut self) -> &mut [LayoutInstanceTransform]` | Transforms of the instanced elements in element order, one per instance. The file stores them grid-relative; spawning rewrites them in place. |
| `fn LayoutFileHdr::elements(&self) -> &[LayoutFileElem]` | Placement elements: name and transform of every object the file spawns. |
| `fn LayoutFileElem::name(&self) -> &str` | The name, up to its terminator. |
| `const fn LayoutFileElem::obj_id(&self) -> eObj` | Object this element places, named by the two-letter prefix and four hex digits the name opens with. |
| `fn LayoutFileElem::is_hap(&self) -> bool` | Whether the element is script-driven. Those carry a scene state and are placed however far away the player is. |
| `fn LayoutFileElem::position(&self) -> cVec3` | Placement position, relative to the grid. |
| `fn LayoutFileElem::rotation(&self) -> cVec3` | Placement euler angles. |
| `fn LayoutFileElem::scale(&self) -> cVec3` | Placement scale. |
| `fn LayoutFileElem::instances(&self) -> usize` | Layout instances this element carries, one transform each. |
| `fn LayoutFileElem::model_instances(&self) -> u32` | Model instances the spawned object needs: its own model, plus the layout instances a `bgd` object carries. |
| `fn LayoutFileElem::user_slots(&self) -> impl Iterator<Item = i16>` | Layout user slots this element switches on, in slot order. |
| `fn LayoutFileElem::em_level_range(&self) -> u32` | Enemy level range in the packed form `SpawnData::em_lvl_range_and_ba_flag` carries, the two numbers of the name in the upper and lower half: `bga200_r120_m000_` gives `0x01200000`. |
| `fn LayoutPrefixEntry::obj_id(&self) -> eObj` | The object id this entry names: its two-letter prefix, in any case, with its suffix added; `OBJ_INVALID` when the prefix names no category. |
| `fn EntityHandle::is_before(&self, other: &EntityHandle) -> bool` | The ordering the game keeps handle tables sorted by. |
| `fn State::copy_from(&mut self, source: &State)` | Copies the state id and the state key of `source`, sharing the key; the state value stays as it is. |
| `fn SignalManager::try_add_signal(&mut self, signal: &mut Signal) -> bool` | Queues `signal` unless an identical one is pending; `true` when it was added. |
| `fn EffectContainerId::grid_effect(grid_nr: i32) -> Self` | The effect file bundled with grid `grid_nr`. |
| `fn EffectContainerId::file_exists(&mut self) -> bool` | Whether the file `Effect/<name>.eff` of this id exists with a size above 0, the object id 0x7c0000 standing for the global container; false for a stage model id. |
| `fn EffectContainerId::register_simple(&mut self)` |  |
| `fn EntityLayout::has_save_bit(&self) -> bool` | Whether this entity layout entry has a persistent save bit assigned. |
| `fn EntityLayout::user_slot(&self, slot: u32) -> bool` | Whether user state slot `slot` is enabled for this entity layout entry. |
| `fn EntityLayout::set_user_slot(&mut self, slot: u32, enable: bool)` | Sets user state slot `slot` to `enable` for this entity layout entry. |
| `fn find_layout_entity<'a>(slots: impl IntoIterator<Item = &'a LayoutData>, name_crc: crc) -> Option<&'a mut Entity>` | Entity of the layout object bound to scene state `name_crc`, searched across `slots`. A slot whose match no longer resolves to a live entity is skipped. |

## `nierbindings::gameext::entity::scene_entities`

The scene's entity list and entity transforms.

Source: [scene_entities.rs](../../../../nams/nierbindings/src/gameext/entity/scene_entities.rs)

| Item | What it does |
| --- | --- |
| `fn SceneEntitySystem::spawn(&mut self, _scene: &mut Scene<'_>, class_name: &CStr, obj_id: eObj, spawn_data: Option<&mut SpawnData>) -> Option<&mut Entity>` | Spawns `obj_id` as a `class_name` entity (using `spawn_data` when provided) and returns it. |
| `fn SceneEntitySystem::find_entity_by_obj_id(&self, _scene: &Scene<'_>, id: eObj, exclude: Option<&Entity>) -> Option<&'static mut Entity>` | Finds the first active entity with object id `id`, optionally skipping `exclude`. |
| `fn Entity::position(&self) -> Option<cVec3>` | World position of the entity's model; `None` while the entity has no model. |
| `fn Entity::rotation(&self) -> Option<cVec3>` | Euler rotation in radians of the entity's model; `None` while the entity has no model. |
| `fn Entity::set_position(&mut self, mut position: cVec3)` | Sets the world position of the entity's model; matrix and collision are not updated, no model means no effect. |
| `fn Entity::set_rotation(&mut self, mut rotation: cVec3)` | Sets the euler rotation in radians of the entity's model; the matrix is not updated. |
| `fn Entity::set_scale(&mut self, mut scale: cVec3)` | Sets the scale of the entity's model, 1.0 being unscaled; root motion takes the x factor. |
| `fn Entity::set_transform(&mut self, mut position: Option<cVec3>, mut rotation: Option<cVec3>)` | Sets world position and euler rotation in radians of the entity's model; `None` leaves that part. |
| `fn Entity::set_suspended(&mut self, suspend: bool)` | Suspends or resumes the entity's behavior; an entity without a behavior is left alone. |
| `fn Entity::is_not_destroyed(&mut self) -> bool` | Whether no destroy was requested for this entity yet. |
| `struct SceneEntitiesRef` | Read view of the scene's active entity list, valid while the scene token is borrowed. |
| `fn SceneEntitiesRef::of(_scene: &'t Scene<'_>) -> Self` | Borrows the scene's entity list for reading on the scene thread. |
| `fn SceneEntitiesRef::is_empty(self) -> bool` | Whether the active list is empty; entities marked destroyed but not yet freed still count. |
| `fn SceneEntitiesRef::capacity(self) -> i32` | Number of entity records the list was created with. |
| `fn SceneEntitiesRef::find_by_obj_id(self, id: eObj) -> Option<EntityHandle>` | Handle of the first active entity with this object id; it may already be marked destroyed. |
| `struct SceneEntitiesMut` | Write view of the scene's active entity list, valid while the scene token is borrowed exclusively. |
| `fn SceneEntitiesMut::of(_scene: &'t mut Scene<'_>) -> Self` | Borrows the scene's entity list for changes on the scene thread. |
| `fn SceneEntitiesMut::as_ref(&self) -> SceneEntitiesRef<'_>` | A read view that cannot outlive this write view. |
| `fn SceneEntitiesMut::spawn_entity(&mut self, class_name: &CStr, obj_id: eObj, spawn_data: &mut SpawnData) -> Option<EntityHandle>` | Spawns `obj_id` as a `class_name` entity built from `spawn_data` and returns its handle. |
| `fn SceneEntitiesMut::create_entity(&mut self, spawn_params: &EntitySpawnParams) -> Option<EntityHandle>` | Creates an entity directly from `spawn_params` and returns its handle. |

## `nierbindings::gameext::entity::scene_entity_map`

Named parts of the scene.

Source: [scene_entity_map.rs](../../../../nams/nierbindings/src/gameext/entity/scene_entity_map.rs)

| Item | What it does |
| --- | --- |
| `fn Array::lookup_handle(&self, name: &str) -> Option<EntityHandle>` | The handle of the first entry whose name hash equals the CRC-32 of `name`, `None` when no entry has it. |
| `fn Array::contains_name(&mut self, name: &str) -> bool` | Whether an entry is stored under `name`. |
| `fn Array::bind_entity(&mut self, identifier: &str, entity: &mut Entity) -> bool` | Stores the handle of `entity` under `identifier` as `Self::upsert` does; false when no entry was stored. |
| `fn Array::upsert(&mut self, identity: &str, handle: &mut EntityHandle) -> *mut HashedString` | Stores `handle` under `identity`: the entry whose name has the same hash gets the new name and handle, else a new entry goes in at its place in hash order; returns that entry. |
| `fn Array::puid_from_state(&mut self, puid: &mut Puid, state: &mut SceneState) -> *mut Puid` |  |
| `fn Array::signal_state_except(&mut self, entity: &mut Entity, state: &mut State) -> bool` | Queues `state` as a signal under every name this map holds for `entity`, skipping a signal already pending; true when the map holds at least one name for it. |
| `fn Array::contains_hashed(&mut self, name: &mut HashedString) -> bool` | Whether an entry is stored under the Shift-JIS `HashedString`. |
| `fn Array::bind_entity_hashed(&mut self, identifier: &mut HashedString, entity: &mut Entity) -> bool` | Stores the handle of `entity` under the Shift-JIS `HashedString`. |
| `fn Array::puid_from_state_key(&mut self, puid: &mut Puid, state: &mut SceneState) -> bool` | Resolves a `Puid` from a `SceneState` key. |
| `fn signal_global_state_except(entity: &mut Entity, state: &mut State) -> bool` | `Array::signal_state_except` on the scene's own name map. |
| `fn signal_state_for_alias(alias: &str, entity: &mut Entity, state: &mut State) -> bool` | When the scene's name map holds `alias`, does `signal_global_state_except`, signalling under every name of `entity`, not only `alias`; false when it does not hold `alias`. |

## `nierbindings::gameext::entity::spawn`

Spawning: how an object comes into the world.

Source: [spawn.rs](../../../../nams/nierbindings/src/gameext/entity/spawn.rs)

| Item | What it does |
| --- | --- |
| `struct SpawnBuilder` | Builder for `SpawnData`, started with `SpawnData::new`. |
| `fn SpawnData::new() -> SpawnBuilder` | Starts a `SpawnBuilder`: identity transform, position and rotation zero, scale one, instance count 1, group id -1, everything else 0. |
| `fn SpawnBuilder::with_em_level_range_and_ba_flag(mut self, em_lvl_range_and_ba_flag: u32) -> Self` | Sets `em_lvl_range_and_ba_flag`, defaults to 0. |
| `fn SpawnBuilder::with_transform(mut self, matrix: &Matrix4x4f) -> Self` | Sets the transform, defaults to `Matrix4x4f::IDENTITY`. |
| `fn SpawnBuilder::with_position(mut self, pos: cVec3) -> Self` | Sets the position, defaults to `cVec3::ZERO`. |
| `fn SpawnBuilder::with_rot_euler(mut self, rot: &cVec3) -> Self` | Sets the euler rotation, defaults to `cVec3::ZERO`. |
| `fn SpawnBuilder::with_scale(mut self, scale: &cVec3) -> Self` | Sets the scale, defaults to `cVec3::ONE`. |
| `fn SpawnBuilder::with_set_type(mut self, set_type: u32) -> Self` | Sets `set_type`, defaults to 0. |
| `fn SpawnBuilder::with_set_rtn(mut self, set_rtn: u32) -> Self` | Sets `set_rtn`, defaults to 0. Spawning copies it into the object's `enabled_type`, which each class reads in its own way: a door (`BehaviorDoor`) with 1 starts open; a pickup (`BehaviorSetItem`) with 0 rolls the drop table its `item_id` names, with 1 gives the item `item_id` is, and an it0040 or it0041 with 3 gives pod C. |
| `fn SpawnBuilder::with_set_flag(mut self, set_flag: i32) -> Self` | Sets `set_flag`, defaults to 0. |
| `fn SpawnBuilder::with_grid_nr(mut self, grid_nr: i32) -> Self` | Sets the grid number, defaults to 0. |
| `fn SpawnBuilder::with_instance_count(mut self, instance_count: u32) -> Self` | Sets the model instance count (1 + layout instances), defaults to 1. |
| `fn SpawnBuilder::with_scene_state_id(mut self, scene_state_id: i32) -> Self` | Sets the scene state id, defaults to 0. |
| `fn SpawnBuilder::with_group_id(mut self, group_id: i32) -> Self` | Sets the group id, defaults to -1. |
| `fn SpawnBuilder::build(self) -> SpawnData` | The finished `SpawnData`. |
| `fn spawn_entity_ex(fallback_pos: &cVec3, name: impl AsCStrSafe, index: impl Into<eObj>, spawn_data: Option<SpawnData>) -> Option<&'static mut cObj>` | Spawns the entity `index` under the name `name` with `spawn_data` (`None` spawns with the defaults) and moves it to `fallback_pos`. Returns its behavior, or `None` when nothing was spawned. |
| `fn EntitySpawnParams::new(spawn_data: &SpawnData, obj_id: eObj) -> Self` | Constructs default spawn parameters for `obj_id` using `spawn_data`. |
| `fn EntitySpawnParams::set_ext_info(&mut self, ext_info: &cFmerge)` | Attaches `ext_info` to these spawn parameters. |
| `fn EntitySpawnParams::with_behavior(mut self, behavior_obj_id: eObj, name: &'static CStr) -> Self` | Sets the behavior object id and entity name on these spawn parameters. |
| `fn SceneEntitySystem::spawn_entity<'a>(class_name: &CStr, obj_id: eObj, spawn_data: &mut SpawnData) -> Option<&'a mut Entity>` | Spawns `obj_id` as a `class_name` entity built from `spawn_data`. |
| `fn SceneEntitySystem::crate_entity<'a>(spawn_params: &EntitySpawnParams) -> Option<&'a mut Entity>` | Creates an entity directly from `spawn_params`. |
| `fn spawn_main_character(phase_group: i32)` | Spawns the controlled player for the phase group `phase_group`, with its HUD and camera. Does nothing for the phase groups `0xf00`, `0xf40` and `0xf60`. |

## `nierbindings::gameext::entity::spawn_request`

Spawn requests.

Source: [spawn_request.rs](../../../../nams/nierbindings/src/gameext/entity/spawn_request.rs)

| Item | What it does |
| --- | --- |
| `enum SpawnError` | Why a spawn did not happen. |
| `struct SpawnRequest` | A spawn of one object, set up before `spawn` creates it. |
| `fn SpawnRequest::new(behavior: eObj, position: cVec3, yaw: f32) -> Self` | A spawn of the object `behavior` at `position`, turned by `yaw` radians. |
| `fn SpawnRequest::name(mut self, name: &'static CStr) -> Self` | Names the entity. |
| `fn SpawnRequest::look(mut self, files: &'f ModelFiles) -> Self` | Wears the mesh, textures and cloth of the model `files` belong to; the object keeps its own behavior, animations and data. |
| `fn SpawnRequest::spawn(self, _scene: &mut Scene<'_>) -> Result<EntityHandle, SpawnError>` | Creates the entity; a look's files stay in memory as long as the entity lives. |
