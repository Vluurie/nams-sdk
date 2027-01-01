# `nierbindings::gameext::world`

_Generated from the comments in the source._

## `nierbindings::gameext::world::access_points`

Access point and transporter interaction controls.

Source: [access_points.rs](../../../../nams/nierbindings/src/gameext/world/access_points.rs)

| Item | What it does |
| --- | --- |
| `enum TransporterState` | Active state of a `BehaviorTransporterBa` access point. |
| `fn BehaviorLibraryAccessPoint::can_interact(&self) -> bool` | Whether this library access point is active and open for interaction. |
| `fn BehaviorLibraryAccessPoint::target_handle(&self) -> Option<EntityHandle>` | Handle of the entity currently linked to this library access point, or `None` when unset. |
| `fn BehaviorTransporterBa::request_activate(&mut self)` | Requests activation of this transporter access point. |
| `fn BehaviorTransporterBa::clear_activate_request(&mut self)` | Clears any pending activation request on this transporter access point. |
| `fn BehaviorTransporterBa::transporter_state(&self) -> Option<TransporterState>` | Current transporter state machine phase, or `None` for another state. |
| `fn BehaviorTransporterBa::is_jammed(&self) -> bool` | Whether the jammed barrier effect is currently shown on this access point. |
| `fn BehaviorTransporterBa::is_marker_shown(&self) -> bool` | Whether the unlocked fast-travel marker effect is currently shown on this access point. |
| `fn BehaviorTransporterBa::location_name(&self) -> Option<String>` | Fast-travel codename of this access point, or `None` when empty. |
| `fn BehaviorTransporterBa::is_unlocked(&self, _scene: &Scene<'_>) -> bool` | Whether this access point's fast-travel location is unlocked in the active save. |
| `fn BehaviorTransporterBa::is_ready_to_unlock(&mut self, _token: &impl CanPlay) -> bool` | Whether this access point's fast-travel entry is ready to be unlocked. |
| `fn BehaviorTransporterBa::is_access_prompt_skipped(&self) -> bool` | Whether the access interaction prompt is skipped on this access point. |
| `fn BehaviorTransporterBa::set_skip_access_prompt(&mut self, skip: bool)` | Sets whether the access interaction prompt is skipped on this access point. |
| `fn BaAccess::is_initially_disabled(&self) -> bool` | Whether this access point starts disabled until enabled by an event. |
| `fn BaAccess::access_icon_type(&self) -> i32` | Interaction prompt icon type configured on this access point. |
| `fn Ba2014::owner_handle(&self) -> Option<EntityHandle>` | Entity handle of the actor this prop is attached to, or `None` when unset. |
| `fn Ba2014::attach_bone_index(&self) -> i32` | Bone index on the owning actor to which this prop attaches. |
| `fn Ba2014::is_dq_box_mode(&self) -> bool` | Whether this prop is operating in locked box mode. |
| `fn Ba2014::is_padlock_removed(&self) -> bool` | Whether the padlock on this prop has been removed. |
| `fn Ba2014::prev_state(&self) -> AnimationState` | Animation state recorded on this prop during the previous update. |
| `fn BehaviorBeltConveyor::conveyor_velocity(&self) -> cVec3` | World-space surface velocity vector imparted by this belt conveyor. |
| `fn BehaviorBeltConveyor::conveyor_speed(&self) -> f32` | Scalar travel speed of this belt conveyor. |
| `fn BehaviorTransporter::bunker_puid(&self) -> &Puid` | PUID of the bunker destination associated with this transporter. |
| `fn BehaviorTransporter::jump_to_matrix_puid(&self) -> &MatrixPuid` | Matrix PUID of the teleport destination associated with this transporter. |

## `nierbindings::gameext::world::animals`

Animals, riding them, and the manager that brings gone animals back.

Source: [animals.rs](../../../../nams/nierbindings/src/gameext/world/animals.rs)

| Item | What it does |
| --- | --- |
| `fn BaAnimal::is_ridden(&self) -> bool` | Whether a player rides this animal. |
| `fn BaAnimal::rider(&self) -> Option<&Pl0000>` | The player riding this animal; `None` when nobody rides it or the rider is gone. |
| `fn BaAnimal::can_be_ridden(&self) -> bool` | Whether this kind of animal can be ridden: `Baa000` and `Baa010` can, `Baa020` cannot. |
| `fn BaAnimal::level(&self) -> i32` | Configured level of this animal. |
| `fn BaAnimal::threat_pos(&self) -> cVec3` | Last recorded threat world position tracked by this animal. |
| `fn BaAnimal::is_feed_interact_active(&self) -> bool` | Whether this animal is currently interacting with a placed feed item. |
| `fn BaAnimal::feed_item_pos(&self) -> cVec3` | World position of the currently tracked feed item. |
| `fn BaAnimal::clear_ride_interaction_target(&mut self, _scene: &mut Scene<'_>)` | Releases any active feed or ride interaction target from the player item manager and resets target fields. |
| `fn BaAnimal::spawn_footstep_particles(&mut self, _scene: &mut Scene<'_>, kind: i32)` | Emits footstep particles for active foot sequence flags using terrain `kind`. |
| `fn BaAnimal::spawn_footstep_particle(&mut self, _scene: &mut Scene<'_>, call_id: i32, bone_id: i32, floor_attribute: u32, socket: &mut ParticleSocket)` | Spawns one footstep particle `call_id` at `bone_id` for `floor_attribute` into `socket`. |
| `fn BaAnimal::apply_damage_hit(&mut self, _scene: &mut Scene<'_>, hit: &mut cDmgHitWk, show_hud: bool) -> bool` | Applies `hit` damage to this animal, optionally showing HUD feedback, and returns whether damage was applied. |
| `fn BaAnimal::should_ignore_damage_from(&self, _scene: &Scene<'_>, hit: &cDmgHitWk) -> bool` | Whether incoming `hit` should be ignored by this animal. |
| `fn BaAnimal::dismount_rider(&mut self, _scene: &mut Scene<'_>) -> bool` | Dismounts any active rider from this rideable animal, returning `false` when unridden or unrideable. |
| `fn BaAnimal::is_grounded(&self) -> bool` | Whether this animal is standing on the ground. |
| `fn BaAnimal::velocity(&self) -> cVec3` | Current linear velocity vector of this animal. |
| `fn BaAnimal::set_velocity(&mut self, velocity: cVec3)` | Sets the linear velocity vector of this animal. |
| `fn BaAnimal::is_gravity_disabled(&self) -> bool` | Whether gravity simulation is currently disabled on this animal. |
| `fn BaAnimal::set_gravity_disabled(&mut self, disabled: bool)` | Enables or disables gravity simulation on this animal. |
| `fn BaAnimal::mesh_fade_alpha(&self) -> f32` | Current mesh fade alpha applied to this animal. |
| `fn Baa000::start_flee_from(&mut self, threat_pos: cVec3) -> bool` | Starts fleeing away from `threat_pos`, stepping the shared RNG once; returns false when `threat_pos` is not finite. |
| `fn Baa000::init_corpse_state(&mut self)` | Transitions this boar into its corpse state, clearing ride interaction and updating animations. |
| `fn Baa000::is_threat_in_view_range(&mut self, _scene: &Scene<'_>) -> bool` | Refreshes the nearest player or buddy threat handle and reports whether it lies within the 120-degree front cone, 3 world units vertically, and 15 world units distance. |
| `fn Baa000::set_escape_pos(&mut self, pos: cVec3) -> bool` | Sets this boar's scripted escape destination `pos` and enters its escape state; false when `pos` is not finite. |
| `fn Baa000::set_prowl(&mut self)` | Enables prowl mode on this boar and resets it to its neutral state. |
| `fn Baa000::turn_toward_point(&mut self, target: cVec3, rate: f32, max_step: f32) -> bool` | Rotates this boar's yaw toward `target` using `rate` and `max_step` radians; false when any input is not finite. |
| `fn Baa000::find_safe_flee_position(&mut self, _scene: &Scene<'_>, start_pos: cVec3, dir: cVec3) -> Option<cVec3>` | Raycasts 15 world units along `dir` from `start_pos` (recursing if blocked) to find a safe flee destination; `None` on non-finite inputs or failure. |
| `fn Baa010::set_move_target(&mut self, target: cVec3) -> bool` | Sets this moose's movement destination to `target` and rolls a fresh idle duration (250..320 frames) via RNG; false when `target` is not finite. |
| `fn Baa010::dismount_rider(&mut self, _scene: &mut Scene<'_>)` | Dismounts any rider from this moose and runs moose-specific dismount cleanup. |
| `fn Baa010::apply_ridden_velocity(&mut self, speed: f32, instant: bool, fast_damp: bool) -> bool` | Applies forward ridden velocity at `speed` with optional immediate speed snap or fast damping; false when `speed` is not finite. |
| `fn Baa000::apply_ridden_velocity(&mut self, speed: f32, instant: bool, fast_damp: bool) -> bool` | Applies forward ridden velocity at `speed` with optional immediate speed snap or fast damping; false when `speed` is not finite. |
| `fn Baa020::is_flock_leader(&self) -> bool` | Whether this bird acts as the leader of its flock. |
| `fn Baa020::flock_member_count(&self) -> usize` | Number of flock members configured on this bird leader, clamped to the handle array length. |
| `fn Baa020::flock_handles(&self) -> &[EntityHandle]` | Slice of registered flock member handles tracked by this bird leader. |
| `fn Baa020::fly_speed(&self) -> f32` | Current flight speed of this bird. |
| `fn Baa020::fly_direction(&self) -> cVec3` | Current world-space flight direction vector of this bird. |
| `fn Baa020::fly_curve_progress(&self) -> f32` | Normalized progress along this bird's flight route curve. |
| `fn Baa020::route_puid(&self) -> Puid` | Route action identifier followed by this bird. |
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
| `fn AnimalRespawnMut::register_tracked(&mut self, handle: EntityHandle) -> bool` | Registers `handle` with the animal respawn manager when it resolves to a `BaAnimal`, returning `true` if tracked. |
| `fn BehaviorFish::anchor_entity_handle(&self) -> Option<EntityHandle>` | Anchor entity handle bound to this swimming fish, or `None` when unset. |
| `fn BehaviorFish::child_entity_handle(&self) -> Option<EntityHandle>` | Child entity handle linked to this swimming fish, or `None` when unset. |
| `fn BehaviorFish::velocity(&self) -> cVec3` | Current swimming velocity vector of this fish. |
| `fn BehaviorFish::swim_lifetime_timer(&self) -> f32` | Remaining swim lifetime timer on this fish. |

## `nierbindings::gameext::world::breakables`

Breakable background objects and their damage stages.

Source: [breakables.rs](../../../../nams/nierbindings/src/gameext/world/breakables.rs)

| Item | What it does |
| --- | --- |
| `fn BehaviorBh::breakable_stage_count(&mut self) -> i32` | Counts and caches how many breakable damage mesh stages this object carries (0..=3). |
| `fn BehaviorBh::set_break_stage(&mut self, stage: i32, emit_fx: bool)` | Switches mesh visibility, collision groups, and damage bounds to `stage` (0..=3), optionally emitting stage effects. |
| `fn BehaviorBh::emit_break_particle(&mut self, offset: cVec3) -> bool` | Advances the break stage, plays break particles and sound at `offset`, and updates mesh visibility; false when `offset` is not finite. |
| `fn BaBreakable::is_alive(&self) -> bool` | Whether this breakable actor is still intact and has positive health. |
| `fn BaBreakable::health(&self) -> i32` | Current health points remaining on this breakable actor. |
| `fn BaBreakable::max_health(&self) -> i32` | Maximum health points configured on this breakable actor. |
| `fn BaBreakable::hp_ratio(&self) -> f32` | Ratio of current health to maximum health, or 0.0 when maximum health is zero. |
| `fn BaBreakable::set_health(&mut self, hp: i32)` | Sets the current health points remaining on this breakable actor, clamped at zero. |
| `fn BaBreakable::set_max_health(&mut self, max_hp: i32)` | Sets the maximum health points on this breakable actor, clamped at zero. |
| `fn BaBreakable::is_collapsed(&self) -> bool` | Whether this breakable actor has collapsed. |
| `fn BaBreakable::was_collapsed(&self) -> bool` | Whether this breakable actor had already collapsed on the previous update. |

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
| `fn BehaviorDoor::is_played_character_outside_area(&self) -> bool` | Whether no character is played or the played character is outside this door's activation area. |
| `fn BehaviorAutoDoor::door_state(&self) -> Option<DoorState>` | Phase of the door's open and close cycle; `None` before the door spawned. |
| `fn BehaviorAutoDoor::is_open(&self) -> bool` | Whether the door is opening or open. |
| `fn BehaviorAutoDoor::is_locked(&self) -> bool` | Whether the door is locked; a locked door closes and stays shut whoever comes near. |
| `fn BehaviorAutoDoor::set_locked(&mut self, locked: bool, silent: bool)` | Locks or unlocks the door, skipping the lock or unlock sound when `silent`; a layout that keeps state respawns it the same way. |
| `fn BehaviorAutoDoor::is_held_open(&self) -> bool` | Whether the door is held open whoever comes near. |
| `fn BehaviorAutoDoor::set_held_open(&mut self, held_open: bool)` | Holds the door open while a character is played and it is unlocked, or releases it; a manual door still waits for a character facing it, and a respawn releases it. |
| `fn BehaviorAutoDoor::set_keylock_mesh_visible(&mut self, visible: bool)` | Shows or hides the keylock indicator mesh on supported automatic doors. |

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
| `fn BehaviorTowerElevator::route_puid(&self) -> &Puid` | Persistent route identifier followed by this tower elevator. |
| `fn BehaviorTowerElevator::is_effect_enabled(&self) -> bool` | Whether the elevator visual effect is enabled. |
| `fn Ba0011::route_state(&self) -> i32` | Current route traversal state index of this roller coaster. |
| `fn Ba0011::is_moving(&self) -> bool` | Whether this roller coaster is currently in motion. |
| `fn Ba0011::move_speed(&self) -> f32` | Travel speed of this roller coaster along its track route. |
| `fn Ba0011::route_puid(&self) -> &Puid` | Persistent route identifier followed by this roller coaster. |
| `fn Ba0011::is_started(&self) -> bool` | Whether this roller coaster has been started. |
| `fn Ba0011::is_stop_mode(&self) -> bool` | Whether this roller coaster is currently in stop mode. |
| `fn Ba0210::is_locked(&self) -> bool` | Whether this elevator is locked against activation. |
| `fn Ba0210::current_floor(&self) -> i32` | Floor index currently occupied by this elevator cab. |
| `fn Ba0210::target_floor(&self) -> i32` | Target floor index selected for this elevator cab. |
| `fn Ba0210::is_player_inside_cab(&self) -> bool` | Whether the player is currently standing inside this elevator cab. |
| `fn Ba0210::is_opened_saved(&self) -> bool` | Whether this elevator's unlocked state has been saved. |
| `fn Ba0210::move_delay_duration(&self) -> f32` | Configured delay duration before this elevator begins moving. |
| `fn Ba0210::move_delay_timer(&self) -> f32` | Remaining delay timer before this elevator begins moving. |
| `fn ElevatorAction::request_floor(&mut self, floor: i32, arrive_time: f32, is_ride: bool)` | Requests this elevator action to move to `floor` over `arrive_time` seconds, with `is_ride` indicating an active passenger ride. |
| `fn ElevatorAction::warp_companion(&mut self)` | Warps the active companion entity into this elevator action's cab. |

## `nierbindings::gameext::world::footprints`

Read and write views of recorded player trail footprints.

Source: [footprints.rs](../../../../nams/nierbindings/src/gameext/world/footprints.rs)

| Item | What it does |
| --- | --- |
| `struct FootPrintEntry` | Copy of one recorded player trail footprint. |
| `struct FootPrintsRef` | Read view of the player footprint trail manager, valid while the scene token is borrowed. |
| `fn FootPrintsRef::of(_scene: &'t Scene<'_>) -> Option<Self>` | Borrows the footprint manager on the scene thread; `None` before allocation or after shutdown. |
| `fn FootPrintsRef::len(self) -> usize` | Number of currently stored trail footprints, at most 16. |
| `fn FootPrintsRef::is_empty(self) -> bool` | Whether no trail footprints are currently recorded. |
| `fn FootPrintsRef::entries(self) -> impl Iterator<Item = FootPrintEntry> + 't` | Recorded trail footprints from oldest to newest. |
| `fn FootPrintsRef::positions(self) -> impl Iterator<Item = cVec3> + 't` | Recorded trail positions from oldest to newest. |
| `fn FootPrintsRef::latest_position(self) -> Option<cVec3>` | Most recently inserted trail position, or `None` when the trail is empty. |
| `struct FootPrintsMut` | Write view of the player footprint trail manager, valid while the scene token is borrowed exclusively. |
| `fn FootPrintsMut::of(_scene: &'t mut Scene<'_>) -> Option<Self>` | Borrows the footprint manager for changes on the scene thread; `None` before allocation or after shutdown. |
| `fn FootPrintsMut::as_ref(&self) -> FootPrintsRef<'_>` | A read view that cannot outlive this write view. |
| `fn FootPrintsMut::clear(&mut self)` | Clears all recorded trail footprints and resets the stored last trail position. |

## `nierbindings::gameext::world::gad`

Graphics adjust manager and post-process filter state views.

Source: [gad.rs](../../../../nams/nierbindings/src/gameext/world/gad.rs)

| Item | What it does |
| --- | --- |
| `fn GraphicAdjustInfo::active() -> Option<(&'static mut Self, u32)>` | Returns the active graphic adjust entry and its room id, if one is active. |
| `fn GadManager::set_manual_filter_override(&mut self, _scene: &mut Scene<'_>, filter: HackingFilter, transition_secs: f32)` | Sets or clears the manual post-process filter override with a blend duration of `transition_secs` seconds. |
| `struct FogLayerSnapshot` | Owned copy of one fog layer configuration. |
| `struct GadRef` | Read view of graphics-adjust manager state safe to inspect while rendering runs. |
| `fn GadRef::of(_scene: &'t Scene<'_>) -> Self` | Borrows graphics-adjust state for reading on the scene thread. |
| `fn GadRef::of_frame(_frame: &'t Frame<'_>) -> Self` | Borrows graphics-adjust state for reading after update and draw finish. |
| `fn GadRef::frame_timer(self) -> f32` | Accumulated timer in frames tracked by the graphics-adjust manager. |
| `fn GadRef::deferred_enabled(self) -> bool` | Whether deferred shading is enabled. |
| `fn GadRef::reflections_enabled(self) -> bool` | Whether environment reflections are enabled. |
| `fn GadRef::blur_enabled(self) -> bool` | Whether post-process blur is enabled. |
| `fn GadRef::sao_enabled(self) -> bool` | Whether ambient occlusion is enabled. |
| `fn GadRef::smaa_enabled(self) -> bool` | Whether SMAA anti-aliasing is enabled. |
| `fn GadRef::texture_lod_bias(self) -> i32` | Texture LOD bias setting index. |
| `fn GadRef::shadow_quality(self) -> i32` | Shadow quality level setting. |
| `fn GadRef::shadow_intensity_factor(self) -> f32` | Global shadow intensity multiplier. |
| `fn GadRef::screen_fade_alpha(self) -> f32` | Current screen fade opacity factor. |
| `fn GadRef::active_room_id(self) -> u32` | Identifier of the room whose graphics profile is active. |
| `fn GadRef::player_room_id(self) -> i32` | Room identifier derived from the player's current position. |
| `fn GadRef::zone_id(self) -> i32` | Active graphics-adjust zone identifier. |
| `fn GadRef::sky_id(self) -> u32` | Active sky dome profile identifier. |
| `fn GadRef::current_filter_no(self) -> i32` | Active filter index within the room's graphics profile. |
| `fn GadRef::target_fog_filter_id(self) -> i32` | Target fog filter identifier being blended toward. |
| `fn GadRef::target_grading_id(self) -> i32` | Target color-grading LUT identifier being blended toward. |
| `fn GadRef::target_fog_id(self) -> i32` | Target fog LUT identifier being blended toward. |
| `fn GadRef::fog_lut_blend_factor(self) -> f32` | Blend factor between previous and current fog LUT textures. |
| `fn GadRef::grading_blend_factor(self) -> f32` | Blend factor between previous and current color-grading LUT textures. |
| `fn GadRef::is_filter_override_active(self) -> bool` | Whether a script or manual filter override is active. |
| `fn GadRef::is_cutscene_filter_active(self) -> bool` | Whether a cutscene graphics profile is active. |
| `fn GadRef::is_manual_filter_active(self) -> bool` | Whether a manual filter override is active. |
| `fn GadRef::manual_filter_type(self) -> i32` | Identifier of the active manual filter preset. |
| `fn GadRef::filter_intensity(self) -> f32` | Current post-process filter intensity multiplier. |
| `struct FilterWorkRef` | Read view of one post-process and fog filter record. |
| `fn FilterWorkRef::new(work: &'t FilterWork) -> Self` | Wraps a borrowed filter record for reading. |
| `fn FilterWorkRef::flags(self) -> [u32; 4]` | Four-word filter feature flag bitmask. |
| `fn FilterWorkRef::saturation(self) -> cVec4` | Saturation control vector. |
| `fn FilterWorkRef::color(self) -> cVec4` | Primary color tint vector. |
| `fn FilterWorkRef::bg_color(self) -> cVec4` | Background color tint vector. |
| `fn FilterWorkRef::glare_color(self) -> cVec4` | Glare and bloom tint vector. |
| `fn FilterWorkRef::add_color(self) -> cVec4` | Additive color offset vector. |
| `fn FilterWorkRef::filter_gad_index(self) -> i32` | Source file index this filter record came from. |
| `fn FilterWorkRef::filter_no(self) -> i32` | Filter number identifying this record inside its room profile. |
| `fn FilterWorkRef::hdr_range(self) -> f32` | HDR dynamic range parameter. |
| `fn FilterWorkRef::kido_base(self) -> f32` | Base auto-exposure luminance target. |
| `fn FilterWorkRef::kido_range(self) -> f32` | Auto-exposure luminance adaptation range. |
| `fn FilterWorkRef::kido_min(self) -> f32` | Minimum clamped exposure luminance. |
| `fn FilterWorkRef::kido_max(self) -> f32` | Maximum clamped exposure luminance. |
| `fn FilterWorkRef::saido_range(self) -> f32` | Saturation range scaling factor. |
| `fn FilterWorkRef::kido_speed(self) -> f32` | Auto-exposure adaptation speed. |
| `fn FilterWorkRef::fog_layer(self, index: usize) -> Option<FogLayerSnapshot>` | Snapshot of fog layer `index` (0..16), or `None` when out of range. |
| `struct FilterWorkMut` | Write view of an exclusively borrowed filter record. |
| `fn FilterWorkMut::new(work: &'t mut FilterWork) -> Self` | Wraps an exclusively borrowed filter record for changes. |
| `fn FilterWorkMut::as_ref(&self) -> FilterWorkRef<'_>` | A read view that cannot outlive this write view. |
| `fn FilterWorkMut::set_saturation(&mut self, saturation: cVec4)` | Sets the saturation control vector. |
| `fn FilterWorkMut::set_color(&mut self, color: cVec4)` | Sets the primary color tint vector. |
| `fn FilterWorkMut::set_bg_color(&mut self, color: cVec4)` | Sets the background color tint vector. |
| `fn FilterWorkMut::set_glare_color(&mut self, color: cVec4)` | Sets the glare and bloom tint vector. |
| `fn FilterWorkMut::set_add_color(&mut self, color: cVec4)` | Sets the additive color offset vector. |
| `fn FilterWorkMut::set_hdr_range(&mut self, range: f32)` | Sets the HDR dynamic range parameter. |
| `fn FilterWorkMut::set_kido_params(&mut self, base: f32, range: f32, min: f32, max: f32, speed: f32)` | Updates base, range, min, max, and speed auto-exposure parameters. |
| `fn FilterWorkMut::set_fog_layer(&mut self, index: usize, layer: FogLayerSnapshot) -> bool` | Writes `layer` into fog slot `index` (0..16), returning false when out of range. |
| `struct FilterManagerRef` | Read view of the active post-process and fog blend manager. |
| `fn FilterManagerRef::of(_scene: &'t Scene<'_>) -> Self` | Borrows the filter manager for reading on the scene thread. |
| `fn FilterManagerRef::of_frame(_frame: &'t Frame<'_>) -> Self` | Borrows the filter manager for reading after update and draw finish. |
| `fn FilterManagerRef::render_output(self) -> FilterWorkRef<'t>` | Blended filter record consumed by rendering shaders. |
| `fn FilterManagerRef::current(self) -> FilterWorkRef<'t>` | Current target filter record. |
| `fn FilterManagerRef::previous(self) -> FilterWorkRef<'t>` | Previous filter record prior to the active blend. |
| `fn FilterManagerRef::blend_progress(self) -> f32` | Normalized blend progress from 0 to 1. |
| `fn FilterManagerRef::blend_frame(self) -> f32` | Elapsed blend time in frames. |
| `fn FilterManagerRef::blend_duration(self) -> f32` | Total blend duration in frames. |
| `fn FilterManagerRef::blend_factor(self) -> f32` | Current blend interpolation weight. |
| `fn FilterManagerRef::hdr_scale_factor(self) -> f32` | Computed HDR exposure scale factor. |
| `fn FilterManagerRef::inv_hdr_range(self) -> f32` | Reciprocal of the active HDR dynamic range. |
| `fn FilterManagerRef::kido_offset(self) -> f32` | Current auto-exposure luminance offset. |
| `fn FilterManagerRef::is_inside_primitive_area(self) -> bool` | Whether the camera or player is inside a primitive filter area. |
| `fn FilterManagerRef::area_filter_id(self) -> u32` | Filter identifier selected by the active area volume. |
| `fn FilterManagerRef::area_sub_filter_id(self) -> u32` | Sub-filter identifier selected by the active area volume. |
| `fn FilterManagerRef::is_initialized(self) -> bool` | Whether the filter manager has been initialized. |

## `nierbindings::gameext::world::gad_area`

Graphic adjust areas: where a room's look changes.

Source: [gad_area.rs](../../../../nams/nierbindings/src/gameext/world/gad_area.rs)

| Item | What it does |
| --- | --- |
| `const PRIM_TYPE_HEXAHEDRON` |  |
| `struct Hexahedron` |  |
| `fn PrimAtData::contains_point(&mut self, mut point: cVec4) -> bool` | Returns whether the given point lies outside this area primitive. |
| `fn PrimAtHexahedronHigh::init_default_box(&mut self)` | Initializes this hexahedron volume to the default unit box. |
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
| `fn set_zone_filter(_scene: &mut Scene<'_>, zone_no: i32, ga_name: &CStr, suspend: bool)` | Suspends or unsuspends graphic adjust filter `ga_name` in zone `zone_no`. |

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
| `fn GadManager::color_correction_mode(&self) -> i32` | Active color correction mode index. |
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
| `fn cDofWork::read_from_xml(&mut self, xml: &BinaryXml<'_>, node: XmlNode)` |  |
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
| `fn map_loading_grid_status() -> bool` | Whether any map grid is currently loading. |

## `nierbindings::gameext::world::ladders`

The ladder manager and the ladders it knows.

Source: [ladders.rs](../../../../nams/nierbindings/src/gameext/world/ladders.rs)

| Item | What it does |
| --- | --- |
| `struct LaddersRef` | Read view of the ladder manager, valid while the scene token is borrowed. |
| `fn LaddersRef::of(_scene: &'t Scene<'_>) -> Option<Self>` | Borrows the ladder manager on the scene thread; `None` before the scene allocates it or after the scene frees it. |
| `fn LaddersRef::handles(self) -> impl Iterator<Item = EntityHandle>` | Handles of the ladders that registered when they spawned, at most 256; a destroyed ladder stays listed until the next climb check drops it. |
| `fn LaddersRef::ladders(self) -> impl Iterator<Item = &'t BehaviorLadder>` | Registered ladders that are still alive. |
| `fn LaddersRef::has_nearby_ladder(self, mut pos: cVec3) -> bool` | Whether a climbable registered ladder lies within horizontal reach (2.5 world units) and vertical span (3.0 world units margin) of `pos`; false when `pos` is not finite. |
| `struct LadderConnectPoint` | Owned copy of one ladder top/bottom entry connection point. |
| `fn BehaviorLadder::connect_points(&self) -> impl Iterator<Item = LadderConnectPoint> + '_` | Registered top/bottom connection points configured on this ladder, at most 2. |
| `fn BehaviorLadder::is_any_connect_point_occupied(&self) -> bool` | Whether any connection point on this ladder is currently occupied by a climber. |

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
| `fn is_position_in_ready_highres_grid(_token: &impl CanPlay, mut pos: cVec3) -> bool` | Whether `pos` lies inside a ready high-resolution map grid (or streaming is not fully enabled). |
| `fn is_in_flashlight_zone(_token: &impl CanPlay, mut pos: cVec3) -> bool` | Whether `pos` lies inside an active flashlight trigger volume. |
| `fn find_closest_point_on_active_path_curve(_token: &impl CanPlay, pos: cVec3, check_active: bool, check_area: bool) -> Option<cVec3>` | Finds the closest point on an active path trigger curve near `pos`, returning `None` when none overlaps or `pos` is not finite. |
| `fn find_hit_disabled_area<'t>(_token: &'t impl CanPlay, mut pos: cVec3) -> Option<&'t Action>` | Returns the active hit-disabled area action overlapping `pos`, or `None` when outside any disabled area. |
| `fn find_recovery_area<'t>(_token: &'t impl CanPlay, pos: cVec3) -> Option<&'t RecoveryArea>` | Returns the active recovery area overlapping `pos`, or `None` when outside any recovery area. |
| `fn find_no_animal_area<'t>(_token: &'t impl CanPlay, pos: cVec3) -> Option<&'t NoAnimalArea>` | Returns the active no-animal area overlapping `pos`, or `None` when outside any no-animal area. |
| `fn RecoveryState::start_fade(&mut self, _scene: &mut Scene<'_>)` | Starts the fade-out recovery transition on this recovery state. |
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
| `fn BehaviorMovableBlock::half_extent(&self) -> f32` | Half-extent size of this pushable block in world units. |
| `fn BehaviorMovableBlock::push_direction(&self) -> cVec3` | Active horizontal push direction vector applied to this block. |
| `fn BehaviorMovableBlock::fall_target_y(&self) -> f32` | Target landing height along the Y axis while this block falls. |
| `fn BehaviorMovableBlock::fall_velocity_y(&self) -> f32` | Current vertical fall velocity of this block along the Y axis. |
| `fn BehaviorMovableBlock::is_move_sound_playing(&self) -> bool` | Whether the block's scraping move sound loop is currently playing. |

## `nierbindings::gameext::world::navigation`

Read views for world navigation graphs, waypoint nodes, and route cursors.

Source: [navigation.rs](../../../../nams/nierbindings/src/gameext/world/navigation.rs)

| Item | What it does |
| --- | --- |
| `struct NavigationManagerRef` | Read view of the navigation manager, valid while the scene token is borrowed. |
| `fn NavigationManagerRef::of(_scene: &'t Scene<'_>) -> Self` | Borrows the navigation manager for reading on the scene thread. |
| `fn NavigationManagerRef::inner(self) -> &'t NavigationManager` | Underlying navigation manager reference for the borrowed lifetime. |
| `fn NavigationManagerRef::is_initialized(self) -> bool` | Whether navigation resources have completed startup initialization. |
| `fn NavigationManagerRef::default_graph(self) -> &'t RouteGraph` | Default navigation graph used when a negative layer index is requested. |
| `fn NavigationManagerRef::graph(self, index: i32) -> Option<&'t RouteGraph>` | Navigation graph for layer index (`< 0` default, `0..=3` standard layers, `4` special). |
| `fn NavigationManagerRef::special_graph(self) -> &'t RouteGraph` | Special-layer navigation graph. |
| `fn NavigationManagerRef::running_job_count(self) -> i64` | Number of pathfinding jobs currently running. |
| `fn NavigationManagerRef::queued_route_count(self) -> i64` | Number of route cursors queued waiting for a pathfinding job slot. |
| `fn NavigationManager::is_initialized(&self) -> bool` | Whether navigation resources have completed startup initialization. |
| `fn NavigationManager::default_graph(&self) -> &RouteGraph` | Default navigation graph used for negative layer indices. |
| `fn NavigationManager::graph(&self, index: i32) -> Option<&RouteGraph>` | Navigation graph for `index` (`< 0` default, `0..=3` standard layers, `4` special). |
| `fn NavigationManager::special_graph(&self) -> &RouteGraph` | Special-layer navigation graph. |
| `fn NavigationManager::running_job_count(&self) -> i64` | Number of pathfinding jobs currently running. |
| `fn NavigationManager::queued_route_count(&self) -> i64` | Number of route cursors queued waiting for a pathfinding job slot. |
| `fn RouteNodeGraph::position(&self) -> cVec3` | World position of this navigation node. |
| `fn RouteNodeGraph::id(&self) -> i32` | Node identifier used for pathfinding start and goal lookups. |
| `fn RouteNodeGraph::arrival_radius(&self) -> f32` | Arrival radius in world units around this node. |
| `fn RouteNodeGraph::is_disabled(&self) -> bool` | Whether this navigation node is currently disabled. |
| `fn RouteNodeGraph::flags(&self) -> u32` | Raw node flag bitmask. |
| `fn RouteNodeGraph::group_index(&self) -> i16` | Group bit index checked against the owning graph's enabled group mask. |
| `fn RouteNodeGraph::tag(&self) -> i16` | Filter tag assigned to this navigation node. |
| `fn RouteNodeGraph::edge_indices(&self) -> &[u16]` | Indices into the owning graph's edge pool for outgoing edges from this node. |
| `fn RouteEdge::to_node_id(&self) -> i32` | Destination node identifier reached by this directed edge. |
| `fn RouteEdge::passable_radius(&self) -> f32` | Maximum passable agent radius along this edge. |
| `fn RouteEdge::is_passable(&self) -> bool` | Whether this edge is enabled and unobstructed for pathfinding. |
| `fn RouteEdge::flags(&self) -> u32` | Raw edge flag bitmask. |
| `fn RouteEdge::cost(&self) -> f32` | Base traversal cost of this edge. |
| `fn WaypointNode::node(&self) -> Option<&RouteNodeGraph>` | Underlying graph node referenced by this waypoint entry, if linked. |
| `fn WaypointNode::link_edge_indices(&self) -> &[u16]` | Outgoing edge indices linked to this waypoint entry. |
| `fn RouteGraph::waypoint_nodes(&self) -> &[WaypointNode]` | Sorted waypoint descriptor entries registered in this navigation graph. |
| `fn RouteGraph::graph_nodes(&self) -> &[RouteNodeGraph]` | Graph node pool backing this navigation graph. |
| `fn RouteGraph::edges(&self) -> &[RouteEdge]` | Directed edge pool backing this navigation graph. |
| `fn RouteGraph::current_area_id(&self) -> i32` | Current area identifier loaded into this navigation graph. |
| `fn RouteGraph::enabled_group_mask(&self) -> u32` | Bitmask of enabled node groups in this graph. |
| `fn RouteGraph::is_ground_check_complete(&self) -> bool` | Whether periodic ground validation has finished scanning this graph. |
| `fn RouteGraph::is_ground_check_active(&self) -> bool` | Whether periodic ground validation is currently active on this graph. |
| `fn RouteGraph::find_enabled_node_by_id(&self, node_id: i32) -> Option<&RouteNodeGraph>` | Enabled graph node with `node_id`, or `None` when absent or its group is disabled. |
| `fn RouteGraph::find_nearest_node(&self, pos: cVec3, tag: Option<i16>) -> Option<&RouteNodeGraph>` | Nearest enabled graph node to `pos`, optionally filtered by `tag` (`None` matches any tag). |
| `fn NavRouteCursor::path_node_indices(&self) -> &[i32]` | Active sequence of graph node indices along the solved path. |
| `fn NavRouteCursor::current_node_id(&self) -> Option<i32>` | Current target node identifier along the route, or `None` when unset. |
| `fn NavRouteCursor::previous_node_id(&self) -> Option<i32>` | Previous node identifier along the route, or `None` when unset. |
| `fn NavRouteCursor::step_index(&self) -> i32` | Current cursor step index within `path_node_indices`. |
| `fn NavRouteCursor::goal_reached_index(&self) -> Option<i32>` | Goal-reached node index, or `None` when cancelled or unset. |
| `fn NavRouteCursor::job_state(&self) -> i32` | Asynchronous pathfinding job state (`0` none, `1` queued, `2` running, `3` complete). |
| `fn NavRouteCursor::cost_scale(&self) -> f32` | Edge cost scale multiplier applied during pathfinding. |
| `fn NavRouteCursor::max_radius(&self) -> f32` | Maximum agent radius constraint applied during pathfinding. |
| `fn NavRouteCursor::graph(&self) -> Option<&RouteGraph>` | Navigation graph currently bound to this route cursor, if any. |
| `fn NavRouteCursor::start_node(&self) -> Option<&RouteNodeGraph>` | Start graph node of this route cursor, if set. |
| `fn NavRouteCursor::goal_node(&self) -> Option<&RouteNodeGraph>` | Goal graph node of this route cursor, if set. |
| `fn NavRouteCursor::current_edge(&self) -> Option<&RouteEdge>` | Active edge being traversed from the current node, if set. |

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
| `fn NoticeAreaManagerMut::get(_scene: &'t mut Scene<'_>) -> Option<Self>` | Returns a write view when the notice area manager is allocated and initialized. |
| `fn NoticeAreaManagerMut::as_ref(&self) -> NoticeAreaManagerRef<'_>` | A read view that cannot outlive this write view. |
| `fn NoticeAreaManagerMut::register(&mut self, owner: EntityHandle, mut pos: cVec3, radius: f32, flags: NoticeAreaFlags, duration: f32, delay: f32) -> bool` | Registers a world-space notice area owned by `owner` and initializes its world position. |
| `fn NoticeAreaManagerMut::register_attached(&mut self, owner: EntityHandle, mut pos: cVec3, radius: f32, flags: NoticeAreaFlags, duration: f32, delay: f32, parts_no: Option<i32>, mut offset: cVec3, mut rotation: cVec3) -> bool` | Registers a notice area attached to `owner` (or one of its bone parts) and initializes its world position. |
| `fn NoticeAreaManagerMut::clear_all(&mut self)` | Clears all active notice areas from the pool. |

## `nierbindings::gameext::world::scrollmovemanagerext`

Source: [scrollmovemanagerext.rs](../../../../nams/nierbindings/src/gameext/world/scrollmovemanagerext.rs)

| Item | What it does |
| --- | --- |
| `fn ScrollMoveManagerImplement::get() -> Option<&'static mut Self>` | Active scroll move manager instance, if allocated. |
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

## `nierbindings::gameext::world::wind`

Scene-wide wind parameters.

Source: [wind.rs](../../../../nams/nierbindings/src/gameext/world/wind.rs)

| Item | What it does |
| --- | --- |
| `struct WindSnapshot` | Owned copy of the scene wind settings. |
| `struct WindRef` | Read view of scene wind settings. |
| `fn WindRef::of(_scene: &'t Scene<'_>) -> Self` | Borrows scene wind settings for reading on the scene thread. |
| `fn WindRef::of_frame(_frame: &'t Frame<'_>) -> Self` | Borrows scene wind settings for reading after update and draw finish. |
| `fn WindRef::mode(self) -> SceneWindMode` | Active scene wind mode. |
| `fn WindRef::strength(self) -> f32` | Active scene wind strength multiplier. |
| `fn WindRef::direction(self) -> cVec3` | World-space wind direction vector. |
| `fn WindRef::snapshot(self) -> WindSnapshot` | Copies the current wind settings into an owned snapshot. |
| `struct WindMut` | Write view of scene wind settings, valid while the scene token is borrowed exclusively. |
| `fn WindMut::of(_scene: &'t mut Scene<'_>) -> Self` | Borrows scene wind settings for changes on the scene thread. |
| `fn WindMut::as_ref(&self) -> WindRef<'_>` | A read view that cannot outlive this write view. |
| `fn WindMut::set_mode(&mut self, mode: SceneWindMode)` | Sets the active scene wind mode. |
| `fn WindMut::set_strength(&mut self, strength: f32)` | Sets the scene wind strength multiplier when finite. |
| `fn WindMut::set_direction(&mut self, direction: cVec3)` | Sets the world-space wind direction vector when all components are finite. |
| `fn WindMut::apply(&mut self, snapshot: WindSnapshot)` | Applies every field of `snapshot` to the scene wind settings. |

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
| `fn BehaviorDropItem::is_drop_effect_suppressed(&self) -> bool` | Whether the glowing drop particle effect is suppressed for this item. |
| `fn BehaviorDropItem::set_drop_effect_suppressed(&mut self, suppressed: bool)` | Sets whether the glowing drop particle effect is suppressed for this item. |
| `fn BehaviorItem::item_id(&self) -> EItemId` | Item identifier granted when this world item is collected. |
| `fn BehaviorItem::set_item_id(&mut self, item: EItemId)` | Sets the item identifier granted when this world item is collected. |
| `fn BehaviorItem::source(&self) -> EntityHandle` | Handle of the object this item was dropped from, kept from the moment the drop was spawned; empty for an item that was not spawned as a drop. |
| `fn BehaviorItem::is_in_attract_range(&mut self) -> bool` | Whether the played character is currently within this item's magnet attraction range. |
| `fn BehaviorItem::is_in_pickup_range(&mut self) -> bool` | Whether the played character is currently within this item's pickup collection range. |
| `fn BehaviorItem::attract_to_player(&mut self)` | Pulls this world item toward the played character. |
| `fn BehaviorDrop::vanish_time_left(&self) -> f32` | Seconds of game time until the drop fades out; it counts down only while the drop idles. |
| `fn BehaviorDrop::set_vanish_time_left(&mut self, seconds: f32)` | Sets the seconds of game time until the drop fades out, at least 0. |
| `fn BehaviorDrop::activate(&mut self)` | Activates the drop's idle state, visibility, pickup particle effect, and gravity registration. |
| `fn BehaviorDrop::velocity(&self) -> cVec3` | Current linear velocity vector of this bouncing world drop. |
| `fn BehaviorDrop::bounce_count(&self) -> i32` | Number of ground bounces completed by this world drop. |
| `fn BehaviorDrop::spin_model(&mut self)` | Advances the idle spin rotation of this world drop's model. |
| `fn BehaviorDrop::apply_pickup_effect(&mut self)` | Applies the pickup reward and feedback effect for this world drop. |
| `fn BehaviorDrop::update_gravity_and_bounce(&mut self) -> bool` | Steps gravity and ground bounce physics on this world drop, returning whether it settled on the ground. |
| `struct DropRoll` | One roll of an enemy's drop table. |
| `fn roll_enemy_drops(_scene: &Scene<'_>, enemy: &mut BehaviorAppBase) -> Option<DropRoll>` | Rolls the drop table row of `enemy`, with the played character's drop rate chip counted in, and spawns or grants nothing; `None` when no row matches the enemy or no character is played; steps the main RNG once per roll. |
| `fn spawn_drop_item(_scene: &mut Scene<'_>, item: EItemId, source: &mut BehaviorAppBase) -> bool` | Spawns a drop of `item` at `source`; false only for an invalid item id, true even when nothing spawned; for an enemy on a shooting path `item` is ignored: the call steps the main RNG and one time in six spawns object 0x70010 at the enemy instead. |
| `fn active_drop_count(_scene: &Scene<'_>) -> usize` | Number of active world item drops currently registered with the drop manager. |
| `fn has_active_drop_within_radius(_scene: &Scene<'_>, pos: cVec3, radius: f32) -> bool` | Whether any active world item drop lies strictly within `radius` world units of `pos`; false when inputs are non-finite or non-positive. |
| `fn reset_drop_pickup_count(_scene: &mut Scene<'_>)` | Resets the drop manager's accumulated item pickup counter to zero. |
| `fn clear_active_drops(_scene: &mut Scene<'_>)` | Clears all active world drops and pickups registered with the drop manager. |
| `fn clear_secondary_drops(_scene: &mut Scene<'_>)` | Clears secondary world drops registered with the drop manager. |

## `nierbindings::gameext::world::yorha_units`

Read and write views of registered YoRHa unit entities.

Source: [yorha_units.rs](../../../../nams/nierbindings/src/gameext/world/yorha_units.rs)

| Item | What it does |
| --- | --- |
| `struct YorhaUnitsRef` | Read view of the YoRHa unit manager, valid while the scene token is borrowed. |
| `fn YorhaUnitsRef::of(_scene: &'t Scene<'_>) -> Option<Self>` | Borrows the YoRHa unit manager on the scene thread; `None` before allocation or after shutdown. |
| `fn YorhaUnitsRef::len(self) -> usize` | Number of entity handles registered with the YoRHa manager, at most 16. |
| `fn YorhaUnitsRef::is_empty(self) -> bool` | Whether no YoRHa units are currently registered. |
| `fn YorhaUnitsRef::handles(self) -> impl Iterator<Item = EntityHandle> + 't` | Registered entity handles tracked by the YoRHa manager. |
| `fn YorhaUnitsRef::units(self) -> impl Iterator<Item = &'t Pl0000> + 't` | Live `Pl0000` behaviors resolved from the registered YoRHa handles. |
| `fn YorhaUnitsRef::nearest_unit(self, mut pos: cVec3, max_dist: f32, exclude: Option<&Entity>, include_unavailable: bool) -> Option<&'t Entity>` | Nearest live YoRHa unit entity to `pos` within `max_dist` (non-positive for unlimited), skipping `exclude`; set `include_unavailable` to match units in any state. |
| `struct YorhaUnitsMut` | Write view of the YoRHa unit manager, valid while the scene token is borrowed exclusively. |
| `fn YorhaUnitsMut::of(_scene: &'t mut Scene<'_>) -> Option<Self>` | Borrows the YoRHa unit manager for changes on the scene thread; `None` when unallocated. |
| `fn YorhaUnitsMut::as_ref(&self) -> YorhaUnitsRef<'_>` | A read view that cannot outlive this write view. |
| `fn YorhaUnitsMut::alert_units_at(&mut self, mut pos: cVec3) -> bool` | Alerts registered YoRHa units within 50 world units of `pos`; false when `pos` is not finite. |
| `fn YorhaUnitsMut::prune_invalid(&mut self)` | Removes dead or invalid entity handles from the registered YoRHa unit list. |
