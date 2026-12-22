//! Layout slots: the per-grid object placement state (`LayoutData`), the layout file views and the
//! lookups the scripting side runs over them.
#![allow(deprecated)]

use std::marker::PhantomData;
use std::mem::MaybeUninit;
use std::ptr::{NonNull, from_ref, null_mut};
use std::slice;

use crate::CCharArrayExt;
use crate::bindings::BOOL;
use crate::bindings::Effect::{EffectContainerId, EffectContainerKind};
use crate::bindings::Hw::{cHeapInfo, cVec3};
use crate::bindings::app::EntityLayout;
use crate::bindings::app::Enums::eObj;
use crate::bindings::cModel::Behavior::Entity;
use crate::bindings::cModel::Entity::EntityHandle;
use crate::bindings::funcgen::Funcs::{
    DeteleLayouts, EffectResourceId_EffFileExists, EffectResourceId_RegisterSimple, GetObjId,
    LayoutData_BindSceneState, LayoutData_GetByGridNr, LayoutData_SpawnLayouts, LayoutData_ctor,
    UnloadMapMaybe, app_EntityLayout_QueryUserSlot, app_EntityLayout_ToggleUserSlot,
    app_EntityLayout_has_save_bit, hap_SignalManager_try_add_signal, hap_State_Copy,
};
use crate::bindings::hap::{
    HashedString, LayoutData, LayoutFileElem, LayoutFileHdr, LayoutInstanceTransform,
    LayoutPrefixEntry, LayoutState, SceneState, Signal, SignalManager, State, crc,
};
use crate::gameext::threads::Scene;
use crate::generics::pair;

/// Entity handles one layout slot keeps; vanilla reserves room for this many.
pub const LAYOUT_HANDLE_CAPACITY: usize = 0x200;
/// Object ids one layout slot keeps; vanilla reserves room for this many.
pub const LAYOUT_OBJ_ID_CAPACITY: usize = 0x80;
/// Index in an element name where the `hap` marker sits.
const HAP_NAME_INDEX: usize = 7;
/// Index in an element name of the hex field holding the upper enemy level.
const EM_LEVEL_HIGH_INDEX: usize = 8;
/// Index in an element name of the hex field holding the lower enemy level.
const EM_LEVEL_LOW_INDEX: usize = 0xd;
/// User slots an element can switch on.
const LAYOUT_USER_SLOTS: i16 = 0x100;

/// Handle → scene state binding of a spawned layout object.
pub type LayoutSceneState = pair<EntityHandle, HashedString>;

impl LayoutData {
    /// A slot with the game's array vtables set and no buffers attached.
    pub fn new_slot() -> Self {
        let mut slot = MaybeUninit::<Self>::zeroed();
        unsafe {
            LayoutData_ctor(slot.as_mut_ptr());
            slot.assume_init()
        }
    }

    /// Attaches the handle and object-id buffers from `heap` when the slot has none and resets it
    /// to `Empty`; the per-slot part of `InitLayoutDatas`.
    pub fn init_buffers(&mut self, heap: &mut cHeapInfo) {
        if self.entityhandles.is_null() {
            let buffer = heap.alloc_array::<EntityHandle>(LAYOUT_HANDLE_CAPACITY);
            self.entityhandles = buffer;
            if !buffer.is_null() {
                self.handle_capacity = 0x200;
                self.handle_count = 0;
                self.handles_owned = BOOL::TRUE;
            }
        }
        if self.obj_ids.is_null() {
            let buffer = heap.alloc_array::<eObj>(LAYOUT_OBJ_ID_CAPACITY);
            self.obj_ids = buffer;
            if !buffer.is_null() {
                self.capacity_obj_ids = 0x80;
                self.count_obj_ids = 0;
                self.obj_ids_owned = BOOL::TRUE;
            }
        }
        self.layout_file = null_mut();
        self.state = LayoutState::Empty;
        self.grid_nr = -1;
        self.unload_countdown = 0;
        self.spawned_count = 0;
        self.unload_requested = BOOL::FALSE;
        self.spawn_cursor = 0;
        self.delete_cursor = 0;
        self.spawned_mask = [0; 16];
    }

    /// Returns the buffers to the allocator and empties the handle/scene-state map; the per-slot
    /// tail of `LayoutManager::ResetAll`.
    pub fn release_buffers(&mut self) {
        if !self.entityhandles.is_null() {
            self.handle_count = 0;
            if self.handles_owned.get() {
                unsafe { cHeapInfo::free(self.entityhandles) };
                self.handles_owned = BOOL::FALSE;
            }
            self.entityhandles = null_mut();
            self.handle_capacity = 0;
        }
        if !self.obj_ids.is_null() {
            self.count_obj_ids = 0;
            if self.obj_ids_owned.get() {
                unsafe { cHeapInfo::free(self.obj_ids) };
                self.obj_ids_owned = BOOL::FALSE;
            }
            self.obj_ids = null_mut();
            self.capacity_obj_ids = 0;
        }
        // SAFETY: `handle_scene_states` is a `DynamicArray` backed by uniquely owned heap storage.
        unsafe { self.handle_scene_states.free_storage() };
    }

    /// Handles of the entities this layout has spawned so far.
    pub fn entity_handles(&self) -> &[EntityHandle] {
        let count = usize::try_from(self.handle_count).unwrap_or(0);
        if self.entityhandles.is_null() || count == 0 {
            return &[];
        }
        unsafe { slice::from_raw_parts(self.entityhandles, count) }
    }

    /// Object ids this layout requested from the object reader.
    pub fn obj_ids(&self) -> &[eObj] {
        let count = usize::try_from(self.count_obj_ids).unwrap_or(0);
        if self.obj_ids.is_null() || count == 0 {
            return &[];
        }
        unsafe { slice::from_raw_parts(self.obj_ids, count) }
    }

    /// Records an object id; `false` when the buffer is full.
    pub fn push_obj_id(&mut self, obj_id: eObj) -> bool {
        if self.obj_ids.is_null() || self.count_obj_ids >= self.capacity_obj_ids {
            return false;
        }
        let Ok(index) = usize::try_from(self.count_obj_ids) else {
            return false;
        };
        unsafe { self.obj_ids.add(index).write(obj_id) };
        self.count_obj_ids += 1;
        true
    }

    /// Stores a spawned object's handle; `false` when the handle table is full.
    pub fn push_handle(&mut self, handle: EntityHandle) -> bool {
        let Ok(index) = usize::try_from(self.handle_count) else {
            return false;
        };
        if index as u64 >= self.handle_capacity {
            return false;
        }
        unsafe { self.entityhandles.add(index).write(handle) };
        self.handle_count += 1;
        true
    }

    /// Whether the slot holds a layout that is loading, loaded or staying resident.
    pub const fn is_resident(&self) -> bool {
        matches!(
            self.state,
            LayoutState::Loading | LayoutState::Loaded | LayoutState::Stay
        )
    }

    /// The spawned object whose scene state name hashes to `name_crc`.
    pub fn find_by_scene_state(&self, name_crc: crc) -> Option<&LayoutSceneState> {
        self.handle_scene_states
            .as_slice()
            .iter()
            .find(|entry| entry.scene_state_crc() == name_crc)
    }

    /// The scene state bound to `handle`, found by a lower bound in the handle-sorted map, then an
    /// exact match.
    pub fn scene_state_of(&self, handle: &EntityHandle) -> Option<&LayoutSceneState> {
        let states = self.handle_scene_states.as_slice();
        let index = states.partition_point(|entry| entry.a.is_before(handle));
        let entry = states.get(index)?;
        (!handle.is_before(&entry.a)).then_some(entry)
    }

    /// Spawns the next batch of this layout's objects.
    pub fn spawn_layouts(&mut self) {
        unsafe { LayoutData_SpawnLayouts(self) }
    }

    /// Destroys the spawned objects, all at once or a few per call from `delete_cursor` on.
    pub fn delete_layouts(&mut self, incremental: bool) {
        unsafe { DeteleLayouts(self, u32::from(incremental)) }
    }

    /// Counts the unload delay down and releases the layout file and object reads once it ran out.
    pub fn unload(&mut self) {
        unsafe { UnloadMapMaybe(self) }
    }

    /// The layout slot bound to `grid_nr`, if one is in the `Loading`, `Loaded`, or `Stay` state.
    #[allow(deprecated)]
    pub fn get_by_grid_nr<'a>(grid_nr: i32) -> Option<&'a mut LayoutData> {
        // SAFETY: returns null or a resident `LayoutData` slot pointer.
        unsafe { LayoutData_GetByGridNr(grid_nr).as_mut() }
    }

    /// Binds `scene_state` to `handle`, dropping whatever entry held that same name before. The
    /// map keeps its entries sorted by handle.
    pub fn bind_scene_state(&mut self, handle: EntityHandle, scene_state: &mut SceneState) {
        let mut handle = handle;
        unsafe { LayoutData_BindSceneState(self, &mut handle, scene_state) }
    }
}

/// Read view of a resident layout slot, valid while the scene token is borrowed.
#[derive(Clone, Copy)]
pub struct LayoutSlotRef<'t> {
    ptr: NonNull<LayoutData>,
    _token: PhantomData<&'t ()>,
}

impl<'t> LayoutSlotRef<'t> {
    /// Borrows the resident layout slot bound to `grid_nr`, if any.
    #[allow(deprecated)]
    pub fn by_grid(_scene: &'t Scene<'_>, grid_nr: i32) -> Option<Self> {
        // SAFETY: `&Scene` keeps resident layout slots valid and immutable for `'t`.
        let ptr = NonNull::new(unsafe { LayoutData_GetByGridNr(grid_nr) })?;
        Some(Self {
            ptr,
            _token: PhantomData,
        })
    }

    fn slot(self) -> &'t LayoutData {
        // SAFETY: `&Scene` keeps the slot alive without concurrent mutation for `'t`.
        unsafe { self.ptr.as_ref() }
    }

    /// Current lifecycle state of this layout slot.
    pub fn state(self) -> LayoutState {
        self.slot().state
    }

    /// Grid number bound to this layout slot.
    pub fn grid_nr(self) -> i32 {
        self.slot().grid_nr
    }

    /// World-space grid origin stored on this layout slot.
    pub fn grid_pos(self) -> cVec3 {
        self.slot().grid_pos
    }

    /// Whether this layout slot is loading, loaded, or staying resident.
    pub fn is_resident(self) -> bool {
        self.slot().is_resident()
    }

    /// Number of layout elements spawned by this slot so far.
    pub fn spawned_count(self) -> i32 {
        self.slot().spawned_count
    }

    /// Whether an unload has been requested for this layout slot.
    pub fn unload_requested(self) -> bool {
        self.slot().unload_requested.get()
    }

    /// Handles of the entities spawned by this layout slot.
    pub fn entity_handles(self) -> &'t [EntityHandle] {
        self.slot().entity_handles()
    }

    /// Object ids requested for this layout slot.
    pub fn obj_ids(self) -> &'t [eObj] {
        self.slot().obj_ids()
    }

    /// Spawned object entry whose scene state name hashes to `name_crc`.
    pub fn find_by_scene_state(self, name_crc: crc) -> Option<&'t LayoutSceneState> {
        self.slot().find_by_scene_state(name_crc)
    }

    /// Scene state entry bound to `handle`.
    pub fn scene_state_of(self, handle: &EntityHandle) -> Option<&'t LayoutSceneState> {
        self.slot().scene_state_of(handle)
    }
}

/// Write view of a resident layout slot, valid while the scene token is borrowed exclusively.
pub struct LayoutSlotMut<'t> {
    ptr: NonNull<LayoutData>,
    _token: PhantomData<&'t mut ()>,
}

impl<'t> LayoutSlotMut<'t> {
    /// Borrows the resident layout slot bound to `grid_nr` for mutation, if any.
    #[allow(deprecated)]
    pub fn by_grid(_scene: &'t mut Scene<'_>, grid_nr: i32) -> Option<Self> {
        // SAFETY: `&mut Scene` guarantees exclusive scene-thread access for `'t`.
        let ptr = NonNull::new(unsafe { LayoutData_GetByGridNr(grid_nr) })?;
        Some(Self {
            ptr,
            _token: PhantomData,
        })
    }

    fn slot_mut(&mut self) -> &mut LayoutData {
        // SAFETY: `&mut Scene` guarantees exclusive access to this slot for `'t`.
        unsafe { self.ptr.as_mut() }
    }

    /// A read view that cannot outlive this write view.
    pub fn as_ref(&self) -> LayoutSlotRef<'_> {
        LayoutSlotRef {
            ptr: self.ptr,
            _token: PhantomData,
        }
    }

    /// Spawns the next batch of this layout's objects.
    pub fn spawn_layouts(&mut self) {
        self.slot_mut().spawn_layouts();
    }

    /// Destroys the spawned objects, all at once or incrementally.
    pub fn delete_layouts(&mut self, incremental: bool) {
        self.slot_mut().delete_layouts(incremental);
    }

    /// Advances the unload countdown and releases files when it completes.
    pub fn unload(&mut self) {
        self.slot_mut().unload();
    }

    /// Binds `scene_state` to `handle`.
    pub fn bind_scene_state(&mut self, handle: EntityHandle, scene_state: &mut SceneState) {
        self.slot_mut().bind_scene_state(handle, scene_state);
    }
}

impl LayoutSceneState {
    /// Crc of the bound scene state name, zero when none is bound.
    pub fn scene_state_crc(&self) -> crc {
        unsafe { crc::new_unchecked(self.b.get_crc()) }
    }
}

impl LayoutFileHdr {
    fn bytes(&self) -> *const u8 {
        from_ref(self).cast::<u8>()
    }

    /// Object prefix table: one entry per layout the file places.
    pub fn prefix_entries(&self) -> &[LayoutPrefixEntry] {
        let (Ok(offset), Ok(count)) = (
            usize::try_from(self.prefix_strings_offset),
            usize::try_from(self.layouts_count),
        ) else {
            return &[];
        };
        unsafe { slice::from_raw_parts(self.bytes().add(offset).cast(), count) }
    }

    /// Transforms of the instanced elements in element order, one per instance. The file stores
    /// them grid-relative; spawning rewrites them in place.
    pub fn instance_transforms(&mut self) -> &mut [LayoutInstanceTransform] {
        let count = self.elements().iter().map(LayoutFileElem::instances).sum();
        let Ok(offset) = usize::try_from(self.instance_transforms_offset) else {
            return &mut [];
        };
        unsafe { slice::from_raw_parts_mut(self.bytes().add(offset).cast_mut().cast(), count) }
    }

    /// Placement elements: name and transform of every object the file spawns.
    pub fn elements(&self) -> &[LayoutFileElem] {
        let (Ok(offset), Ok(count)) = (
            usize::try_from(self.elements_offset),
            usize::try_from(self.elements_count),
        ) else {
            return &[];
        };
        unsafe { slice::from_raw_parts(self.bytes().add(offset).cast(), count) }
    }
}

/// An element name is one free-form string that also spells out the element's parameters, so the
/// accessors below read them straight out of it:
///
/// ```text
/// bga200_r120_m000_     object bga200, enemy level 0x120 at index 8 and 0x000 at index 0xd
/// bga106_minmaparea13   object bga106, no level digits at index 8, "a" at index 0xd
/// ba0000_hap_1          object ba0000, script-driven, "hap" at index 7
/// bg008e_17             object bg008e, name ends well before index 8
/// ```
impl LayoutFileElem {
    /// The name, up to its terminator.
    pub fn name(&self) -> &str {
        self.name.to_str().unwrap_or_default()
    }

    /// The hex number the name spells from `index` on, ending at the first character that is not a
    /// hex digit. Zero when the name is shorter than that or starts with a non-hex character.
    fn name_hex(&self, index: usize) -> u32 {
        let tail = self.name().get(index..).unwrap_or_default();
        let digits = tail
            .find(|c: char| !c.is_ascii_hexdigit())
            .unwrap_or(tail.len());
        u32::from_str_radix(&tail[..digits], 16).unwrap_or(0)
    }

    /// Object this element places, named by the two-letter prefix and four hex digits the name
    /// opens with.
    pub const fn obj_id(&self) -> eObj {
        eObj::from_object_name_buffer(self.name.as_slice())
    }

    /// Whether the element is script-driven. Those carry a scene state and are placed however far
    /// away the player is.
    pub fn is_hap(&self) -> bool {
        self.name().find("hap") == Some(HAP_NAME_INDEX)
    }

    /// Placement position, relative to the grid.
    pub fn position(&self) -> cVec3 {
        cVec3::new(self.position[0], self.position[1], self.position[2])
    }

    /// Placement euler angles.
    pub fn rotation(&self) -> cVec3 {
        cVec3::new(self.rotation[0], self.rotation[1], self.rotation[2])
    }

    /// Placement scale.
    pub fn scale(&self) -> cVec3 {
        cVec3::new(self.scale[0], self.scale[1], self.scale[2])
    }

    /// Layout instances this element carries, one transform each.
    pub fn instances(&self) -> usize {
        usize::try_from(self.instance_count).unwrap_or(0)
    }

    /// Model instances the spawned object needs: its own model, plus the layout instances a `bgd`
    /// object carries.
    pub fn model_instances(&self) -> u32 {
        if self.instance_count == 0 || !self.obj_id().is_bgd() {
            return 1;
        }
        self.instance_count.saturating_add(1)
    }

    /// Layout user slots this element switches on, in slot order.
    pub fn user_slots(&self) -> impl Iterator<Item = i16> {
        let bits = self.user_slot_bits;
        (0..LAYOUT_USER_SLOTS).filter(move |slot| {
            let Ok(index) = usize::try_from(*slot) else {
                return false;
            };
            bits[index / 32] & (0x8000_0000u32 >> (index % 32)) != 0
        })
    }

    /// Enemy level range in the packed form `SpawnData::em_lvl_range_and_ba_flag` carries, the two
    /// numbers of the name in the upper and lower half: `bga200_r120_m000_` gives `0x01200000`.
    pub fn em_level_range(&self) -> u32 {
        self.name_hex(EM_LEVEL_HIGH_INDEX) * 0x10000 + self.name_hex(EM_LEVEL_LOW_INDEX)
    }
}

impl LayoutPrefixEntry {
    /// The object id this entry names: its two-letter prefix, in any case, with its suffix added; `OBJ_INVALID` when the prefix names no category.
    pub fn obj_id(&self) -> eObj {
        unsafe { GetObjId(from_ref(self).cast_mut(), self.suffix) }
    }
}

impl EntityHandle {
    /// The ordering the game keeps handle tables sorted by.
    pub fn is_before(&self, other: &EntityHandle) -> bool {
        self.handle.cast_signed() < other.handle.cast_signed()
    }
}

impl State {
    /// Copies the state id and the state key of `source`, sharing the key; the state value stays as it is.
    pub fn copy_from(&mut self, source: &State) {
        unsafe { hap_State_Copy(self, from_ref(source).cast_mut()) }
    }
}

impl SignalManager {
    /// Queues `signal` unless an identical one is pending; `true` when it was added.
    pub fn try_add_signal(&mut self, signal: &mut Signal) -> bool {
        unsafe { hap_SignalManager_try_add_signal(self, signal) }
    }
}

impl EffectContainerId {
    /// The effect file bundled with grid `grid_nr`.
    pub fn grid_effect(grid_nr: i32) -> Self {
        let mut id = unsafe { MaybeUninit::<Self>::zeroed().assume_init() };
        id.kind = EffectContainerKind::MAP;
        id.id = grid_nr.max(0);
        id
    }

    /// Whether the file `Effect/<name>.eff` of this id exists with a size above 0, the object id 0x7c0000 standing for the global container; false for a stage model id.
    pub fn file_exists(&mut self) -> bool {
        unsafe { EffectResourceId_EffFileExists(self).get() }
    }

    pub fn register_simple(&mut self) {
        unsafe { EffectResourceId_RegisterSimple(self) }
    }
}

impl EntityLayout {
    /// Whether this entity layout entry has a persistent save bit assigned.
    #[allow(deprecated)]
    pub fn has_save_bit(&self) -> bool {
        // SAFETY: `self` is a live `EntityLayout` and the callee only reads its save-bit state.
        unsafe { app_EntityLayout_has_save_bit(from_ref(self).cast_mut()) }
    }

    /// Whether user state slot `slot` is enabled for this entity layout entry.
    #[allow(deprecated)]
    pub fn user_slot(&self, slot: u32) -> bool {
        // SAFETY: `self` is a live `EntityLayout` and the callee only reads the user slot bit.
        unsafe { app_EntityLayout_QueryUserSlot(from_ref(self).cast_mut(), slot) }
    }

    /// Sets user state slot `slot` to `enable` for this entity layout entry.
    #[allow(deprecated)]
    pub fn set_user_slot(&mut self, slot: u32, enable: bool) {
        // SAFETY: `self` is a live `EntityLayout`, exclusively borrowed for the call.
        unsafe { app_EntityLayout_ToggleUserSlot(self, slot, enable) };
    }
}

/// Entity of the layout object bound to scene state `name_crc`, searched across `slots`. A slot
/// whose match no longer resolves to a live entity is skipped.
pub fn find_layout_entity<'a>(
    slots: impl IntoIterator<Item = &'a LayoutData>,
    name_crc: crc,
) -> Option<&'a mut Entity> {
    for slot in slots {
        if slot.state == LayoutState::Empty {
            continue;
        }
        if let Some(entry) = slot.find_by_scene_state(name_crc)
            && let Some(entity) = entry.a.get_entity_mut()
        {
            return Some(entity);
        }
    }
    None
}
