//! Script fiber tables and trigger priority parsing.

#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

use std::mem::size_of;
use std::ops::ControlFlow;
use std::ptr::drop_in_place;

use crate::bindings::hap::mruby::{EventFiber, MrubyFiberTable};
use crate::gameext::HashedStr;
use crate::gameext::scenestate::crc32;
use crate::gameext::threads::CanTouchEntities;
use crate::{game_globals, memfree};

use super::{funcall, make_nil_value, make_str_value};

fn parse_decimal(input: &str) -> Option<i32> {
    let mut value = 0i64;
    let mut any = false;
    for &b in input.as_bytes().iter().take_while(|b| b.is_ascii_digit()) {
        any = true;
        value = value.wrapping_mul(10).wrapping_add(i64::from(b - b'0'));
    }
    any.then_some(value as i32)
}

fn parse_hex(input: &str) -> Option<i32> {
    let mut value = 0i64;
    let mut any = false;
    for &b in input.as_bytes().iter().take_while(|b| b.is_ascii_hexdigit()) {
        any = true;
        let digit = match b {
            b'0'..=b'9' => b - b'0',
            b'A'..=b'F' => b - b'A' + 10,
            _ => b - b'a' + 10,
        };
        value = value.wrapping_shl(4).wrapping_add(i64::from(digit));
    }
    any.then_some(value as i32)
}

/// Parses a leading signed decimal or `0x`-prefixed hexadecimal number into an `i32`.
pub fn parse_hap_state_value(input: &str) -> Option<i32> {
    if let Some(rest) = input.strip_prefix('+') {
        parse_decimal(rest)
    } else if let Some(rest) = input.strip_prefix('-') {
        parse_decimal(rest).map(i32::wrapping_neg)
    } else if let Some(rest) = input.strip_prefix("0x") {
        parse_hex(rest)
    } else {
        parse_decimal(input)
    }
}

/// Channel prefix of a script trigger name before the first underscore.
pub fn trigger_channel(trigger: &str) -> &str {
    match trigger.split_once('_') {
        Some((channel, _)) => channel,
        None => trigger,
    }
}

/// Priority parsed from the suffix after the first underscore of a trigger name, or `0`.
pub fn parse_trigger_priority(trigger: &str) -> i32 {
    trigger
        .split_once('_')
        .and_then(|(_, suffix)| parse_hap_state_value(suffix))
        .unwrap_or(0)
}

impl EventFiber {
    /// Priority value assigned to this fiber.
    pub fn priority(&self) -> i32 {
        self.priority
    }

    /// Owned reference to this fiber's full trigger name, or `None` when unset.
    pub fn trigger(&self, token: &impl CanTouchEntities) -> Option<HashedStr> {
        HashedStr::from_handle(&self.hashed_str, token)
    }

    /// CRC-32 hash of this fiber's full trigger name, or `0` when unset.
    pub fn trigger_crc(&self, token: &impl CanTouchEntities) -> u32 {
        self.trigger(token).map_or(0, |s| u32::from(s.crc()))
    }

    /// Clears the Ruby fiber value stored on this entry to `nil`.
    pub fn clear_value(&mut self) {
        self.fiber = make_nil_value();
    }

    /// Releases the trigger name and frees this fiber allocation.
    ///
    /// # Safety
    /// `self` must be a live heap-allocated `EventFiber` no longer referenced by any fiber table.
    pub unsafe fn destroy(&mut self) {
        // SAFETY: drops the owned `HashedString` handle before returning the allocation to the heap.
        unsafe {
            drop_in_place(&mut self.hashed_str);
            memfree(self, size_of::<Self>());
        }
    }
}

impl MrubyFiberTable {
    /// Whether `auto`-channel fiber creation is currently blocked.
    pub fn auto_fibers_blocked(_token: &impl CanTouchEntities) -> bool {
        *game_globals().g_AutoFiberBlockCount > 0
    }

    /// Visits every active fiber table in the intrusive list, stopping early on `ControlFlow::Break`.
    pub fn for_each_mut<T: CanTouchEntities>(
        token: &mut T,
        mut f: impl FnMut(&mut Self, &T) -> ControlFlow<()>,
    ) -> ControlFlow<()> {
        let mut cur = *game_globals().g_pMrubyImplRoot;
        while !cur.is_null() {
            // SAFETY: the root list links live fiber tables exclusively accessible under `token`.
            let table = unsafe { &mut *cur };
            let next = table.next;
            if let ControlFlow::Break(()) = f(table, &*token) {
                return ControlFlow::Break(());
            }
            cur = next;
        }
        ControlFlow::Continue(())
    }

    /// Index of the entry keyed by `channel_crc`, if present.
    pub fn find_fiber_index(&self, channel_crc: u32) -> Option<usize> {
        self.fibers
            .as_slice()
            .binary_search_by_key(&channel_crc, |entry| entry.a)
            .ok()
    }

    /// Active fiber at `index`, if within bounds and non-null.
    pub fn fiber_at(&self, index: usize) -> Option<&EventFiber> {
        let ptr = self.fibers.as_slice().get(index)?.b;
        // SAFETY: non-null entries in `fibers` point to live `EventFiber` instances.
        unsafe { ptr.as_ref() }
    }

    /// Active fiber registered for `channel`, if present.
    pub fn fiber(&self, channel: &str) -> Option<&EventFiber> {
        let idx = self.find_fiber_index(crc32(channel))?;
        self.fiber_at(idx)
    }

    /// Removes and frees the fiber at `index` and releases its Ruby keep entry.
    pub fn evict_fiber_at(&mut self, index: usize, token: &impl CanTouchEntities) -> bool {
        let Some(entry) = self.fibers.as_slice().get(index) else {
            return false;
        };
        let fiber_ptr = entry.b;
        // SAFETY: non-null entries in `fibers` point to live heap-allocated `EventFiber` instances.
        if let Some(fiber) = unsafe { fiber_ptr.as_mut() } {
            fiber.clear_value();
            let old_trigger = fiber.trigger(token);
            let name_val = make_str_value(
                old_trigger
                    .as_ref()
                    .and_then(HashedStr::to_str)
                    .unwrap_or(""),
            );
            drop(old_trigger);
            if let Some(name_val) = name_val {
                let _ = funcall(&self.proxy_self, c"remove_keep", &[name_val]);
            }
            // SAFETY: the slot is removed from `self.fibers` below, leaving no remaining references.
            unsafe { fiber.destroy() };
        }
        self.fibers.remove(index).is_some()
    }
}
