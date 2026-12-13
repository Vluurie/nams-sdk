use std::ffi::c_void;

use crate::bindings::hap::{Action, Hap};
use crate::bindings::lib::Archive;

pub type NewByParse = unsafe extern "C" fn(*mut Hap, *mut Archive) -> *mut Action;

#[repr(C)]
pub struct CreateMixin {
    pub vt: *const c_void,
    pub m_next: *mut CreateMixin,
    pub m_union: usize,
    pub new_by_parse: Option<NewByParse>,
    pub new_by_name: Option<unsafe extern "C" fn()>,
}

const _: () = assert!(size_of::<CreateMixin>() == 0x28);
