use std::ffi::{CString, c_char, c_void};
use std::mem::size_of;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::ptr::null;
use std::slice::from_raw_parts;
use std::str::from_utf8;

use nams_sdk::abi::{graphics_backend, host_api, is_mod_loaded, is_plugin_loaded};
use nams_sdk::services::{ServiceId, host_services};
use nams_sdk::tracing::{debug, error, info, trace, warn};

use crate::constants::{
    NAMS_C_SDK_BRIDGE_VERSION, NAMS_C_LOG_DEBUG, NAMS_C_LOG_ERROR, NAMS_C_LOG_INFO, NAMS_C_LOG_WARN,
};
use crate::sdk_api::{NamsSdkApi, SDK_API};

#[repr(C)]
pub struct NamsBridge {
    pub size: u32,
    pub bridge_version: u32,
    pub plugin_name: *const c_char,
    pub nams_version: *const c_char,
    pub mod_id: *const c_char,
    pub mod_version: *const c_char,
    pub author: *const c_char,
    pub issues_url: *const c_char,
    pub support_url: *const c_char,
    pub mod_dir: *const c_char,
    pub config_dir: *const c_char,
    pub log: extern "C" fn(level: u32, msg: *const u8, msg_len: usize),
    pub is_plugin_loaded: extern "C" fn(name: *const u8, name_len: usize) -> bool,
    pub is_mod_loaded: extern "C" fn(mod_id: *const u8, mod_id_len: usize) -> bool,
    pub has_plugin_arg: extern "C" fn(name: *const u8, name_len: usize) -> bool,
    pub get_plugin_arg:
        extern "C" fn(name: *const u8, name_len: usize, buf: *mut u8, cap: usize) -> usize,
    pub graphics_backend: extern "C" fn() -> u32,
    pub get_service: extern "C" fn(service_id: u32, version: u32) -> *const c_void,
    pub sdk: *const NamsSdkApi,
}

#[repr(C)]
pub struct NamsFileEvent {
    pub size: u32,
    pub handle: u32,
    pub file_type: u32,
    pub _pad: u32,
    pub path: *const u8,
    pub path_len: usize,
    pub data: *const u8,
    pub data_len: usize,
}

pub(crate) struct BridgeStrings {
    pub plugin_name: CString,
    pub nams_version: CString,
    pub mod_id: CString,
    pub mod_version: Option<CString>,
    pub author: Option<CString>,
    pub issues_url: Option<CString>,
    pub support_url: Option<CString>,
    pub mod_dir: CString,
    pub config_dir: Option<CString>,
}

fn opt_cstr_ptr(opt: &Option<CString>) -> *const c_char {
    opt.as_ref().map_or(null(), |c| c.as_ptr())
}

pub(crate) fn build_bridge(strings: &BridgeStrings) -> Box<NamsBridge> {
    Box::new(NamsBridge {
        size: size_of::<NamsBridge>() as u32,
        bridge_version: NAMS_C_SDK_BRIDGE_VERSION,
        plugin_name: strings.plugin_name.as_ptr(),
        nams_version: strings.nams_version.as_ptr(),
        mod_id: strings.mod_id.as_ptr(),
        mod_version: opt_cstr_ptr(&strings.mod_version),
        author: opt_cstr_ptr(&strings.author),
        issues_url: opt_cstr_ptr(&strings.issues_url),
        support_url: opt_cstr_ptr(&strings.support_url),
        mod_dir: strings.mod_dir.as_ptr(),
        config_dir: opt_cstr_ptr(&strings.config_dir),
        log: bridge_log,
        is_plugin_loaded: bridge_is_plugin_loaded,
        is_mod_loaded: bridge_is_mod_loaded,
        has_plugin_arg: bridge_has_plugin_arg,
        get_plugin_arg: bridge_get_plugin_arg,
        graphics_backend: bridge_graphics_backend,
        get_service: bridge_get_service,
        sdk: &SDK_API,
    })
}

fn read_utf8_bytes<'a>(ptr: *const u8, len: usize) -> Option<&'a str> {
    if ptr.is_null()
        || len == 0
        || len > isize::MAX as usize
        || (ptr as usize).checked_add(len).is_none()
    {
        return None;
    }
    // SAFETY: caller guarantees `ptr` is readable for `len` bytes during the synchronous call.
    from_utf8(unsafe { from_raw_parts(ptr, len) }).ok()
}

extern "C" fn bridge_log(level: u32, msg: *const u8, msg_len: usize) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        let Some(text) = read_utf8_bytes(msg, msg_len) else {
            return;
        };
        match level {
            NAMS_C_LOG_ERROR => error!("{text}"),
            NAMS_C_LOG_WARN => warn!("{text}"),
            NAMS_C_LOG_INFO => info!("{text}"),
            NAMS_C_LOG_DEBUG => debug!("{text}"),
            _ => trace!("{text}"),
        }
    }));
}

extern "C" fn bridge_is_plugin_loaded(name: *const u8, name_len: usize) -> bool {
    catch_unwind(AssertUnwindSafe(|| {
        read_utf8_bytes(name, name_len).is_some_and(is_plugin_loaded)
    }))
    .unwrap_or(false)
}

extern "C" fn bridge_is_mod_loaded(mod_id: *const u8, mod_id_len: usize) -> bool {
    catch_unwind(AssertUnwindSafe(|| {
        read_utf8_bytes(mod_id, mod_id_len).is_some_and(is_mod_loaded)
    }))
    .unwrap_or(false)
}

extern "C" fn bridge_has_plugin_arg(name: *const u8, name_len: usize) -> bool {
    catch_unwind(AssertUnwindSafe(|| {
        let Some(arg) = read_utf8_bytes(name, name_len) else {
            return false;
        };
        (host_services().has_plugin_arg_fn)(arg.as_ptr(), arg.len())
    }))
    .unwrap_or(false)
}

extern "C" fn bridge_get_plugin_arg(
    name: *const u8,
    name_len: usize,
    buf: *mut u8,
    cap: usize,
) -> usize {
    catch_unwind(AssertUnwindSafe(|| {
        let Some(arg) = read_utf8_bytes(name, name_len) else {
            return usize::MAX;
        };
        (host_services().get_plugin_arg_fn)(arg.as_ptr(), arg.len(), buf, cap)
    }))
    .unwrap_or(usize::MAX)
}

extern "C" fn bridge_graphics_backend() -> u32 {
    catch_unwind(AssertUnwindSafe(|| graphics_backend() as u32)).unwrap_or(0)
}

extern "C" fn bridge_get_service(service_id: u32, version: u32) -> *const c_void {
    catch_unwind(AssertUnwindSafe(|| {
        (host_api().get_service)(ServiceId(service_id), version)
    }))
    .unwrap_or(null())
}
