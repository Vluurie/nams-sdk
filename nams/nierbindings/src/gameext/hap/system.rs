//! The HAP system: `hap::System`, the global that holds the active and pending lists and ticks them
//! on the scene task.
#![deny(unsafe_op_in_unsafe_fn)]

use std::marker::PhantomData;
use std::ptr::NonNull;

use crate::bindings::GameGlobals;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    hap_System_IsGroupLoading, hap_System_get_action_by_id, hap_System_reset_haps,
    hap_TalkMan_end_talk,
};
use crate::bindings::hap::{Hap, System, TalkMan};
use crate::game_globals;
use crate::gameext::queue_main;
use crate::gameext::scenestate::crc32;
use crate::gameext::threads::CanReadHap;

use super::action::{ActionHandle, ActionRef};
use super::action_class::ActionClass;
use super::group::{GroupHandle, GroupRef};
use super::list::{ListHandle, ListRef};
use super::token::TokenCategoryRef;

/// The HAP system, readable while the token is borrowed.
#[derive(Clone, Copy)]
pub struct HapSystem<'t> {
    ptr: *mut System,
    _token: PhantomData<(&'t (), *const ())>,
}

impl System {
    /// Whether the group is still loading.
    #[allow(deprecated)]
    pub fn is_group_loading(&mut self, group: u32) -> bool {
        // SAFETY: the system is live and held exclusively.
        unsafe { hap_System_IsGroupLoading(self, group) }
    }
}

impl<'t> HapSystem<'t> {
    /// Resets every list and its actions on the main task.
    pub fn queue_reset() {
        queue_main(|| {
            // SAFETY: the system global is live.
            unsafe { hap_System_reset_haps(game_globals().g_HAP_SYSTEM.as_ptr()) }
        });
    }

    /// A read view of the HAP system for as long as the token `_hap` is borrowed.
    pub fn get(_hap: &'t impl CanReadHap) -> Self {
        Self {
            ptr: unsafe { (*GameGlobals::ptr()).g_HAP_SYSTEM.as_ptr() },
            _token: PhantomData,
        }
    }

    fn active_lists(&self) -> &'t [*mut Hap] {
        // SAFETY: the token keeps the active array unchanged for `'t`; the action cache next to it
        // is not borrowed.
        unsafe { (*self.ptr).active_haps.as_slice() }
    }

    /// The active lists, in the order the system ticks them.
    pub fn lists(self) -> impl Iterator<Item = ListRef<'t>> {
        self.active_lists()
            .iter()
            .filter_map(|&list| NonNull::new(list))
            .map(|list| unsafe { ListRef::new(list) })
    }

    /// The active list `handle` names.
    pub fn list(self, handle: ListHandle) -> Option<ListRef<'t>> {
        self.lists().find(|list| list.id() == handle.id())
    }

    /// The list `handle` names while it waits as pending; the next tick makes it active.
    pub fn pending_list(self, handle: ListHandle) -> Option<ListRef<'t>> {
        // SAFETY: the token keeps the pending array unchanged for `'t`.
        let pending: &'t [*mut Hap] = unsafe { (*self.ptr).pending_haps.as_slice() };
        pending
            .iter()
            .filter_map(|&list| NonNull::new(list))
            // SAFETY: a pending list is live, and the token lives for `'t`.
            .map(|list| unsafe { ListRef::new(list) })
            .find(|list| list.id() == handle.id())
    }

    /// Every action of every active list.
    pub fn actions(self) -> impl Iterator<Item = ActionRef<'t>> {
        self.lists().flat_map(ListRef::actions)
    }

    /// The action `handle` names in an active list, looked up in the system's id cache.
    pub fn action(self, handle: ActionHandle) -> Option<ActionRef<'t>> {
        // SAFETY: the cache takes the system's own lock. It only holds actions of active or pending
        // lists, and it is emptied whenever such a list's actions are freed or read again, so it
        // never holds a freed action.
        let action = NonNull::new(unsafe { hap_System_get_action_by_id(self.ptr, handle.id()) })?;
        let list = unsafe { (*action.as_ptr()).hap };
        self.active_lists()
            .contains(&list)
            // SAFETY: the action belongs to an active list, and the token lives for `'t`.
            .then(|| unsafe { ActionRef::new(action) })
    }

    /// Every loaded group, in the order of the system's group chain.
    pub fn groups(self) -> impl Iterator<Item = GroupRef<'t>> {
        // SAFETY: the token keeps the chain unchanged for `'t`.
        let mut next = unsafe { (*GameGlobals::ptr()).g_GroupImpl.as_ptr().read() };
        std::iter::from_fn(move || {
            let group = NonNull::new(next)?;
            next = unsafe { (*group.as_ptr()).next };
            Some(unsafe { GroupRef::new(group) })
        })
    }

    /// The loaded group `handle` names.
    pub fn group(self, handle: GroupHandle) -> Option<GroupRef<'t>> {
        self.groups().find(|group| group.id() == handle.id())
    }

    /// Every token category, in the order of the chain.
    pub fn token_categories(self) -> impl Iterator<Item = TokenCategoryRef<'t>> {
        unsafe { TokenCategoryRef::all() }
    }

    /// The token category named `name`.
    pub fn token_category(self, name: &str) -> Option<TokenCategoryRef<'t>> {
        self.token_categories()
            .find(|category| category.name().as_deref() == Some(name))
    }

    /// Every registered action class, the last registered first.
    pub fn classes(self) -> impl Iterator<Item = ActionClass<'t>> {
        unsafe { ActionClass::all() }
    }

    /// The registered action class with the type id `type_id`, `None` when no class has it.
    pub fn class_by_type_id(self, type_id: u32) -> Option<ActionClass<'t>> {
        unsafe { ActionClass::by_type_id(type_id) }
    }

    /// The class registered under `name`, the tag an action's `<code>` names in a file.
    pub fn class_by_name(self, name: &str) -> Option<ActionClass<'t>> {
        unsafe { ActionClass::by_name_crc(crc32(name)) }
    }
}

impl TalkMan {
    /// Ends the current talk session cleanly.
    #[allow(deprecated)]
    pub fn end_talk(&mut self) -> bool {
        // SAFETY: `self` is exclusively borrowed.
        unsafe { hap_TalkMan_end_talk(self) }
    }
}
