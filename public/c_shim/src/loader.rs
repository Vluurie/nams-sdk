use std::ffi::CString;
use std::fs::read_to_string;
use std::io::ErrorKind;
use std::mem::{size_of, transmute};
use std::os::windows::ffi::OsStrExt;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Component, Path, PathBuf};
use std::ptr::{from_mut, write_bytes};
use std::sync::Arc;

use nams_sdk::InitOptions;
use nams_sdk::abi::{mod_info, nams_version};
use nams_sdk::arc_swap::ArcSwapOption;
use nams_sdk::tracing::{error, info};
use windows::Win32::Foundation::{FreeLibrary, HMODULE};
use windows::Win32::System::LibraryLoader::{
    GetProcAddress, LOAD_WITH_ALTERED_SEARCH_PATH, LoadLibraryExW,
};
use windows::core::{PCSTR, PCWSTR};

use crate::bridge::{BridgeStrings, NamsBridge, build_bridge};
use crate::callbacks::{NamsModuleCallbacks, register_callbacks};
use crate::constants::NAMS_C_SDK_BRIDGE_VERSION;

const DEFAULT_MODULE_NAME: &str = "module.dll";
const INIT_SYMBOL: &[u8] = b"nams_module_init\0";

pub type NamsModuleInitFn =
    extern "C" fn(bridge: *const NamsBridge, callbacks: *mut NamsModuleCallbacks) -> bool;

struct LoadedModule {
    handle: HMODULE,
    callbacks: NamsModuleCallbacks,
    _bridge: Box<NamsBridge>,
    _strings: BridgeStrings,
}

// SAFETY: `HMODULE` and `NamsBridge` stay pinned for the process lifetime.
unsafe impl Send for LoadedModule {}
unsafe impl Sync for LoadedModule {}

impl Drop for LoadedModule {
    fn drop(&mut self) {
        if !self.handle.is_invalid() {
            unsafe {
                let _ = FreeLibrary(self.handle);
            }
        }
    }
}

static LOADED: ArcSwapOption<LoadedModule> = ArcSwapOption::const_empty();

pub(crate) fn with_callback<F, R>(
    f: impl FnOnce(&NamsModuleCallbacks) -> Option<F>,
    run: impl FnOnce(F) -> R,
) -> Option<R> {
    let guard = LOADED.load();
    let loaded = guard.as_ref()?;
    let cb = f(&loaded.callbacks)?;
    Some(run(cb))
}

fn validate_module_name(name: &str) -> Option<&str> {
    if name.is_empty() || name.trim() != name || !name.to_ascii_lowercase().ends_with(".dll") {
        return None;
    }
    let mut components = Path::new(name).components();
    match (components.next(), components.next()) {
        (Some(Component::Normal(_)), None) => Some(name),
        _ => None,
    }
}

fn strip_toml_comment(line: &str) -> &str {
    let mut quote: Option<char> = None;
    for (idx, ch) in line.char_indices() {
        match (quote, ch) {
            (None, '"') | (None, '\'') => quote = Some(ch),
            (Some(q), c) if q == c => quote = None,
            (None, '#') => return line[..idx].trim(),
            _ => {}
        }
    }
    line.trim()
}

fn unquote_toml_string(raw: &str) -> Option<&str> {
    let trimmed = raw.trim();
    if let Some(inner) = trimmed.strip_prefix('"').and_then(|s| s.strip_suffix('"')) {
        return Some(inner);
    }
    if let Some(inner) = trimmed.strip_prefix('\'').and_then(|s| s.strip_suffix('\'')) {
        return Some(inner);
    }
    None
}

fn read_configured_module_name(mod_dir: &Path) -> Option<String> {
    let toml_path = mod_dir.join("shim.toml");
    let text = match read_to_string(&toml_path) {
        Ok(text) => text,
        Err(err) if err.kind() == ErrorKind::NotFound => return Some(DEFAULT_MODULE_NAME.to_owned()),
        Err(err) => {
            error!("nams_c_shim: failed to read shim.toml: {err}");
            return None;
        }
    };
    let mut in_root = true;
    let body = text.strip_prefix('\u{feff}').unwrap_or(&text);
    for raw_line in body.lines() {
        let line = strip_toml_comment(raw_line);
        if line.is_empty() {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            in_root = false;
            continue;
        }
        if !in_root {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        if key.trim() == "module" {
            let unquoted = unquote_toml_string(value)?;
            return validate_module_name(unquoted).map(str::to_owned);
        }
    }
    Some(DEFAULT_MODULE_NAME.to_owned())
}

fn to_wide_null(path: &Path) -> Vec<u16> {
    let mut wide: Vec<u16> = path.as_os_str().encode_wide().collect();
    wide.push(0);
    wide
}

fn path_to_cstring(path: &Path) -> Option<CString> {
    CString::new(path.to_str()?).ok()
}

pub(crate) fn init_module(options: &mut InitOptions) {
    let Some(info) = mod_info() else {
        error!("nams_c_shim: missing mod metadata");
        return;
    };
    let Some(mod_dir) = info.mod_dir() else {
        error!("nams_c_shim: missing mod directory");
        return;
    };
    let Some(module_name) = read_configured_module_name(mod_dir) else {
        error!("nams_c_shim: invalid module configuration in shim.toml");
        return;
    };
    let module_path: PathBuf = mod_dir.join(&module_name);
    let wide_path = to_wide_null(&module_path);
    let handle = match unsafe {
        LoadLibraryExW(
            PCWSTR(wide_path.as_ptr()),
            None,
            LOAD_WITH_ALTERED_SEARCH_PATH,
        )
    } {
        Ok(h) if !h.is_invalid() => h,
        Ok(_) => {
            error!("nams_c_shim: LoadLibraryExW returned null for {module_name}");
            return;
        }
        Err(err) => {
            error!("nams_c_shim: failed to load {module_name}: {err}");
            return;
        }
    };

    let init_proc = unsafe { GetProcAddress(handle, PCSTR(INIT_SYMBOL.as_ptr())) };
    let Some(raw_init) = init_proc else {
        error!("nams_c_shim: {module_name} does not export nams_module_init");
        unsafe {
            let _ = FreeLibrary(handle);
        }
        return;
    };

    let mod_id_str = info.mod_id();
    let owner_name = if mod_id_str.is_empty() {
        options.name()
    } else {
        mod_id_str
    };
    let (Some(plugin_name), Some(nams_ver), Some(mod_id), Some(mod_dir_c)) = (
        CString::new(owner_name).ok(),
        CString::new(nams_version()).ok(),
        CString::new(mod_id_str).ok(),
        path_to_cstring(mod_dir),
    ) else {
        error!("nams_c_shim: invalid metadata string for {module_name}");
        unsafe {
            let _ = FreeLibrary(handle);
        }
        return;
    };

    let strings = BridgeStrings {
        plugin_name,
        nams_version: nams_ver,
        mod_id,
        mod_version: info.mod_version().and_then(|s| CString::new(s).ok()),
        author: info.author().and_then(|s| CString::new(s).ok()),
        issues_url: info.issues_url().and_then(|s| CString::new(s).ok()),
        support_url: info.support_url().and_then(|s| CString::new(s).ok()),
        mod_dir: mod_dir_c,
        config_dir: info.config_dir().and_then(path_to_cstring),
    };
    let bridge = build_bridge(&strings);
    let bridge_ptr: *const NamsBridge = bridge.as_ref();

    // SAFETY: `INIT_SYMBOL` matches `NamsModuleInitFn`.
    let init_fn: NamsModuleInitFn = unsafe { transmute::<_, NamsModuleInitFn>(raw_init) };

    let mut callbacks = NamsModuleCallbacks::empty();
    let ok = catch_unwind(AssertUnwindSafe(|| init_fn(bridge_ptr, &mut callbacks))).unwrap_or(false);

    let cb_size = callbacks.size as usize;
    let valid_callbacks = ok
        && callbacks.bridge_version == NAMS_C_SDK_BRIDGE_VERSION
        && cb_size >= size_of::<u32>() * 2
        && cb_size <= size_of::<NamsModuleCallbacks>()
        && cb_size % size_of::<usize>() == 0;

    if valid_callbacks && cb_size < size_of::<NamsModuleCallbacks>() {
        // SAFETY: zero any unpopulated tail bytes past `cb_size` before reading slots.
        unsafe {
            let base = from_mut(&mut callbacks).cast::<u8>();
            write_bytes(base.add(cb_size), 0, size_of::<NamsModuleCallbacks>() - cb_size);
        }
    }

    let final_callbacks = if valid_callbacks {
        callbacks
    } else {
        if !ok {
            error!("nams_c_shim: nams_module_init returned false for {module_name}");
        } else {
            error!(
                "nams_c_shim: incompatible callbacks table from {module_name} (v{}, size {})",
                callbacks.bridge_version, callbacks.size
            );
        }
        NamsModuleCallbacks::empty()
    };

    let loaded = Arc::new(LoadedModule {
        handle,
        callbacks: final_callbacks,
        _bridge: bridge,
        _strings: strings,
    });
    LOADED.store(Some(loaded));
    if valid_callbacks {
        register_callbacks(options, &final_callbacks);
        info!("nams_c_shim: loaded {module_name}");
    }
}
