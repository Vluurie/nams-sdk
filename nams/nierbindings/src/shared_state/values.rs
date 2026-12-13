use std::mem::size_of;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::ptr::{copy_nonoverlapping, null_mut};
use std::sync::RwLock;
use std::sync::atomic::{AtomicU64, Ordering};

use super::{arg, shared_state};
use crate::abi::Abi;

/// The key a mod's id is stored under, followed by the mod's folder name.
const MOD_ID_KEY: &str = "mod.id.";

/// Bits in the shared flag word. Claim one per feature and keep it listed here
/// so two features cannot pick the same bit.
pub mod flags {
    /// The player used a phase jump this session, so the scene they are in no
    /// longer matches their story progress.
    pub const PHASE_JUMPED: u32 = 0;
    /// Allows pod shots aimed below the horizon on Easy and Normal instead of leveling them.
    pub const POD_AIM_BELOW_HORIZON: u32 = 1;
}

/// Flag bits and string values every image reads and writes.
pub struct Values {
    flags: AtomicU64,
    values: RwLock<Vec<(String, String)>>,
}

impl Values {
    pub(super) const fn new() -> Self {
        Self {
            flags: AtomicU64::new(0),
            values: RwLock::new(Vec::new()),
        }
    }

    pub(super) fn mod_id_key(folder: &str) -> String {
        let mut key = String::from(MOD_ID_KEY);
        key.push_str(folder);
        key
    }

    pub fn set_flag(&self, bit: u32, on: bool) {
        if bit >= u64::BITS {
            return;
        }
        let mask = 1u64 << bit;
        if on {
            self.flags.fetch_or(mask, Ordering::Relaxed);
        } else {
            self.flags.fetch_and(!mask, Ordering::Relaxed);
        }
    }

    pub fn flag(&self, bit: u32) -> bool {
        if bit >= u64::BITS {
            return false;
        }
        self.flags.load(Ordering::Relaxed) & (1u64 << bit) != 0
    }

    /// Sets `bit` and returns what it was, so a caller can act only on the edge.
    pub fn swap_flag(&self, bit: u32, on: bool) -> bool {
        if bit >= u64::BITS {
            return false;
        }
        let mask = 1u64 << bit;
        let prev = if on {
            self.flags.fetch_or(mask, Ordering::Relaxed)
        } else {
            self.flags.fetch_and(!mask, Ordering::Relaxed)
        };
        prev & mask != 0
    }

    /// Stores a string under `key`, replacing any previous value.
    pub fn set_value(&self, key: &str, value: &str) {
        let mut slot = self.values.write().unwrap_or_else(|e| e.into_inner());
        match slot.iter_mut().find(|(k, _)| k == key) {
            Some((_, existing)) => *existing = value.to_string(),
            None => slot.push((key.to_string(), value.to_string())),
        }
    }

    pub fn value(&self, key: &str) -> Option<String> {
        let slot = self.values.read().unwrap_or_else(|e| e.into_inner());
        slot.iter().find(|(k, _)| k == key).map(|(_, v)| v.clone())
    }

    pub fn clear_value(&self, key: &str) {
        let mut slot = self.values.write().unwrap_or_else(|e| e.into_inner());
        slot.retain(|(k, _)| k != key);
    }

    /// Records that the mod in folder `folder` loaded as `id`.
    pub fn publish_mod_id(&self, folder: &str, id: &str) {
        self.set_value(&Self::mod_id_key(folder), id);
    }

    /// Whether any loaded mod was published under `id`.
    pub fn has_mod_id(&self, id: &str) -> bool {
        let slot = self.values.read().unwrap_or_else(|e| e.into_inner());
        slot.iter()
            .any(|(k, v)| k.starts_with(MOD_ID_KEY) && v == id)
    }
}

/// C view of [`Values`]. Strings are `(ptr, len)` UTF-8.
#[repr(C)]
#[derive(Abi)]
pub struct ValuesApi {
    pub size: u32,
    pub set_flag: extern "C" fn(bit: u32, on: bool),
    pub flag: extern "C" fn(bit: u32) -> bool,
    pub swap_flag: extern "C" fn(bit: u32, on: bool) -> bool,
    pub set_value:
        extern "C" fn(key: *const u8, key_len: usize, value: *const u8, value_len: usize),
    /// Copies the value into `buf` and returns its full length; `usize::MAX` when `key` is
    /// unknown. A null buffer only queries the length.
    pub value: extern "C" fn(key: *const u8, key_len: usize, buf: *mut u8, cap: usize) -> usize,
    pub clear_value: extern "C" fn(key: *const u8, key_len: usize),
}

impl ValuesApi {
    pub(super) const TABLE: Self = Self {
        size: size_of::<Self>() as u32,
        set_flag: set_flag_impl,
        flag: flag_impl,
        swap_flag: swap_flag_impl,
        set_value: set_value_impl,
        value: value_impl,
        clear_value: clear_value_impl,
    };

    pub fn set_flag(&self, bit: u32, on: bool) {
        (self.set_flag)(bit, on)
    }

    pub fn flag(&self, bit: u32) -> bool {
        (self.flag)(bit)
    }

    pub fn swap_flag(&self, bit: u32, on: bool) -> bool {
        (self.swap_flag)(bit, on)
    }

    pub fn set_value(&self, key: &str, value: &str) {
        (self.set_value)(key.as_ptr(), key.len(), value.as_ptr(), value.len())
    }

    pub fn value(&self, key: &str) -> Option<String> {
        let mut len = (self.value)(key.as_ptr(), key.len(), null_mut(), 0);
        loop {
            if len == usize::MAX {
                return None;
            }
            if len == 0 {
                return Some(String::new());
            }
            let mut buf = vec![0u8; len];
            let actual = (self.value)(key.as_ptr(), key.len(), buf.as_mut_ptr(), buf.len());
            if actual == usize::MAX {
                return None;
            }
            if actual <= buf.len() {
                buf.truncate(actual);
                return Some(String::from_utf8_lossy(&buf).into_owned());
            }
            len = actual;
        }
    }

    pub fn clear_value(&self, key: &str) {
        (self.clear_value)(key.as_ptr(), key.len())
    }

    /// The id the mod in folder `folder` loaded as; `None` for a folder that did not load.
    pub fn mod_id(&self, folder: &str) -> Option<String> {
        self.value(&Values::mod_id_key(folder))
    }
}

extern "C" fn set_flag_impl(bit: u32, on: bool) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        shared_state().values.set_flag(bit, on);
    }));
}

extern "C" fn flag_impl(bit: u32) -> bool {
    catch_unwind(AssertUnwindSafe(|| shared_state().values.flag(bit))).unwrap_or(false)
}

extern "C" fn swap_flag_impl(bit: u32, on: bool) -> bool {
    catch_unwind(AssertUnwindSafe(|| {
        shared_state().values.swap_flag(bit, on)
    }))
    .unwrap_or(false)
}

extern "C" fn set_value_impl(key: *const u8, key_len: usize, value: *const u8, value_len: usize) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        let (Some(key), Some(value)) = (unsafe { arg(key, key_len) }, unsafe {
            arg(value, value_len)
        }) else {
            return;
        };
        shared_state().values.set_value(key, value);
    }));
}

extern "C" fn value_impl(key: *const u8, key_len: usize, buf: *mut u8, cap: usize) -> usize {
    catch_unwind(AssertUnwindSafe(|| {
        let Some(key) = (unsafe { arg(key, key_len) }) else {
            return usize::MAX;
        };
        let Some(value) = shared_state().values.value(key) else {
            return usize::MAX;
        };
        if !buf.is_null() && cap > 0 {
            let n = value.len().min(cap);
            // SAFETY: caller provides a writable buffer of at least `cap` bytes.
            unsafe { copy_nonoverlapping(value.as_ptr(), buf, n) };
        }
        value.len()
    }))
    .unwrap_or(usize::MAX)
}

extern "C" fn clear_value_impl(key: *const u8, key_len: usize) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        let Some(key) = (unsafe { arg(key, key_len) }) else {
            return;
        };
        shared_state().values.clear_value(key);
    }));
}
