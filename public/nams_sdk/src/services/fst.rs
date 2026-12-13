use nierbindings::abi::Abi;

/// Mounts folders of loose data files.
///
/// A mounted folder holds files at their paths inside `data`: a request for
/// `misctex/misctex_item_thumb_900001.dat` finds
/// `<folder>/misctex/misctex_item_thumb_900001.dat`. Mounting changes which file the next
/// load reads; data that is already loaded stays until it is loaded again. Every mounted
/// folder adds one lookup to each file open, so mount as few folders as possible.
///
/// Shipping the thumbnail of a new item with the plugin:
///
/// ```no_run
/// use std::fs;
/// use std::io;
/// use std::path::Path;
///
/// use nams_sdk::services::host_services;
///
/// const THUMB_DAT: &[u8] = &[]; // load via include_bytes!("../assets/misctex_item_thumb_900001.dat")
/// const THUMB_DTT: &[u8] = &[]; // load via include_bytes!("../assets/misctex_item_thumb_900001.dtt")
///
/// fn install_item_thumbnail(plugin_dir: &Path) -> io::Result<()> {
///     let data = plugin_dir.join("data");
///     let misctex = data.join("misctex");
///     fs::create_dir_all(&misctex)?;
///     fs::write(misctex.join("misctex_item_thumb_900001.dat"), THUMB_DAT)?;
///     fs::write(misctex.join("misctex_item_thumb_900001.dtt"), THUMB_DTT)?;
///
///     if host_services().custom_fst.register(&data.to_string_lossy()).is_none() {
///         return Err(io::Error::other("thumbnail folder could not be mounted"));
///     }
///     Ok(())
/// }
/// ```
///
/// A slot holds one folder at a time. Pointing it at another folder switches which files are
/// read, e.g. between outfits that contain the same model files:
///
/// ```no_run
/// use nams_sdk::services::host_services;
///
/// let fst = &host_services().custom_fst;
/// let outfit = fst.create_slot();
///
/// fst.set_slot_path(outfit, "C:/my_plugin/outfits/black/data");
/// fst.set_slot_path(outfit, "C:/my_plugin/outfits/white/data");
/// fst.clear_slot(outfit);
/// ```
#[repr(C)]
#[derive(Clone, Abi)]
pub struct CustomFstApi {
    #[doc(hidden)]
    pub size: u32,
    #[doc(hidden)]
    pub register: extern "C" fn(path: *const u8, path_len: usize) -> u64,
    #[doc(hidden)]
    pub unregister: extern "C" fn(handle: u64) -> bool,
    #[doc(hidden)]
    pub create_slot: extern "C" fn() -> u64,
    #[doc(hidden)]
    pub set_slot_path: extern "C" fn(slot: u64, path: *const u8, path_len: usize) -> u64,
    #[doc(hidden)]
    pub clear_slot: extern "C" fn(slot: u64) -> bool,
}

impl CustomFstApi {
    /// Mounts the folder `path`. Returns its handle, or `None` if it could not be mounted.
    pub fn register(&self, path: &str) -> Option<u64> {
        let handle = (self.register)(path.as_ptr(), path.len());
        (handle != 0).then_some(handle)
    }

    /// Unmounts a folder mounted with [`register`](Self::register).
    pub fn unregister(&self, handle: u64) -> bool {
        (self.unregister)(handle)
    }

    /// Creates an empty slot.
    pub fn create_slot(&self) -> u64 {
        (self.create_slot)()
    }

    /// Mounts the folder `path` in `slot`, replacing the folder it held before. Returns the
    /// handle of the mounted folder, or `None` if it could not be mounted.
    pub fn set_slot_path(&self, slot: u64, path: &str) -> Option<u64> {
        let handle = (self.set_slot_path)(slot, path.as_ptr(), path.len());
        (handle != 0).then_some(handle)
    }

    /// Unmounts the folder held by `slot`.
    pub fn clear_slot(&self, slot: u64) -> bool {
        (self.clear_slot)(slot)
    }
}
