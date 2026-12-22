//! HAP lists: `hap::Hap`, one action list read from a file, held by the system and switched by its
//! group.
#![deny(unsafe_op_in_unsafe_fn)]

use std::marker::PhantomData;
use std::mem::ManuallyDrop;
use std::ptr::{NonNull, drop_in_place};

use crate::bindings::GameGlobals;
use crate::bindings::Hw::cHeapInfo;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    Hap_Init, Hap_reset, HapHeap_Allocate, HapSystem_GenerateUniqueActionID,
    HapSystem_LoadActionIntoSystem, hap_Hap_CleanupAllActions, hap_Hap_CleanupAllGroupContent,
    hap_Hap_create_action_on_parse, hap_Hap_is_enabled, hap_Hap_read_hap_doc,
    hap_Hap_write_hap_doc,
    lib_DynamicArray_lt_hap_Action_ptr_hap_configure_Allocator_gt__ResetArray,
    theSystem_handlePendingHaps, theSystem_invalidate_caches,
};
use crate::bindings::hap::{Action, Hap, HapAttributes, System};
use crate::bindings::lib::Archive;
use crate::gameext::HashedStr;
use crate::gameext::document_archivez_ext::YaxArchive;
use crate::gameext::threads::{CanReadHap, Scene};

use super::action::{ActionHandle, ActionMut, ActionRef};
use super::action_class::ActionClass;
use super::group::GroupRef;
use super::system::HapSystem;

/// Names a list by the id it carries in its file.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ListHandle(u32);

impl ListHandle {
    /// Names the list that carries the id `id`; nothing is looked up until `get`.
    pub const fn new(id: u32) -> Self {
        Self(id)
    }

    /// The list id the handle names, as `ListRef::id` reports it.
    pub const fn id(self) -> u32 {
        self.0
    }

    /// A read view of the list, when it is active.
    pub fn get<'t>(self, hap: &'t impl CanReadHap) -> Option<ListRef<'t>> {
        HapSystem::get(hap).list(self)
    }

    /// A write view of the list, when it is active.
    pub fn get_mut<'t>(self, scene: &'t mut Scene<'_>) -> Option<ListMut<'t>> {
        self.get(&*scene).map(|inner| ListMut { inner })
    }

    /// A write view of the list, while it waits as pending.
    pub fn get_pending_mut<'t>(self, scene: &'t mut Scene<'_>) -> Option<ListMut<'t>> {
        HapSystem::get(&*scene)
            .pending_list(self)
            .map(|inner| ListMut { inner })
    }
}

/// A list, readable while the token is borrowed.
#[derive(Clone, Copy)]
pub struct ListRef<'t> {
    ptr: NonNull<Hap>,
    _token: PhantomData<(&'t (), *const ())>,
}

impl<'t> ListRef<'t> {
    /// # Safety
    /// `ptr` is a live list, and a token that may read the HAP system lives for `'t`.
    pub(super) unsafe fn new(ptr: NonNull<Hap>) -> Self {
        Self {
            ptr,
            _token: PhantomData,
        }
    }

    /// A handle to this list by its id, which finds the list while it is active or, through `get_pending_mut`, pending.
    pub fn handle(&self) -> ListHandle {
        ListHandle(self.id())
    }

    /// The list's id: the `id` from its file, or for a detached list 0 until activation gives it an id no other list has.
    pub fn id(&self) -> u32 {
        unsafe { (*self.ptr.as_ptr()).id }
    }

    /// The list's name: the `name` from its file, or the one a detached list was made with.
    pub fn name(&self) -> String {
        unsafe { (*self.ptr.as_ptr()).name.to_string() }
    }

    /// The list's `owner` text from its file.
    pub fn owner(&self) -> String {
        unsafe { (*self.ptr.as_ptr()).owner.to_string() }
    }

    /// The list's `comment` text from its file.
    pub fn comment(&self) -> String {
        unsafe { (*self.ptr.as_ptr()).comment.to_string() }
    }

    /// The list's `priority` from its file.
    pub fn priority(&self) -> i32 {
        unsafe { (*self.ptr.as_ptr()).priority }
    }

    /// The group that switches the list.
    pub fn group(&self) -> Option<GroupRef<'t>> {
        let slot_id = unsafe { (*self.ptr.as_ptr()).group_slot_id };
        // SAFETY: a `ListRef<'t>` exists only while a token that may read the HAP system lives for
        // `'t`.
        unsafe { GroupRef::by_slot(slot_id) }
    }

    /// The list's attribute flags: the ones its file's `attribute` sets plus the runtime ones, such as the switch-off `disable` sets and the removal mark `remove` sets.
    pub fn attribute(&self) -> HapAttributes {
        unsafe { (*self.ptr.as_ptr()).attribute }
    }

    /// How many of the list's actions have started, in order; the list runs on from there.
    pub fn started(&self) -> u32 {
        unsafe { (*self.ptr.as_ptr()).indexOfAction }
    }
    /// Whether the list and its group chain are switched on.
    #[allow(deprecated)]
    pub fn is_on(&self) -> bool {
        // SAFETY: the list is live for `'t`; the call only reads it and its groups.
        unsafe { hap_Hap_is_enabled(self.ptr.as_ptr()) }
    }

    /// The list's actions in file order.
    pub fn actions(self) -> impl Iterator<Item = ActionRef<'t>> {
        let actions = unsafe { &(*self.ptr.as_ptr()).hapActionArray };
        actions
            .as_slice()
            .iter()
            .filter_map(|&action| NonNull::new(action))
            // SAFETY: a list holds only fully built actions, and the token lives for `'t`.
            .map(|action| unsafe { ActionRef::new(action) })
    }
}

/// A list, writable while the `Scene` token is borrowed exclusively.
pub struct ListMut<'t> {
    inner: ListRef<'t>,
}

impl ListMut<'_> {
    /// A read view that cannot outlive this write view.
    pub fn as_ref(&self) -> ListRef<'_> {
        self.inner
    }

    /// The list. It stays valid, and nothing else reads or writes it, while this view lives.
    pub fn as_ptr(&mut self) -> *mut Hap {
        self.inner.ptr.as_ptr()
    }

    /// The list's actions in file order, writable.
    pub fn actions_mut<'a>(&'a mut self) -> impl Iterator<Item = ActionMut<'a>> {
        let list: ListRef<'a> = self.inner;
        // SAFETY: the view holds `&mut Scene` for `'a`, and a list holds each action once.
        list.actions()
            .map(|action| unsafe { ActionMut::of(action) })
    }

    fn set_runtime_disabled(&mut self, off: bool) {
        // SAFETY: `self` holds exclusive access to the live `Hap`.
        let attribute = unsafe { &mut (*self.inner.ptr.as_ptr()).attribute };
        attribute.set_flag(HapAttributes::RUNTIME_DISABLED, off);
    }

    /// Switches the list back on at runtime.
    pub fn enable(&mut self) {
        self.set_runtime_disabled(false);
    }

    /// Switches the list off at runtime.
    pub fn disable(&mut self) {
        self.set_runtime_disabled(true);
    }

    /// Resets the list and its actions to their start state, the runtime switch included; skipped
    /// while the list is off in its file or a group up its chain has the off bit. Consumes the view.
    #[allow(deprecated)]
    pub fn reset(self) {
        // SAFETY: the list is live and `&mut Scene` is held; no reference into HAP memory exists
        // during the call.
        unsafe { Hap_reset(self.inner.ptr.as_ptr()) }
    }

    /// Frees the actions and empties the action cache.
    #[allow(deprecated)]
    pub fn clear_actions(&mut self) {
        unsafe {
            hap_Hap_CleanupAllActions(self.as_ptr());
            theSystem_invalidate_caches((*GameGlobals::ptr()).g_HAP_SYSTEM.as_ptr());
        }
    }

    /// Reads the list from `archive`, replacing its actions.
    ///
    /// # Safety
    /// `archive` reads and stays in place.
    #[allow(deprecated)]
    pub unsafe fn read_document(&mut self, archive: *mut Archive) -> bool {
        unsafe {
            let read = hap_Hap_read_hap_doc(self.as_ptr(), archive);
            theSystem_invalidate_caches((*GameGlobals::ptr()).g_HAP_SYSTEM.as_ptr());
            read
        }
    }

    /// Reads the list from a validated YAX archive, replacing its actions.
    pub fn read_yax(&mut self, archive: &mut YaxArchive<'_>) -> bool {
        // SAFETY: `archive` validates its records and stays in place for the call.
        unsafe { self.read_document(archive.as_ptr()) }
    }

    /// Writes the list into `archive`.
    ///
    /// # Safety
    /// `archive` writes and stays in place.
    #[allow(deprecated)]
    pub unsafe fn write_document(&mut self, archive: *mut Archive) -> bool {
        unsafe { hap_Hap_write_hap_doc(self.as_ptr(), archive) }
    }

    /// Appends an action read from `archive`; `false` when none was added.
    ///
    /// # Safety
    /// `archive` reads and stays in place.
    #[allow(deprecated)]
    pub unsafe fn create_action(&mut self, archive: *mut Archive) -> bool {
        let hap = self.as_ptr();
        unsafe {
            let before = (*hap).hapActionArray.len();
            hap_Hap_create_action_on_parse(hap, archive);
            (*hap).hapActionArray.len() == before + 1
        }
    }

    /// Adds a new action of the class with `type_id`, parsed with `archive`.
    ///
    /// # Safety
    /// `archive` stays in place during the call.
    pub unsafe fn create_by_parse(&mut self, type_id: u32, archive: *mut Archive) -> bool {
        // SAFETY: the view holds the `Scene` token, so no class registers meanwhile.
        let class = unsafe { ActionClass::by_type_id(type_id) };
        let Some(new_by_parse) = class.and_then(|class| class.new_by_parse()) else {
            return false;
        };
        let hap = self.as_ptr();
        unsafe {
            let before = (*hap).hapActionArray.len();
            new_by_parse(hap, archive);
            (*hap).hapActionArray.len() == before + 1
        }
    }

    /// Adds a new action of the class with `type_id`, named `name`, with the class's start
    /// values; `None` when the class makes none this way.
    pub fn create_by_name(&mut self, type_id: u32, name: &str) -> Option<ActionHandle> {
        // SAFETY: the view holds the `Scene` token, so no class registers meanwhile.
        let class = unsafe { ActionClass::by_type_id(type_id) };
        let new_by_name = class.and_then(|class| class.new_by_name())?;
        let mut name = HashedStr::new(name)?.into_handle();
        // SAFETY: the list is live and held exclusively; the class builds the action and appends
        // it to the list.
        let action = unsafe { new_by_name(self.as_ptr(), &mut name) };
        // SAFETY: a returned action is live and in the list.
        unsafe { action.as_ref() }.map(|action| ActionHandle::new(action.id))
    }

    /// Takes the list out of the HAP system: the next tick frees it with its actions.
    pub fn remove(mut self) {
        let hap = self.as_ptr();
        // SAFETY: the list is live and `&mut Scene` is held; the tick sweeps marked lists once
        // the system is dirty.
        unsafe {
            let attribute = &mut (*hap).attribute;
            attribute.set_flag(HapAttributes::ATTR_MARKED_FOR_DELETION, true);
            let system = (*GameGlobals::ptr()).g_HAP_SYSTEM.as_ptr();
            (*system).isDirty = true;
        }
    }
}

/// `wanted`, or the next free list id after it when a list already has it.
fn free_list_id(system: &System, wanted: u32) -> u32 {
    let lists = || {
        system
            .active_haps
            .as_slice()
            .iter()
            .chain(system.pending_haps.as_slice())
    };
    // SAFETY: the system's arrays hold live lists or null.
    let taken =
        |id: u32| lists().any(|&list| unsafe { list.as_ref() }.is_some_and(|list| list.id == id));
    let mut state = wanted;
    let mut id = wanted;
    while taken(id) {
        let low = state.wrapping_mul(0x0019_660d).wrapping_add(0x3c6e_f35f);
        state = low.wrapping_mul(0x0019_660d).wrapping_add(0x3c6e_f35f);
        id = (state & 0xffff_0000) | (low >> 16);
    }
    id
}

/// A list outside the HAP system, freed when dropped.
pub struct DetachedList(NonNull<Hap>);

impl DetachedList {
    /// An empty list with id 0; `None` when the HAP heap is full.
    pub fn new(scene: &mut Scene<'_>) -> Option<Self> {
        Self::named(scene, "")
    }

    /// An empty list named `name`, with id 0; `None` when the HAP heap is full.
    #[allow(deprecated)]
    pub fn named(_scene: &mut Scene<'_>, name: &str) -> Option<Self> {
        let mut name = HashedStr::new(name)?.into_handle();
        let hap = NonNull::new(unsafe { HapHeap_Allocate(size_of::<Hap>() as u64) }.cast::<Hap>())?;
        unsafe { Hap_Init(hap.as_ptr(), &mut name, 0) };
        Some(Self(hap))
    }

    /// Hands the list to the HAP system under the global group, with an id no other list has.
    /// The list waits as pending and is active from the next tick on; before the system's first
    /// tick it is active at once. `None` when the system did not take it; the list is freed then.
    #[allow(deprecated)]
    pub fn activate(self, _scene: &mut Scene<'_>) -> Option<ListHandle> {
        let list = self.0.as_ptr();
        // SAFETY: `&mut Scene` is held, so nothing else reads or writes the system; the list is
        // live and ours.
        let taken = unsafe {
            let globals = GameGlobals::ptr();
            let system = (*globals).g_HAP_SYSTEM.as_ptr();
            (*list).id = free_list_id(&*system, (*list).id);
            (*list).group_slot_id = (*globals).g_GROUP_CONSTANT.as_ptr().read();
            let pending = &mut (*system).pending_haps;
            let taken = pending.insert(&list);
            if taken && !(*system).isProcessingHaps {
                theSystem_handlePendingHaps(system);
            }
            taken
        };
        if !taken {
            return None;
        }
        // SAFETY: the system owns the list from here on and frees it.
        let id = unsafe { (*list).id };
        let _owned_by_system = ManuallyDrop::new(self);
        Some(ListHandle::new(id))
    }

    /// A write view of the list.
    pub fn get_mut<'t>(&'t mut self, _scene: &'t mut Scene<'_>) -> ListMut<'t> {
        // SAFETY: the list is ours and live, and the token lives for `'t`.
        ListMut {
            inner: unsafe { ListRef::new(self.0) },
        }
    }
}

impl Drop for DetachedList {
    fn drop(&mut self) {
        unsafe { Hap::destroy(self.0.as_ptr()) }
    }
}

impl Hap {
    /// Gives the action its id, hands it to the HAP system and appends it to the list.
    pub(crate) fn add_action(&mut self, action: &mut Action) -> bool {
        // SAFETY: both are live and held exclusively.
        unsafe {
            HapSystem_GenerateUniqueActionID(self, action);
            HapSystem_LoadActionIntoSystem(action);
        }
        let entry: *mut Action = action;
        self.hapActionArray.insert(&entry)
    }

    /// Frees the list with its actions and groups.
    ///
    /// # Safety
    /// `hap` is a live list nothing uses afterwards.
    pub unsafe fn destroy(hap: *mut Hap) {
        unsafe {
            hap_Hap_CleanupAllActions(hap);
            hap_Hap_CleanupAllGroupContent(&mut (*hap).root_group);
            lib_DynamicArray_lt_hap_Action_ptr_hap_configure_Allocator_gt__ResetArray(
                &mut (*hap).hapActionArray,
            );
            drop_in_place(&mut (*hap).owner);
            drop_in_place(&mut (*hap).comment);
            drop_in_place(&mut (*hap).name);
            cHeapInfo::free(hap);
        }
    }
}
