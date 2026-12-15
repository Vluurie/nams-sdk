# `nams_sdk::abi`

_Generated from the comments in the source._

## `nams_sdk::abi`

Source: [mod.rs](../../../nams_sdk/src/abi/mod.rs)

| Item | What it does |
| --- | --- |
| `extern "C" fn nams_plugin_entry(host: *const HostApi) -> *const PluginApi` | Entry point NAMS resolves from every plugin DLL. A plugin that cannot work with this NAMS returns a table whose `PluginApi::refusal` says why, before it publishes anything. A `host` that does not point to readable memory gets null, like a null `host`. |

### `host.rs`

Source: [host.rs](../../../nams_sdk/src/abi/host.rs) (re-exported from `nams_sdk::abi`)

| Item | What it does |
| --- | --- |
| `struct HostApi` | The table NAMS hands a plugin in `nams_plugin_entry`. Every pointer stays valid for the whole process. |
| `struct ModInfo` | What a mod's `mod.toml` says about itself, as NAMS hands it to the mod's plugin. Every string is NUL-terminated and stays valid for the whole process; an optional one is null when the manifest does not set it. |
| `fn ModInfo::mod_id(&self) -> &'static str` | The mod's `id`. |
| `fn ModInfo::mod_version(&self) -> Option<&'static str>` | The mod's `version`. |
| `fn ModInfo::author(&self) -> Option<&'static str>` | The mod's `author`. |
| `fn ModInfo::issues_url(&self) -> Option<&'static str>` | Where users report bugs of the mod (`issues_url`). |
| `fn ModInfo::support_url(&self) -> Option<&'static str>` | Where users get help with the mod (`support_url`). |
| `fn ModInfo::mod_dir(&self) -> Option<&'static Path>` | The mod folder on disk, where `mod.toml`, `data/`, and the plugin DLL live. |
| `fn ModInfo::config_dir(&self) -> Option<&'static Path>` | Persistent writable config folder for this mod (`nams/config/<mod_id>/`), preserved across mod updates. |
| `fn mod_info() -> Option<&'static ModInfo>` | The manifest of the mod this plugin belongs to, `None` for a plugin NAMS ships itself or before `nams_plugin_entry` ran. |
| `fn nams_version() -> &'static str` | The NAMS version string, empty before `nams_plugin_entry` ran. |
| `fn is_plugin_loaded(name: &str) -> bool` | Whether another plugin with `name` (its `plugin_config!` name) is loaded. |
| `fn is_mod_loaded(mod_id: &str) -> bool` | Whether a mod with `mod_id` (its `mod.toml` `id`) is loaded. |
| `fn graphics_backend() -> GraphicsBackend` | Active `GraphicsBackend` NAMS is presenting through. |

### `plugin_api.rs`

Source: [plugin_api.rs](../../../nams_sdk/src/abi/plugin_api.rs) (re-exported from `nams_sdk::abi`)

| Item | What it does |
| --- | --- |
| `struct PluginApi` | The table a plugin returns from `nams_plugin_entry`. Every callback is optional; see the matching setter of `InitOptions` for when it runs. |
| `fn PluginApi::plugin_version(&self) -> &str` | The plugin's `CARGO_PKG_VERSION`. |

### `version.rs`

Source: [version.rs](../../../nams_sdk/src/abi/version.rs) (re-exported from `nams_sdk::abi`)

| Item | What it does |
| --- | --- |
| `const SDK_CORE_VERSION` | NAMS and a plugin talk only when both carry the same value. Bumped only when the head of `super::HostApi`, `super::PluginApi` or `crate::services::HostServices` changes. |
| `struct RefusalDetail` | Optional structured diagnostic attached to a refused `super::PluginApi`. |
| `const fn RefusalDetail::new(component: &'static CStr, kind: u32, expected: u32, actual: u32) -> Self` |  |
| `const SDK_VERSION` | The `nams_sdk` version this plugin was built with, packed by `packed_version`. |
| `const fn packed_version(version: &str) -> u32` | Packs `major.minor.patch` as `major << 16 \| minor << 8 \| patch`. |
| `fn version_string(packed: u32) -> String` | Formats a version packed by `packed_version` as `major.minor.patch`. |
