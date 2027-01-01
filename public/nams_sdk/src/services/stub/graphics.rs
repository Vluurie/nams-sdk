use std::ffi::c_void;
use std::mem::size_of;

use super::super::{
    D3d12PassCallback, FrameCameraInfo, GraphicsApi, GraphicsCapabilities, GraphicsOverrideDesc,
};

extern "C" fn capabilities(_: *mut GraphicsCapabilities) -> bool {
    false
}

extern "C" fn register_d3d12_pass(
    _: *const u8,
    _: usize,
    _: u8,
    _: u8,
    _: u8,
    _: u32,
    _: D3d12PassCallback,
    _: extern "C" fn(*mut c_void),
    _: *mut c_void,
) -> u32 {
    0
}

extern "C" fn unregister_d3d12_pass(_: *const u8, _: usize, _: u32) -> bool {
    false
}

extern "C" fn acquire_override(_: *const u8, _: usize, _: *const GraphicsOverrideDesc) -> u32 {
    0
}

extern "C" fn update_override(
    _: *const u8,
    _: usize,
    _: u32,
    _: *const GraphicsOverrideDesc,
) -> bool {
    false
}

extern "C" fn release_override(_: *const u8, _: usize, _: u32) -> bool {
    false
}

extern "C" fn frame_camera(_: *mut FrameCameraInfo) -> bool {
    false
}

extern "C" fn set_jitter(_: *const u8, _: usize, _: f32, _: f32, _: u32) -> bool {
    false
}

pub(in crate::services) static GRAPHICS: GraphicsApi = GraphicsApi {
    size: size_of::<GraphicsApi>() as u32,
    capabilities,
    register_d3d12_pass,
    unregister_d3d12_pass,
    acquire_override,
    update_override,
    release_override,
    frame_camera,
    set_jitter,
    register_d3d12_draw_callback: None,
    unregister_d3d12_draw_callback: None,
};
