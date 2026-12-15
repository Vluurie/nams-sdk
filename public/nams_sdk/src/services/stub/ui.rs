use std::ffi::c_void;
use std::mem::size_of;

use super::super::{UiApi, UiClassDesc, UiWidgetVTable};

extern "C" fn register_class(_: *const UiClassDesc) -> u32 {
    0
}
extern "C" fn show(_: u32, _: *mut c_void, _: *const UiWidgetVTable) -> u32 {
    0
}
extern "C" fn update(
    _: u32,
    _: *mut c_void,
    _: extern "C" fn(*mut c_void, *mut c_void) -> u32,
    _: extern "C" fn(*mut c_void),
) -> bool {
    false
}
extern "C" fn is_open(_: u32) -> bool {
    false
}
extern "C" fn close(_: u32) {}

pub(in crate::services) static UI: UiApi = UiApi {
    size: size_of::<UiApi>() as u32,
    register_class,
    show,
    update,
    is_open,
    close,
};
