//! HAP token categories: `hap::TokenCategory`, one static object per kind of state a group can name
//! (room, grid, phase, quest, scene state, …), linked into the system's category chain at startup.
#![deny(unsafe_op_in_unsafe_fn)]

use std::iter::successors;
use std::marker::PhantomData;
use std::ptr::NonNull;

use crate::bindings::GameGlobals;
use crate::bindings::hap::{GroupImpl, HapGroupFlags, TokenCategory, crc};
use crate::gameext::mruby::diagnostics::cstr_to_utf8;
use crate::gameext::scenestate::crc32;

/// Known HAP token category names accepted by the group token chain.
pub const TOKEN_CATEGORY_NAMES: [&str; 14] = [
    "@SceneState",
    "GlobalRoom",
    "SubPhase",
    "GlobalPhase",
    "Phase",
    "Hacking",
    "Quest",
    "Grid",
    "Room",
    "Global",
    "Event",
    "Scenario",
    "Debug",
    "Test",
];

/// Resolves the canonical category name for a token category CRC32.
pub fn token_category_name(code: u32) -> Option<&'static str> {
    TOKEN_CATEGORY_NAMES
        .iter()
        .copied()
        .find(|name| crc32(name) == code)
}

/// What a group does when its tokens are checked against the current state.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TokenMode {
    OffWhenAbsent,
    OffWhenPresent,
    PauseWhenPresent,
    PauseWhenAbsent,
}

impl TokenMode {
    /// The mode bits 4 and 5 of a group's `flags` select: 0 off when its tokens are absent, 1 off when present, 2 paused when present, 3 paused when absent.
    pub fn of(flags: HapGroupFlags) -> Self {
        match (u32::from(flags) >> 4) & 3 {
            0 => Self::OffWhenAbsent,
            1 => Self::OffWhenPresent,
            2 => Self::PauseWhenPresent,
            _ => Self::PauseWhenAbsent,
        }
    }
}

/// What a token category says about a group's tokens of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TokenMatch {
    /// The group names the category's current value.
    Present,
    /// The group names only other values of the category.
    Absent,
}

/// One token of a group: a category and an id in it.
#[derive(Clone, Copy)]
pub struct GroupToken<'t> {
    pub category: TokenCategoryRef<'t>,
    pub id: i32,
}

/// A token category, readable while the token is borrowed.
#[derive(Clone, Copy)]
pub struct TokenCategoryRef<'t> {
    ptr: NonNull<TokenCategory>,
    _token: PhantomData<(&'t (), *const ())>,
}

impl<'t> TokenCategoryRef<'t> {
    /// # Safety
    /// `ptr` is a category of the system's category chain, and a token that may read the HAP system
    /// lives for `'t`.
    pub(super) unsafe fn new(ptr: NonNull<TokenCategory>) -> Self {
        Self {
            ptr,
            _token: PhantomData,
        }
    }

    /// Every category, in the order of the chain.
    ///
    /// # Safety
    /// A token that may read the HAP system lives for `'t`.
    pub(super) unsafe fn all() -> impl Iterator<Item = TokenCategoryRef<'t>> {
        // SAFETY: the head is written only by the static initializers that link the categories in.
        let head = unsafe { (*GameGlobals::ptr()).g_TOKENCATEGORY_LINKEDLIST.as_ptr().read() };
        successors(NonNull::new(head), |category| {
            NonNull::new(unsafe { (*category.as_ptr()).next })
        })
        .map(|category| unsafe { Self::new(category) })
    }

    /// The crc32 of the category's name, the key that tells categories apart.
    pub fn crc(&self) -> crc {
        unsafe { (*self.ptr.as_ptr()).crc }
    }

    /// The category's name, such as `GlobalPhase`; `None` when it has none.
    pub fn name(&self) -> Option<String> {
        let name = unsafe { (*self.ptr.as_ptr()).name };
        // SAFETY: a category's name is a static NUL-terminated string.
        (!name.is_null()).then(|| unsafe { cstr_to_utf8(name.cast()) })
    }

    /// What the category says about the tokens `group` names of it; none when it names none.
    ///
    /// # Safety
    /// `group` is a group of the system's group chain, live for the call.
    pub(super) unsafe fn match_of(&self, group: *mut GroupImpl) -> Option<TokenMatch> {
        let category = self.ptr.as_ptr();
        // SAFETY: the category and the group are live.
        let status = unsafe { ((*(*category).vt).get_match_status)(category, group) };
        match status {
            0 => Some(TokenMatch::Absent),
            1 => Some(TokenMatch::Present),
            _ => None,
        }
    }
}
