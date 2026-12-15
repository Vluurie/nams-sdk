use std::ptr::null;

use nierbindings::abi::Abi;

use super::read_ffi_bytes;

/// Error returned when switching the active save profile fails.
#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Abi)]
pub enum SaveProfileError {
    /// Profile name must be 1..=32 ASCII letters, digits, `-`, or `_`.
    InvalidName = 1,
    /// Save I/O is currently in progress.
    Busy = 2,
    /// Save profiles can only be switched at startup or while idle on the title screen.
    NotOnTitleScreen = 3,
    /// Resolved profile save path exceeds the native 259-byte ANSI limit.
    PathTooLong = 4,
    /// Failed to create or access the profile directory on disk.
    IoError = 5,
    /// Host does not support save profiles.
    Unsupported = 6,
}

impl SaveProfileError {
    fn from_code(code: u32) -> Result<(), Self> {
        match code {
            0 => Ok(()),
            1 => Err(Self::InvalidName),
            2 => Err(Self::Busy),
            3 => Err(Self::NotOnTitleScreen),
            4 => Err(Self::PathTooLong),
            5 => Err(Self::IoError),
            _ => Err(Self::Unsupported),
        }
    }
}

/// A plugin's own data in a save slot and isolated save profile control.
///
/// NAMS keeps a sidecar file next to every save slot; each plugin stores its records there as named
/// sections. Write in [`InitOptions::set_on_save_write`](crate::InitOptions::set_on_save_write),
/// read in [`InitOptions::set_on_save_loaded`](crate::InitOptions::set_on_save_loaded); both hand
/// you the slot. Prefix section names with your plugin name. A section is read back only in the
/// version it was written with, so bump the version when the layout changes.
#[repr(C)]
#[derive(Clone, Abi)]
pub struct SaveApi {
    #[doc(hidden)]
    pub size: u32,
    #[doc(hidden)]
    pub write: extern "C" fn(
        slot: i32,
        name: *const u8,
        name_len: usize,
        version: u16,
        bytes: *const u8,
        len: usize,
    ) -> bool,
    #[doc(hidden)]
    pub read: extern "C" fn(
        slot: i32,
        name: *const u8,
        name_len: usize,
        version: u16,
        buf: *mut u8,
        cap: usize,
    ) -> usize,
    #[doc(hidden)]
    pub delete: extern "C" fn(slot: i32, name: *const u8, name_len: usize) -> bool,
    #[doc(hidden)]
    pub set_profile: extern "C" fn(name: *const u8, name_len: usize) -> u32,
    #[doc(hidden)]
    pub current_profile: extern "C" fn(buf: *mut u8, cap: usize) -> usize,
}

impl SaveApi {
    /// Stores `bytes` as the section `name` of `slot`, replacing an older one of that name.
    pub fn write(&self, slot: i32, name: &str, version: u16, bytes: &[u8]) -> bool {
        (self.write)(slot, name.as_ptr(), name.len(), version, bytes.as_ptr(), bytes.len())
    }

    /// The section `name` of `slot` as written with `version`, `None` when the slot has none.
    pub fn read(&self, slot: i32, name: &str, version: u16) -> Option<Vec<u8>> {
        read_ffi_bytes(|buf, cap| {
            (self.read)(slot, name.as_ptr(), name.len(), version, buf, cap)
        })
    }

    /// Deletes the section `name` from `slot`. Returns `true` when a section was removed.
    pub fn delete(&self, slot: i32, name: &str) -> bool {
        (self.delete)(slot, name.as_ptr(), name.len())
    }

    /// Switches to an isolated save profile (`Some(name)`) or back to the default save set (`None`).
    /// Callable at startup or while idle on the title screen; redirects save files and sidecars and
    /// refreshes title/load slot headers.
    pub fn set_profile(&self, name: Option<&str>) -> Result<(), SaveProfileError> {
        let code = match name {
            Some(name) => (self.set_profile)(name.as_ptr(), name.len()),
            None => (self.set_profile)(null(), 0),
        };
        SaveProfileError::from_code(code)
    }

    /// Name of the active isolated save profile, or `None` when using the default save set.
    pub fn current_profile(&self) -> Option<String> {
        let bytes = read_ffi_bytes(|buf, cap| (self.current_profile)(buf, cap))?;
        String::from_utf8(bytes).ok()
    }
}
