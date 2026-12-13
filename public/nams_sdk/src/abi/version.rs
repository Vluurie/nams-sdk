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
