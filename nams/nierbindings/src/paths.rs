use std::env::{current_dir, current_exe, var_os};
use std::fs::create_dir_all;
use std::path::{Path, PathBuf};

use crate::{CCharArrayExt, game_globals};

pub fn exe_dir() -> PathBuf {
    if let Some(dir) = var_os("NAMS_HOST_DIR").filter(|dir| !dir.is_empty()) {
        return PathBuf::from(dir);
    }
    current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|dir| dir.to_path_buf()))
        .unwrap_or_default()
}

pub fn plugins_dir() -> PathBuf {
    exe_dir().join("plugins")
}

pub fn logs_dir() -> PathBuf {
    exe_dir().join("logs")
}

pub fn thirdparty_dir(subdir: &str) -> PathBuf {
    exe_dir().join("thirdparty").join(subdir)
}

pub fn boot_root() -> PathBuf {
    let cwd = current_dir().unwrap_or_default();
    if cwd
        .file_name()
        .is_some_and(|name| name.eq_ignore_ascii_case("data"))
    {
        cwd.parent().map(|p| p.to_path_buf()).unwrap_or(cwd)
    } else {
        cwd
    }
}

pub fn boot_nams_dir() -> PathBuf {
    boot_root().join("nams")
}

/// `nams\thirdparty\<kind>\`, which holds one folder per third-party mod.
pub fn nams_thirdparty_dir(kind: &str) -> PathBuf {
    boot_nams_dir().join("thirdparty").join(kind)
}

pub fn game_root() -> PathBuf {
    let data = game_globals().game_data_dir.to_string_acp();
    Path::new(&data)
        .parent()
        .map(|p| p.to_path_buf())
        .unwrap_or_else(boot_root)
}

pub fn nams_dir() -> PathBuf {
    game_root().join("nams")
}

pub fn nams_subdir(name: &str) -> PathBuf {
    let path = nams_dir().join(name);
    let _ = create_dir_all(&path);
    path
}




