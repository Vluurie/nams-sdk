# `nierbindings::gameext::world`

_Generated from the comments in the source._

## `nierbindings::gameext::world::animals`

Animals, riding them, and the manager that brings gone animals back.

Source: [animals.rs](../../../../nams/nierbindings/src/gameext/world/animals.rs)

| Item | What it does |
| --- | --- |
| `fn BaAnimal::is_ridden(&self) -> bool` | Whether a player rides this animal. |
| `fn BaAnimal::rider(&self) -> Option<&Pl0000>` | The player riding this animal; `None` when nobody rides it or the rider is gone. |
| `fn BaAnimal::can_be_ridden(&self) -> bool` | Whether this kind of animal can be ridden: `Baa000` and `Baa010` can, `Baa020` cannot. |
| `fn Pl0000::is_riding(&self) -> bool` | Whether this player rides an animal or another mount. |
| `fn Pl0000::mount(&self) -> Option<&BehaviorAppBase>` | The object this player rides, an animal or an enemy; `None` when not riding or once the mount is gone. |
| `fn Pl0000::ridden_animal(&self) -> Option<&BaAnimal>` | The animal this player rides; `None` when not riding, when the mount is not an animal or once it is gone. |
| `fn Pl0000::is_controlled_player(&self) -> bool` | Whether this is the player the user controls, the only one ride prompts and act events act on. |
| `fn Pl0000::ride(&mut self, animal: EntityHandle) -> bool` | Puts this player on the animal `animal` names at once, skipping the jump, when its ride prompt could be taken now: the controlled player, alive, on the ground, free to interact, not staggering or dying, not riding, within 2.3 m across the ground of the animal's root bone (times a `Baa000`'s height scale), act events running; the animal alive, unridden and rideable, whatever it is doing; false and nothing happens otherwise; can step the main RNG. |
| `fn Pl0000::dismount(&mut self) -> bool` | Gets off the mount as the interact button does: the player jumps off at the mount's back and the mount is released, an enemy mount waiting out its ride cooldown; false and nothing happens when not riding; can step the main RNG. |
| `struct AnimalRespawnRef` | Read view of the animal respawn manager, valid while the scene token is borrowed. |
| `fn AnimalRespawnRef::of(_scene: &'t Scene<'_>) -> Self` | Borrows the animal respawn manager for reading on the scene thread. |
| `fn AnimalRespawnRef::count_from(self, source: &Puid) -> u32` | How many animals spawned by `source`, a layout entry or a spawner action, the manager watches alive or waits to bring back; 0 before it starts or for an unset puid. |
| `struct AnimalRespawnMut` | Write view of the animal respawn manager, valid while the scene token is borrowed exclusively. |
| `fn AnimalRespawnMut::of(_scene: &'t mut Scene<'_>) -> Self` | Borrows the animal respawn manager for changes on the scene thread. |
| `fn AnimalRespawnMut::as_ref(&self) -> AnimalRespawnRef<'_>` | A read view that cannot outlive this write view. |
| `fn AnimalRespawnMut::forget_all(&mut self)` | Forgets every watched animal and every pending respawn: animals already gone stay gone, and living ones are not brought back once they are gone. |

## `nierbindings::gameext::world::doors`

Doors that open, close and lock.

Source: [doors.rs](../../../../nams/nierbindings/src/gameext/world/doors.rs)

| Item | What it does |
| --- | --- |
| `enum DoorState` | Phase of a door's open and close cycle. |
| `fn BehaviorDoor::door_state(&self) -> Option<DoorState>` | Phase of the door's open and close cycle; `None` before the door spawned. |
| `fn BehaviorDoor::is_open(&self) -> bool` | Whether the door is opening or open. |
| `fn BehaviorDoor::open(&mut self, instant: bool)` | Opens the door, skipping the opening animation when `instant`; nothing happens while it is opening or open, and a layout that keeps state respawns it open. |
| `fn BehaviorDoor::close(&mut self, instant: bool)` | Closes the door, skipping the closing animation when `instant`; nothing happens unless it is opening or open. |
| `fn BehaviorDoor::is_locked(&self) -> bool` | Whether the door is locked: using it then sends its locked signal instead of opening it. |
| `fn BehaviorDoor::set_locked(&mut self, locked: bool)` | Locks or unlocks the door against being used; `open` still works, and a respawn starts it unlocked. |
| `fn BehaviorAutoDoor::door_state(&self) -> Option<DoorState>` | Phase of the door's open and close cycle; `None` before the door spawned. |
| `fn BehaviorAutoDoor::is_open(&self) -> bool` | Whether the door is opening or open. |
| `fn BehaviorAutoDoor::is_locked(&self) -> bool` | Whether the door is locked; a locked door closes and stays shut whoever comes near. |
| `fn BehaviorAutoDoor::set_locked(&mut self, locked: bool, silent: bool)` | Locks or unlocks the door, skipping the lock or unlock sound when `silent`; a layout that keeps state respawns it the same way. |
| `fn BehaviorAutoDoor::is_held_open(&self) -> bool` | Whether the door is held open whoever comes near. |
| `fn BehaviorAutoDoor::set_held_open(&mut self, held_open: bool)` | Holds the door open while a character is played and it is unlocked, or releases it; a manual door still waits for a character facing it, and a respawn releases it. |

## `nierbindings::gameext::world::elevator`

Loop elevator manager views and switch controls.

Source: [elevator.rs](../../../../nams/nierbindings/src/gameext/world/elevator.rs)

| Item | What it does |
| --- | --- |
| `enum LoopElevatorFloor` | Floor index on a two-floor loop elevator. |
| `const fn LoopElevatorFloor::from_index(index: i32) -> Option<Self>` | Converts a `0` or `1` floor index into a typed floor. |
| `const fn LoopElevatorFloor::index(self) -> u8` | Numeric floor index (`0` or `1`). |
| `enum LoopElevatorAccessOutcome` | Outcome of requesting a loop elevator door switch through an entity handle. |
| `struct LoopElevatorRef` | Read view of the active loop elevator manager, valid while the `Scene` token is borrowed. |
| `fn LoopElevatorRef::get(_scene: &'t Scene<'_>) -> Option<Self>` | Returns a read view when a loop elevator cage is currently bound. |
| `fn LoopElevatorRef::state(self) -> i32` | Raw state machine value of the active loop elevator. |
| `fn LoopElevatorRef::elevator_id(self) -> i32` | Identifier selecting the active loop elevator route. |
| `fn LoopElevatorRef::current_floor(self) -> Option<LoopElevatorFloor>` | Floor currently occupied by the cage, if valid. |
| `fn LoopElevatorRef::is_locked(self) -> bool` | Whether both loop elevator doors are currently locked. |
| `fn LoopElevatorRef::is_player_riding(self) -> bool` | Whether the active trip is carrying the player inside the cage. |
| `fn LoopElevatorRef::cage_handle(self) -> Option<EntityHandle>` | Bound cage entity handle, if present. |
| `fn LoopElevatorRef::door_handle(self, floor: LoopElevatorFloor) -> Option<EntityHandle>` | Bound door entity handle for `floor`, if present. |
| `fn LoopElevatorRef::is_door_open(self, floor: Option<LoopElevatorFloor>) -> bool` | Whether the door on `floor` (or either floor when `None`) is open. |
| `fn LoopElevatorRef::door_floor_for(self, handle: EntityHandle) -> Option<LoopElevatorFloor>` | Floor associated with `handle` when it matches one of the bound doors. |
| `struct LoopElevatorMut` | Write view of the active loop elevator manager, valid while the `Scene` token is borrowed exclusively. |
| `fn LoopElevatorMut::get(scene: &'t mut Scene<'_>) -> Option<Self>` | Returns a write view when a loop elevator cage is currently bound. |
| `fn LoopElevatorMut::as_ref(&self) -> LoopElevatorRef<'_>` | A read view that cannot outlive this write view. |
| `fn LoopElevatorMut::press_outside_switch(&mut self, floor: LoopElevatorFloor) -> bool` | Triggers the outside call switch for `floor` when the elevator is unlocked and ready. |
| `fn LoopElevatorMut::press_inside_switch(&mut self, floor: LoopElevatorFloor) -> bool` | Triggers the inside departure switch for `floor` when the door is open there. |
| `fn LoopElevatorMut::access_door(&mut self, handle: EntityHandle) -> LoopElevatorAccessOutcome` | Triggers the outside switch matching bound door `handle`. |
| `fn LoopElevatorMut::lock(&mut self)` | Locks both bound doors of the active loop elevator. |
| `fn LoopElevatorMut::unlock(&mut self)` | Unlocks both bound doors of the active loop elevator. |
| `fn LoopElevatorMut::start_tower_ascent(&mut self)` | Starts the tower ascent transition on the active loop elevator. |

## `nierbindings::gameext::world::gad_area`

Graphic adjust areas: where a room's look changes.

Source: [gad_area.rs](../../../../nams/nierbindings/src/gameext/world/gad_area.rs)

| Item | What it does |
| --- | --- |
| `const PRIM_TYPE_HEXAHEDRON` |  |
| `struct Hexahedron` |  |
| `fn PrimAtHexahedron::read_volume(&self) -> Hexahedron` |  |
| `fn PrimAtHexahedron::write_volume(&mut self, volume: &Hexahedron)` |  |
| `fn PrimAtHexahedron::refresh_edge_cache(&mut self)` |  |
| `fn PrimAtHexahedron::translate(&mut self, delta: cVec3)` |  |
| `fn PrimAtHexahedron::contains(&self, x: f32, y: f32, z: f32) -> bool` |  |
| `fn PrimAtHexahedron::center(&self) -> cVec3` |  |
| `fn GraphicAdjustInfo::name(&self) -> String` |  |
| `fn GraphicAdjustInfo::has_name(&self, name: &CStr) -> bool` |  |
| `fn GraphicAdjustInfo::contains_point(&self, point: &mut cVec4) -> bool` |  |
| `fn GraphicAdjustInfo::hexahedron(&self) -> Option<&PrimAtHexahedron>` |  |
| `fn GraphicAdjustInfo::hexahedron_mut(&mut self) -> Option<&mut PrimAtHexahedron>` |  |
| `fn MapFilter::graphic_adjust_infos(&self) -> Vec<&'static mut GraphicAdjustInfo>` |  |
| `fn MapFilter::remove_graphic_adjust_infos(&mut self, name: &CStr) -> usize` |  |
| `fn MapFilter::find_graphic_adjust_info(&self, name: &CStr) -> Option<&'static mut GraphicAdjustInfo>` |  |
| `fn MapFilter::acquire(room_id: i32) -> Option<&'static mut MapFilter>` | Takes a reference on the filter slot of `room_id`, claiming a free slot when the room has none yet; `None` when all 16 slots are taken. |
| `fn MapFilter::set_filter(&mut self, name: &CStr, suspend: bool)` | Suspends or unsuspends every `GraphicAdjustInfo` of this room named `name`. |
| `struct GraphicAdjustIter` | Iterator over the active `GraphicAdjustInfo` entries owned by a room filter slot. |
| `struct MapFilterRef` | Read view of an occupied room filter slot, valid while the scene token is borrowed. |
| `fn MapFilterRef::of(_scene: &'t Scene<'_>, room_id: i32) -> Option<Self>` | Borrows the active filter slot for `room_id`, if occupied. |
| `fn MapFilterRef::all(_scene: &'t Scene<'_>) -> impl Iterator<Item = Self>` | Iterates read views of every occupied room filter slot. |
| `fn MapFilterRef::room_id(self) -> i32` | Room id owned by this slot. |
| `fn MapFilterRef::state(self) -> Option<RoomLoadState>` | Current loading state of this room slot. |
| `fn MapFilterRef::ref_count(self) -> i32` | Active reference count holding this room slot loaded. |
| `fn MapFilterRef::entries(self) -> GraphicAdjustIter<'t>` | Iterates the active graphic adjust entries of this room slot. |
| `fn MapFilterRef::has_filter(self, name: &CStr) -> bool` | Whether any graphic adjust entry in this room matches `name`. |
| `fn MapFilterRef::is_filter_suspended(self, name: &CStr) -> Option<bool>` | Whether every graphic adjust entry named `name` is suspended; `None` when none match. |
| `struct MapFilterMut` | Write view of an occupied room filter slot, valid while the scene token is borrowed exclusively. |
| `fn MapFilterMut::of(_scene: &'t mut Scene<'_>, room_id: i32) -> Option<Self>` | Borrows the active filter slot for `room_id` for mutation, if occupied. |
| `fn MapFilterMut::as_ref(&self) -> MapFilterRef<'_>` | A read view that cannot outlive this write view. |
| `fn MapFilterMut::set_filter(&mut self, name: &CStr, suspend: bool)` | Suspends or unsuspends every graphic adjust entry of this room named `name`. |
| `fn MapFilterMut::remove_filters(&mut self, name: &CStr) -> usize` | Removes every graphic adjust entry of this room named `name` and returns the count removed. |
| `fn loaded_map_filters() -> Vec<&'static mut MapFilter>` |  |
| `fn find_map_filter(room_id: i32) -> Option<&'static mut MapFilter>` |  |

## `nierbindings::gameext::world::gad_xml`

A room's look on its way back to a `.gad` file.

Source: [gad_xml.rs](../../../../nams/nierbindings/src/gameext/world/gad_xml.rs)

| Item | What it does |
| --- | --- |
| `fn WTBLinkedList::room_texture(&mut self, prefix: &str, room: u32, id: u32) -> Option<&'static mut cTexture>` | The GAD texture `<prefix>_r<room>_<id>` from the bank of `room`, then from any other loaded room's bank. |
| `fn WTBLinkedList::core_texture(&mut self, prefix: &str, id: u32) -> Option<&'static mut cTexture>` | The GAD texture `<prefix>_Core_<id>` from the core bank, which the looks a script sets read from. |
| `fn WTBLinkedList::holds(&self, texture: *const cTexture) -> bool` | Whether one of the loaded banks still hands out `texture`. Compares addresses only, so a texture that was freed together with its bank can be checked. |
| `fn GadManager::filter_mode() -> FILTER_MODE` |  |
| `fn GadManager::core_light_data(&self) -> &cLightDataMinimum` |  |
| `fn GadManager::unknown_0x44(&self) -> i32` |  |
| `fn GadManager::find_filter_work(&mut self, filter_no: i32) -> Option<&'static mut FilterWork>` |  |
| `fn GadManager::find_shadow_param(&mut self, filter_no: i32) -> Option<&'static mut cShadowParam>` |  |
| `fn GadManager::filter_work_ids(&mut self) -> Vec<i32>` |  |
| `fn GadManager::find_dof_work(&mut self, filter_no: i32) -> Option<&'static mut cDofWork>` |  |
| `fn GadManager::add_dof_work(&mut self, work: &cDofWork) -> bool` | Stores a copy of `work` in the DoF entry list the way `GadManager::ReadFile` stores a file's `DOF` section: takes the first free entry, gives it the `cDofWork` vtable and links it in front of the list's tail. `false` when no entry is free. |
| `fn current_filter_work() -> &'static mut FilterWork` |  |
| `fn current_shadow_param() -> &'static mut cShadowParam` |  |
| `fn current_dof_work() -> &'static mut cDofWork` |  |
| `fn FilterWork::filter_xml(&self) -> String` |  |
| `fn FilterWork::fog_xml(&self) -> String` |  |
| `fn cShadowParam::to_xml(&self) -> String` |  |
| `fn cDofWork::to_xml(&self) -> String` |  |
| `fn indent_light_xml(xml: &str) -> String` |  |
| `fn compose_gad_xml(no: i32, sections: &[&str]) -> String` |  |
| `fn rendered_filter_work() -> &'static mut FilterWork` |  |
| `fn current_gad_xml_with_light(no: i32, light_xml: &str) -> String` |  |
| `fn current_gad_xml(no: i32) -> String` |  |

## `nierbindings::gameext::world::high_map_controller`

The map controller: the ring of grids kept loaded around the player.

Source: [high_map_controller.rs](../../../../nams/nierbindings/src/gameext/world/high_map_controller.rs)

| Item | What it does |
| --- | --- |
| `fn GridFileInfo::clear_for_reuse(&mut self)` | Returns the file info to its unused state. The list links are left alone. |
| `fn GridFileInfo::has_collision_file(&self) -> bool` |  |
| `fn GridFileInfo::has_layout_file(&self) -> bool` |  |
| `fn MapGridInfo::file_info(&self) -> Option<&GridFileInfo>` | Active streaming file record bound to this grid slot, if any. |
| `fn MapGridInfo::file_info_mut(&mut self) -> Option<&mut GridFileInfo>` |  |
| `fn MapGridInfo::map_instance_mut(&mut self) -> Option<&mut BehaviorScr>` |  |
| `fn MapControllerInner::pool_index(&self, info: &GridFileInfo) -> i32` | Index of `info` in the file-info pool, -1 when it is not pool memory. The index doubles as the heap slot the grid's files are loaded into. |
| `fn MapControllerInner::find_file_info(&mut self, grid_id: i32) -> Option<&mut GridFileInfo>` | The active file info that streams `grid_id`, if any. |
| `fn MapControllerInner::acquire_file_info(&mut self, grid_id: i32) -> Option<&mut GridFileInfo>` | Pops an unused file info, binds it to `grid_id` and links it in front of the active list. `None` when every pool entry is in use. |
| `fn cMapControllerBase::max_count(&self) -> i32` | Number of grid slots configured in this controller. |
| `fn cMapControllerBase::is_active(&self) -> bool` | Whether this controller accepts grid updates. |
| `fn cMapControllerBase::grid_infos(&self) -> &[MapGridInfo]` | Slice of grid slots up to `max_count`, or empty when unallocated. |
| `fn cMapControllerBase::grid_infos_mut(&mut self) -> &mut [MapGridInfo]` | Mutable slice of grid slots up to `max_count`, or empty when unallocated. |
| `fn cHighMapController::max_count(&self) -> i32` | Number of slots in this controller. |
| `fn cHighMapController::is_active(&self) -> bool` | Whether the controller currently accepts grid updates. |
| `fn cHighMapController::grid_infos(&self) -> &[MapGridInfo]` | Slot array. Length = `max_count`. Empty if the underlying `grid_infos` pointer is null. |
| `fn cHighMapController::grid_infos_mut(&mut self) -> &mut [MapGridInfo]` |  |
| `fn cHighMapController::invalidate_spawn(&mut self)` | Resets the spawn-initiated flag — engine re-runs the spawn pass. |
| `fn cHighMapController::lod_slots(&self) -> &[cLodSlot; 7]` |  |
| `fn cHighMapController::slot_index(&self, grid: &MapGridInfo) -> Option<usize>` |  |
| `fn cHighMapController::grid_ready(&mut self, grid_id: i32) -> bool` |  |
| `fn cHighMapController::has_loaded_grid(&self, grid: u32) -> bool` |  |
| `fn grid_active(grid: u32) -> bool` |  |
| `fn set_map_system_enabled(enabled: bool) -> bool` | Requests the map grid system on or off; `false` while a previous request is still pending. |
| `struct LoadedGrid` | Snapshot of one active high-detail map grid slot. |
| `fn loaded_grids(_scene: &Scene<'_>) -> Vec<LoadedGrid>` | Active and pending slots in the high-detail map controller. |
| `fn map_streaming_enabled(_scene: &Scene<'_>) -> bool` | Whether automatic distance-based map grid streaming is enabled. |
| `fn map_loader_idle(_scene: &Scene<'_>) -> bool` | Whether the map chunk loader has no pending reset, load, or unload in flight. |
| `fn request_grid(_scene: &mut Scene<'_>, slot: usize, grid_id: i32, position: cVec3) -> bool` | Requests `grid_id` into high-detail slot `slot` at `position` while streaming is disabled. |
| `fn release_grid(_scene: &mut Scene<'_>, slot: usize) -> bool` | Clears the desired grid in high-detail slot `slot` while streaming is disabled. |
| `fn grid_is_ready(_scene: &mut Scene<'_>, grid_id: i32) -> bool` | Whether `grid_id` is loaded in the high-detail controller with its layout, room filter, and effects ready. |

## `nierbindings::gameext::world::ladders`

The ladder manager and the ladders it knows.

Source: [ladders.rs](../../../../nams/nierbindings/src/gameext/world/ladders.rs)

| Item | What it does |
| --- | --- |
| `struct LaddersRef` | Read view of the ladder manager, valid while the scene token is borrowed. |
| `fn LaddersRef::of(_scene: &'t Scene<'_>) -> Option<Self>` | Borrows the ladder manager on the scene thread; `None` before the scene allocates it or after the scene frees it. |
| `fn LaddersRef::handles(self) -> impl Iterator<Item = EntityHandle>` | Handles of the ladders that registered when they spawned, at most 256; a destroyed ladder stays listed until the next climb check drops it. |
| `fn LaddersRef::ladders(self) -> impl Iterator<Item = &'t BehaviorLadder>` | Registered ladders that are still alive. |

## `nierbindings::gameext::world::loaded_rooms`

Loaded rooms and room id lookups.

Source: [loaded_rooms.rs](../../../../nams/nierbindings/src/gameext/world/loaded_rooms.rs)

| Item | What it does |
| --- | --- |
| `enum RoomLoadState` | Where a room of the room table stands in loading. |
| `struct LoadedRoom` | One taken slot of the room table. |
| `const fn LoadedRoom::stage(&self) -> i32` | Number of the `st` folder the room's archive lies in: the room id above its low 8 bits. |
| `fn loaded_rooms(_scene: &Scene<'_>) -> Vec<LoadedRoom>` | Rooms of the room table in slot order, at most 16; empty slots are left out. |
| `fn room_for_grid(_scene: &Scene<'_>, grid_nr: i32) -> i32` | Room id belonging to `grid_nr` in the active phase group. |
| `fn current_room(_scene: &Scene<'_>) -> u32` | Room id at the player's current position, or 0 when unavailable. |
| `fn is_room_filter_active(_scene: &Scene<'_>, room_id: i32) -> bool` | Whether `room_id` occupies a slot in the room filter table. |
| `fn is_global_room_active(_scene: &Scene<'_>, room_id: u32) -> bool` | Whether `room_id` is listed in the global room token group. |
| `fn room_no_from_grid_nr(grid_nr: i32) -> i32` | Room id belonging to `grid_nr` in the current phase group. |
| `fn get_current_room_no() -> u32` | Room id at the player's current position, or 0 when unavailable. |
| `fn room_filter_active(room_id: i32) -> bool` | Whether `room_id` currently occupies a slot in the room filter table. |
| `fn global_room_active(room_id: u32) -> bool` | Whether `room_id` is currently listed in `HapGroupGlobalRoom`. |

## `nierbindings::gameext::world::map`

The map: grids and how one is loaded.

Source: [map.rs](../../../../nams/nierbindings/src/gameext/world/map.rs)

| Item | What it does |
| --- | --- |
| `const DISTANCE_BETWEEN_MAP_CHUNKS` | Distance from a hex tile center to the midpoint of an edge, in meters. |
| `struct GridTile` | One hexagonal map grid tile with its BCD `(q, r)`, packed grid number, and world center. |
| `const fn hex_literal_to_decimal(mut value: i32) -> i32` | Decodes a BCD-encoded grid coordinate (e.g. `0x13` -> `13`). |
| `const fn decimal_literal_to_hex(value: i32) -> i32` | Encodes a linear decimal grid coordinate into BCD (e.g. `13` -> `0x13`). |
| `const fn grid_has_layout(grid_nr: i32) -> bool` | Whether a grid carries layout data (`wd2` and `wd4` have none). |
| `const fn GridTile::q(&self) -> i32` | BCD-encoded `q` coordinate. |
| `const fn GridTile::r(&self) -> i32` | BCD-encoded `r` coordinate. |
| `const fn GridTile::center(&self) -> cVec3` | World-space center of this tile. |
| `const fn GridTile::grid_nr(&self) -> u32` | Packed grid number including layer nibble and BCD coordinates. |
| `const fn GridTile::new(room_nr: u32, center: cVec3) -> Self` | Builds a tile from its packed grid number and explicit world center. |
| `const fn GridTile::center_for_coords(q: i32, r: i32) -> cVec3` | World center of the hex grid at linear axial coordinates `(q, r)`. |
| `const fn GridTile::coords(&self) -> (i32, i32)` | Linear axial coordinates `(q, r)` decoded from the BCD fields. |
| `fn GridTile::from_coords(q: i32, r: i32, lowres: bool) -> Self` | Grid tile at linear axial coordinates `(q, r)` for the active phase. |
| `const fn GridTile::from_grid_nr(grid_nr: u32) -> Self` | Grid tile decoded from `grid_nr` with its computed hex world center. |
| `fn GridTile::neighbors(&self, lowres: bool) -> [GridTile; 6]` | The six adjacent hex tiles around this tile for the active phase. |
| `fn GridTile::ring(&self, radius: i32, lowres: bool) -> Vec<GridTile>` | All hex tiles at exact hex distance `radius` from this tile (`radius == 0` returns `[self]`). |
| `const fn GridTile::has_layout(&self) -> bool` | Whether this tile's layer carries layout data. |
| `fn GridTile::get_dat_path(&self) -> String` | Archive path `wd<layer>\g<grid_nr>.dat`. |
| `fn GridTile::get_dtt_path(&self) -> String` | Archive path `wd<layer>\g<grid_nr>.dtt`. |
| `fn GridTile::layout<'t>(&self, scene: &'t Scene<'_>) -> Option<LayoutSlotRef<'t>>` | Read view of the resident layout slot bound to this tile, if any. |

## `nierbindings::gameext::world::movable_block`

Blocks a character pushes and pulls.

Source: [movable_block.rs](../../../../nams/nierbindings/src/gameext/world/movable_block.rs)

| Item | What it does |
| --- | --- |
| `fn BehaviorMovableBlock::is_falling(&self) -> bool` | Whether the block drops after a push took it over an edge; it rests again once it lands. |
| `fn BehaviorMovableBlock::is_held_by(&self, character: &Pl0000) -> bool` | Whether `character` holds this block to push or pull it. |
| `fn BehaviorMovableBlock::move_to(&mut self, position: &cVec3) -> bool` | Moves the block to the world position `position` at its next update and stores it in its layout state, so a respawn starts there too; false while it falls or when its layout keeps no state. |

## `nierbindings::gameext::world::notice_area`

Active notice area sphere inspection, queries, and registration.

Source: [notice_area.rs](../../../../nams/nierbindings/src/gameext/world/notice_area.rs)

| Item | What it does |
| --- | --- |
| `const NOTICE_AREA_SLOT_COUNT` | Total number of slots in the notice area pool. |
| `struct NoticeAreaSnapshot` | Owned snapshot of an active notice area slot. |
| `struct NoticeAreaRef` | Read view of an active notice area slot, valid while the `Scene` token is borrowed. |
| `fn NoticeAreaRef::index(self) -> usize` | Pool index of this notice area slot. |
| `fn NoticeAreaRef::owner(self) -> Option<EntityHandle>` | Owner entity handle of this notice area, if non-zero. |
| `fn NoticeAreaRef::flags(self) -> NoticeAreaFlags` | Effect bitflags emitted by this notice area. |
| `fn NoticeAreaRef::base_pos(self) -> cVec3` | Base position stored at registration. |
| `fn NoticeAreaRef::world_pos(self) -> cVec3` | Resolved world-space center tested during overlap queries. |
| `fn NoticeAreaRef::radius(self) -> f32` | Sphere radius of this notice area. |
| `fn NoticeAreaRef::duration(self) -> f32` | Remaining active duration in seconds. |
| `fn NoticeAreaRef::delay(self) -> f32` | Remaining startup delay in seconds. |
| `fn NoticeAreaRef::is_attached(self) -> bool` | Whether this notice area tracks an attached object or bone. |
| `fn NoticeAreaRef::attach_parts_no(self) -> Option<i32>` | Attached bone part identifier, or `None` when using the root transform. |
| `fn NoticeAreaRef::attach_offset(self) -> cVec3` | Local attachment offset vector. |
| `fn NoticeAreaRef::snapshot(self) -> NoticeAreaSnapshot` | Copies this active notice area into an owned snapshot. |
| `struct NoticeAreaManagerRef` | Read view of the notice area manager, valid while the `Scene` token is borrowed. |
| `fn NoticeAreaManagerRef::get(_scene: &'t Scene<'_>) -> Option<Self>` | Returns a read view when the notice area manager is allocated and initialized. |
| `fn NoticeAreaManagerRef::slot(self, index: usize) -> Option<NoticeAreaRef<'t>>` | Returns an active notice area at `index`, or `None` if inactive or out of range. |
| `fn NoticeAreaManagerRef::active_areas(self) -> impl Iterator<Item = NoticeAreaRef<'t>>` | Iterates over all currently active notice areas. |
| `fn NoticeAreaManagerRef::active_count(self) -> usize` | Number of currently active notice areas. |
| `fn NoticeAreaManagerRef::query_flags(self, mut pos: cVec3, radius: f32) -> NoticeAreaFlags` | Returns the combined flags of all active notice areas overlapping the sphere `(pos, radius)`. |
| `struct NoticeAreaManagerMut` | Write view of the notice area manager, valid while the `Scene` token is borrowed exclusively. |
| `fn NoticeAreaManagerMut::get(scene: &'t mut Scene<'_>) -> Option<Self>` | Returns a write view when the notice area manager is allocated and initialized. |
| `fn NoticeAreaManagerMut::as_ref(&self) -> NoticeAreaManagerRef<'_>` | A read view that cannot outlive this write view. |
| `fn NoticeAreaManagerMut::register(&mut self, owner: EntityHandle, mut pos: cVec3, radius: f32, flags: NoticeAreaFlags, duration: f32, delay: f32) -> bool` | Registers a world-space notice area owned by `owner` and initializes its world position. |
| `fn NoticeAreaManagerMut::register_attached(&mut self, owner: EntityHandle, mut pos: cVec3, radius: f32, flags: NoticeAreaFlags, duration: f32, delay: f32, parts_no: Option<i32>, mut offset: cVec3, mut rotation: cVec3) -> bool` | Registers a notice area attached to `owner` (or one of its bone parts) and initializes its world position. |
| `fn NoticeAreaManagerMut::clear_all(&mut self)` | Clears all active notice areas from the pool. |

## `nierbindings::gameext::world::scrollmovemanagerext`

Source: [scrollmovemanagerext.rs](../../../../nams/nierbindings/src/gameext/world/scrollmovemanagerext.rs)

| Item | What it does |
| --- | --- |
| `fn ScrollMoveManagerImplement::update(&mut self)` | Per-frame update — rotates the Bunker geometry around the player. |
| `fn ScrollMoveManagerImplement::is_enabled(&mut self) -> bool` | The master gate; everything bails out when this is 0. |
| `fn ScrollMoveManagerImplement::start(&mut self, player: &mut Entity, bg: &mut cObj)` | Binds the manager to a player and seeds the bg array with `bg`. |
| `fn ScrollMoveManagerImplement::add_bg_object(&mut self, bg: &mut cObj)` | Appends a background object. Requires the manager to already be enabled. |
| `fn ScrollMoveManagerImplement::reset(&mut self)` | Clears the enable flag, the player handle and the bg array. |
| `fn ScrollMoveManagerImplement::camera_pos(&mut self) -> cVec4` |  |
| `fn ScrollMoveManagerImplement::bg_matrix(&mut self) -> Option<Matrix4x4f>` | Matrix of the first live background object, or `None` when there is none. |
| `fn ScrollMoveManagerImplement::set_camera_euler(&mut self, euler: &mut cVec4)` | Pushes euler angles to the global camera. |
| `fn ScrollMoveManagerImplement::set_player_handle(&mut self, handle: EntityHandle)` | Repoint the manager at a different player entity. |

## `nierbindings::gameext::world::set_item`

Source: [set_item.rs](../../../../nams/nierbindings/src/gameext/world/set_item.rs)

| Item | What it does |
| --- | --- |
| `fn BehaviorSetItem::on_pickup(&mut self)` |  |
| `fn BehaviorSetItem::pick(&mut self)` | Starts the player pickup flow for this set item. |
| `fn BehaviorDropItem::enter_picked_up_state(&mut self)` | Moves the item into the picked-up animation state. |

## `nierbindings::gameext::world::world_items`

Items lying in the world.

Source: [world_items.rs](../../../../nams/nierbindings/src/gameext/world/world_items.rs)

| Item | What it does |
| --- | --- |
| `fn BehaviorSetItem::is_locked(&self) -> bool` | Whether the pickup is locked: no prompt and no auto-collect while set. |
| `fn BehaviorSetItem::set_locked(&mut self, locked: bool)` | Locks or unlocks the pickup. |
| `fn BehaviorSetItem::is_pickup_disabled(&self) -> bool` | Whether picking up is switched off for this item, as it is for feed items. |
| `fn BehaviorSetItem::scan_effect_time_left(&self) -> f32` | Seconds of game time the scanner reveal effect still runs. |
| `fn BehaviorSetItem::reveal_for(&mut self, seconds: f32)` | Runs the scanner reveal effect for `seconds` of game time, at least 0. |
| `fn BehaviorSetItem::enter_picked_up_state(&mut self)` | Moves the pickup into its picked-up state; does nothing while picking up is switched off. |
| `fn BehaviorDropItem::drop_item_id(&self) -> EItemId` | Item this drop grants when collected. |
| `fn BehaviorDropItem::set_drop_item_id(&mut self, item: EItemId)` | Sets the item this drop grants when collected. |
| `fn BehaviorDropItem::was_picked_up(&self) -> bool` | Whether a player collected this drop. |
| `fn BehaviorItem::source(&self) -> EntityHandle` | Handle of the object this item was dropped from, kept from the moment the drop was spawned; empty for an item that was not spawned as a drop. |
| `fn BehaviorDrop::vanish_time_left(&self) -> f32` | Seconds of game time until the drop fades out; it counts down only while the drop idles. |
| `fn BehaviorDrop::set_vanish_time_left(&mut self, seconds: f32)` | Sets the seconds of game time until the drop fades out, at least 0. |
| `struct DropRoll` | One roll of an enemy's drop table. |
| `fn roll_enemy_drops(_scene: &Scene<'_>, enemy: &mut BehaviorAppBase) -> Option<DropRoll>` | Rolls the drop table row of `enemy`, with the played character's drop rate chip counted in, and spawns or grants nothing; `None` when no row matches the enemy or no character is played; steps the main RNG once per roll. |
| `fn spawn_drop_item(_scene: &mut Scene<'_>, item: EItemId, source: &mut BehaviorAppBase) -> bool` | Spawns a drop of `item` at `source`; false only for an invalid item id, true even when nothing spawned; for an enemy on a shooting path `item` is ignored: the call steps the main RNG and one time in six spawns object 0x70010 at the enemy instead. |
