use std::env::var;
use std::fs::{create_dir_all, read, read_dir, write};
use std::path::{Path, PathBuf};

use cbindgen::{Builder, Config};

fn watch_rs_files(dir: &Path) {
    let Ok(entries) = read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            watch_rs_files(&path);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            println!("cargo:rerun-if-changed={}", path.display());
        }
    }
}

fn main() {
    let crate_dir = PathBuf::from(var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let config_path = crate_dir.join("cbindgen.toml");
    let out_path = crate_dir.join("include").join("nams_c_sdk.h");

    println!("cargo:rerun-if-changed={}", config_path.display());
    watch_rs_files(&crate_dir.join("src"));
    watch_rs_files(&crate_dir.join("..").join("nams_sdk").join("src"));

    let config = Config::from_file(&config_path).expect("load cbindgen.toml");
    let bindings = Builder::new()
        .with_crate(&crate_dir)
        .with_config(config)
        .generate()
        .expect("generate C header with cbindgen");

    let mut raw = Vec::new();
    bindings.write(&mut raw);
    let text = String::from_utf8(raw).expect("cbindgen output must be UTF-8");
    let lf = text
        .replace("\r\n", "\n")
        .replace("typedef struct Option_ShaderOverrideSink Option_ShaderOverrideSink;\n\n", "")
        .replace("struct Option_ShaderOverrideSink set_bytecode;", "ShaderOverrideSink set_bytecode;")
        .replace("Option_ShaderOverrideSink set_bytecode;", "ShaderOverrideSink set_bytecode;")
        .replace("[LANGUAGES]", "[NAMS_MOD_MENU_LANGUAGES]")
        .lines()
        .filter(|line| {
            !line.starts_with("#define ScriptValue_NIL ")
                && !line.starts_with("#define InitOptions_DEFAULT_MAX_THREAD_COUNT ")
        })
        .collect::<Vec<_>>()
        .join("\n")
        + "\n";

    let unchanged = read(&out_path)
        .ok()
        .is_some_and(|existing| existing == lf.as_bytes());
    if !unchanged {
        if let Some(parent) = out_path.parent() {
            create_dir_all(parent).expect("create include directory");
        }
        write(&out_path, lf.as_bytes()).expect("write nams_c_sdk.h");
    }
}
