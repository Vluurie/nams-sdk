use std::ffi::c_void;
use std::mem::size_of;

use crate::events::PresentFrame;

use super::super::TaskApi;

extern "C" fn add_task(
    _: extern "C" fn(*mut c_void),
    _: extern "C" fn(*mut c_void),
    _: *mut c_void,
) -> bool {
    false
}
extern "C" fn add_render_task(
    _: extern "C" fn(*mut c_void, *const PresentFrame),
    _: extern "C" fn(*mut c_void),
    _: *mut c_void,
) -> u32 {
    2
}

pub(in crate::services) static TASKS: TaskApi = TaskApi {
    size: size_of::<TaskApi>() as u32,
    add_task,
    add_render_task,
};
