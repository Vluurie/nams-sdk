//! Hashed strings.

#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

use std::ffi::{CStr, CString};
use std::fmt::{Debug, Display, Formatter, Result as FmtResult};
use std::hash::{Hash, Hasher};
use std::mem::{ManuallyDrop, transmute};
use std::ptr::{NonNull, addr_of, addr_of_mut, from_ref, null_mut};

use windows::Win32::System::Threading::{EnterCriticalSection, LeaveCriticalSection};

use nams_sdk_derive::with_unchecked;

use crate::CStrPtr;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    HashedString_insert, lib_HashedString_AssignReference, lib_HashedString_ReleaseHashedString,
    lib_HashedString_new_by_quest_id,
};
use crate::bindings::app::QuestId;
use crate::bindings::hap::{HashedString, HashedStringInner, TreeState, crc};
use crate::game_globals;
use crate::gameext::scenestate::{crc32, crc32_bytes};
use crate::gameext::threads::CanTouchEntities;
use crate::{cstr, zeroed_unchecked};

/// One owned reference to a string of the hashed string pool; the string stays alive and unchanged while this value lives.
#[repr(transparent)]
pub struct HashedStr {
    node: NonNull<HashedStringInner>,
}

impl HashedStr {
    /// Looks up `bytes` in the hashed string pool without inserting a new entry; `None` if absent.
    pub fn find_existing_bytes(bytes: &[u8]) -> Option<Self> {
        let key = crc32_bytes(bytes);
        let map = &mut *game_globals().m_map;
        // SAFETY: `map.CRITICAL_SECTION` is initialized before pool access and released on exit.
        unsafe { EnterCriticalSection(&mut map.CRITICAL_SECTION) };
        let mut cur = map.scene_state.name.inner;
        let mut found: *mut HashedStringInner = null_mut();
        // SAFETY: RB-tree nodes remain valid while `map.CRITICAL_SECTION` is held; pool nodes are 4-byte aligned.
        while !cur.is_null() && unsafe { (*cur).data_state } == TreeState::HAS_DATA {
            let node_crc = u32::from(unsafe { addr_of!((*cur).crc).read_unaligned() });
            if node_crc < key {
                cur = unsafe { addr_of!((*cur).right.inner).read_unaligned() };
            } else {
                found = cur;
                cur = unsafe { addr_of!((*cur).left.inner).read_unaligned() };
            }
        }
        let result = if !found.is_null()
            && unsafe { (*found).data_state } == TreeState::HAS_DATA
            && u32::from(unsafe { addr_of!((*found).crc).read_unaligned() }) == key
        {
            // SAFETY: `map.CRITICAL_SECTION` is held while incrementing `refCount` on the live node.
            unsafe {
                let rc = addr_of_mut!((*found).refCount);
                rc.write_unaligned(rc.read_unaligned().wrapping_add(1));
            }
            NonNull::new(found).map(|node| Self { node })
        } else {
            None
        };
        // SAFETY: matches the `EnterCriticalSection` call above on this thread.
        unsafe { LeaveCriticalSection(&mut map.CRITICAL_SECTION) };
        result
    }

    /// Looks up `text` in the hashed string pool without inserting a new entry; `None` if absent.
    pub fn find_existing(text: &str) -> Option<Self> {
        Self::find_existing_bytes(text.as_bytes())
    }

    /// Interns `text` and takes one reference to it; `None` for a text with a NUL byte and while the pool hands out no string. Texts with the same CRC-32 share one string, the one interned first.
    #[allow(deprecated)]
    pub fn new(text: &str) -> Option<Self> {
        let buffer = CString::new(text).ok()?;
        let map = game_globals().m_map.as_ptr();
        // SAFETY: `buffer` holds the `text.len() + 1` bytes the callee copies, and the callee takes the pool lock itself.
        let node = unsafe {
            HashedString_insert(map, crc32(text), buffer.as_cptr(), text.len() as u64)
        };
        NonNull::new(node).map(|node| Self { node })
    }

    /// Interns a NUL-terminated `CStr` and takes one reference to it; `None` while the pool hands out no string.
    #[allow(deprecated)]
    pub fn from_c_str(text: &CStr) -> Option<Self> {
        let bytes = text.to_bytes();
        let map = game_globals().m_map.as_ptr();
        // SAFETY: `text` holds the `bytes.len() + 1` bytes the callee copies, and the callee takes the pool lock itself.
        let node = unsafe {
            HashedString_insert(
                map,
                crc32_bytes(bytes),
                text.as_cptr(),
                bytes.len() as u64,
            )
        };
        NonNull::new(node).map(|node| Self { node })
    }

    /// Takes an own reference to the string `handle` points at; `None` for an empty handle. The token keeps the owner of `handle` from releasing it during the call.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn from_handle(handle: &HashedString, _token: &impl CanTouchEntities) -> Option<Self> {
        if handle.inner.is_null() {
            return None;
        }
        let mut source = handle.inner;
        let mut target: *mut HashedStringInner = null_mut();
        // SAFETY: both locals have the one-pointer layout of a handle; the callee adds a reference under the pool lock and stores the string in `target`, or leaves it null for a null `source`.
        unsafe {
            lib_HashedString_AssignReference((&raw mut target).cast(), (&raw mut source).cast())
        };
        NonNull::new(target).map(|node| Self { node })
    }

    /// Interns and returns the quest name for `quest_id` (`"qXXX"`, `"qXXX_Y"`, `"INVALID_QUESTID"`, or custom quest stem).
    #[allow(deprecated)]
    pub fn from_quest_id(quest_id: QuestId) -> Option<Self> {
        let mut out = ManuallyDrop::new(HashedString::empty());
        // SAFETY: `out` is a valid `HashedString` slot initialized by `new_by_quest_id`.
        unsafe { lib_HashedString_new_by_quest_id(&mut *out, quest_id) };
        NonNull::new(out.inner).map(|node| Self { node })
    }

    /// Hash the pool keys this string by: the CRC-32 of the text it was first interned with.
    pub fn crc(&self) -> crc {
        // SAFETY: the string stays allocated while this reference is held; pool strings are only 4-byte aligned, so the field is read unaligned.
        unsafe { (&raw const (*self.node.as_ptr()).crc).read_unaligned() }
    }

    /// The text as the pool stores it.
    pub fn as_c_str(&self) -> &CStr {
        // SAFETY: as in `crc`; the text pointer is written once when the string is created and is read unaligned for the same reason.
        let text = unsafe { (&raw const (*self.node.as_ptr()).stringPointer).read_unaligned() };
        if text.is_null() {
            return c"";
        }
        // SAFETY: a non-null text pointer is the string's own NUL-terminated copy, which lives as long as this reference.
        unsafe { CStr::from_ptr(text.cast()) }
    }

    /// The text when it is valid UTF-8.
    pub fn to_str(&self) -> Option<&str> {
        self.as_c_str().to_str().ok()
    }

    /// The same string as a `HashedString`, the handle type struct fields hold, lent while this value is borrowed.
    pub fn as_handle(&self) -> &HashedString {
        // SAFETY: `HashedStr` is a transparent wrapper of one non-null string pointer, which is the layout of `HashedString`.
        unsafe { &*(&raw const *self).cast::<HashedString>() }
    }

    /// Turns this reference into a `HashedString` that owns it, for storing into a struct field.
    pub fn into_handle(self) -> HashedString {
        let this = ManuallyDrop::new(self);
        // SAFETY: both types are one string pointer; the reference moves into the returned handle, whose drop gives it back.
        unsafe { transmute::<NonNull<HashedStringInner>, HashedString>(this.node) }
    }
}

impl Clone for HashedStr {
    #[allow(deprecated)]
    fn clone(&self) -> Self {
        let mut source = self.node.as_ptr();
        let mut target: *mut HashedStringInner = null_mut();
        // SAFETY: both locals have the one-pointer layout of a handle; the callee adds a reference to the string under the pool lock.
        unsafe {
            lib_HashedString_AssignReference((&raw mut target).cast(), (&raw mut source).cast())
        };
        Self { node: self.node }
    }
}

impl Drop for HashedStr {
    #[allow(deprecated)]
    fn drop(&mut self) {
        let mut handle = self.node.as_ptr();
        // SAFETY: `handle` has the one-pointer layout of a handle and holds this value's reference, which the callee gives back under the pool lock.
        unsafe { lib_HashedString_ReleaseHashedString((&raw mut handle).cast()) };
    }
}

impl PartialEq for HashedStr {
    fn eq(&self, other: &Self) -> bool {
        self.node == other.node
    }
}

impl Eq for HashedStr {}

impl Hash for HashedStr {
    fn hash<H: Hasher>(&self, state: &mut H) {
        u32::from(self.crc()).hash(state);
    }
}

impl Debug for HashedStr {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        write!(f, "HashedStr({:?}, {:#010x})", self.as_c_str(), u32::from(self.crc()))
    }
}

impl Display for HashedStr {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        f.write_str(&self.as_c_str().to_string_lossy())
    }
}

impl HashedString {
    /// An empty handle holding no pool reference.
    pub const fn empty() -> Self {
        // SAFETY: an all-zero `HashedString` holds a null `inner` pointer.
        unsafe { zeroed_unchecked() }
    }

    /// CRC-32 of the interned string, or 0 for an empty handle.
    pub fn get_crc(&self) -> u32 {
        if self.inner.is_null() {
            return 0;
        }
        // SAFETY: a non-null handle points to a live pool node; pool nodes are 4-byte aligned.
        u32::from(unsafe { (&raw const (*self.inner).crc).read_unaligned() })
    }

    /// Whether this handle is empty or points to an empty string.
    pub fn is_empty(&self) -> bool {
        self.as_c_str().is_none_or(CStr::is_empty)
    }

    /// Borrows the interned C string, or `None` when the handle or its text pointer is null.
    pub fn as_c_str(&self) -> Option<&CStr> {
        if self.inner.is_null() {
            return None;
        }
        // SAFETY: a non-null handle points to a live pool node; pool nodes are 4-byte aligned.
        let text = unsafe { (&raw const (*self.inner).stringPointer).read_unaligned() };
        if text.is_null() {
            return None;
        }
        // SAFETY: a non-null text pointer is the pool node's NUL-terminated copy, valid while `self` is borrowed.
        Some(unsafe { CStr::from_ptr(text.cast()) })
    }

    /// Borrows the interned text as UTF-8, or `None` when the handle is empty or the bytes are not valid UTF-8.
    pub fn to_str(&self) -> Option<&str> {
        self.as_c_str()?.to_str().ok()
    }

    /// Releases any current reference in `self` and assigns a reference from `source` (`None` clears `self`).
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn assign_reference(
        &mut self,
        source: Option<&HashedString>,
        _token: &impl CanTouchEntities,
    ) {
        let src = source.map_or(null_mut(), |s| from_ref(s).cast_mut());
        // SAFETY: `self` is a valid mutable `HashedString`, `src` is null or a valid `HashedString`, and caller upholds thread invariants.
        unsafe { lib_HashedString_AssignReference(self, src) };
    }
}

impl Display for HashedString {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        if self.inner.is_null() {
            return Ok(());
        }
        // SAFETY: a non-null handle points to a live pool node; pool nodes are 4-byte aligned.
        let text = unsafe { (&raw const (*self.inner).stringPointer).read_unaligned() };
        // SAFETY: a non-null text pointer is a NUL-terminated pool string.
        match unsafe { text.as_ref() } {
            Some(value_ref) => match cstr::to_string(value_ref) {
                Ok(text) => f.write_str(&text),
                Err(_) => f.write_str("[DECODING ERROR]"),
            },
            None => Ok(()),
        }
    }
}

impl Clone for HashedString {
    #[allow(deprecated)]
    fn clone(&self) -> Self {
        if self.inner.is_null() {
            return Self::empty();
        }
        let mut source = self.inner;
        let mut target: *mut HashedStringInner = null_mut();
        // SAFETY: both locals have the one-pointer layout of a handle; the callee adds a reference under the pool lock or leaves `target` null.
        unsafe {
            lib_HashedString_AssignReference((&raw mut target).cast(), (&raw mut source).cast())
        };
        // SAFETY: `HashedString` has the layout of `*mut HashedStringInner` and owns the reference written to `target`.
        unsafe { transmute::<*mut HashedStringInner, HashedString>(target) }
    }
}

impl Drop for HashedString {
    #[allow(deprecated)]
    fn drop(&mut self) {
        if self.inner.is_null() {
            return;
        }
        // SAFETY: `self` is a valid non-null handle whose reference is released under the pool lock.
        unsafe { lib_HashedString_ReleaseHashedString(self) };
    }
}

#[cfg(test)]
mod tests {
    use super::HashedString;

    #[test]
    fn empty_hashed_string_clones_and_drops_without_bindings() {
        let empty = HashedString::empty();
        let cloned = empty.clone();
        assert!(cloned.inner.is_null());
        assert_eq!(cloned.get_crc(), 0);
        drop(cloned);
        drop(empty);
    }
}
