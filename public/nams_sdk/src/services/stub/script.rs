use std::ffi::c_void;
use std::mem::size_of;

use super::super::{ScriptApi, ScriptFn};

extern "C" fn register_module_function(
    _: *const u8,
    _: usize,
    _: *const u8,
    _: usize,
    _: *const u8,
    _: usize,
    _: u32,
    _: ScriptFn,
    _: extern "C" fn(*mut c_void),
    _: *mut c_void,
) -> bool {
    false
}

extern "C" fn unregister_module_function(
    _: *const u8,
    _: usize,
    _: *const u8,
    _: usize,
    _: *const u8,
    _: usize,
) -> bool {
    false
}

pub(in crate::services) static SCRIPT: ScriptApi = ScriptApi {
    size: size_of::<ScriptApi>() as u32,
    register_module_function,
    unregister_module_function,
};
