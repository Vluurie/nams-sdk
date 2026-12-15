use std::ffi::{CStr, c_char};
use std::mem::size_of;

use nierbindings::abi::Abi;

/// NAMS and a plugin talk only when both carry the same value. Bumped only when the head of
/// [`super::HostApi`], [`super::PluginApi`] or [`crate::services::HostServices`] changes.
pub const SDK_CORE_VERSION: u32 = 1;

/// Why a plugin refused NAMS, in [`super::PluginApi::refusal`].
#[doc(hidden)]
pub mod refusal {
    pub const NONE: u32 = 0;
    pub const CORE: u32 = 1;
    pub const NAMS_OLDER: u32 = 2;
    pub const UNRESOLVED: u32 = 3;
    pub const SDK_VERSION_MISMATCH: u32 = 4;
    pub const HOST_API_TOO_SMALL: u32 = 5;
    pub const SERVICES_INCOMPATIBLE: u32 = 6;
    pub const REGISTRY_MISMATCH: u32 = 7;
    pub const REGISTRY_TABLE_MISMATCH: u32 = 8;
    pub const INVALID_POINTER: u32 = 9;
    pub const MISSING_REGISTRATION: u32 = 10;
}

/// Discriminates how [`RefusalDetail::expected`] and [`RefusalDetail::actual`] are interpreted.
#[doc(hidden)]
pub mod mismatch_kind {
    pub const NONE: u32 = 0;
    pub const SIZE: u32 = 1;
    pub const VERSION: u32 = 2;
    pub const POINTER: u32 = 3;
}

/// Optional structured diagnostic attached to a refused [`super::PluginApi`].
#[repr(C)]
#[derive(Clone, Copy, Abi)]
pub struct RefusalDetail {
    pub size: u32,
    pub mismatch_kind: u32,
    pub expected: u32,
    pub actual: u32,
    pub component: *const c_char,
}

unsafe impl Send for RefusalDetail {}
unsafe impl Sync for RefusalDetail {}

impl RefusalDetail {
    pub const fn new(component: &'static CStr, kind: u32, expected: u32, actual: u32) -> Self {
        Self {
            size: size_of::<Self>() as u32,
            mismatch_kind: kind,
            expected,
            actual,
            component: component.as_ptr(),
        }
    }
}

/// The `nams_sdk` version this plugin was built with, packed by [`packed_version`].
pub const SDK_VERSION: u32 = packed_version(env!("CARGO_PKG_VERSION"));

/// Packs `major.minor.patch` as `major << 16 | minor << 8 | patch`.
pub const fn packed_version(version: &str) -> u32 {
    let bytes = version.as_bytes();
    let mut parts = [0u32; 3];
    let mut part = 0;
    let mut i = 0;
    while i < bytes.len() && part < 3 {
        let b = bytes[i];
        if b == b'.' {
            part += 1;
        } else if b.is_ascii_digit() {
            parts[part] = parts[part] * 10 + (b - b'0') as u32;
        } else {
            break;
        }
        i += 1;
    }
    assert!(
        parts[0] <= 0xffff && parts[1] <= 0xff && parts[2] <= 0xff,
        "SDK version component out of range"
    );
    (parts[0] << 16) | (parts[1] << 8) | parts[2]
}

/// Formats a version packed by [`packed_version`] as `major.minor.patch`.
pub fn version_string(packed: u32) -> String {
    format!(
        "{}.{}.{}",
        packed >> 16,
        (packed >> 8) & 0xff,
        packed & 0xff
    )
}
