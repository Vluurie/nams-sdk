use std::ffi::c_void;
use std::mem::size_of;

use super::super::{RenderApi, RenderPassCallback};

extern "C" fn register_render_pass(
    _: *const u8,
    _: usize,
    _: u8,
    _: u8,
    _: u32,
    _: RenderPassCallback,
    _: extern "C" fn(*mut c_void),
    _: *mut c_void,
) -> u32 {
    0
}
extern "C" fn unregister_render_pass(_: *const u8, _: usize, _: u32) -> bool {
    false
}

pub(in crate::services) static RENDER: RenderApi = RenderApi {
    size: size_of::<RenderApi>() as u32,
    register_render_pass,
    unregister_render_pass,
};
