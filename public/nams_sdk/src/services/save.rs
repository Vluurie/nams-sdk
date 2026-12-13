use nierbindings::abi::Abi;

/// A plugin's own data in a save slot.
///
/// NAMS keeps a file next to every save slot; each plugin stores its records there as named
/// sections, so they travel with the slot and survive the game's own save format. Write in
/// [`InitOptions::set_on_save_write`](crate::InitOptions::set_on_save_write), read in
/// [`InitOptions::set_on_save_loaded`](crate::InitOptions::set_on_save_loaded); both hand you the
/// slot. Prefix section names with your plugin name. A section is read back only in the version
/// it was written with, so bump the version when the layout changes.
///
/// ```no_run
/// # use std::sync::atomic::{AtomicU32, Ordering};
/// use nams_sdk::services::host_services;
///
/// const SECTION: &str = "dream.clarity";
/// # static CLARITY: AtomicU32 = AtomicU32::new(0);
/// # fn clarity() -> u32 { CLARITY.load(Ordering::Relaxed) }
/// # fn set_clarity(value: u32) { CLARITY.store(value, Ordering::Relaxed); }
///
/// fn on_save_write(slot: i32) {
///     host_services().save.write(slot, SECTION, 1, &clarity().to_le_bytes());
/// }
///
/// fn on_save_loaded(slot: i32) {
///     if let Some(bytes) = host_services().save.read(slot, SECTION, 1)
///         && let Ok(raw) = <[u8; 4]>::try_from(bytes.as_slice())
///     {
///         set_clarity(u32::from_le_bytes(raw));
///     }
/// }
/// ```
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
}

impl SaveApi {
    /// Stores `bytes` as the section `name` of `slot`, replacing an older one of that name.
    pub fn write(&self, slot: i32, name: &str, version: u16, bytes: &[u8]) -> bool {
        (self.write)(slot, name.as_ptr(), name.len(), version, bytes.as_ptr(), bytes.len())
    }

    /// The section `name` of `slot` as written with `version`, None when the slot has none.
    pub fn read(&self, slot: i32, name: &str, version: u16) -> Option<Vec<u8>> {
        let mut len =
            (self.read)(slot, name.as_ptr(), name.len(), version, std::ptr::null_mut(), 0);
        loop {
            if len == usize::MAX {
                return None;
            }
            if len == 0 {
                return Some(Vec::new());
            }
            let mut bytes = vec![0u8; len];
            let actual = (self.read)(
                slot,
                name.as_ptr(),
                name.len(),
                version,
                bytes.as_mut_ptr(),
                bytes.len(),
            );
            if actual == usize::MAX {
                return None;
            }
            if actual <= bytes.len() {
                bytes.truncate(actual);
                return Some(bytes);
            }
            len = actual;
        }
    }

    /// Deletes the section `name` from `slot`. Returns `true` when a section was removed.
    pub fn delete(&self, slot: i32, name: &str) -> bool {
        (self.delete)(slot, name.as_ptr(), name.len())
    }
}
