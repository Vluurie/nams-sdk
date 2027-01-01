use std::cell::UnsafeCell;
use std::ffi::{CStr, c_char, c_void};
use std::hint::spin_loop;
use std::mem::{MaybeUninit, offset_of, size_of};
use std::path::Path;
use std::ptr::{copy_nonoverlapping, null, read_unaligned};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU8, Ordering};

use nierbindings::abi::Abi;
use nierbindings::hooks::HookInstaller;
use windows::Win32::System::Memory::{
    MEM_COMMIT, MEMORY_BASIC_INFORMATION, PAGE_EXECUTE_READ, PAGE_EXECUTE_READWRITE,
    PAGE_EXECUTE_WRITECOPY, PAGE_GUARD, PAGE_READONLY, PAGE_READWRITE, PAGE_WRITECOPY,
    VirtualQuery,
};

use crate::events::GraphicsBackend;
use crate::services::{HostServices, ServiceId};

/// The table NAMS hands a plugin in `nams_plugin_entry`. Every pointer stays valid for the
/// whole process.
#[repr(C)]
#[derive(Abi)]
pub struct HostApi {
    pub size: u32,
    pub version: u32,
    /// [`super::SDK_VERSION`] of NAMS.
    pub sdk_version: u32,
    pub install_hook: HookInstaller,
    pub services: *const HostServices,
    /// The address of the binary symbol behind a binding ID, 0 for an ID NAMS does not know. The
    /// plugin's bindings carry IDs until `nams_plugin_entry` has asked this for every one.
    pub resolve_address: extern "C" fn(u64) -> usize,
    /// The image base of the target binary globals in this process.
    pub game_base: usize,
    /// The `mod.toml` of the mod this plugin belongs to, null for a plugin NAMS ships itself.
    pub mod_info: *const ModInfo,
    /// The service table `id` in layout `version`, null when NAMS does not offer that version.
    pub get_service: extern "C" fn(id: ServiceId, version: u32) -> *const c_void,
    /// NUL-terminated NAMS version string (e.g. `"5.0.0"`).
    pub nams_version: *const c_char,
    /// Whether a plugin with the given `plugin_config!` name is loaded.
    pub is_plugin_loaded: extern "C" fn(name: *const u8, name_len: usize) -> bool,
    /// Whether a mod with the given `mod.toml` id is loaded.
    pub is_mod_loaded: extern "C" fn(mod_id: *const u8, mod_id_len: usize) -> bool,
    /// Active graphics backend NAMS is using (`GraphicsBackend` discriminant as `u32`).
    pub graphics_backend: extern "C" fn() -> u32,
}

/// Minimum [`HostApi`] prefix required to start a plugin (up through `get_service`).
pub(super) const HOST_API_MIN_SIZE: usize = offset_of!(HostApi, nams_version);

unsafe impl Send for HostApi {}
unsafe impl Sync for HostApi {}

/// What a mod's `mod.toml` says about itself, as NAMS hands it to the mod's plugin. Every string
/// is NUL-terminated and stays valid for the whole process; an optional one is null when the
/// manifest does not set it.
#[repr(C)]
#[non_exhaustive]
#[derive(Abi)]
pub struct ModInfo {
    pub size: u32,
    mod_id: *const c_char,
    mod_version: *const c_char,
    author: *const c_char,
    issues_url: *const c_char,
    support_url: *const c_char,
    mod_dir: *const c_char,
    config_dir: *const c_char,
}

unsafe impl Send for ModInfo {}
unsafe impl Sync for ModInfo {}

impl ModInfo {
    /// Builds a `ModInfo` from raw C string pointers.
    ///
    /// # Safety
    /// Every non-null pointer must point to a valid NUL-terminated UTF-8/C string valid for `'static`.
    #[doc(hidden)]
    #[allow(clippy::too_many_arguments)]
    pub const unsafe fn from_raw(
        mod_id: *const c_char,
        mod_version: *const c_char,
        author: *const c_char,
        issues_url: *const c_char,
        support_url: *const c_char,
        mod_dir: *const c_char,
        config_dir: *const c_char,
    ) -> Self {
        Self {
            size: size_of::<Self>() as u32,
            mod_id,
            mod_version,
            author,
            issues_url,
            support_url,
            mod_dir,
            config_dir,
        }
    }

    fn text(ptr: *const c_char) -> Option<&'static str> {
        if ptr.is_null() {
            return None;
        }
        // SAFETY: non-null pointers in `ModInfo` are valid NUL-terminated `'static` C strings.
        unsafe { CStr::from_ptr(ptr) }.to_str().ok()
    }

    /// The mod's `id`.
    pub fn mod_id(&self) -> &'static str {
        Self::text(self.mod_id).unwrap_or("")
    }

    /// The mod's `version`.
    pub fn mod_version(&self) -> Option<&'static str> {
        Self::text(self.mod_version)
    }

    /// The mod's `author`.
    pub fn author(&self) -> Option<&'static str> {
        Self::text(self.author)
    }

    /// Where users report bugs of the mod (`issues_url`).
    pub fn issues_url(&self) -> Option<&'static str> {
        Self::text(self.issues_url)
    }

    /// Where users get help with the mod (`support_url`).
    pub fn support_url(&self) -> Option<&'static str> {
        Self::text(self.support_url)
    }

    /// The mod folder on disk, where `mod.toml`, `data/`, and the plugin DLL live.
    pub fn mod_dir(&self) -> Option<&'static Path> {
        if (self.size as usize) < offset_of!(ModInfo, mod_dir) + size_of::<*const c_char>() {
            return None;
        }
        Self::text(self.mod_dir).map(Path::new)
    }

    /// Persistent writable config folder for this mod (`nams/config/<mod_id>/`), preserved across
    /// mod updates.
    pub fn config_dir(&self) -> Option<&'static Path> {
        if (self.size as usize) < offset_of!(ModInfo, config_dir) + size_of::<*const c_char>() {
            return None;
        }
        Self::text(self.config_dir).map(Path::new)
    }
}

struct ModInfoSlot(UnsafeCell<MaybeUninit<ModInfo>>);

// SAFETY: written once before `MOD_INFO_STATE` transitions to `MOD_INFO_READY`.
unsafe impl Sync for ModInfoSlot {}

const MOD_INFO_UNINIT: u8 = 0;
const MOD_INFO_WRITING: u8 = 1;
const MOD_INFO_READY: u8 = 2;
const MOD_INFO_NONE: u8 = 3;

static HOST: OnceLock<HostApi> = OnceLock::new();
static MOD_INFO: ModInfoSlot = ModInfoSlot(UnsafeCell::new(MaybeUninit::zeroed()));
static MOD_INFO_STATE: AtomicU8 = AtomicU8::new(MOD_INFO_UNINIT);

unsafe extern "C" fn stub_install_hook(_: usize, _: usize, _: usize, _: usize, _: usize) -> usize {
    0
}

extern "C" fn stub_resolve_address(_: u64) -> usize {
    0
}

extern "C" fn stub_get_service(_: ServiceId, _: u32) -> *const c_void {
    null()
}

extern "C" fn stub_is_loaded(_: *const u8, _: usize) -> bool {
    false
}

extern "C" fn stub_graphics_backend() -> u32 {
    GraphicsBackend::Unknown as u32
}

fn stub_host_api() -> HostApi {
    HostApi {
        size: size_of::<HostApi>() as u32,
        version: 0,
        sdk_version: 0,
        install_hook: stub_install_hook,
        services: null(),
        resolve_address: stub_resolve_address,
        game_base: 0,
        mod_info: null(),
        get_service: stub_get_service,
        nams_version: null(),
        is_plugin_loaded: stub_is_loaded,
        is_mod_loaded: stub_is_loaded,
        graphics_backend: stub_graphics_backend,
    }
}

/// Copies the host's [`HostApi`] prefix onto a stub-populated local table so optional tail helpers
/// degrade safely on older hosts.
///
/// # Safety
/// `raw` must be aligned, readable for `copy_len` bytes, and `copy_len` must be a pointer-aligned
/// size `>= HOST_API_MIN_SIZE` and `<= size_of::<HostApi>()`.
pub(super) unsafe fn adopt_host_api(raw: *const HostApi, copy_len: usize) -> &'static HostApi {
    let host = HOST.get_or_init(|| {
        let mut copy = stub_host_api();
        // SAFETY: `raw` is readable for `copy_len <= size_of::<HostApi>()` bytes on a pointer boundary,
        // so copied fields are valid and any uncopied tail fields keep valid stub pointers.
        unsafe {
            copy_nonoverlapping(raw.cast::<u8>(), (&raw mut copy).cast::<u8>(), copy_len);
        }
        copy.size = size_of::<HostApi>() as u32;
        copy
    });
    init_mod_info(host.mod_info);
    host
}

fn init_mod_info(raw: *const ModInfo) {
    if MOD_INFO_STATE
        .compare_exchange(
            MOD_INFO_UNINIT,
            MOD_INFO_WRITING,
            Ordering::AcqRel,
            Ordering::Acquire,
        )
        .is_err()
    {
        return;
    }
    let min_size = offset_of!(ModInfo, mod_id) + size_of::<*const c_char>();
    if raw.is_null() || !readable(raw.cast(), size_of::<u32>()) {
        MOD_INFO_STATE.store(MOD_INFO_NONE, Ordering::Release);
        return;
    }
    // SAFETY: `readable` verified at least 4 bytes at `raw`.
    let reported = unsafe { read_unaligned(raw.cast::<u32>()) } as usize;
    let copy_len = reported.min(size_of::<ModInfo>());
    if reported < min_size || reported % size_of::<usize>() != 0 || !readable(raw.cast(), copy_len)
    {
        MOD_INFO_STATE.store(MOD_INFO_NONE, Ordering::Release);
        return;
    }
    let mut copy = MaybeUninit::<ModInfo>::zeroed();
    // SAFETY: `readable` verified `copy_len` bytes at `raw`; zeroed tail pointers are null.
    unsafe {
        copy_nonoverlapping(raw.cast::<u8>(), copy.as_mut_ptr().cast::<u8>(), copy_len);
        (*MOD_INFO.0.get()).write(copy.assume_init());
    }
    MOD_INFO_STATE.store(MOD_INFO_READY, Ordering::Release);
}

/// The manifest of the mod this plugin belongs to, `None` for a plugin NAMS ships itself or
/// before `nams_plugin_entry` ran.
pub fn mod_info() -> Option<&'static ModInfo> {
    loop {
        match MOD_INFO_STATE.load(Ordering::Acquire) {
            MOD_INFO_READY => {
                // SAFETY: `MOD_INFO` was fully initialized before publishing `MOD_INFO_READY`.
                return Some(unsafe { &*MOD_INFO.0.get().cast::<ModInfo>() });
            }
            MOD_INFO_WRITING => spin_loop(),
            _ => return None,
        }
    }
}

/// The NAMS version string, empty before `nams_plugin_entry` ran.
pub fn nams_version() -> &'static str {
    let Some(host) = HOST.get() else {
        return "";
    };
    if host.nams_version.is_null() {
        return "";
    }
    unsafe { CStr::from_ptr(host.nams_version) }
        .to_str()
        .unwrap_or("")
}

/// Whether another plugin with `name` (its `plugin_config!` name) is loaded.
pub fn is_plugin_loaded(name: &str) -> bool {
    let Some(host) = HOST.get() else {
        return false;
    };
    (host.is_plugin_loaded)(name.as_ptr(), name.len())
}

/// Whether a mod with `mod_id` (its `mod.toml` `id`) is loaded.
pub fn is_mod_loaded(mod_id: &str) -> bool {
    let Some(host) = HOST.get() else {
        return false;
    };
    (host.is_mod_loaded)(mod_id.as_ptr(), mod_id.len())
}

/// Active [`GraphicsBackend`] NAMS is presenting through.
pub fn graphics_backend() -> GraphicsBackend {
    let Some(host) = HOST.get() else {
        return GraphicsBackend::Unknown;
    };
    GraphicsBackend::from_raw((host.graphics_backend)())
}

#[doc(hidden)]
pub fn host_api() -> &'static HostApi {
    HOST.get().expect("nams_plugin_entry has not run")
}

pub(crate) fn has_game_base() -> bool {
    HOST.get().is_some_and(|h| h.game_base != 0)
}

#[doc(hidden)]
pub fn readable(address: *const c_void, len: usize) -> bool {
    if address.is_null() {
        return false;
    }
    if len == 0 {
        return true;
    }
    let Some(end) = (address as usize).checked_add(len) else {
        return false;
    };
    let readable_pages = PAGE_READONLY.0
        | PAGE_READWRITE.0
        | PAGE_WRITECOPY.0
        | PAGE_EXECUTE_READ.0
        | PAGE_EXECUTE_READWRITE.0
        | PAGE_EXECUTE_WRITECOPY.0;
    let mut cursor = address as usize;
    while cursor < end {
        let mut info = MEMORY_BASIC_INFORMATION::default();
        let written = unsafe {
            VirtualQuery(
                Some(cursor as *const c_void),
                &mut info,
                size_of::<MEMORY_BASIC_INFORMATION>(),
            )
        };
        if written == 0
            || info.State != MEM_COMMIT
            || info.Protect.0 & PAGE_GUARD.0 != 0
            || info.Protect.0 & readable_pages == 0
        {
            return false;
        }
        let region_end = (info.BaseAddress as usize).saturating_add(info.RegionSize);
        if region_end <= cursor {
            return false;
        }
        cursor = region_end;
    }
    true
}
