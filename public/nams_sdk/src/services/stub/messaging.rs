use std::ffi::c_void;
use std::mem::size_of;

use super::super::{MessageFn, MessagingApi};

extern "C" fn register_listener(
    _: *const u8,
    _: usize,
    _: *const u8,
    _: usize,
    _: MessageFn,
    _: extern "C" fn(*mut c_void),
    _: *mut c_void,
) -> bool {
    false
}
extern "C" fn unregister_listener(_: *const u8, _: usize, _: *const u8, _: usize) -> bool {
    false
}
extern "C" fn dispatch(
    _: *const u8,
    _: usize,
    _: u32,
    _: *const u8,
    _: usize,
    _: *const u8,
    _: usize,
) -> u32 {
    0
}

pub(in crate::services) static MESSAGING: MessagingApi = MessagingApi {
    size: size_of::<MessagingApi>() as u32,
    register_listener,
    dispatch,
    unregister_listener,
};
