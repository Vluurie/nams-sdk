# `nierbindings::gameext::physics`

_Generated from the comments in the source._

## `nierbindings::gameext::physics::collision`

Collision: the solid shape of the world.

Source: [collision.rs](../../../../nams/nierbindings/src/gameext/physics/collision.rs)

| Item | What it does |
| --- | --- |
| `fn sweep_capsule(_scene: &Scene<'_>, mut start: cVec4, mut end: cVec4, radius: f32, channel: CollisionChannel) -> Option<CollisionHitInfo>` | Sweeps a capsule of `radius` from `start` to `end` against world geometry on `channel`, returning the hit info when blocked. |
| `fn ExCollision::update_bounds(&mut self)` | Resets swept collision bounds on this extension after a direct position change. |
| `fn ExCollision::setup_ray_check(&mut self, radius: f32, mut direction: cVec4, bone_id: Option<u16>, mut offset: cVec4, segment_mask: u32, object_mask: u32)` | Configures a ray collision probe on this extension when not yet configured and `radius` is positive. |
| `fn ExCollision::setup_sphere_check(&mut self, radius: f32, bone_id: Option<u16>, mut offset: cVec4, segment_mask: u32, object_mask: u32)` | Configures a sphere overlap collision probe on this extension when not yet configured and `radius` is positive. |
| `fn ExCollision::set_layer_masks(&mut self, segment_mask: u32, object_mask: u32)` | Sets the collision segment and object layer bitmasks used by subsequent probes. |
| `fn ExCollision::set_scene_prop_index(&mut self, scene_prop_index: i32)` | Sets the scene prop index used by this extension's collision raytrace queries. |
| `fn ExCollision::set_exclude_flags(&mut self, flags: u32)` | Sets bits in the segment-layer exclude mask applied to collision raycasts. |
| `fn ExCollision::clear_exclude_flags(&mut self, flags: u32)` | Clears bits in the segment-layer exclude mask applied to collision raycasts. |
| `fn ExCollision::set_positions(&mut self, mut pos: cVec4)` | Sets both previous and current probe anchor positions to `pos`. |
| `fn ExCollision::transform_prev_pos(&mut self, matrix: &Matrix4x4f)` | Transforms the stored previous-frame anchor position by `matrix`. |
| `fn ExCollision::current_anchor_pos(&self) -> cVec4` | Computes the current world-space probe anchor from the owner bone and local offset. |
| `fn ExCollision::sync_current_pos(&mut self)` | Recomputes and stores the current probe anchor position when non-zero and finite. |
| `fn ExCollision::update_ray_collision(&mut self) -> bool` | Executes the configured ray, sphere, or capsule probe against world geometry and returns whether it hit. |
| `fn ExCollision::update_capsule_sweep(&mut self)` | Sweeps between the previous and current anchor positions and pushes the owner out of blocking geometry. |
| `fn ExCollision::resolve_penetration(&mut self)` | Applies penetration push-out to the owner skeleton along the last recorded collision contact. |
| `fn ExCollision::commit_frame_pos(&mut self)` | Copies the current clip-enabled state and anchor position into the previous-frame slots. |
| `fn ExCollision::reset_hit_result(&mut self)` | Clears the stored hit position, bounding box, and surface metadata. |
| `fn ExCollision::reset_if_disabled(&mut self)` | Clears hit state and raytrace masks when clipping is currently disabled. |
| `fn ExCollision::is_clip_enabled(&self) -> bool` | Whether collision clipping is enabled on this extension for the current frame. |
| `fn ExCollision::set_clip_enabled(&mut self, enabled: bool)` | Enables or disables collision clipping for the current frame. |
| `fn ExCollision::has_hit(&self) -> bool` | Whether the most recent probe recorded a collision hit. |
| `fn ExCollision::hit_position(&self) -> cVec4` | World-space contact position of the most recent collision hit. |
| `fn ExCollision::hit_layer_mask(&self) -> i32` | Collision layer mask recorded from the struck surface. |
| `fn ExCollision::is_configured(&self) -> bool` | Whether a probe shape has been configured on this extension. |
| `fn GravityZone::init_box_fixed(&mut self, _scene: &mut Scene<'_>, entity: &mut Entity, bone_index: u32, mut pos: cVec4, mut half_extents: cVec4, mut gravity_dir: cVec4)` | Configures this gravity zone as a fixed-direction box on `entity` at `bone_index` (`u32::MAX` for root) and registers it with the gravity manager. |
| `fn GravityZone::init_sphere_pull(&mut self, _scene: &mut Scene<'_>, entity: &mut Entity, bone_index: u32, mut pos: cVec4, radius: f32)` | Configures this gravity zone as an inward-pulling sphere of `radius` on `entity` at `bone_index` (`u32::MAX` for root) and registers it with the gravity manager. |
| `fn GravityZone::init_cylinder_pull(&mut self, _scene: &mut Scene<'_>, entity: &mut Entity, upper_bone_index: u32, mut upper_pos: cVec4, lower_bone_index: u32, mut lower_pos: cVec4, radius: f32)` | Configures this gravity zone as an inward-pulling cylinder of `radius` between two bone-relative endpoints on `entity` and registers it with the gravity manager. |
| `fn GravityZone::init_cylinder_push(&mut self, _scene: &mut Scene<'_>, entity: &mut Entity, upper_bone_index: u32, mut upper_pos: cVec4, lower_bone_index: u32, mut lower_pos: cVec4, radius: f32)` | Configures this gravity zone as an outward-pushing cylinder of `radius` between two bone-relative endpoints on `entity` and registers it with the gravity manager. |
| `fn CollisionHitResult::has_hit(&self) -> bool` | Whether this swept or raycast collision query recorded a hit. |
| `fn CollisionHitResult::hit_pos(&self) -> cVec3` | World-space contact position of the collision hit. |
| `fn CollisionHitResult::hit_normal(&self) -> cVec3` | World-space contact normal of the collision hit. |
| `fn CollisionHitResult::resolved_pos(&self) -> cVec3` | Resolved actor position after applying penetration push-out. |
| `fn CollisionHitResult::tri_normal(&self) -> cVec3` | Surface normal of the struck collision triangle. |
| `fn CollisionHitResult::hit_entity(&self) -> Option<EntityHandle>` | Entity handle associated with the struck collision surface, or `None` when static world geometry. |
| `fn CollisionHitResult::hit_scr_id(&self) -> i32` | Scripted collision object identifier for the struck surface. |
| `fn CollisionHitResult::chunk_index(&self) -> u32` | Collision chunk index for the struck triangle. |
| `fn CollisionHitResult::surface_flags(&self) -> u32` | Raw surface flag bitmask of the struck collision material. |
| `fn CollisionHitResult::surface_type(&self) -> u32` | Surface type code of the struck collision material. |
| `fn CollisionHitResult::surface_param(&self) -> u32` | Auxiliary surface parameter of the struck collision material. |
| `fn CollisionHitResult::surface_group(&self) -> u32` | Collision surface group identifier. |
| `enum CollisionShapes` | The shape array a segment carries, resolved from its shape type. |
| `fn cCollisionDataSegment::shapes(&self) -> Option<CollisionShapes<'_>>` | Borrows the shape array as the type `shape_type` selects. |
| `fn cCollisionDataSegment::triangles(&self) -> Option<&[CPolygonComponent]>` | Shorthand for `Self::shapes` when only triangles are of interest. |
| `fn run_for_each_segment(mut callback: impl FnMut(&mut cCollisionObjectName, &mut cCollisionDataSegment), max_dist: (cVec3, f32))` | Runs a callback for all collision within 'max_dist' |
| `fn run_for_each_cdo(mut callback: impl FnMut(&mut cCollisionDataObjectImpl))` | Runs a callback for all collisions |
| `fn cCollisionDataObjectImpl::init(&mut self)` | Registers this collision data object with the collision manager. |
| `fn cCollisionDataObjectImpl::enable(&mut self)` | Enables collision on this object. |
| `fn cCollisionDataObjectImpl::disable(&mut self)` | Disables collision on this object. |
| `fn cCollisionDataObjectImpl::scene_prop_index(&self) -> u32` | Scene prop index associated with this collision object. |
| `unsafe fn cCollisionDataObjectImpl::raytrace_0x20(&self, rts: *mut RayTraceStruct2, raytrace_params: *const RaytraceParam, query: *const RayTraceQuery)` | Invokes the object's virtual raytrace slot. Safety: All pointers must remain valid for the duration of the call. |
| `struct CollisionObjectRef` | Read view of a registered collision object, valid while the scene token is borrowed. |
| `fn CollisionObjectRef::is_enabled(self) -> bool` | Whether collision queries consider this object enabled. |
| `fn CollisionObjectRef::is_ready_to_clear(self) -> bool` | Whether this object is queued for removal from the collision manager. |
| `fn CollisionObjectRef::bounding_box(self) -> &'t cBoundingBox` | Axis-aligned bounding box of this collision object. |
| `fn CollisionObjectRef::aabb_center(self) -> cVec3` | Midpoint of this collision object's axis-aligned bounding box. |
| `fn CollisionObjectRef::object_layer_mask(self) -> u32` | Object collision layer bitmask. |
| `fn CollisionObjectRef::segment_layer_mask(self) -> u32` | Segment collision layer bitmask. |
| `fn CollisionObjectRef::scene_prop_index(self) -> u32` | Scene prop index owning this collision object. |
| `fn CollisionObjectRef::segment_count(self) -> usize` | Number of collision segments attached to this object. |
| `struct CollisionObjectMut` | Write view of a registered collision object, valid while the scene token is borrowed exclusively. |
| `fn CollisionObjectMut::as_ref(&self) -> CollisionObjectRef<'_>` | A read view that cannot outlive this write view. |
| `fn CollisionObjectMut::register(&mut self)` | Registers this collision object with the collision manager. |
| `fn CollisionObjectMut::set_enabled(&mut self, enabled: bool)` | Enables or disables collision on this object. |
| `struct CollisionObjectsIter` | Iterator over registered collision objects in the collision manager. |
| `struct CollisionManagerRef` | Read view of the collision data object manager, valid while the scene token is borrowed. |
| `fn CollisionManagerRef::of(_scene: &'t Scene<'_>) -> Option<Self>` | Borrows the collision data object manager when allocated. |
| `fn CollisionManagerRef::objects(self) -> CollisionObjectsIter<'t>` | Iterates read views of every registered collision object. |
| `struct CollisionManagerMut` | Write view of the collision data object manager, valid while the scene token is borrowed exclusively. |
| `fn CollisionManagerMut::of(_scene: &'t mut Scene<'_>) -> Option<Self>` | Borrows the collision data object manager for changes when allocated. |
| `fn CollisionManagerMut::as_ref(&self) -> CollisionManagerRef<'_>` | A read view that cannot outlive this write view. |
| `fn CollisionManagerMut::for_each_mut(&mut self, mut visit: impl FnMut(CollisionObjectMut<'_>))` | Visits every registered collision object mutably in manager list order. |

## `nierbindings::gameext::physics::physics_manager_ext`

`PhysicsManager`: the cloth on a model.

Source: [physics_manager_ext.rs](../../../../nams/nierbindings/src/gameext/physics/physics_manager_ext.rs)

| Item | What it does |
| --- | --- |
| `fn PhysicsManager::init(&mut self)` | Puts the manager into its start state, inactive with no cloth entries and default values; it frees nothing, so a manager that holds entries leaks them. |
| `fn PhysicsManager::destroy(&mut self)` | Frees the cloth bone and cloth collision entries and empties both lists; the active flag stays as it is. |
| `fn PhysicsManager::deactivate_and_destroy(&mut self)` | Deactivates the physics manager and frees its cloth bone/collision allocations. |
| `fn PhysicsManager::update(&mut self, time_scale: f32)` |  |
| `fn PhysicsManager::transform_cloth(&mut self, matrix: &Matrix4x4f)` | Transforms every simulated cloth bone's world position by `matrix` when cloth simulation is active. |
| `fn PhysicsManager::reset_cloth_bones(&mut self)` | Resets all simulated cloth bone positions and velocities back to the owning skeleton's current pose. |
| `fn PhysicsManager::suspend_update(&mut self)` | Marks this physics manager to skip cloth simulation updates until resumed. |
| `unsafe fn PhysicsManager::load_clp(&mut self, file: *mut c_str, behavior: &mut Behavior, blend: f32) -> bool` | Applies a `.clp` cloth parameter buffer to this manager for `behavior`. Safety: `file` must be null or point to a valid loaded `.clp` BXM buffer. |
| `unsafe fn PhysicsManager::load_clh(&mut self, file: *mut c_str, behavior: &mut Behavior)` | Applies a `.clh` cloth collision buffer to this manager for `behavior`. Safety: `file` must be null or point to a valid loaded `.clh` BXM buffer. |
| `unsafe fn PhysicsManager::load_clw(&mut self, file: *mut c_str, behavior: &mut Behavior)` | Applies a `.clw` cloth wind buffer to this manager for `behavior`. Safety: `file` must be null or point to a valid loaded `.clw` BXM buffer. |
| `fn find_physics_file(dat_data: &mut impl Sized, name: &str) -> *mut c_str` | Pointer to the data of the file `name` in the merged archive index `dat_data`, null when the index is empty or holds no such file; an empty `name` gives the index's first block instead. |
| `fn GravityZoneReceiver::in_zone(&self) -> bool` | Whether this receiver is enabled and currently inside an active gravity zone. |
| `fn GravityZoneReceiver::register(&mut self, entity: &mut Entity, bone_index: u32)` | Binds this gravity receiver to `entity` at `bone_index` (`u32::MAX` for root) and registers it with the gravity manager. |
| `fn GravityZoneReceiver::unregister(&mut self)` | Removes this gravity receiver from the active gravity manager list if registered. |

## `nierbindings::gameext::physics::raycast`

A ray through the collision world.

Source: [raycast.rs](../../../../nams/nierbindings/src/gameext/physics/raycast.rs)

| Item | What it does |
| --- | --- |
| `enum RaycastLayer` |  |
| `fn RaycastHit::is_valid(&self) -> bool` | True when this hit is meaningful — game checks `flags & 0x80 == 0` (bit 7 marks "ignore / back-face / too close"). |
| `fn RaycastHit::position(&self) -> cVec3` | Hit position |
| `fn RaycastHit::normal(&self) -> cVec3` | Surface normal at the hit point. |
| `fn RaycastHit::hit_distance(&self) -> f32` | Distance along the ray from origin to the hit point. |
| `fn RaycastHit::hit_flags(&self) -> u32` | Raw collision hit flag bitmask recorded on this hit. |
| `fn RaycastHit::surface_flags(&self) -> u8` | Raw surface flag byte recorded on this hit. |
| `fn RaycastHit::surface_id_lo(&self) -> i32` | Lower 32-bit surface identifier recorded on this hit. |
| `fn RaycastHit::surface_id(&self) -> i32` | Surface identifier recorded on this hit. |
| `fn RaycastHit::surface_attribute(&self) -> u8` | Surface attribute byte recorded on this hit. |
| `fn RaycastHit::surface_attribute_byte(&self) -> u8` | Surface attribute byte recorded on this hit. |
| `fn raycast(from: &mut cVec4, to: &mut cVec4, layer: RaycastLayer) -> Option<RaycastHit>` | Casts a ray from `from` to `to` against the requested collision layer. Returns the hit only if the raycast reported `true` and the hit's flags indicate it is usable (`is_valid`). |
| `fn raycast_trace(mut start: cVec4, mut end: cVec4, collision_type: i32) -> Option<cVec4>` | Traces a segment from `start` to `end` against `collision_type`, returning the hit point on contact. |
| `fn ground_below(at: cVec3, above: f32, below: f32) -> Option<f32>` | The height of the static ground under `at`, searched from `above` metres over it down to `below` metres under it. |
| `fn raycast_effect_segment(mut start: cVec3, mut end: cVec3) -> Option<cVec3>` | Casts an effect collision ray from `start` to `end`, returning the hit position or `None` on miss or non-finite input. |
| `fn raycast_effect_segment_with_normal(mut start: cVec3, mut end: cVec3) -> Option<(cVec3, cVec3)>` | Casts an effect collision ray from `start` to `end`, returning `(hit_position, hit_normal)` or `None` on miss or non-finite input. |
| `fn raycast_param(_token: &impl CanPlay, mut start: cVec3, mut end: cVec3, param: &RaytraceParam) -> Option<Matrix4x4Ext>` | Casts a collision ray from `start` to `end` configured by `param`, returning the hit transform matrix on contact. |

## `nierbindings::gameext::physics::raytrace`

Source: [raytrace.rs](../../../../nams/nierbindings/src/gameext/physics/raytrace.rs)

| Item | What it does |
| --- | --- |
| `fn RaytraceParam::new() -> Self` | A parameter block with every byte 0. |

## `nierbindings::gameext::physics::sap`

Hits between objects.

Source: [sap.rs](../../../../nams/nierbindings/src/gameext/physics/sap.rs)

| Item | What it does |
| --- | --- |
| `fn cHitPrim::prim_type(&self) -> HitPrimType` | Geometric primitive shape kind of this hit volume. |
| `fn cHitPrim::local_start(&self) -> cVec3` | Local-space start position of this hit primitive. |
| `fn cHitPrim::local_end(&self) -> cVec3` | Local-space end position of this hit primitive. |
| `fn cHitPrim::world_start(&self) -> cVec3` | World-space start position of this hit primitive. |
| `fn cHitPrim::world_end(&self) -> cVec3` | World-space end position of this hit primitive. |
| `fn cHitPrim::world_current(&self) -> cVec3` | World-space current position of this hit primitive. |
| `fn cHitPrim::world_origin(&self) -> cVec3` | World-space origin position of this hit primitive. |
| `fn cHitPrim::radius(&self) -> f32` | Collision radius of this hit primitive. |
| `fn cHitPrim::attached_entity(&self) -> Option<EntityHandle>` | Entity handle this hit primitive is attached to, or `None` when detached. |
| `fn cHitPrim::bone_index(&self) -> Option<i32>` | Skeleton bone index this hit primitive follows, or `None` when unbound. |
| `fn SAPNode::owner_mut<'a>(&self) -> Option<&'a mut cObjHit>` | The collision object this node tracks, if the node still owns one. |
| `fn for_each_tracked_obj(mut callback: impl FnMut(&mut cObjHit))` | Runs `callback` for every collision object currently in the SAP active pool, in list order. Null nodes / owners are skipped, so the walk is safe even while the list is mid-mutation. |
| `fn try_for_each_tracked_obj(mut callback: impl FnMut(&mut cObjHit) -> ControlFlow<()>)` | Like `for_each_tracked_obj`, but the callback may return `ControlFlow::Break` to stop the walk early (e.g. when a per-tick buffer is full). |
| `enum BodyCollision` |  |
| `fn EntityHandle::set_body_collision(&self, mode: BodyCollision) -> usize` | Applies `cObjHit::set_body_collision` with `mode` to every tracked hit body this handle owns and returns how many it changed. |
| `fn cObjHit::new() -> Self` | A constructed, unregistered body. |
| `fn cObjHit::init_capsule(&mut self, entity: &mut Entity, center: cVec4, radius: f32, height: f32, attack_type: i32)` | A vertical capsule body on `entity`: `center` relative to the entity, `radius` its thickness, `height` the axis length. Registers the body in the SAP. |
| `fn cObjHit::destroy(&mut self)` | Removes the body from the SAP; call before the owner is freed. |
| `fn cObjHit::set_enabled(&mut self, enabled: bool)` | Puts the body into the hit sweep or takes it out; the sweep never tests a disabled body. |
| `fn cObjHit::set_body_collision(&mut self, mode: BodyCollision)` | `None` takes the body out of the hit sweep; `All` and `NoPlayer` put it back, `NoPlayer` also skipping contact with bodies of type 1, which playable characters use, and `All` ending that skip. |
| `fn cObjHit::recalc_world_positions(&mut self)` | Recomputes the world-space positions of this hit primitive. |
| `fn cObjHit::do_collision(&mut self, other: &mut cObjHit) -> bool` | Tests and resolves a collision between this object and `other`. Returns true when a collision was handled. |
| `fn cObjHit::is_collision_active(&self) -> bool` | Whether collision detection is currently active on this hit object. |
| `fn cObjHit::squared_distance_to(&mut self, point: &mut cVec3) -> f32` | Squared world-space distance from this object's `world_start` to a point. |
| `fn cObjHit::sweep_x_axis_collisions(&mut self, scratch: &mut Vec<(*mut cObjHit, EntityHandle)>)` | Two-phase X-axis sweep: snapshot candidates first, then collide with entity-handle revalidation — DoCollision can kill entities whose dtor unlinks their axis nodes into the free list mid-sweep. |
| `fn cObjHit::init_capsule_on_bone(&mut self, entity: &mut Entity, mut center: cVec4, radius: f32, height: f32, bone_index: i32, hit_group: i16, attack_type: i32, flags: i32)` | Initializes a hit capsule attached to the given bone. |
| `fn cObjHit::set_capsule_vertical_bounds(&mut self, mut start_pos: cVec4, radius: f32, height: f32) -> bool` | Updates a vertical capsule's local start offset, radius, and height and refreshes its world bounds. |
| `fn cObjHit::init_segment(&mut self, entity: &mut Entity, mut position: cVec4, radius: f32, mut direction: cVec3, bone_idx: i32, hit_group: i16, attack_type: i32, hit_flags: u32) -> bool` | Initializes a segment hit body on `entity` from `position` along `direction` with radius `radius` and registers it in the SAP. |
| `fn cObjHit::owner_behavior_mut(&mut self) -> Option<&mut Behavior>` | Resolves the owning behavior for this hit object's entity handle, or `None` when unloaded. |
| `fn SAPAxis::insert_endpoints(&mut self, obj: &mut cObjHit)` | Inserts an object's min/max endpoints into this axis. |
| `fn SAP_CollisionManager::cull_distance_squared(&self) -> f32` | The squared cull distance configured on the collision manager. |
| `struct CollisionObjSnapshot` |  |
| `fn cObjHit::snapshot(&self) -> CollisionObjSnapshot` | Read-only snapshot of this object for inspection / visualization. |
| `struct CollisionManagerSnapshot` |  |
| `fn SAP_CollisionManager::snapshot(&self) -> CollisionManagerSnapshot` | Snapshot the manager config and every tracked collision object. |
| `fn collision_manager_snapshot() -> CollisionManagerSnapshot` | Snapshot the global SAP collision manager |
