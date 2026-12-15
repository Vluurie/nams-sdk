use std::ffi::c_void;
use std::mem::size_of;

use super::super::{SignalFn, SignalsApi};

extern "C" fn subscribe(
    _: *const u8,
    _: usize,
    _: *const u8,
    _: usize,
    _: SignalFn,
    _: extern "C" fn(*mut c_void),
    _: *mut c_void,
) -> u64 {
    0
}

extern "C" fn unsubscribe(_: u64) -> bool {
    false
}

extern "C" fn emit(_: *const u8, _: usize, _: u64, _: *const u8, _: usize, _: u32) -> u32 {
    0
}

extern "C" fn subscriber_count(_: *const u8, _: usize) -> u32 {
    0
}

pub(in crate::services) static SIGNALS: SignalsApi = SignalsApi {
    size: size_of::<SignalsApi>() as u32,
    subscribe,
    unsubscribe,
    emit,
    subscriber_count,
};
