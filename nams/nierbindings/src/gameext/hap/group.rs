//! HAP groups: `hap::GroupImpl`, read from a file next to its lists, linked into the system's group
//! chain and slot table, and switching the lists and groups below it.
#![deny(unsafe_op_in_unsafe_fn)]

use std::iter::successors;
use std::marker::PhantomData;
use std::ptr::NonNull;

use crate::bindings::GameGlobals;
use crate::bindings::funcgen::Funcs::{
    hap_GroupImpl_applyTokenCategoryConditions, hap_GroupImpl_isEnabled,
};
use crate::bindings::hap::{GroupImpl, HapGroupFlags, HapGroupRootEntry};
use crate::gameext::threads::{CanReadHap, Scene};

use super::system::HapSystem;
use super::token::{GroupToken, TokenCategoryRef, TokenMatch, TokenMode};

const SLOTS: usize = 0x500;

/// The group registered in slot `slot_id` of the slot table, null when the slot holds another id.
///
/// # Safety
/// A token that may read the HAP system is held, so no slot is claimed or freed during the call.
unsafe fn slot_group(slot_id: u32) -> *mut GroupImpl {
    let table: *mut [HapGroupRootEntry; SLOTS] =
        unsafe { (*GameGlobals::ptr()).g_HapGroupRootEntry.as_ptr() };
    if table.is_null() {
        return std::ptr::null_mut();
    }
    let entry = unsafe {
        table
            .cast::<HapGroupRootEntry>()
            .add(slot_id as usize % SLOTS)
    };
    // SAFETY: the entry is live and nothing writes it during the call; it is packed, so both
    // fields are read unaligned.
    unsafe {
        if (&raw const (*entry).groupID).read_unaligned() != slot_id {
            return std::ptr::null_mut();
        }
        (&raw const (*entry).groupImpl).read_unaligned()
    }
}

/// Names a group by the id it carries in its file.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct GroupHandle(u32);

impl GroupHandle {
    /// Names the group whose id is `id`; nothing is looked up until `get`.
    pub const fn new(id: u32) -> Self {
        Self(id)
    }

    /// The group id the handle names, as `GroupRef::id` reports it.
    pub const fn id(self) -> u32 {
        self.0
    }

    /// A read view of the group, when it is loaded.
    pub fn get<'t>(self, hap: &'t impl CanReadHap) -> Option<GroupRef<'t>> {
        HapSystem::get(hap).group(self)
    }

    /// A write view of the group, when it is loaded.
    pub fn get_mut<'t>(self, scene: &'t mut Scene<'_>) -> Option<GroupMut<'t>> {
        self.get(&*scene).map(|inner| GroupMut { inner })
    }
}

/// A group, readable while the token is borrowed.
#[derive(Clone, Copy)]
pub struct GroupRef<'t> {
    ptr: NonNull<GroupImpl>,
    _token: PhantomData<(&'t (), *const ())>,
}

impl<'t> GroupRef<'t> {
    /// # Safety
    /// `ptr` is a group in the system's group chain, and a token that may read the HAP system lives
    /// for `'t`.
    pub(super) unsafe fn new(ptr: NonNull<GroupImpl>) -> Self {
        Self {
            ptr,
            _token: PhantomData,
        }
    }

    /// The group in slot `slot_id` of the slot table; slot 0 is no group.
    ///
    /// # Safety
    /// A token that may read the HAP system lives for `'t`.
    pub(super) unsafe fn by_slot(slot_id: u32) -> Option<Self> {
        if slot_id == 0 {
            return None;
        }
        let group = unsafe { slot_group(slot_id) };
        // SAFETY: a group in the slot table is in the group chain, and the token lives for `'t`.
        NonNull::new(group).map(|group| unsafe { Self::new(group) })
    }

    /// A handle to this group by its id, which finds the group while it is loaded.
    pub fn handle(&self) -> GroupHandle {
        GroupHandle(self.id())
    }

    /// The group's id: the `id` from its file, or for a group created at runtime, such as a grid's group, the crc32 of its name with bit 28 cleared.
    pub fn id(&self) -> u32 {
        unsafe { (*self.ptr.as_ptr()).id }
    }

    /// The group's slot id in the group table.
    pub fn slot_id(&self) -> u32 {
        unsafe { (*self.ptr.as_ptr()).slot_id }
    }

    /// The group's name: the `name` from its file, or the one it was created with at runtime.
    pub fn name(&self) -> String {
        unsafe { (*self.ptr.as_ptr()).name.to_string() }
    }

    /// The group's slash-separated path from its root parent down to this group.
    pub fn full_name(&self) -> String {
        let mut parts: Vec<String> = successors(Some(*self), GroupRef::parent)
            .take(SLOTS)
            .map(|group| group.name())
            .collect();
        parts.reverse();
        let mut path = String::new();
        for part in parts {
            if !path.is_empty() {
                path.push('/');
            }
            path.push_str(&part);
        }
        path
    }

    /// The group's `owner` text from its file.
    pub fn owner(&self) -> String {
        unsafe { (*self.ptr.as_ptr()).owner.to_string() }
    }

    /// The group's `comment` text from its file.
    pub fn comment(&self) -> String {
        unsafe { (*self.ptr.as_ptr()).comment.to_string() }
    }

    /// The group's `priority` from its file.
    pub fn priority(&self) -> i32 {
        unsafe { (*self.ptr.as_ptr()).priority }
    }

    /// The group's attribute flags: the ones its file's `attribute` sets plus the ones scripts and token checks set while it runs.
    pub fn flags(&self) -> HapGroupFlags {
        unsafe { (*self.ptr.as_ptr()).attribute }
    }

    /// The group above this one, none for a top group.
    pub fn parent(&self) -> Option<GroupRef<'t>> {
        let parent = unsafe { (*self.ptr.as_ptr()).parent_slot_id };
        // SAFETY: a `GroupRef<'t>` exists only while a token that may read the HAP system lives
        // for `'t`.
        unsafe { Self::by_slot(parent) }.filter(|group| group.slot_id() != self.slot_id())
    }

    /// Whether neither the group nor a group above it is switched off.
    pub fn is_on(&self) -> bool {
        // SAFETY: the group is live for `'t`; the call only reads it and the groups above it.
        unsafe { hap_GroupImpl_isEnabled(self.ptr.as_ptr()) }
    }

    /// The group's tokens; a token whose category was not found when its file was read is left out.
    pub fn tokens(self) -> impl Iterator<Item = GroupToken<'t>> {
        let tokens = unsafe { &(*self.ptr.as_ptr()).tokens };
        tokens.as_slice().iter().filter_map(|token| {
            let category = NonNull::new(token.category)?;
            Some(GroupToken {
                // SAFETY: a token's category is one of the static categories of the chain, and the
                // token lives for `'t`.
                category: unsafe { TokenCategoryRef::new(category) },
                id: token.id,
            })
        })
    }

    /// What the group does when its tokens are checked; the result of the last check is in
    /// `flags()`.
    pub fn token_mode(&self) -> TokenMode {
        TokenMode::of(self.flags())
    }

    /// Each token category's answer for the group's tokens; categories it names no token of are
    /// left out.
    pub fn token_matches(self) -> impl Iterator<Item = (TokenCategoryRef<'t>, TokenMatch)> {
        let group = self.ptr.as_ptr();
        // SAFETY: the token lives for `'t`, so the chain and the group stay unchanged.
        unsafe { TokenCategoryRef::all() }.filter_map(move |category| {
            // SAFETY: as above.
            unsafe { category.match_of(group) }.map(|found| (category, found))
        })
    }
}

/// A group, writable while the `Scene` token is borrowed exclusively.
pub struct GroupMut<'t> {
    inner: GroupRef<'t>,
}

impl GroupMut<'_> {
    /// A read view that cannot outlive this write view.
    pub fn as_ref(&self) -> GroupRef<'_> {
        self.inner
    }

    fn set_off_by_script(&mut self, off: bool) {
        let flags = unsafe { &mut (*self.inner.ptr.as_ptr()).attribute };
        flags.set_flag(HapGroupFlags::OFF_BY_SCRIPT, off);
    }

    /// Switches the group back on, as a script's enable command does.
    pub fn enable(&mut self) {
        self.set_off_by_script(false);
    }

    /// Switches the group off, as a script's disable command does.
    pub fn disable(&mut self) {
        self.set_off_by_script(true);
    }

    /// Puts the group back into the on or off state its file starts it in, as a script's reset
    /// command does.
    pub fn reset(&mut self) {
        let starts_off = self.inner.flags().contains(HapGroupFlags::STARTS_OFF);
        self.set_off_by_script(starts_off);
    }

    /// Checks the group's tokens against the current state again and stores the result in its
    /// flags.
    pub fn apply_token_conditions(&mut self) {
        // SAFETY: the group is live and `&mut Scene` is held; the call reads the categories and
        // writes only the group's flags.
        unsafe { hap_GroupImpl_applyTokenCategoryConditions(self.inner.ptr.as_ptr()) }
    }
}
