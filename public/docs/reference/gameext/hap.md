# `nierbindings::gameext::hap`

_Generated from the comments in the source._

## `nierbindings::gameext::hap::action`

HAP actions: `hap::Action`, the base of every action class, created and owned by a list.

Source: [action.rs](../../../../nams/nierbindings/src/gameext/hap/action.rs)

| Item | What it does |
| --- | --- |
| `struct ActionHandle` | Names an action by the id it carries in its list's file. After its list is read again it finds the new action with that id. |
| `const fn ActionHandle::new(id: u32) -> Self` | Names the action whose `id` in its list's file is `id`; nothing is looked up until `get`. |
| `const fn ActionHandle::id(self) -> u32` | The action id the handle names, the `id` the action has in its list's file. |
| `fn ActionHandle::get<'t>(self, hap: &'t impl CanReadHap) -> Option<ActionRef<'t>>` | A read view of the action. |
| `fn ActionHandle::get_mut<'t>(self, scene: &'t mut Scene<'_>) -> Option<ActionMut<'t>>` | A write view of the action. |
| `unsafe fn ActionHandle::get_unchecked<'a>(self) -> Option<&'a mut Action>` | The action, without a token. Safety: No list is built or freed during the call, and nothing else touches or frees the action while the reference lives. |
| `fn Action::downcast_mut<T: IsActionChildClass + VTClass>(&mut self) -> Option<&mut T>` | The action as its class `T`, when it is one. |
| `fn Action::type_id(&self) -> u32` | The type id of the action's class. |
| `fn Action::node(&self) -> Option<&'static HapActionNode>` | The node of the action's class. |
| `fn Action::reset(&mut self)` | Resets the action to its start state. |
| `fn Action::set_state(&mut self, key: hap_action_state, value: i32) -> bool` | Sets and signals the action's state by crc and value; false when unchanged. |
| `fn Action::set_state_value(&mut self, value: i32) -> bool` | Updates the numeric state value on this action; returns false when unchanged. |
| `fn Action::set_state_named(&mut self, name: &str, value: i32) -> bool` | Interns `name` and sets and signals the action's state; false when unchanged. |
| `struct ActionState` | The state an action is in: the crc of the state's name and its value. |
| `struct ActionRef` | An action, readable while the token is borrowed. |
| `fn ActionRef::handle(&self) -> ActionHandle` | A handle to this action by its id, which finds the action again after its list is read again. |
| `fn ActionRef::id(&self) -> u32` | The action's `id` from its list's file. |
| `fn ActionRef::type_id(&self) -> u32` | The type id of the action's class. |
| `fn ActionRef::class(&self) -> Option<ActionClass<'t>>` | The registered class of the action. |
| `fn ActionRef::name(&self) -> String` | The action's name from its file. |
| `fn ActionRef::list(&self) -> Option<ListHandle>` | The list that holds the action. |
| `fn ActionRef::state(&self) -> ActionState` | The state the action is in now: the crc of the state's name and its value. |
| `fn ActionRef::attribute(&self) -> HapActionAttributes` | The action's attribute flags: the ones its file's `attribute` sets plus the ones set while it runs, such as the runtime switch-off that `disable` sets. |
| `fn ActionRef::is_on(&self) -> bool` | Whether the action, its list and its group chain are switched on; `DONE` still counts as on. |
| `fn ActionRef::downcast<T: IsActionChildClass + VTClass>(self) -> Option<&'t T>` | The action as its class `T`, when it is one. |
| `fn ActionRef::custom<A: CustomAction>(self) -> Option<&'t A>` | The action as the custom action `A`, when it is one. |
| `fn ActionRef::mixins<T: ActionMixinClass + 't>(self) -> impl Iterator<Item = &'t T>` | The action's mixins of class `T` or of a class built on it, the last linked first. |
| `struct ActionMut` | An action, writable while the `Scene` token is borrowed exclusively. |
| `fn ActionMut::as_ref(&self) -> ActionRef<'_>` | A read view that cannot outlive this write view. |
| `fn ActionMut::enable(&mut self)` | Switches the action back on at runtime. |
| `fn ActionMut::disable(&mut self)` | Switches the action off at runtime. |
| `fn ActionMut::reset(self)` | Resets the action to its start state; skipped while it, its list or its group chain is off. Consumes the view, since the class's reset can run any code. |
| `fn ActionMut::set_state(self, state: ActionState) -> bool` | Sets and signals the action's state; false when it already was in it. Consumes the view. |
| `fn ActionMut::set_state_named(self, name: &str, value: i32) -> bool` | Interns `name` and sets and signals the action's state; false when unchanged. Consumes the view. |
| `unsafe fn ActionMut::downcast_mut<T: IsActionChildClass + VTClass>(&mut self) -> Option<&mut T>` | The action as its class `T`, when it is one, writable. Safety: Only plain value fields declared by `T` are written. Never written: the `Action` base (`vt`, `hap`, `name`, `id`, `attribute`, `state`, `mixins`), `T` as a whole (`*t = ..`, `mem::swap`, `mem::replace`), and any pointer, length, capacity or index that other code follows to reach memory. |
| `unsafe fn ActionMut::mixins_mut<'a, T: ActionMixinClass + 'a>(&'a mut self) -> impl Iterator<Item = &'a mut T>` | The action's mixins of class `T` or of a class built on it, writable. Safety: Only plain value fields of a mixin are written. Never written: its `Mixin_Action` base, the mixin as a whole, and any pointer, length, capacity or index that other code follows to reach memory. |

## `nierbindings::gameext::hap::action_class`

HAP action classes: the class list every action type registers its node in.

Source: [action_class.rs](../../../../nams/nierbindings/src/gameext/hap/action_class.rs)

| Item | What it does |
| --- | --- |
| `fn HapActionNode::by_crc32(name_crc: crc) -> Option<&'static Self>` | Registered action descriptor matching `name_crc`, if present. |
| `struct ActionClass` | One registered action class, readable while the token is borrowed. |
| `fn ActionClass::type_id(&self) -> u32` | The type id of the class, the one every action of the class reports. |
| `fn ActionClass::name(&self) -> Option<String>` | The class name, such as `BattleBgmAction`, whose crc is `name_crc`; `None` when the class has no name. |
| `fn ActionClass::name_crc(&self) -> u32` | The crc of the name, the key a file's `<code>` is looked up by. |
| `fn ActionClass::size(&self) -> usize` | The size of an action of this class in bytes. |
| `fn ActionClass::parent(&self) -> Option<ActionClass<'t>>` | The class this one is built on. |
| `fn ActionClass::creatable(&self) -> bool` | Whether the class makes new actions by parse. |

## `nierbindings::gameext::hap::areas`

Areas.

Source: [areas.rs](../../../../nams/nierbindings/src/gameext/hap/areas.rs)

| Item | What it does |
| --- | --- |
| `fn BoxArea::new() -> Self` | A new box area at the origin, unrotated, with a scale of 0.5 on every axis and, in its own space, a square footprint with corners at ±1 and a height of 1; its matrices are already computed. |
| `fn Area::downcast_ref<T: IsAreaChildClass + VTClass>(&self) -> Option<&T>` | The area as its class `T`, when it is one. |
| `fn Area::downcast_mut<T: IsAreaChildClass + VTClass>(&mut self) -> Option<&mut T>` | The area as its class `T`, when it is one. |
| `fn Area::contains_point(&self, mut pos: cVec4) -> bool` | Whether `pos` lies inside this shape without updating global trigger slots. |
| `fn Area::center(&self) -> Option<cVec3>` | World center of this shape, when it is a box, cylinder, or sphere. |
| `unsafe fn Area::serialize(slot: &mut *mut Area, archive: *mut Archive) -> bool` | Writes the area in `slot` into `archive`, or reads a new one from it into `slot`. Safety: `archive` stays in place during the call, and `slot` is null or a live area. |
| `fn HapSystem::action_area_center(self, action_id: u32) -> Option<cVec3>` | World center of the first shape on `action_id` or its linked area actions. |

## `nierbindings::gameext::hap::checkpoint`

HAP checkpoint state capture and restore.

Source: [checkpoint.rs](../../../../nams/nierbindings/src/gameext/hap/checkpoint.rs)

| Item | What it does |
| --- | --- |
| `fn capture_hap_state(_hap: &impl CanReadHap) -> Option<String>` | Captures the full live HAP state document (scene states, variables, flags, saved action blocks). |
| `fn restore_hap_state(scene: &mut Scene<'_>, text: &str) -> bool` | Restores a HAP state document produced by `capture_hap_state` and refreshes group conditions. |
| `fn reset_hap_state(scene: &mut Scene<'_>)` | Clears saved HAP state, active scene states, scenario flags, variant values, and loaded quests, then resets active lists and group conditions. |

## `nierbindings::gameext::hap::conditions`

Conditions.

Source: [conditions.rs](../../../../nams/nierbindings/src/gameext/hap/conditions.rs)

| Item | What it does |
| --- | --- |
| `fn PuidCondition::check(&self) -> bool` | Evaluates the condition, which can invoke its method or post its signal. |
| `fn MultiConditionMixin::is_empty(&self) -> bool` | Whether the list holds no condition targeting a resolved object. |
| `fn MultiConditionMixin::reset(&mut self)` | Clears the latched pass flag on every condition in the list. |
| `fn MultiConditionMixin::check(&mut self) -> bool` | Evaluates the condition list according to its combine mode, latching passed items. |
| `fn MultiConditionMixin::is_ok(&self) -> bool` | Reports whether this condition list is currently satisfied without re-evaluating items. |
| `enum ConditionNow` | What the target of a condition reports now. |
| `struct ConditionView` | What one condition asks. |
| `struct ActionConditions` | The conditions an action carries. |
| `fn HapSystem::conditions(self, action: ActionRef<'t>) -> Option<ActionConditions>` | The conditions `action` carries, when its class carries any. |

## `nierbindings::gameext::hap::container`

HAP containers.

Source: [container.rs](../../../../nams/nierbindings/src/gameext/hap/container.rs)

| Item | What it does |
| --- | --- |
| `const CUSTOM_QUEST_TAG` | Bit 30 marks a deterministic custom string quest identifier. |
| `const CUSTOM_QUEST_HASH_MASK` | Hash mask keeping custom quest IDs positive, non-sub-quest, and outside unsaved ranges. |
| `fn is_custom_quest_id(id: u32) -> bool` | Whether `id` is a tagged custom string quest identifier. |
| `fn is_custom_quest_stem(name: &str) -> bool` | Whether `name` is a namespaced custom quest stem (`<mod>__<slug>`). |
| `fn custom_quest_id(stem: &str) -> u32` | Deterministic tagged 32-bit identifier derived from a canonical custom quest stem. |
| `enum ContainerId` | What a hap file belongs to. A room, phase, quest or grid has a root group below the global group, named after it; everything else is core. |
| `fn ContainerId::of_quest(id: u32) -> Self` | The container of the quest with the raw `QuestId` `id`. |
| `fn ContainerId::root_name(self) -> Option<String>` | The name of the root group: `r150`, `p200`, `q450`, `q450_1`, `g00123`; none for core or custom tagged quests. |
| `fn ContainerId::from_root_name(name: &str) -> Option<Self>` | The container whose root group is named `name`. |
| `fn GroupRef::root_group_name(self) -> Option<String>` | The name of the top-level container group directly below the global root, if any. |
| `fn GroupRef::container(self) -> ContainerId` | The container the group belongs to. |
| `fn HapSystem::groups_of(self, container: ContainerId) -> impl Iterator<Item = GroupRef<'t>>` | The groups of `container`, in chain order. |
| `fn HapSystem::lists_of(self, container: ContainerId) -> impl Iterator<Item = ListRef<'t>>` | The lists in the groups of `container`. |
| `fn HapSystem::layouts_of(self, container: ContainerId) -> impl Iterator<Item = &'t EntityLayout>` | The layouts set by the actions in the active lists of `container`. |

## `nierbindings::gameext::hap::cutscene`

Cutscene actions: `PhaseEventAction`, the HAP action that loads and plays a cutscene.

Source: [cutscene.rs](../../../../nams/nierbindings/src/gameext/hap/cutscene.rs)

| Item | What it does |
| --- | --- |
| `struct PhaseEventActionRef` | Borrowed read-only view of a `PhaseEventAction`. |
| `fn PhaseEventActionRef::action(&self) -> ActionRef<'t>` | Underlying generic `ActionRef` view. |
| `fn PhaseEventActionRef::event_no(&self) -> i32` | Authored event number on this action. |
| `fn PhaseEventActionRef::event_id(&self) -> EventId` | Resolved primary event identifier. |
| `fn PhaseEventActionRef::event_type(&self) -> PhaseEventType` | Asset lookup mode (`normal`, `phase`, or `room`). |
| `fn PhaseEventActionRef::start_type(&self) -> PhaseEventStartType` | Automatic loading and playback trigger mode. |
| `fn PhaseEventActionRef::release_when_leave_load_area(&self) -> bool` | Whether leaving the load area releases preloaded data. |
| `fn PhaseEventActionRef::override_leave_area_check(&self) -> bool` | Whether the leave-area release check is currently bypassed. |
| `fn PhaseEventActionRef::preload_slots(&self) -> [(i32, EventId); 3]` | Three optional preload `(read_event_type, event_id)` slots. |
| `fn PhaseEventActionRef::start_specific_sub_phase(&self) -> bool` | Whether playback is gated on matching `Self::sub_phase`. |
| `fn PhaseEventActionRef::sub_phase(&self) -> String` | Sub-phase filter name string. |
| `fn PhaseEventActionRef::is_finished(&self) -> bool` | Whether the action has finished executing. |
| `fn PhaseEventActionRef::connect_type(&self) -> PhaseEventConnectType` | Transition mode executed before playback starts. |
| `fn PhaseEventActionRef::connect_walk_dist(&self) -> f32` | Walk distance used when `Self::connect_type` is walk-in. |
| `fn PhaseEventActionRef::connect_walk_caption_wait(&self) -> f32` | Caption wait duration used during walk-in connect. |
| `fn PhaseEventActionRef::is_stop_sequence_triggered(&self) -> bool` | Whether the stop sequence has been triggered on this action. |
| `fn PhaseEventActionRef::stops_overlays(&self) -> bool` | Whether starting this cutscene closes active message windows and conversations. |
| `fn PhaseEventActionRef::black_time(&self) -> f32` | Pre-cutscene fade-to-black duration in seconds. |
| `fn PhaseEventActionRef::black_fade_total_time(&self) -> f32` | Total duration of the active black fade timer. |
| `fn PhaseEventActionRef::black_fade_timer(&self) -> f32` | Remaining seconds on the black fade timer. |
| `fn PhaseEventActionRef::noise_time(&self) -> f32` | Pre-cutscene noise overlay duration in seconds. |
| `fn PhaseEventActionRef::noise_effect_started(&self) -> bool` | Whether the pre-cutscene noise effect has started. |
| `fn PhaseEventActionRef::noise_effect_total_time(&self) -> f32` | Total duration of the active noise effect timer. |
| `fn PhaseEventActionRef::noise_effect_timer(&self) -> f32` | Remaining seconds on the noise effect timer. |
| `fn PhaseEventActionRef::fade_id(&self) -> i32` | Active screen fade handle owned by this action, or negative when unused. |
| `fn PhaseEventActionRef::is_data_released(&self) -> bool` | Whether preloaded cutscene data has been released. |
| `fn PhaseEventActionRef::caption_wait_total_time(&self) -> f32` | Total wait duration for caption-connect mode. |
| `fn PhaseEventActionRef::caption_wait_timer(&self) -> f32` | Remaining wait timer for caption-connect mode. |
| `fn PhaseEventActionRef::caption_sequence_state(&self) -> i32` | State machine step for caption-connect mode. |
| `fn PhaseEventActionRef::previous_state(&self) -> hap_action_state` | Action state prior to the latest transition. |
| `fn PhaseEventActionRef::start_fade(&self) -> bool` | Whether the gentle start fade is enabled. |
| `fn PhaseEventActionRef::fade_phase(&self) -> i32` | Phase group checked for `Self::start_fade`. |
| `fn PhaseEventActionRef::fade_sub_phase(&self) -> String` | Sub-phase name checked for `Self::start_fade`. |
| `fn PhaseEventActionRef::is_playing(&self) -> bool` | Whether this action currently tracks active cutscene playback. |
| `fn PhaseEventActionRef::next_action(&self) -> Option<PhaseEventActionRef<'t>>` | Next linked cutscene action in the chain, if any. |
| `struct PhaseEventActionMut` | Borrowed mutable view of a `PhaseEventAction`. |
| `fn PhaseEventActionMut::as_ref(&self) -> PhaseEventActionRef<'_>` | Read-only view of this cutscene action. |
| `fn PhaseEventActionMut::set_event_no(&mut self, event_no: i32)` | Sets the authored event number. |
| `fn PhaseEventActionMut::set_event_type(&mut self, event_type: PhaseEventType)` | Sets the asset lookup mode (`normal`, `phase`, or `room`). |
| `fn PhaseEventActionMut::set_start_type(&mut self, start_type: PhaseEventStartType)` | Sets the automatic trigger mode. |
| `fn PhaseEventActionMut::set_release_when_leave_load_area(&mut self, release: bool)` | Sets whether leaving the load area releases preloaded data. |
| `fn PhaseEventActionMut::set_connect_type(&mut self, connect_type: PhaseEventConnectType)` | Sets the pre-playback connect mode. |
| `fn PhaseEventActionMut::set_connect_walk_dist(&mut self, dist: f32)` | Sets the walk-in connect distance. |
| `fn PhaseEventActionMut::set_connect_walk_caption_wait(&mut self, wait: f32)` | Sets the walk-in connect caption wait duration. |
| `fn PhaseEventActionMut::set_stops_overlays(&mut self, stop: bool)` | Sets whether starting playback clears active overlays and conversations. |
| `fn PhaseEventActionMut::set_black_time(&mut self, seconds: f32)` | Sets the pre-playback fade-to-black duration in seconds. |
| `fn PhaseEventActionMut::set_noise_time(&mut self, seconds: f32)` | Sets the pre-playback noise overlay duration in seconds. |
| `fn PhaseEventActionMut::set_start_fade(&mut self, enabled: bool)` | Sets whether the gentle start fade is enabled. |
| `fn PhaseEventActionMut::set_fade_phase(&mut self, phase: i32)` | Sets the phase group checked for `PhaseEventActionRef::start_fade`. |
| `fn PhaseEventActionMut::resolve_data_ids(&mut self)` | Recomputes resolved primary and preload `EventId` values from the action fields. |
| `fn PhaseEventActionMut::load(self) -> bool` | Runs the `LOAD` command on this cutscene action. |
| `fn PhaseEventActionMut::play(self) -> bool` | Runs the `PLAY` command on this cutscene action. |
| `fn PhaseEventActionMut::play_imm(self) -> bool` | Runs the immediate `PLAY_IMM` command on this cutscene action. |
| `fn PhaseEventActionMut::pause(self) -> bool` | Runs the `PAUSE` command on this cutscene action. |
| `fn PhaseEventActionMut::resume(self) -> bool` | Runs the `RESUME` command on this cutscene action. |
| `fn PhaseEventActionMut::stop(self) -> bool` | Runs the `STOP` command on this cutscene action. |
| `fn PhaseEventActionMut::release_data(self) -> bool` | Releases preloaded event data when not blocked by active playback states. |
| `fn ActionRef::as_phase_event(self) -> Option<PhaseEventActionRef<'t>>` | Views this action as a `PhaseEventActionRef` when it is a cutscene action. |
| `fn ActionMut::as_phase_event(&mut self) -> Option<PhaseEventActionMut<'_>>` | Views this action as a mutable `PhaseEventActionMut` when it is a cutscene action. |
| `fn ActionMut::stop_cutscene(self) -> bool` | Runs the `STOP` command of a cutscene action: the playing event is stopped and its skip is requested, as when a list sends the command. `false` unless the action is a cutscene action that plays or is paused. Consumes the view, since the command sets and signals the action's state. |
| `fn phase_event_queue(_scene: &Scene<'_>) -> Vec<Puid>` | Returns the queued cutscene action PUIDs waiting in the global phase event queue. |
| `fn clear_phase_event_queue(_scene: &mut Scene<'_>)` | Clears all pending cutscene action PUIDs from the global phase event queue. |
| `fn play_queued_phase_event(_scene: &mut Scene<'_>)` | Dequeues and starts the next cutscene action in the global phase event queue. |
| `fn skip_cutscenes(scene: &mut Scene<'_>) -> usize` | Sends `STOP` to every cutscene action that plays or is paused, and returns how many took it. |

## `nierbindings::gameext::hap::document`

HAP action documents.

Source: [document.rs](../../../../nams/nierbindings/src/gameext/hap/document.rs)

| Item | What it does |
| --- | --- |
| `enum Value` | One value of an element, in the type the class wrote it with. |
| `fn Value::text(&self) -> Option<Cow<'_, str>>` | Borrows or decodes the text of a valid Shift-JIS string value. |
| `fn Value::integer(&self) -> Option<i128>` | The value of an integer or a bool; `None` for floats and text. |
| `fn Value::float(&self) -> Option<f64>` | The value of a float; `None` for everything else. |
| `struct XyzType` | The vector type recorded by the archive in this run. |
| `fn XyzType::get(hap: &impl CanReadHap) -> Option<Self>` | Copies the registered vector type for use with owned documents from this run. |
| `enum FieldEditError` | Why an element edit could not be applied. |
| `struct Element` | One element: the name and type id the class asked for, the values it wrote into the element and the elements it opened inside. |
| `fn Element::name_from_bytes(bytes: &[u8]) -> String` | An element name as a class passes it: Shift-JIS bytes. |
| `fn Element::as_ref(&self) -> ElementRef<'_>` | Borrows this element for reading. |
| `fn Element::as_mut(&mut self) -> ElementMut<'_>` | Borrows this element for editing. |
| `struct ElementRef` | A read-only view of a document element. |
| `fn ElementRef::name(self) -> &'a str` | The name written by the class. |
| `fn ElementRef::type_id(self) -> u32` | The type id written for this element. |
| `fn ElementRef::values(self) -> &'a [Value]` | The scalar values in archive order. |
| `fn ElementRef::children(self) -> impl ExactSizeIterator<Item = Self> + DoubleEndedIterator` | The child elements in archive order. |
| `fn ElementRef::to_owned(self) -> Element` | Copies the element and its descendants. |
| `fn ElementRef::xyz(self, ty: XyzType) -> Option<cVec3>` | Reads the three components of a vector field. |
| `fn ElementRef::list_entries(self) -> Option<impl ExactSizeIterator<Item = Self> + DoubleEndedIterator>` | The value entries of a size- or count-prefixed field in document order. |
| `struct ElementMut` | An exclusive view of a document element. |
| `fn ElementMut::set_value(&mut self, index: usize, value: Value) -> Result<(), FieldEditError>` | Replaces a scalar at its archive index while preserving its type. |
| `fn ElementMut::set_text(&mut self, index: usize, text: &str) -> Result<(), FieldEditError>` | Encodes a string into an existing text slot without changing any other value. |
| `fn ElementMut::as_ref(&self) -> ElementRef<'_>` | Borrows the current contents for reading. |
| `fn ElementMut::child_mut(&mut self, index: usize) -> Option<ElementMut<'_>>` | Borrows the child at its index in archive order for editing. |
| `fn ElementMut::list_entry_mut(&mut self, index: usize) -> Result<ElementMut<'_>, FieldEditError>` | Borrows a counted list entry by its index among the values. |
| `fn ElementMut::set_xyz(&mut self, ty: XyzType, xyz: cVec3) -> Result<(), FieldEditError>` | Writes the three components of a vector field. |
| `fn ElementMut::insert_list_entry(&mut self, index: usize, entry: Element) -> Result<(), FieldEditError>` | Inserts a supplied value at an entry index, including the end of the list. |
| `fn ElementMut::remove_list_entry(&mut self, index: usize) -> Result<Element, FieldEditError>` | Removes the value at an entry index and updates the stored count. |
| `struct Document` | The top-level elements of a list. |
| `fn Document::roots(&self) -> impl ExactSizeIterator<Item = ElementRef<'_>> + DoubleEndedIterator` | Borrows the top-level elements for reading in archive order. |
| `fn Document::root_mut(&mut self, index: usize) -> Option<ElementMut<'_>>` | Borrows the top-level element at its index for editing. |

## `nierbindings::gameext::hap::document_archivez_ext`

The archives a hap is read through: the `.yax` records of a pak, the zlib XML of a `.z` and the save-state document trees all reach the same `parse` of every action.

Source: [document_archivez_ext.rs](../../../../nams/nierbindings/src/gameext/hap/document_archivez_ext.rs)

| Item | What it does |
| --- | --- |
| `const TYPE_BOOL` |  |
| `const TYPE_INT32` |  |
| `const TYPE_FLOAT32` |  |
| `const TYPE_NODE` |  |
| `fn Archive::has_data(&mut self) -> bool` | False while the archive is writing rather than reading. A read then leaves its target alone, which is how a missing element keeps its default. |
| `fn Archive::is_binary_format(&mut self) -> bool` | Whether the archive uses the binary format: true for the binary output archive, false for the document readers. |
| `fn Archive::is_sequential(&mut self) -> bool` | True when the archive stores no element names: every element is found where it is asked for, and a value equal to its default is still written. |
| `fn Archive::find_node(&mut self, name: &CStr, type_id: lib::TypeId) -> bool` | Steps into the element `name`, so the reads that follow read inside it; false when it is missing, and the reader then stays where it was. |
| `fn Archive::end_section(&mut self, name: &CStr, type_id: lib::TypeId)` | Steps back out of the element `name` that `find_node` stepped into. |
| `fn Archive::read_present(&mut self, name: &CStr, type_id: lib::TypeId, body: impl FnOnce(&mut Self) -> bool) -> Option<bool>` | Steps into `name`, runs `body` on it and steps out, the way every element reader does. `None` when the element is missing; a missing element consumes nothing. |
| `fn Archive::read_string(&mut self, name: &CStr, type_id: lib::TypeId) -> Option<String>` | The text of the element `name`; `None` when it is missing or the archive writes. |
| `fn Archive::read_string_here(&mut self) -> Option<String>` | The text of the element already stepped into; `None` on an archive that writes. |
| `unsafe fn DocumentArchiveZ::from_uncompressed_hap_data(uncompressed_data: *mut c_void) -> Self` | Builds a `DocumentArchiveZ` over an uncompressed `.yax` buffer, reading the leading `u32` as `recordCount`. Safety: When non-null, `uncompressed_data` must point to a readable `.yax` buffer of at least 4 bytes that outlives the returned archive. |
| `struct YaxArchive` | The game's reader over one `.yax` document, read in place. |
| `fn YaxArchive::new(yax: &'a [u8]) -> Option<Self>` | `None` when the reader would read past `yax`. |
| `fn YaxArchive::top_level_count(&self, name: &str) -> usize` | How many top-level elements are named `name`. |
| `fn YaxArchive::as_ptr(&mut self) -> *mut Archive` | The reader as an `Archive` pointer for the readers that take one, valid while this `YaxArchive` lives and does not move. |
| `fn Archive::downcast_mut<T: IsArchiveChildClass + VTClass>(&mut self) -> Option<&mut T>` | The archive as its class `T`, when it is one. |
| `fn DocumentArchiveZ::peek_id_element(&self, name: &CStr) -> Option<u32>` | The id in element `name` that the next read returns, without moving the archive. |
| `fn Archive::read_bool_element(&mut self, name: &CStr, value: &mut bool) -> bool` | Steps into the element `name`, reads it into `value` and steps out; false when the element is missing or does not read. |
| `fn Archive::read_int_element(&mut self, name: &CStr, value: &mut i32) -> bool` | Steps into the element `name`, reads it into `value` and steps out; false when the element is missing or does not read. |
| `fn Archive::read_float_element(&mut self, name: &CStr, value: &mut f32) -> bool` | Steps into the element `name`, reads it into `value` and steps out; false when the element is missing or does not read. |
| `fn Archive::read_id_element(&mut self, name: &CStr, value: &mut u32) -> bool` | Steps into the element `name`, reads it into `value` as an unsigned 32-bit id and steps out; false when the element is missing or does not read. |
| `fn Archive::read_hashed_string_element(&mut self, name: &CStr, value: &mut hap::HashedString) -> bool` | Reads the text of the element `name` into `value` as an interned string, releasing the one `value` held; false when the element is missing or does not read. |
| `fn Archive::read_text_into_hashed_string(&mut self, value: &mut hap::HashedString) -> bool` | The text of the element already stepped into, as an engine refcounted string. |
| `fn Archive::read_vector(&mut self, value: &mut Math::cVec4) -> bool` | The `x`/`y`/`z` of the element already stepped into. Reading sets `w` to `1.0`. |
| `fn Archive::read_puid_element(&mut self, name: &CStr, puid: &mut hap::Puid) -> bool` | Reads the reference in the element `name` into `puid`: the `code` (the crc of a class name) and the `id` of what it names; false when the element, its `code` or its `id` is missing. An archive that writes writes `puid` instead. |
| `fn Archive::read_area_element(&mut self, name: &CStr, area: &mut ActionAreaMixin) -> bool` | Reads the area set in the element `name` into `area`: its `layer`, its `link` to another area action and its list of shapes; false when the element is missing or does not read. |
| `fn Archive::read_condition_element(&mut self, name: &CStr, condition: &mut hap::ConditionMixin) -> bool` | Reads the condition in the element `name`: its `type`, the `puid` of what it watches, its `condition` with a `state` and a `pred`, and its `args`; false when the element, the `puid` or the `condition` is missing. |
| `fn Archive::read_multi_condition_element(&mut self, name: &CStr, conditions: &mut MultiConditionMixin) -> bool` | Reads the condition list in the element `name`: its `conditions` and its `type`; false when the element or its `conditions` is missing. |
| `fn Archive::read_location_element(&mut self, name: &CStr, location: &mut hap::LocationMixin) -> bool` | Reads the location in the element `name` through the location's own parse, which for a plain location reads `position`, `rotation` and `parent`; false when the element is missing or does not read. |
| `fn Archive::read_script_element(&mut self, name: &CStr, script: &mut hap::ScriptMixin) -> bool` | Reads the script `id` in the element `name` into `script`, a missing one as 0; an id other than the script's current one that is 0 or taken by another script becomes a random id instead, which steps the main RNG; false when the element is missing or its id does not read. |
| `fn Archive::read_state_element(&mut self, name: &CStr, state: &mut hap::State) -> bool` | Reads the state in the element `name`: its `label` and its `value`, a missing one read as no label or 0; false when the element is missing or a part does not read. |
| `fn Archive::read_state_body(&mut self, state: &mut hap::State) -> bool` | `label` and `value` of the state element already stepped into. |
| `fn Archive::read_child_section(&mut self, name: &CStr, node: &mut DocumentNode) -> bool` | Reads the element `name` as a tree of `tag`/`value` nodes into `node`, replacing its children; false when the element is missing or does not read. An archive that writes writes `node` instead. |
| `fn Archive::read_action_attribute(&mut self, attribute: &mut u32) -> bool` | The `attribute` bits of the action element already stepped into; keeps the low five bits and derives `0x400` from `off-on-reset`. |
| `fn Archive::read_vec3_array(&mut self, values: &mut DynamicArray<Hw::cVec3>) -> bool` | A `<size>`-prefixed list of vectors. |
| `fn Archive::read_list<T>(&mut self, name: &CStr, items: &mut [T], mut read_item: impl FnMut(&mut Self, &mut T) -> bool) -> Option<usize>` | A `<size>`-prefixed list: the count as a strict int element, then one `value` element per item, which is how the game writes every list into the binary hap. Returns how many items were read; a missing list reads as empty. |
| `fn Archive::read_state_element_if_present(&mut self, name: &CStr, state: &mut hap::State) -> Option<bool>` | Reads the state in the element `name` as `read_state_element` does; `None` when the element is missing, else whether its `label` and `value` read. |
| `fn Archive::read_puid_element_if_present(&mut self, name: &CStr, puid: &mut hap::Puid) -> Option<bool>` | Reads the reference in the element `name` as `read_puid_element` does; `None` when the element is missing, else whether its `code` and `id` read. |
| `fn Archive::read_multi_condition_element_if_present(&mut self, name: &CStr, conditions: &mut MultiConditionMixin) -> Option<bool>` | Reads the condition list in the element `name` as `read_multi_condition_element` does; `None` when the element is missing, else whether its `conditions` and `type` read. |
| `fn Archive::read_location_element_if_present(&mut self, name: &CStr, location: &mut hap::LocationMixin) -> Option<bool>` | The body is the location's own `parse`, which for a `LocationMixin` is `Self::read_pos_rot`. |
| `fn Archive::read_bool_property(&mut self, name: &CStr, value: &mut bool) -> bool` | Reads the element `name` into `value`; a missing element leaves `value` as it is and still succeeds, false only when the element is there but does not read. |
| `fn Archive::read_int_property(&mut self, name: &CStr, value: &mut i32) -> bool` | Reads the element `name` into `value`; a missing element leaves `value` as it is and still succeeds, false only when the element is there but does not read. |
| `fn Archive::read_float_property(&mut self, name: &CStr, value: &mut f32) -> bool` | Reads the element `name` into `value`; a missing element leaves `value` as it is and still succeeds, false only when the element is there but does not read. |
| `fn Archive::read_area_property(&mut self, name: &CStr, area: &mut ActionAreaMixin) -> bool` | Reads the area set (`layer`, `link` and shapes) in the element `name` into `area`; a missing element leaves `area` as it is and still succeeds, false only when the element is there but does not read. |
| `fn Archive::read_condition_property(&mut self, name: &CStr, condition: &mut hap::ConditionMixin) -> bool` | Reads the condition in the element `name` as `read_condition_element` does, but a missing element leaves `condition` as it is and still succeeds. |
| `fn Archive::read_entity_layouts_property(&mut self, name: &CStr, layouts: &mut EntityLayoutsMixins) -> bool` | The `normal`/`hard`/`extream` layout sets of one element. |
| `fn Archive::read_entity_layouts_values(&mut self, name: &CStr, layouts: &mut EntityLayoutsMixin) -> bool` | One difficulty's layout values, the inner half of `Self::read_entity_layouts_property`. |
| `fn Archive::read_area_property_or(&mut self, name: &CStr, area: &mut ActionAreaMixin, is_default: bool) -> bool` | Reads exactly like `Self::read_area_property`; `is_default` only matters while writing, where an empty mixin leaves the element out. |
| `fn Archive::read_bool_property_or(&mut self, name: &CStr, value: &mut bool, default: bool) -> bool` | Reads the element `name` into `value`; a missing element sets `value` to `default` and still succeeds, false only when the element is there but does not read. |
| `fn Archive::read_int_property_or(&mut self, name: &CStr, value: &mut i32, default: i32) -> bool` | Reads the element `name` into `value`; a missing element sets `value` to `default` and still succeeds, false only when the element is there but does not read. |
| `fn Archive::read_float_property_or(&mut self, name: &CStr, value: &mut f32, default: f32) -> bool` | Reads the element `name` into `value`; a missing element sets `value` to `default` and still succeeds, false only when the element is there but does not read. |
| `fn Archive::read_id_property_or(&mut self, name: &CStr, value: &mut i32, default: i32) -> bool` | Reads the element `name` into `value` as an unsigned 32-bit id; a missing element sets `value` to `default` and still succeeds, false only when the element is there but does not read. |
| `fn Archive::read_vector_property_or(&mut self, name: &CStr, value: &mut Math::cVec4, default: Math::cVec4) -> bool` | Reads the `x`, `y` and `z` of the element `name` into `value` with `w` set to 1; a missing element sets `value` to `default` and still succeeds, false only when the element is there but does not read. |
| `fn Archive::read_int_range_property_or(&mut self, name: &CStr, range: &mut hap::IntRange, default: &mut hap::IntRange) -> bool` | Reads the `min` and `max` of the element `name` into `range`, each 0 when missing and the two swapped when `min` is the larger; a missing element sets `range` to `default` and still succeeds. |
| `fn Archive::read_float_range_property_or(&mut self, name: &CStr, range: &mut hap::FloatRange, default: &mut hap::FloatRange) -> bool` | Reads the `min` and `max` of the element `name` into `range`, each 0 when missing and the two swapped when `min` is the larger; a missing element sets `range` to `default` and still succeeds. |
| `fn Archive::read_parent_property_or(&mut self, name: &CStr, value: &mut MatrixPuid, default: &mut MatrixPuid) -> bool` | The `parent` element of a layout. |
| `fn Archive::read_param_property_or(&mut self, name: &CStr, value: &mut hap::MetaParamHandle, default: &mut hap::MetaParamHandle) -> bool` | Reads or writes a layout's named parameter block, applying the default when reading an absent block. |
| `fn Archive::read_state_label_property_or(&mut self, name: &CStr, value: &mut hap::State, default: &mut hap::State) -> bool` | The `label` of a state, without its `value`. |
| `fn Archive::read_areas(&mut self, areas: &mut hap::ActionAreas) -> bool` | Reads an area set from the element already stepped into: its `layer` and its `link`, 0 and none when missing, and its list of shapes, which replaces the old one; false when one of them is there but does not read. |
| `fn Archive::read_pos_rot(&mut self, location: &mut hap::LocationMixin) -> bool` | Reads a location's `position`, `rotation` and `parent` from the element already stepped into; a missing one reads as zero or no parent, false when one is there but does not read. |
| `fn Archive::read_variables(&mut self, variables: &mut hap::ActionVariablesMixin) -> bool` |  |
| `fn Archive::read_meta_param(&mut self, param: &mut hap::MetaParamMixin) -> bool` | Reads the `param` block of a parameter mixin from the element already stepped into; a missing `param` sets the empty block, false when it is there but does not read. An archive that writes writes the block instead. |
| `fn Archive::read_curve(&mut self, curve: &mut hap::BezierCurveMixinT_BezierCurveAction_MyNode) -> bool` | Reads a bezier curve from the element already stepped into: its `attribute` and `parent`, then its `controls` and `nodes` lists. |

## `nierbindings::gameext::hap::document_node_ext`

HAP documents.

Source: [document_node_ext.rs](../../../../nams/nierbindings/src/gameext/hap/document_node_ext.rs)

| Item | What it does |
| --- | --- |
| `trait DocumentNodeExt` |  |
| `unsafe fn find_record(record_name: &str) -> Option<&'static mut DocumentNode>` | The tree of the first document named `record_name` in the document list whose own attribute does not switch it off; unlike the document system's own lookup it does not check whether the document's group is off. `None` when there is none. Safety: The document list must be initialized and not concurrently modified, and no aliasing reference to the returned node may coexist. |
| `unsafe fn find_all_records(record_name: &str) -> Vec<*mut DocumentNode>` | The trees of every document named `record_name` whose own attribute does not switch it off, in document list order; whether a document's group is off is not checked. Safety: The document list must be initialized and not concurrently modified during traversal. |
| `fn inject_nodes(record_name: &str, keys: &[&str]) -> u32` | Inject child nodes (by key) into a DocumentRecord. |
| `fn inject_nodes_with_values(record_name: &str, entries: &[(&str, &str)]) -> u32` | Inject child nodes with key AND value. |
| `fn inject_subtree(record_name: &str, parent_key: &str, children: &[(&str, &str)]) -> bool` | Inject a subtree: a parent node (by key) with child key/value pairs. |

## `nierbindings::gameext::hap::document::metaparams`

Meta-parameters of layout placements and generator items.

Source: [metaparams.rs](../../../../nams/nierbindings/src/gameext/hap/document/metaparams.rs)

| Item | What it does |
| --- | --- |
| `struct ParamPuid` | The class code and target ID stored in a parameter reference. |
| `enum MetaParamValue` | A parameter body in its archived type, with strings borrowed as Shift-JIS bytes. |
| `fn MetaParamValue::code(self) -> u32` | The file code for this body. |
| `fn MetaParamValue::archive_input(self, name: &[u8]) -> Result<Document, MetaParamError>` | Creates input fields for a named entry to be read by the native archive. |
| `enum MetaParamError` | Why a placement parameter could not be read or changed. |
| `struct MetaParamRef` | A named parameter borrowed from its placement block. |
| `fn MetaParamRef::body(self) -> Option<ElementRef<'a>>` | The full body tree, including fields of unfamiliar registered types. |
| `fn MetaParamRef::to_owned(self) -> MetaParamEntry` | Copies the entry with the element types needed to insert it in another placement. |
| `struct MetaParamEntry` | An owned parameter entry with its native archive element types. |
| `struct MetaParamsRef` | The ordered parameters of one object entry, including an omitted empty block. |
| `fn MetaParamsRef::len(self) -> usize` | The number of named entries. |
| `fn MetaParamsRef::is_empty(self) -> bool` | Whether this placement has no named entries. |
| `fn MetaParamsRef::entries(self) -> impl ExactSizeIterator<Item = Result<MetaParamRef<'a>, MetaParamError>> + DoubleEndedIterator` | Reads each entry in archive order, including repeated names. |
| `fn MetaParamsRef::to_owned(self) -> Option<MetaParamBlock>` | Copies an explicitly present block with all its archive element types. |
| `fn MetaParamsRef::get(self, index: usize) -> Result<MetaParamRef<'a>, MetaParamError>` | Reads the parameter at its index in archive order. |
| `struct MetaParamsMut` | An exclusive view of an object entry's ordered parameters. |
| `fn MetaParamsMut::as_ref(&self) -> MetaParamsRef<'_>` | Borrows the current entries for reading. |
| `fn MetaParamsMut::rename(&mut self, index: usize, name: &[u8]) -> Result<(), MetaParamError>` | Changes a name while preserving its type, body and position. |
| `fn MetaParamsMut::set_value(&mut self, index: usize, value: MetaParamValue<'_>) -> Result<(), MetaParamError>` | Changes an existing body of the same type. |
| `fn MetaParamsMut::replace(&mut self, index: usize, entry: &MetaParamEntry) -> Result<(), MetaParamError>` | Replaces one entry, including its name and type. |
| `fn MetaParamsMut::insert(&mut self, index: usize, entry: &MetaParamEntry) -> Result<(), MetaParamError>` | Inserts an entry at its index and creates an omitted parameter block when needed. |
| `fn MetaParamsMut::remove(&mut self, index: usize) -> Result<(), MetaParamError>` | Removes one entry and updates the count. |
| `fn ElementRef::layout_params(self) -> Result<LayoutParamsRef<'a>, MetaParamError>` | Reads the parameter block directly owned by this layout placement. |
| `fn ElementRef::generator_item_params(self, index: usize) -> Result<MetaParamsRef<'a>, MetaParamError>` | Reads the parameters of the indexed item in this EnemyGenerator action. |
| `fn ElementMut::layout_params_mut(&mut self) -> Result<LayoutParamsMut<'_>, MetaParamError>` | Edits the parameter block directly owned by this layout placement. |
| `fn ElementMut::generator_item_params_mut(&mut self, index: usize) -> Result<MetaParamsMut<'_>, MetaParamError>` | Edits the parameters of the indexed item in this EnemyGenerator action. |
| `struct MetaParamBlock` | An owned parameter block that can be inspected and edited away from a scene task. |
| `fn MetaParamBlock::from_document(document: Document) -> Result<Self, MetaParamError>` | Checks the count and bodies of a single archived parameter block. |
| `fn MetaParamBlock::document(&self) -> &Document` | The full block in archive order. |
| `fn MetaParamBlock::as_ref(&self) -> MetaParamsRef<'_>` | Reads the entries of this block. |
| `fn MetaParamBlock::as_mut(&mut self) -> MetaParamsMut<'_>` | Edits the entries of this block. |
| `fn MetaParamBlock::check_opaque_bodies(&self, source: &Self) -> Result<(), MetaParamError>` | Checks that every unfamiliar body already occurs in a block written by the native archive. |

## `nierbindings::gameext::hap::fast_travel`

HAP fast travel points and jumps.

Source: [fast_travel.rs](../../../../nams/nierbindings/src/gameext/hap/fast_travel.rs)

| Item | What it does |
| --- | --- |
| `struct TravelPointInfo` | A loaded access-point travel action. |
| `fn travel_points(hap: &impl CanReadHap) -> Vec<TravelPointInfo>` | All loaded travel points currently registered in the fast-travel state object. |
| `fn is_fast_traveling() -> bool` | Whether a fast-travel jump is currently queued or in progress. |
| `enum FastTravelError` | Reason a fast-travel request was rejected. |
| `fn fast_travel(_scene: &mut Scene<'_>, codename: &str) -> Result<(), FastTravelError>` | Starts a fast-travel jump to the named access point `codename`. |
| `fn is_fast_travel_unlocked(codename: &str) -> bool` | Whether the access point `codename` is marked unlocked in the current save. |
| `fn unlock_fast_travel(_scene: &mut Scene<'_>, codename: &str)` | Marks the access point `codename` as unlocked in the current save when known. |
| `fn travel_to_hashed_key(_scene: &mut Scene<'_>, key: &HashedString) -> bool` | Starts a fast-travel jump directly to the access point identified by `key`. |
| `fn set_save_flag_conditionally(_scene: &mut Scene<'_>, flag_name: &CStr)` | Sets the save flag named by `flag_name` conditionally on the scene thread. |

## `nierbindings::gameext::hap::grid`

The grid HAP registry.

Source: [grid.rs](../../../../nams/nierbindings/src/gameext/hap/grid.rs)

| Item | What it does |
| --- | --- |
| `fn GridCategory::entries(&self) -> &[Entry]` | Registered grid HAPs, one per loaded grid. |
| `fn GridCategory::group_of(&self, grid_id: i32) -> Option<u32>` | The id of the HAP group that holds the grid HAP of `grid_id`, `None` when no grid HAP with that id is registered. |
| `fn GridCategory::load_grid(&mut self, rri: &mut cRoomReadInfo)` | Creates a HAP group named `g` plus the grid id in five hex digits for the grid `rri` reads, registers it, loads that grid's HAP from its file into it and, when that load succeeds, checks the tokens of every loaded group again; grid ids 0x5000 to 0x6000, 0x20000 to 0x2ffff and 0x40000 to 0x4ffff and an id already registered do nothing, and with the registry full nothing is registered or loaded. |
| `fn GridCategory::apply_grid_loaded(&mut self, rri: &mut cRoomReadInfo)` | When the grid `rri` reads has a registered grid HAP and its id lies outside 0x5000 to 0x6000, 0x20000 to 0x2ffff and 0x40000 to 0x4ffff, checks the tokens of every loaded group against the current state again; otherwise does nothing. |
| `fn GridCategory::entry_capacity(&self) -> usize` | Grid HAPs the registry can hold. `LoadHapGrids` skips a grid's HAP once the registry is full, so this must stay above the number of grids resident at once. |
| `unsafe fn GridCategory::grow_registry(&mut self, capacity: usize, heap: &mut cHeapInfo) -> bool` | Repoints the registry at `capacity` entries allocated from `heap`, past the 32 inline slots. The inline storage is part of the global and stays unused. Safety: Runs after `HapGroupGrid::Init` set the vtables and before any grid loads, and `heap` outlives the registry's use. |

## `nierbindings::gameext::hap::group`

HAP groups: `hap::GroupImpl`, read from a file next to its lists, linked into the system's group chain and slot table, and switching the lists and groups below it.

Source: [group.rs](../../../../nams/nierbindings/src/gameext/hap/group.rs)

| Item | What it does |
| --- | --- |
| `struct GroupHandle` | Names a group by the id it carries in its file. |
| `const fn GroupHandle::new(id: u32) -> Self` | Names the group whose id is `id`; nothing is looked up until `get`. |
| `const fn GroupHandle::id(self) -> u32` | The group id the handle names, as `GroupRef::id` reports it. |
| `fn GroupHandle::get<'t>(self, hap: &'t impl CanReadHap) -> Option<GroupRef<'t>>` | A read view of the group, when it is loaded. |
| `fn GroupHandle::get_mut<'t>(self, scene: &'t mut Scene<'_>) -> Option<GroupMut<'t>>` | A write view of the group, when it is loaded. |
| `struct GroupRef` | A group, readable while the token is borrowed. |
| `fn GroupRef::handle(&self) -> GroupHandle` | A handle to this group by its id, which finds the group while it is loaded. |
| `fn GroupRef::id(&self) -> u32` | The group's id: the `id` from its file, or for a group created at runtime, such as a grid's group, the crc32 of its name with bit 28 cleared. |
| `fn GroupRef::slot_id(&self) -> u32` | The group's slot id in the group table. |
| `fn GroupRef::name(&self) -> String` | The group's name: the `name` from its file, or the one it was created with at runtime. |
| `fn GroupRef::full_name(&self) -> String` | The group's slash-separated path from its root parent down to this group. |
| `fn GroupRef::owner(&self) -> String` | The group's `owner` text from its file. |
| `fn GroupRef::comment(&self) -> String` | The group's `comment` text from its file. |
| `fn GroupRef::priority(&self) -> i32` | The group's `priority` from its file. |
| `fn GroupRef::flags(&self) -> HapGroupFlags` | The group's attribute flags: the ones its file's `attribute` sets plus the ones scripts and token checks set while it runs. |
| `fn GroupRef::parent(&self) -> Option<GroupRef<'t>>` | The group above this one, none for a top group. |
| `fn GroupRef::is_on(&self) -> bool` | Whether neither the group nor a group above it is switched off. |
| `fn GroupRef::tokens(self) -> impl Iterator<Item = GroupToken<'t>>` | The group's tokens; a token whose category was not found when its file was read is left out. |
| `fn GroupRef::token_mode(&self) -> TokenMode` | What the group does when its tokens are checked; the result of the last check is in `flags()`. |
| `fn GroupRef::token_matches(self) -> impl Iterator<Item = (TokenCategoryRef<'t>, TokenMatch)>` | Each token category's answer for the group's tokens; categories it names no token of are left out. |
| `struct GroupMut` | A group, writable while the `Scene` token is borrowed exclusively. |
| `fn GroupMut::as_ref(&self) -> GroupRef<'_>` | A read view that cannot outlive this write view. |
| `fn GroupMut::enable(&mut self)` | Switches the group back on, as a script's enable command does. |
| `fn GroupMut::disable(&mut self)` | Switches the group off, as a script's disable command does. |
| `fn GroupMut::reset(&mut self)` | Puts the group back into the on or off state its file starts it in, as a script's reset command does. |
| `fn GroupMut::apply_token_conditions(&mut self)` | Checks the group's tokens against the current state again and stores the result in its flags. |

## `nierbindings::gameext::hap::hap_command`

Declare a receiver method with `hap_command!` and register it from your plugin with `host_services().hap_commands.register(...)`.

Source: [hap_command.rs](../../../../nams/nierbindings/src/gameext/hap/hap_command.rs)

| Item | What it does |
| --- | --- |
| `trait HapCommandTarget` | A receiver with a native adapter for a command without arguments or a return value. |
| `struct HapCommand` | A named command whose handler takes a mutable receiver and no additional arguments. |
| `const fn HapCommand::new(method: &'static str, handler: extern "C" fn(Option<&mut T>)) -> Self` | Declares a method for this receiver type. |
| `fn HapCommand::method(&self) -> &'static str` | The method name used by HAP scripts. |
| `fn HapCommand::handler(&self) -> extern "C" fn(Option<&mut T>)` | The callback for a resolved receiver. |
| `macro hap_command!` | Declares a typed command under its HAP method name. |

## `nierbindings::gameext::hap::layouts`

Entity layouts.

Source: [layouts.rs](../../../../nams/nierbindings/src/gameext/hap/layouts.rs)

| Item | What it does |
| --- | --- |
| `struct LayoutParamEdit` | An owned parameter handle staged under an exclusive scene borrow. |
| `fn LayoutParamEdit::detached(_scene: &'t mut Scene<'_>) -> Self` | Starts with an empty parameter block for archive conversion. |
| `fn LayoutParamEdit::loaded(_scene: &'t mut Scene<'_>, id: u32) -> Option<Self>` | Resolves a loaded placement by its ID and retains its current parameters. |
| `fn LayoutParamEdit::in_list(list: &'t mut ListMut<'_>, id: u32) -> Option<Self>` | Resolves a placement within one exclusively borrowed list. |
| `fn LayoutParamEdit::key(&self) -> u32` | The content key of this block, or zero for an empty block. |
| `fn LayoutParamEdit::archive(&mut self, archive: &mut Archive) -> bool` | Transfers the staged parameters through the archive's named param section. |
| `fn LayoutParamEdit::commit(mut self) -> bool` | Assigns the staged handle to the selected placement. |
| `fn EntityLayoutAction::construct(&mut self)` | Builds an empty entity layout action in place over `self`: its action base, its three layout sections and its parameter block, linked to it; what `self` held is overwritten, not freed. |
| `fn EntityLayout::new_detached() -> Self` | A layout that belongs to no layout section. |
| `fn EntityLayout::from_scene_id(scene_id: u32) -> Option<&'static mut EntityLayout>` | The layout with `scene_id`. |
| `fn EntityLayout::from_id(id: u32) -> Option<&'static EntityLayout>` | The layout with `id`, the id a puid names it by. |
| `fn EntityLayout::from_id_mut(id: u32) -> Option<&'static mut EntityLayout>` | Mutable reference to the layout with `id`, the id a puid names it by. |
| `fn EntityLayout::id(&self) -> u32` | The id a puid names the layout by. |
| `fn EntityLayout::alias_str(&self) -> Option<String>` | Layout alias string when present and non-empty. |
| `fn EntityLayout::owner_action_id(&self) -> Option<u32>` | Owning HAP action id when the layout belongs to a mixin attached to an action. |
| `fn EntityLayout::state(&self) -> LayoutState` | How far the layout's object has got through being loaded. |
| `fn EntityLayout::world_position(&self) -> cVec3` | Live entity position when spawned, otherwise the placement's authored world position. |
| `fn EntityLayout::world_rotation(&self) -> cVec3` | Placement rotation in world space, combined with its parent matrix when one resolves. |
| `fn HapSystem::loaded_layouts(self) -> impl Iterator<Item = &'t EntityLayout>` | Every layout built in memory, whether its action's list is active or not, in the order of the layout chain. |
| `fn HapSystem::layout(self, id: u32) -> Option<&'t EntityLayout>` | The layout with `id`, as a puid finds it. |
| `fn HapSystem::layout_by_id(self, id: u32) -> Option<&'t EntityLayout>` | The layout with `id`, falling back to a scan over loaded layouts when not indexed. |
| `fn HapSystem::active_owner(self, layout: &EntityLayout) -> Option<ActionRef<'t>>` | The action that sets `layout`, when that action is in an active list. |
| `fn ActionRef::layouts(self) -> impl Iterator<Item = &'t EntityLayout>` | The placements the action sets, the last linked section first. |
| `fn ActionRef::entity_handles(self) -> Vec<EntityHandle>` | Deduplicated non-zero entity handles owned by this action's layouts and enemy generator. |
| `struct LayoutMut` | A placement, writable while the `Scene` token is borrowed exclusively. |
| `fn LayoutMut::get(&self) -> &EntityLayout` | The placement for reading. |
| `fn LayoutMut::set_object(&mut self, object: eObj)` | Sets the object the placement creates. |
| `fn LayoutMut::set_position(&mut self, position: cVec3)` | Sets the placement's position, in the space of its layout section's parent when that parent resolves, else in world space. |
| `fn LayoutMut::set_rotation(&mut self, rotation: cVec3)` | Sets the rotation as euler angles. |
| `fn LayoutMut::set_scale(&mut self, x: f32, y: f32, z: f32)` | Sets the placement's scale on x, y and z, applied with its position and rotation when its transform is built. |
| `fn LayoutMut::set_setup(&mut self, set_type: i32, set_rtn: i32, set_flag: i32)` | Sets the three values the created object is set up with. |
| `fn ActionMut::layouts_mut(&mut self) -> impl Iterator<Item = LayoutMut<'_>>` | The placements the action sets, writable; they apply when the action creates its objects. |

## `nierbindings::gameext::hap::list`

HAP lists: `hap::Hap`, one action list read from a file, held by the system and switched by its group.

Source: [list.rs](../../../../nams/nierbindings/src/gameext/hap/list.rs)

| Item | What it does |
| --- | --- |
| `struct ListHandle` | Names a list by the id it carries in its file. |
| `const fn ListHandle::new(id: u32) -> Self` | Names the list that carries the id `id`; nothing is looked up until `get`. |
| `const fn ListHandle::id(self) -> u32` | The list id the handle names, as `ListRef::id` reports it. |
| `fn ListHandle::get<'t>(self, hap: &'t impl CanReadHap) -> Option<ListRef<'t>>` | A read view of the list, when it is active. |
| `fn ListHandle::get_mut<'t>(self, scene: &'t mut Scene<'_>) -> Option<ListMut<'t>>` | A write view of the list, when it is active. |
| `fn ListHandle::get_pending_mut<'t>(self, scene: &'t mut Scene<'_>) -> Option<ListMut<'t>>` | A write view of the list, while it waits as pending. |
| `struct ListRef` | A list, readable while the token is borrowed. |
| `fn ListRef::handle(&self) -> ListHandle` | A handle to this list by its id, which finds the list while it is active or, through `get_pending_mut`, pending. |
| `fn ListRef::id(&self) -> u32` | The list's id: the `id` from its file, or for a detached list 0 until activation gives it an id no other list has. |
| `fn ListRef::name(&self) -> String` | The list's name: the `name` from its file, or the one a detached list was made with. |
| `fn ListRef::owner(&self) -> String` | The list's `owner` text from its file. |
| `fn ListRef::comment(&self) -> String` | The list's `comment` text from its file. |
| `fn ListRef::priority(&self) -> i32` | The list's `priority` from its file. |
| `fn ListRef::group(&self) -> Option<GroupRef<'t>>` | The group that switches the list. |
| `fn ListRef::attribute(&self) -> HapAttributes` | The list's attribute flags: the ones its file's `attribute` sets plus the runtime ones, such as the switch-off `disable` sets and the removal mark `remove` sets. |
| `fn ListRef::started(&self) -> u32` | How many of the list's actions have started, in order; the list runs on from there. |
| `fn ListRef::is_on(&self) -> bool` | Whether the list and its group chain are switched on. |
| `fn ListRef::actions(self) -> impl Iterator<Item = ActionRef<'t>>` | The list's actions in file order. |
| `struct ListMut` | A list, writable while the `Scene` token is borrowed exclusively. |
| `fn ListMut::as_ref(&self) -> ListRef<'_>` | A read view that cannot outlive this write view. |
| `fn ListMut::as_ptr(&mut self) -> *mut Hap` | The list. It stays valid, and nothing else reads or writes it, while this view lives. |
| `fn ListMut::actions_mut<'a>(&'a mut self) -> impl Iterator<Item = ActionMut<'a>>` | The list's actions in file order, writable. |
| `fn ListMut::enable(&mut self)` | Switches the list back on at runtime. |
| `fn ListMut::disable(&mut self)` | Switches the list off at runtime. |
| `fn ListMut::reset(self)` | Resets the list and its actions to their start state, the runtime switch included; skipped while the list is off in its file or a group up its chain has the off bit. Consumes the view. |
| `fn ListMut::clear_actions(&mut self)` | Frees the actions and empties the action cache. |
| `unsafe fn ListMut::read_document(&mut self, archive: *mut Archive) -> bool` | Reads the list from `archive`, replacing its actions. Safety: `archive` reads and stays in place. |
| `fn ListMut::read_yax(&mut self, archive: &mut YaxArchive<'_>) -> bool` | Reads the list from a validated YAX archive, replacing its actions. |
| `unsafe fn ListMut::write_document(&mut self, archive: *mut Archive) -> bool` | Writes the list into `archive`. Safety: `archive` writes and stays in place. |
| `unsafe fn ListMut::create_action(&mut self, archive: *mut Archive) -> bool` | Appends an action read from `archive`; `false` when none was added. Safety: `archive` reads and stays in place. |
| `unsafe fn ListMut::create_by_parse(&mut self, type_id: u32, archive: *mut Archive) -> bool` | Adds a new action of the class with `type_id`, parsed with `archive`. Safety: `archive` stays in place during the call. |
| `fn ListMut::create_by_name(&mut self, type_id: u32, name: &str) -> Option<ActionHandle>` | Adds a new action of the class with `type_id`, named `name`, with the class's start values; `None` when the class makes none this way. |
| `fn ListMut::remove(mut self)` | Takes the list out of the HAP system: the next tick frees it with its actions. |
| `struct DetachedList` | A list outside the HAP system, freed when dropped. |
| `fn DetachedList::new(scene: &mut Scene<'_>) -> Option<Self>` | An empty list with id 0; `None` when the HAP heap is full. |
| `fn DetachedList::named(_scene: &mut Scene<'_>, name: &str) -> Option<Self>` | An empty list named `name`, with id 0; `None` when the HAP heap is full. |
| `fn DetachedList::activate(self, _scene: &mut Scene<'_>) -> Option<ListHandle>` | Hands the list to the HAP system under the global group, with an id no other list has. The list waits as pending and is active from the next tick on; before the system's first tick it is active at once. `None` when the system did not take it; the list is freed then. |
| `fn DetachedList::get_mut<'t>(&'t mut self, _scene: &'t mut Scene<'_>) -> ListMut<'t>` | A write view of the list. |
| `unsafe fn Hap::destroy(hap: *mut Hap)` | Frees the list with its actions and groups. Safety: `hap` is a live list nothing uses afterwards. |

## `nierbindings::gameext::hap::mixins`

Mixins: the parts of an action's XML that action kinds share.

Source: [mixins.rs](../../../../nams/nierbindings/src/gameext/hap/mixins.rs)

| Item | What it does |
| --- | --- |
| `unsafe trait ActionMixinClass` | A mixin class an action's mixin list can be searched for. Safety: `Self` is `repr(C)` and starts with `Mixin_Action`, and every mixin whose type check accepts `ActionMixinClass::type_id` is a `Self`. |
| `fn CommandsMixin::send(&mut self) -> i32` | Dispatches all commands owned by this mixin. |
| `fn CommandsMixin::reset(&mut self)` | Resets the dispatch state of all commands owned by this mixin. |
| `fn Mixin_ClassClass::is(&self, type_id: TypeId) -> bool` | Whether the mixin is of the class with `type_id` or built on it, by its own type check; `false` for a mixin without a vtable. |
| `fn Mixin_Action::is(&self, type_id: TypeId) -> bool` | Whether the mixin is of the class with `type_id` or built on it, by its own type check; `false` for a mixin without a vtable. |
| `unsafe fn Mixin_Action::link_to(&mut self, action: &mut Action)` | Links the mixin into `action`'s mixin list. Safety: The mixin is part of `action`, has its class's vtable, and is neither moved nor freed while the action lives. |
| `fn ActionMixinList::all_ptr<T: ActionMixinClass>(&self) -> impl Iterator<Item = *mut T>` | Every mixin of class `T` or of a class built on it, the last linked first, as pointers into the action; the first is the one the game's own lookup returns. |
| `unsafe fn ActionMixinList::all<'a, T: ActionMixinClass + 'a>(&'a self) -> impl Iterator<Item = &'a T>` | `ActionMixinList::all_ptr` as references. Safety: No `&mut` into the action's mixins exists while the references live. |
| `unsafe fn ActionMixinList::all_mut<'a, T: ActionMixinClass + 'a>(&'a mut self) -> impl Iterator<Item = &'a mut T>` | `ActionMixinList::all_ptr` as writable references. Safety: No other reference into the action's mixins exists while the references live, and no mixin is linked twice. |
| `fn LocationMixin::update(&mut self, pos: cVec4, rot: cVec4, code: u32, id: u32, n_parts: u32)` | * `pos`: The new position * `rot`: The new rotation * `code`: The CRC32 code of the parent object, this will be for app::EntityLayout or for hap::SceneEntities. * `id`: The ID of the parent object it should reference to. * `n_parts`: The index used to get the matrix of the target ref. |
| `fn LocationMixin::with_parent(&mut self, code: u32, id: u32, n_parts: u32) -> &mut Self` | Makes the location relative to the object with `id` among the objects of the class whose name has crc `code`; unchanged when that class owns no ids. |
| `fn LocationMixin::get_parent_code(&self) -> u32` | The `code` of the class of the object the location is relative to; 0 when it has none. |
| `fn Location::parent_matrix(&self) -> Option<Matrix4x4f>` | The world matrix of the object this location is given relative to, `None` when it names no parent or the parent does not resolve. |
| `fn Location::world_position(&self) -> cVec4` | The location's position in world space, transformed by its parent matrix when one resolves. |
| `fn Location::world_rotation(&self) -> cVec4` | The location's rotation in world space, combined with its parent matrix when one resolves. |
| `unsafe fn ActionAreaMixin::init(&mut self, label: &'static CStr, action: &mut Action)` | Builds the mixin in place, named `label`, and links it into `action`. Safety: As for `Mixin_Action::link_to`. |
| `fn ActionAreaMixin::contains_point(&self, point: [f32; 3]) -> bool` | Whether `point` lies inside any of the mixin's areas. |
| `fn ActionAreaMixin::label(&self) -> Option<String>` | The XML element name of this area mixin, when set. |
| `fn ActionAreas::is_hit(&self, mut pos: cVec4) -> bool` | Whether `pos` lies inside any of the areas: the game's own hit test. A hit on areas with a layer claims that layer's trigger slot, as the game's own test does. |
| `fn ActionAreas::contains_point(&self, point: [f32; 3]) -> bool` | True if `point` lies inside this area set. |
| `fn ActionAreas::is_player_hit(&self, _scene: &mut Scene<'_>) -> bool` | Whether the controlled player currently lies inside any of these areas. |
| `fn ActionAreas::shapes(&self) -> impl Iterator<Item = &Area>` | Each geometric shape owned directly by this area set. |
| `fn ActionAreas::contains_point_readonly(&self, pos: cVec4) -> bool` | Whether `pos` lies inside any owned shape without mutating trigger slots. |
| `fn ActionAreas::get_link_code(&self) -> u32` | The type id of the mixin the areas' link names; 0 when they link nothing. |
| `enum LayoutDifficulty` | Difficulty enum for entity layouts |
| `fn EntityLayoutsMixins::update_layout(&mut self, difficulty: i32, layout_index: usize, obj_id: i32, pos: cVec3, rot: cVec3, scale: [f32; 3], alias: &str, delay: f32, set_type: i32, set_rtn: i32, set_flag: i32, flags: u32)` | Overwrites the placement at `layout_index` of the difficulty set `difficulty` (0 `normal`, 1 `hard`, 2 `extream`) with the given object, position, rotation, scale, alias, delay, setup values and flags; an empty `alias` keeps the old one, and another difficulty or an index out of range does nothing. |
| `fn EntityLayoutsMixins::total_layout_count(&self) -> usize` | How many placements the `normal`, `hard` and `extream` sets hold together. |
| `fn BezierCurveMixinT_BezierCurveAction_MyNode::advance_along_curve(&self, distance: f32, progress: f32) -> (f32, cVec4)` | Advances along this curve by `distance` from `progress`, returning the new progress and sampled position. |
| `fn BezierCurveMixinT_BezierCurveAction_MyNode::is_past_last_segment(&self, progress: f32) -> bool` | Whether `progress` has passed the final segment of this curve. |

## `nierbindings::gameext::hap::records`

Document records.

Source: [records.rs](../../../../nams/nierbindings/src/gameext/hap/records.rs)

| Item | What it does |
| --- | --- |
| `struct RecordRef` | A document record, readable while the token is borrowed. |
| `struct NodeRef` | A node of a document tree, readable while the token is borrowed. |
| `fn HapSystem::records(self) -> impl Iterator<Item = RecordRef<'t>>` | Every document record, in the order of the record list. |
| `fn HapSystem::record(self, name: &str) -> Option<RecordRef<'t>>` | The record named `name` a lookup by name finds. |
| `fn HapSystem::live_state(self) -> NodeRef<'t>` | The live game state the save keeps. |
| `fn RecordRef::id(&self) -> u32` | The document's `id` from its file. |
| `fn RecordRef::name(&self) -> String` | The document's `name` from its file, the name a lookup by name matches. |
| `fn RecordRef::owner(&self) -> String` | The `owner` text from the document's file. |
| `fn RecordRef::comment(&self) -> String` | Comment stored on the record. |
| `fn RecordRef::priority(&self) -> i32` | The `priority` from the document's file. |
| `fn RecordRef::attribute(&self) -> u32` | Raw attribute flags stored on the record. |
| `fn RecordRef::group(&self) -> u32` | Group id stored on the record. |
| `fn RecordRef::source_file(&self) -> String` | Source file path stored on the record. |
| `fn RecordRef::is_enabled(&self) -> bool` | Whether a lookup by name can find the record. |
| `fn RecordRef::root(self) -> NodeRef<'t>` | The record's tree. |
| `fn NodeRef::key(&self) -> String` | The node's key text, written as `tag` in a document file. |
| `fn NodeRef::value(&self) -> String` | The node's value text, written as `value` in a document file. |
| `fn NodeRef::children(self) -> impl Iterator<Item = NodeRef<'t>>` | The child nodes, in order. |
| `fn NodeRef::child(self, key: &str) -> Option<NodeRef<'t>>` | The first child with key `key`. |
| `struct DetachedRecord` | A parsed document record kept outside the loaded record list, freed when dropped. |
| `fn DetachedRecord::from_yax(_scene: &mut Scene<'_>, yax: &[u8]) -> Option<Self>` | Parses one document `.yax` blob into an owned record without inserting it into the loaded list. |
| `fn DetachedRecord::as_ref<'t>(&'t self, _hap: &'t impl CanReadHap) -> RecordRef<'t>` | A read view of this record valid while the HAP token and record are borrowed. |

## `nierbindings::gameext::hap::signal`

Signals: the events a script waits for with `event_trigger`, and a `ConditionBlock` with a signal condition. A signal is a name (hashed like `makeKey`) sent to a puid: an entity layout, an action, or the global group. It lasts one frame: whatever is sent during a frame can be picked up in the next one and is gone after that, where a scene state stays until it is removed.

Source: [signal.rs](../../../../nams/nierbindings/src/gameext/hap/signal.rs)

| Item | What it does |
| --- | --- |
| `fn signal_manager() -> &'static mut SignalManager` | The HAP system's signal manager, which holds the queue sent signals go into and the current list a flush moves them to. |
| `struct SignalName` | A signal's name, hashed once; a `const` of it hashes at compile time. |
| `const fn SignalName::new(name: &str) -> Self` | The signal name `name` as its crc32, the key a signal is sent and matched by; in a `const` it is computed at compile time. |
| `fn Signal::new(target: &Puid, name: impl Into<SignalName>) -> Self` | The signal called `name` for `target`, with value 0. |
| `fn Signal::with_value(mut self, value: i32) -> Self` | This signal with `value` as its value instead of 0. |
| `fn Signal::send(&mut self) -> bool` | Queues the signal unless an identical one is already pending; `true` when it was added. |
| `fn Signal::is_pending(&mut self) -> bool` | Whether an identical signal is pending right now. |
| `fn SignalManager::has_signal(&mut self, signal: &mut Signal) -> bool` | Whether the current signals, the list `current` returns, hold one with the same target, name and value as `signal`; a signal just sent is found only after a flush moved it there. |
| `fn SignalManager::signal(&mut self, puid: &mut Puid, state: &mut State) -> bool` | Raises `state` for `puid` right away. |
| `fn SignalManager::current(&self) -> &[Signal]` | The signals of this frame, the list `has_signal` searches: the ones sent before the last flush. |
| `fn SignalManager::flush_pending(&mut self)` | Makes the pending signals current and frees the ones that were current last frame. |
| `fn Puid::signal(&self, name: impl Into<SignalName>) -> bool` | Sends the named signal to this puid. |
| `fn Puid::signal_now(&self, name: impl Into<SignalName>) -> bool` | Raises the named signal for this puid right away instead of queuing it for the next frame. |

## `nierbindings::gameext::hap::snapshot`

HAP snapshots.

Source: [snapshot.rs](../../../../nams/nierbindings/src/gameext/hap/snapshot.rs)

| Item | What it does |
| --- | --- |
| `struct HapSnapshot` | The world context, groups, lists, actions, layouts and active scene states at one moment. |
| `struct WorldContext` | The current phase, registered HAP grids and player location. |
| `fn WorldContext::take(scene: &impl CanReadHap) -> Self` | Copies the world context on the scene thread. |
| `struct GroupSnapshot` |  |
| `struct ListSnapshot` |  |
| `struct ActionSnapshot` |  |
| `struct LayoutSnapshot` |  |
| `fn HapSnapshot::take(hap: &impl CanReadHap) -> Self` | Copies the world context, every loaded group, every active list with its actions, every layout built in memory and the active scene states; an empty owner of a group, or of a list that has a group, becomes that group's container name, or `core` when the container has none. |
| `fn HapSnapshot::take_of(hap: &impl CanReadHap, container: ContainerId) -> Self` | The groups, lists and layouts of `container`, and the active scene states named after it. |

## `nierbindings::gameext::hap::system`

The HAP system: `hap::System`, the global that holds the active and pending lists and ticks them on the scene task.

Source: [system.rs](../../../../nams/nierbindings/src/gameext/hap/system.rs)

| Item | What it does |
| --- | --- |
| `struct HapSystem` | The HAP system, readable while the token is borrowed. |
| `fn System::is_group_loading(&mut self, group: u32) -> bool` | Whether the group is still loading. |
| `fn HapSystem::queue_reset()` | Resets every list and its actions on the main task. |
| `fn HapSystem::get(_hap: &'t impl CanReadHap) -> Self` | A read view of the HAP system for as long as the token `_hap` is borrowed. |
| `fn HapSystem::lists(self) -> impl Iterator<Item = ListRef<'t>>` | The active lists, in the order the system ticks them. |
| `fn HapSystem::list(self, handle: ListHandle) -> Option<ListRef<'t>>` | The active list `handle` names. |
| `fn HapSystem::pending_list(self, handle: ListHandle) -> Option<ListRef<'t>>` | The list `handle` names while it waits as pending; the next tick makes it active. |
| `fn HapSystem::actions(self) -> impl Iterator<Item = ActionRef<'t>>` | Every action of every active list. |
| `fn HapSystem::action(self, handle: ActionHandle) -> Option<ActionRef<'t>>` | The action `handle` names in an active list, looked up in the system's id cache. |
| `fn HapSystem::groups(self) -> impl Iterator<Item = GroupRef<'t>>` | Every loaded group, in the order of the system's group chain. |
| `fn HapSystem::group(self, handle: GroupHandle) -> Option<GroupRef<'t>>` | The loaded group `handle` names. |
| `fn HapSystem::token_categories(self) -> impl Iterator<Item = TokenCategoryRef<'t>>` | Every token category, in the order of the chain. |
| `fn HapSystem::token_category(self, name: &str) -> Option<TokenCategoryRef<'t>>` | The token category named `name`. |
| `fn HapSystem::classes(self) -> impl Iterator<Item = ActionClass<'t>>` | Every registered action class, the last registered first. |
| `fn HapSystem::class_by_type_id(self, type_id: u32) -> Option<ActionClass<'t>>` | The registered action class with the type id `type_id`, `None` when no class has it. |
| `fn HapSystem::class_by_name(self, name: &str) -> Option<ActionClass<'t>>` | The class registered under `name`, the tag an action's `<code>` names in a file. |
| `fn TalkMan::end_talk(&mut self) -> bool` | Ends the current talk session cleanly. |

## `nierbindings::gameext::hap::token`

HAP token categories: `hap::TokenCategory`, one static object per kind of state a group can name (room, grid, phase, quest, scene state, …), linked into the system's category chain at startup.

Source: [token.rs](../../../../nams/nierbindings/src/gameext/hap/token.rs)

| Item | What it does |
| --- | --- |
| `const TOKEN_CATEGORY_NAMES` | Known HAP token category names accepted by the group token chain. |
| `fn token_category_name(code: u32) -> Option<&'static str>` | Resolves the canonical category name for a token category CRC32. |
| `enum TokenMode` | What a group does when its tokens are checked against the current state. |
| `fn TokenMode::of(flags: HapGroupFlags) -> Self` | The mode bits 4 and 5 of a group's `flags` select: 0 off when its tokens are absent, 1 off when present, 2 paused when present, 3 paused when absent. |
| `enum TokenMatch` | What a token category says about a group's tokens of it. |
| `struct GroupToken` | One token of a group: a category and an id in it. |
| `struct TokenCategoryRef` | A token category, readable while the token is borrowed. |
| `fn TokenCategoryRef::crc(&self) -> crc` | The crc32 of the category's name, the key that tells categories apart. |
| `fn TokenCategoryRef::name(&self) -> Option<String>` | The category's name, such as `GlobalPhase`; `None` when it has none. |
