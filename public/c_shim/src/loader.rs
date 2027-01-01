use std::collections::HashSet;
use std::ffi::CString;
use std::fs::{create_dir_all, read_dir, read_to_string};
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
use nams_sdk::tracing::{error, info, warn};
use windows::Win32::Foundation::{
    CloseHandle, ERROR_ALREADY_EXISTS, FreeLibrary, GetLastError, HANDLE, HMODULE,
};
use windows::Win32::System::LibraryLoader::{
    GetProcAddress, LOAD_WITH_ALTERED_SEARCH_PATH, LoadLibraryExW,
};
use windows::Win32::System::Threading::{CreateEventW, GetCurrentProcessId};
use windows::core::{PCSTR, PCWSTR};

use crate::bridge::{BridgeStrings, NamsBridge, build_bridge, init_guarded_services};
use crate::callbacks::{NamsModuleCallbacks, register_callbacks};
use crate::constants::NAMS_C_SDK_BRIDGE_VERSION;

const DEFAULT_MODULE_NAME: &str = "module.dll";
const INIT_SYMBOL: &[u8] = b"nams_module_init\0";

pub type NamsModuleInitFn =
    extern "C" fn(bridge: *const NamsBridge, callbacks: *mut NamsModuleCallbacks) -> bool;

struct ProcessGuard(HANDLE);

// SAFETY: Event handle is owned for the process lifetime and only closed on drop.
unsafe impl Send for ProcessGuard {}
unsafe impl Sync for ProcessGuard {}

impl Drop for ProcessGuard {
    fn drop(&mut self) {
        if !self.0.is_invalid() {
            unsafe {
                let _ = CloseHandle(self.0);
            }
        }
    }
}

pub(crate) struct LoadedModule {
    handle: HMODULE,
    pub(crate) callbacks: NamsModuleCallbacks,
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

struct LoadedModules {
    _guard: Option<ProcessGuard>,
    modules: Vec<LoadedModule>,
}

static LOADED: ArcSwapOption<LoadedModules> = ArcSwapOption::const_empty();

pub(crate) fn for_each_callback<F>(
    select: impl Fn(&NamsModuleCallbacks) -> Option<F>,
    mut run: impl FnMut(F),
) {
    let guard = LOADED.load();
    let Some(loaded) = guard.as_ref() else {
        return;
    };
    for module in &loaded.modules {
        if let Some(cb) = select(&module.callbacks) {
            run(cb);
        }
    }
}

pub(crate) fn fold_callbacks<F, T>(
    init: T,
    select: impl Fn(&NamsModuleCallbacks) -> Option<F>,
    mut step: impl FnMut(T, F) -> T,
) -> T {
    let guard = LOADED.load();
    let Some(loaded) = guard.as_ref() else {
        return init;
    };
    let mut acc = init;
    for module in &loaded.modules {
        if let Some(cb) = select(&module.callbacks) {
            acc = step(acc, cb);
        }
    }
    acc
}

pub(crate) fn try_find_callback<F, T>(
    select: impl Fn(&NamsModuleCallbacks) -> Option<F>,
    mut run: impl FnMut(F) -> Option<T>,
) -> Option<T> {
    let guard = LOADED.load();
    let loaded = guard.as_ref()?;
    for module in &loaded.modules {
        if let Some(cb) = select(&module.callbacks)
            && let Some(found) = run(cb)
        {
            return Some(found);
        }
    }
    None
}

fn claim_process_guard() -> Option<ProcessGuard> {
    let pid = unsafe { GetCurrentProcessId() };
    let name = format!("Local\\nams_c_shim_loaded_{pid}\0");
    let wide: Vec<u16> = name.encode_utf16().collect();
    let handle = match unsafe { CreateEventW(None, true, false, PCWSTR(wide.as_ptr())) } {
        Ok(h) if !h.is_invalid() => h,
        _ => return None,
    };
    if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
        unsafe {
            let _ = CloseHandle(handle);
        }
        return None;
    }
    Some(ProcessGuard(handle))
}

fn validate_module_name(name: &str) -> Option<&str> {
    if name.is_empty()
        || name.trim() != name
        || name.contains(':')
        || !name.to_ascii_lowercase().ends_with(".dll")
    {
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
    let mut escaped = false;
    for (idx, ch) in line.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        match (quote, ch) {
            (Some('"'), '\\') => escaped = true,
            (None, '"') | (None, '\'') => quote = Some(ch),
            (Some(q), c) if q == c => quote = None,
            (None, '#') => return line[..idx].trim(),
            _ => {}
        }
    }
    line.trim()
}

fn parse_toml_string(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if let Some(inner) = trimmed.strip_prefix('\'').and_then(|s| s.strip_suffix('\'')) {
        return Some(inner.to_owned());
    }
    let inner = trimmed.strip_prefix('"').and_then(|s| s.strip_suffix('"'))?;
    let mut out = String::with_capacity(inner.len());
    let mut chars = inner.chars();
    while let Some(ch) = chars.next() {
        if ch == '\\' {
            match chars.next()? {
                '"' => out.push('"'),
                '\\' => out.push('\\'),
                'n' => out.push('\n'),
                'r' => out.push('\r'),
                't' => out.push('\t'),
                other => out.push(other),
            }
        } else {
            out.push(ch);
        }
    }
    Some(out)
}

fn parse_root_toml_strings(text: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut in_root = true;
    let body = text.strip_prefix('\u{feff}').unwrap_or(text);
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
        if let Some((key, value)) = line.split_once('=')
            && let Some(parsed) = parse_toml_string(value)
        {
            out.push((key.trim().to_owned(), parsed));
        }
    }
    out
}

fn find_unquoted_close_bracket(text: &str) -> Option<usize> {
    let mut quote: Option<char> = None;
    let mut escaped = false;
    for (idx, ch) in text.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        match (quote, ch) {
            (Some('"'), '\\') => escaped = true,
            (None, '"') | (None, '\'') => quote = Some(ch),
            (Some(q), c) if q == c => quote = None,
            (None, ']') => return Some(idx),
            _ => {}
        }
    }
    None
}

fn parse_toml_string_array(text: &str, target_key: &str) -> Vec<String> {
    let body = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut in_root = true;
    let mut collecting = false;
    let mut buf = String::new();
    for raw_line in body.lines() {
        let line = strip_toml_comment(raw_line);
        if line.is_empty() {
            continue;
        }
        if !collecting {
            if line.starts_with('[') && line.ends_with(']') {
                in_root = false;
                continue;
            }
            if !in_root {
                continue;
            }
            if let Some((key, value)) = line.split_once('=')
                && key.trim() == target_key
            {
                let rest = value.trim();
                if let Some(after) = rest.strip_prefix('[') {
                    collecting = true;
                    buf.push_str(after);
                    if find_unquoted_close_bracket(&buf).is_some() {
                        break;
                    }
                }
            }
        } else {
            buf.push(' ');
            buf.push_str(line);
            if find_unquoted_close_bracket(&buf).is_some() {
                break;
            }
        }
    }
    if !collecting {
        return Vec::new();
    }
    let slice = match find_unquoted_close_bracket(&buf) {
        Some(end) => &buf[..end],
        None => &buf,
    };
    let mut items = Vec::new();
    let mut chars = slice.chars();
    while let Some(ch) = chars.next() {
        if ch == '"' || ch == '\'' {
            let quote = ch;
            let mut item = String::new();
            while let Some(c) = chars.next() {
                if c == '\\' && quote == '"' {
                    match chars.next() {
                        Some('"') => item.push('"'),
                        Some('\\') => item.push('\\'),
                        Some('n') => item.push('\n'),
                        Some('r') => item.push('\r'),
                        Some('t') => item.push('\t'),
                        Some(other) => item.push(other),
                        None => break,
                    }
                } else if c == quote {
                    break;
                } else {
                    item.push(c);
                }
            }
            let normalized = normalize_mod_path(&item);
            if !normalized.is_empty() {
                items.push(normalized);
            }
        }
    }
    items
}

fn normalize_mod_path(path: &str) -> String {
    path.trim()
        .replace('\\', "/")
        .trim_matches('/')
        .to_owned()
}

fn simplify_path(path: PathBuf) -> PathBuf {
    let raw = path.to_string_lossy();
    if let Some(stripped) = raw.strip_prefix("\\\\?\\")
        && !stripped.starts_with("UNC\\")
    {
        return PathBuf::from(stripped);
    }
    path
}

fn canonical_or_self(path: &Path) -> PathBuf {
    simplify_path(path.canonicalize().unwrap_or_else(|_| path.to_path_buf()))
}

fn relative_to_nams(nams_dir: &Path, path: &Path) -> Option<String> {
    let canon_root = canonical_or_self(nams_dir);
    let canon_path = canonical_or_self(path);
    let rel = canon_path
        .strip_prefix(&canon_root)
        .or_else(|_| canon_path.strip_prefix(nams_dir))
        .or_else(|_| path.strip_prefix(&canon_root))
        .or_else(|_| path.strip_prefix(nams_dir))
        .ok()?;
    Some(normalize_mod_path(&rel.to_string_lossy()))
}

fn is_disabled_dir(nams_dir: &Path, disabled: &[String], dir: &Path) -> bool {
    let Some(rel_str) = relative_to_nams(nams_dir, dir) else {
        return false;
    };
    disabled.iter().any(|entry| {
        rel_str == *entry || rel_str.starts_with(&format!("{entry}/"))
    })
}

fn priority_for_dir(nams_dir: &Path, load_order: &[String], dir: &Path) -> i32 {
    let Some(rel_str) = relative_to_nams(nams_dir, dir) else {
        return 0;
    };
    let Some(index) = load_order.iter().position(|entry| {
        rel_str == *entry || rel_str.starts_with(&format!("{entry}/"))
    }) else {
        return 0;
    };
    index as i32 - (load_order.len() as i32 - 1)
}

fn fnv1a64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for &b in bytes {
        h ^= b as u64;
        h = h.wrapping_mul(0x00000100000001B3);
    }
    h
}

fn sanitise_mod_id(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        match ch {
            'a'..='z' | '0'..='9' | '_' => out.push(ch),
            'A'..='Z' => out.push(ch.to_ascii_lowercase()),
            _ => out.push('_'),
        }
    }
    if out.chars().all(|c| c == '_') {
        return format!("mod_{:016x}", fnv1a64(raw.as_bytes()));
    }
    out
}

fn version_at_least(current: &str, wanted: &str) -> bool {
    fn parse(text: &str) -> Option<[u32; 3]> {
        let mut parts = text.trim().trim_start_matches('v').split('.');
        let mut out = [0u32; 3];
        for slot in &mut out {
            *slot = parts.next()?.trim().parse().ok()?;
        }
        Some(out)
    }
    match (parse(current), parse(wanted)) {
        (Some(have), Some(need)) => have >= need,
        _ => true,
    }
}

fn read_configured_module_name(mod_dir: &Path, require_shim_toml: bool) -> Option<String> {
    let toml_path = mod_dir.join("shim.toml");
    let text = match read_to_string(&toml_path) {
        Ok(text) => text,
        Err(err) if err.kind() == ErrorKind::NotFound => {
            if require_shim_toml {
                return None;
            }
            return mod_dir
                .join(DEFAULT_MODULE_NAME)
                .is_file()
                .then(|| DEFAULT_MODULE_NAME.to_owned());
        }
        Err(err) => {
            error!("nams_c_shim: failed to read {}: {err}", toml_path.display());
            return None;
        }
    };
    for (key, value) in parse_root_toml_strings(&text) {
        if key == "module" {
            let Some(valid) = validate_module_name(&value) else {
                error!(
                    "nams_c_shim: invalid module name '{value}' in {}",
                    toml_path.display()
                );
                return None;
            };
            return Some(valid.to_owned());
        }
    }
    if mod_dir.join(DEFAULT_MODULE_NAME).is_file() {
        warn!(
            "nams_c_shim: {} has no 'module' key, falling back to {DEFAULT_MODULE_NAME}",
            toml_path.display()
        );
        return Some(DEFAULT_MODULE_NAME.to_owned());
    }
    warn!(
        "nams_c_shim: {} has no 'module' key and no {DEFAULT_MODULE_NAME} found",
        toml_path.display()
    );
    None
}

struct ModMeta {
    id: String,
    version: Option<String>,
    author: Option<String>,
    issues_url: Option<String>,
    support_url: Option<String>,
    nams_min_version: Option<String>,
}

fn read_mod_meta(mod_dir: &Path) -> ModMeta {
    let fallback_id = mod_dir
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let mut raw_id = fallback_id;
    let mut meta = ModMeta {
        id: String::new(),
        version: None,
        author: None,
        issues_url: None,
        support_url: None,
        nams_min_version: None,
    };
    if let Ok(text) = read_to_string(mod_dir.join("mod.toml")) {
        for (key, value) in parse_root_toml_strings(&text) {
            match key.as_str() {
                "id" if !value.is_empty() => raw_id = value,
                "version" if !value.is_empty() => meta.version = Some(value),
                "author" if !value.is_empty() => meta.author = Some(value),
                "issues_url" if !value.is_empty() => meta.issues_url = Some(value),
                "support_url" if !value.is_empty() => meta.support_url = Some(value),
                "nams_min_version" if !value.is_empty() => meta.nams_min_version = Some(value),
                _ => {}
            }
        }
    }
    meta.id = if raw_id.is_empty() {
        String::new()
    } else {
        sanitise_mod_id(&raw_id)
    };
    meta
}

fn to_wide_null(path: &Path) -> Vec<u16> {
    let mut wide: Vec<u16> = path.as_os_str().encode_wide().collect();
    wide.push(0);
    wide
}

fn path_to_cstring(path: &Path) -> Option<CString> {
    CString::new(path.to_str()?).ok()
}

fn resolve_config_dir(nams_dir: Option<&Path>, mod_id: &str) -> Option<PathBuf> {
    let nams_dir = nams_dir?;
    if mod_id.is_empty() || mod_id.contains(['/', '\\']) || mod_id.contains("..") {
        return None;
    }
    let dir = nams_dir.join("config").join(mod_id);
    let _ = create_dir_all(&dir);
    Some(canonical_or_self(&dir))
}

struct LoadSeen {
    paths: HashSet<PathBuf>,
    handles: HashSet<usize>,
    basenames: HashSet<String>,
    mod_ids: HashSet<String>,
}

fn load_single_module(
    mod_dir: &Path,
    module_name: &str,
    nams_dir: Option<&Path>,
    current_nams: &str,
    default_owner: &str,
    seen: &mut LoadSeen,
) -> Option<LoadedModule> {
    let meta = read_mod_meta(mod_dir);
    if let Some(min_ver) = meta.nams_min_version.as_deref()
        && !version_at_least(current_nams, min_ver)
    {
        warn!(
            "nams_c_shim: mod '{}' needs NAMS {min_ver} or newer (installed {current_nams}), skipping {module_name}",
            meta.id
        );
        return None;
    }

    let module_path: PathBuf = mod_dir.join(module_name);
    if !module_path.is_file() {
        error!(
            "nams_c_shim: module '{module_name}' not found in {}",
            mod_dir.display()
        );
        return None;
    }
    let canonical = canonical_or_self(&module_path);
    if !seen.paths.insert(canonical) {
        return None;
    }
    let lower_name = module_name.to_ascii_lowercase();
    if !seen.basenames.insert(lower_name) {
        warn!(
            "nams_c_shim: duplicate DLL filename '{module_name}' in mod '{}'; use a unique <mod_id>.dll name to avoid loader collisions",
            meta.id
        );
    }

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
            return None;
        }
        Err(err) => {
            error!("nams_c_shim: failed to load {module_name}: {err}");
            return None;
        }
    };
    if !seen.handles.insert(handle.0 as usize) {
        warn!(
            "nams_c_shim: {module_name} in mod '{}' resolved to an already loaded module handle; rename the DLL uniquely",
            meta.id
        );
        unsafe {
            let _ = FreeLibrary(handle);
        }
        return None;
    }

    let init_proc = unsafe { GetProcAddress(handle, PCSTR(INIT_SYMBOL.as_ptr())) };
    let Some(raw_init) = init_proc else {
        error!("nams_c_shim: {module_name} does not export nams_module_init");
        unsafe {
            let _ = FreeLibrary(handle);
        }
        return None;
    };

    let owner_name = if meta.id.is_empty() {
        default_owner
    } else {
        meta.id.as_str()
    };
    if !meta.id.is_empty() && !seen.mod_ids.insert(meta.id.clone()) {
        warn!(
            "nams_c_shim: duplicate mod id '{}' for {module_name}; modules will share plugin_name and config_dir",
            meta.id
        );
    }
    let clean_mod_dir = canonical_or_self(mod_dir);
    let config_dir = resolve_config_dir(nams_dir, &meta.id);
    let (Some(plugin_name), Some(nams_ver), Some(mod_id), Some(mod_dir_c)) = (
        CString::new(owner_name).ok(),
        CString::new(current_nams).ok(),
        CString::new(meta.id.as_str()).ok(),
        path_to_cstring(&clean_mod_dir),
    ) else {
        error!("nams_c_shim: invalid metadata string for {module_name}");
        unsafe {
            let _ = FreeLibrary(handle);
        }
        return None;
    };

    let strings = BridgeStrings {
        plugin_name,
        nams_version: nams_ver,
        mod_id,
        mod_version: meta.version.as_deref().and_then(|s| CString::new(s).ok()),
        author: meta.author.as_deref().and_then(|s| CString::new(s).ok()),
        issues_url: meta.issues_url.as_deref().and_then(|s| CString::new(s).ok()),
        support_url: meta
            .support_url
            .as_deref()
            .and_then(|s| CString::new(s).ok()),
        mod_dir: mod_dir_c,
        config_dir: config_dir.as_deref().and_then(path_to_cstring),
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

    if !valid_callbacks {
        if !ok {
            error!("nams_c_shim: nams_module_init returned false for {module_name}");
        } else {
            error!(
                "nams_c_shim: incompatible callbacks table from {module_name} (v{}, size {})",
                callbacks.bridge_version, callbacks.size
            );
        }
        unsafe {
            let _ = FreeLibrary(handle);
        }
        return None;
    }

    info!("nams_c_shim: loaded {module_name} (mod '{owner_name}')");
    Some(LoadedModule {
        handle,
        callbacks,
        _bridge: bridge,
        _strings: strings,
    })
}

fn discover_and_load_modules(
    this_mod_dir: &Path,
    default_owner: &str,
    current_nams: &str,
) -> Vec<LoadedModule> {
    let mods_dir = this_mod_dir.parent();
    let nams_dir = mods_dir.and_then(Path::parent);
    let disabled = nams_dir
        .and_then(|dir| read_to_string(dir.join("disabled_mods.toml")).ok())
        .map(|text| parse_toml_string_array(&text, "disabled"))
        .unwrap_or_default();
    let load_order = nams_dir
        .and_then(|dir| read_to_string(dir.join("mod_load_order.toml")).ok())
        .map(|text| parse_toml_string_array(&text, "load_order"))
        .unwrap_or_default();

    let mut candidate_dirs: Vec<PathBuf> = match mods_dir.and_then(|dir| read_dir(dir).ok()) {
        Some(entries) => entries
            .flatten()
            .map(|e| e.path())
            .filter(|p| {
                p.is_dir() && nams_dir.is_none_or(|root| !is_disabled_dir(root, &disabled, p))
            })
            .collect(),
        None => vec![this_mod_dir.to_path_buf()],
    };
    if let Some(root) = nams_dir {
        candidate_dirs.sort_by(|a, b| {
            let pa = priority_for_dir(root, &load_order, a);
            let pb = priority_for_dir(root, &load_order, b);
            pa.cmp(&pb).then_with(|| a.cmp(b))
        });
    } else {
        candidate_dirs.sort();
    }

    let this_canon = canonical_or_self(this_mod_dir);
    let mut seen = LoadSeen {
        paths: HashSet::new(),
        handles: HashSet::new(),
        basenames: HashSet::new(),
        mod_ids: HashSet::new(),
    };
    let mut modules = Vec::new();
    for dir in &candidate_dirs {
        let is_self = canonical_or_self(dir) == this_canon;
        let Some(module_name) = read_configured_module_name(dir, !is_self) else {
            continue;
        };
        if let Some(loaded) = load_single_module(
            dir,
            &module_name,
            nams_dir,
            current_nams,
            default_owner,
            &mut seen,
        ) {
            modules.push(loaded);
        }
    }
    modules
}

pub(crate) fn init_module(options: &mut InitOptions) {
    let Some(process_guard) = claim_process_guard() else {
        return;
    };
    init_guarded_services();
    let Some(info) = mod_info() else {
        error!("nams_c_shim: missing mod metadata");
        return;
    };
    let Some(this_mod_dir) = info.mod_dir() else {
        error!("nams_c_shim: missing mod directory");
        return;
    };

    let modules = discover_and_load_modules(this_mod_dir, options.name(), nams_version());
    let has_modules = !modules.is_empty();
    let state = Arc::new(LoadedModules {
        _guard: Some(process_guard),
        modules,
    });
    LOADED.store(Some(Arc::clone(&state)));
    if has_modules {
        register_callbacks(options, &state.modules);
    }
}

#[cfg(test)]
mod tests {
    use std::env::temp_dir;
    use std::fs::{copy, create_dir_all, remove_dir_all, write};
    use std::path::Path;
    use std::process::{Command, id as process_id};
    use std::sync::Arc;

    use super::{
        LOADED, LoadedModules, claim_process_guard, discover_and_load_modules, fold_callbacks,
        for_each_callback, is_disabled_dir, parse_root_toml_strings, parse_toml_string_array,
        priority_for_dir, sanitise_mod_id, strip_toml_comment, try_find_callback, version_at_least,
    };

    #[test]
    fn toml_parsers_handle_quotes_brackets_comments_and_escapes() {
        assert_eq!(strip_toml_comment("id = \"a#b\" # trailing"), "id = \"a#b\"");
        assert_eq!(
            strip_toml_comment("id = \"a\\\"#b\" # trailing"),
            "id = \"a\\\"#b\""
        );
        let arr = parse_toml_string_array(
            "disabled = [\n  \"mods/[wip]foo\", # comment\n  'mods\\Bar/',\n]\n[other]\ndisabled = [\"nope\"]\n",
            "disabled",
        );
        assert_eq!(arr, vec!["mods/[wip]foo", "mods/Bar"]);

        let root = parse_root_toml_strings(
            "id = \"My-Mod\"\ndisplay_name = \"A \\\"Quoted\\\" Mod\"\n[section]\nid = \"ignored\"\n",
        );
        assert_eq!(
            root,
            vec![
                ("id".to_owned(), "My-Mod".to_owned()),
                ("display_name".to_owned(), "A \"Quoted\" Mod".to_owned()),
            ]
        );
    }

    #[test]
    fn id_sanitise_and_version_check_match_nams() {
        assert_eq!(sanitise_mod_id("My-Mod 1"), "my_mod_1");
        assert!(sanitise_mod_id("___").starts_with("mod_"));
        assert!(version_at_least("5.1.0", "5.1.0"));
        assert!(version_at_least("5.1.0", "5.0.9"));
        assert!(!version_at_least("5.1.0", "5.2.0"));
        assert!(version_at_least("5.1.0", "malformed"));
    }

    #[test]
    fn disabled_and_load_order_match_nams_path_normalization() {
        let root = Path::new("C:/fake/nams");
        let disabled = vec!["mods/mod_gamma".to_owned()];
        assert!(is_disabled_dir(root, &disabled, Path::new("C:/fake/nams/mods/mod_gamma")));
        assert!(!is_disabled_dir(root, &disabled, Path::new("C:/fake/nams/mods/mod_alpha")));

        let order = vec!["mods/mod_beta".to_owned(), "mods/mod_alpha".to_owned()];
        let pb = priority_for_dir(root, &order, Path::new("C:/fake/nams/mods/mod_beta"));
        let pa = priority_for_dir(root, &order, Path::new("C:/fake/nams/mods/mod_alpha"));
        assert!(pb < pa);
    }

    #[test]
    fn process_guard_blocks_second_claim_until_dropped() {
        let first = claim_process_guard();
        assert!(first.is_some());
        assert!(claim_process_guard().is_none());
        drop(first);
        assert!(claim_process_guard().is_some());
    }

    #[test]
    fn end_to_end_multi_mod_c_dlls_load_and_dispatch() {
        if Command::new("clang").arg("--version").output().is_err() {
            return;
        }
        let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
        let include_dir = manifest_dir.join("include");
        let example_c = manifest_dir.join("example").join("example_module.c");
        let sandbox = temp_dir().join(format!(
            "nams_c_shim_test_{}",
            process_id()
        ));
        let _ = remove_dir_all(&sandbox);
        let nams_dir = sandbox.join("nams");
        let mods_dir = nams_dir.join("mods");
        let mod_a = mods_dir.join("mod_alpha");
        let mod_b = mods_dir.join("mod_beta");
        let mod_disabled = mods_dir.join("mod_gamma");
        let mod_future = mods_dir.join("mod_future");
        for d in [&mod_a, &mod_b, &mod_disabled, &mod_future] {
            create_dir_all(d).expect("create mod dir");
        }

        // Verify the shipped example compiles cleanly in both C11 and C++17 against nams_c_sdk.h.
        let example_c_dll = sandbox.join("example_c11.dll");
        let status_c = Command::new("clang")
            .args(["-std=c11", "-shared", "-O2", "-Wall", "-Wextra", "-Werror", "-I"])
            .arg(&include_dir)
            .arg(&example_c)
            .arg("-o")
            .arg(&example_c_dll)
            .status()
            .expect("run clang C11");
        assert!(status_c.success(), "example_module.c failed C11 build");

        let example_cpp = sandbox.join("example_cpp17.cpp");
        copy(&example_c, &example_cpp).expect("copy example to .cpp");
        let example_cpp_dll = sandbox.join("example_cpp17.dll");
        let status_cpp = Command::new("clang++")
            .args([
                "-std=c++17",
                "-shared",
                "-O2",
                "-Wall",
                "-Wextra",
                "-Werror",
                "-Wno-unused-parameter",
                "-I",
            ])
            .arg(&include_dir)
            .arg(&example_cpp)
            .arg("-o")
            .arg(&example_cpp_dll)
            .status()
            .expect("run clang++ C++17");
        assert!(status_cpp.success(), "example_module.c failed C++17 build");

        let build_probe_dll = |src_path: &Path, dll_path: &Path, expected_id: &str, vram_bytes: u64, ret_update: u32| {
            let code = format!(
                r#"#include <string.h>
#include "nams_c_sdk.h"

static uint64_t on_vram(void) {{ return {vram_bytes}ULL; }}
static uint32_t on_upd(void) {{ return {ret_update}u; }}

NAMS_EXPORT bool nams_module_init(const NamsBridge *bridge, NamsModuleCallbacks *cb) {{
    if (!bridge || !cb || bridge->bridge_version != NAMS_C_SDK_BRIDGE_VERSION) return false;
    if (!bridge->mod_id || strcmp(bridge->mod_id, "{expected_id}") != 0) return false;
    if (!bridge->plugin_name || strcmp(bridge->plugin_name, "{expected_id}") != 0) return false;
    if (!bridge->config_dir || !bridge->mod_dir) return false;
    cb->size = (uint32_t)sizeof(*cb);
    cb->bridge_version = NAMS_C_SDK_BRIDGE_VERSION;
    cb->on_vram_exhausted = on_vram;
    cb->on_update = on_upd;
    return true;
}}
"#
            );
            write(src_path, code).expect("write probe C");
            let status = Command::new("clang")
                .args(["-std=c11", "-shared", "-O2", "-I"])
                .arg(&include_dir)
                .arg(src_path)
                .arg("-o")
                .arg(dll_path)
                .status()
                .expect("compile probe DLL");
            assert!(status.success(), "failed compiling {}", dll_path.display());
        };

        build_probe_dll(&sandbox.join("a.c"), &mod_a.join("alpha.dll"), "mod_alpha", 100, 2);
        build_probe_dll(&sandbox.join("b.c"), &mod_b.join("beta.dll"), "mod_beta", 250, 0);
        build_probe_dll(&sandbox.join("g.c"), &mod_disabled.join("gamma.dll"), "mod_gamma", 999, 1);
        build_probe_dll(&sandbox.join("f.c"), &mod_future.join("future.dll"), "mod_future", 888, 1);

        write(mod_a.join("mod.toml"), "id = \"Mod-Alpha\"\ndisplay_name = \"Alpha\"\n").unwrap();
        write(mod_a.join("shim.toml"), "module = \"alpha.dll\"\n").unwrap();

        write(mod_b.join("mod.toml"), "id = \"mod_beta\"\ndisplay_name = \"Beta\"\n").unwrap();
        write(mod_b.join("shim.toml"), "module = \"beta.dll\"\n").unwrap();

        write(mod_disabled.join("mod.toml"), "id = \"mod_gamma\"\ndisplay_name = \"Gamma\"\n").unwrap();
        write(mod_disabled.join("shim.toml"), "module = \"gamma.dll\"\n").unwrap();

        write(
            mod_future.join("mod.toml"),
            "id = \"mod_future\"\ndisplay_name = \"Future\"\nnams_min_version = \"99.0.0\"\n",
        )
        .unwrap();
        write(mod_future.join("shim.toml"), "module = \"future.dll\"\n").unwrap();

        write(nams_dir.join("disabled_mods.toml"), "disabled = [\"mods/mod_gamma\"]\n").unwrap();
        write(
            nams_dir.join("mod_load_order.toml"),
            "load_order = [\"mods/mod_beta\", \"mods/mod_alpha\"]\n",
        )
        .unwrap();

        let modules = discover_and_load_modules(&mod_a, "nams_c_shim", "5.1.0");
        assert_eq!(modules.len(), 2, "expected only mod_beta + mod_alpha loaded");
        LOADED.store(Some(Arc::new(LoadedModules {
            _guard: None,
            modules,
        })));

        let mut vram_order = Vec::new();
        for_each_callback(|c| c.on_vram_exhausted, |f| vram_order.push(f()));
        assert_eq!(vram_order, vec![250, 100], "mod_load_order.toml order mismatch");

        let total_vram = fold_callbacks(0u64, |c| c.on_vram_exhausted, |acc, f| acc + f());
        assert_eq!(total_vram, 350);

        let first_nonzero = try_find_callback(
            |c| c.on_update,
            |f| {
                let v = f();
                (v != 0).then_some(v)
            },
        );
        assert_eq!(first_nonzero, Some(2));

        LOADED.store(None);
        let _ = remove_dir_all(&sandbox);
    }
}
