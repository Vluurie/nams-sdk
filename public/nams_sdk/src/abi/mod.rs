use std::mem::{offset_of, size_of};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::ptr::{null, read_unaligned};
use std::sync::OnceLock;

use nierbindings::gameext::act_event::publish_act_events;
use nierbindings::gameext::custom_behavior::{PlayerState, publish_classes};
use nierbindings::hooks::{resolve_bindings, set_hook_installer};
use nierbindings::init_game_at;
use nierbindings::shared_state::{REGISTRY_VERSION, RegistryApi, adopt_registry};
use tracing::warn;

use crate::plugin::{init_plugin_logging, plugin_startup, try_registration};
use crate::services::{HOST_SERVICES_HEAD, init as init_services};

mod host;
mod plugin_api;
mod trampolines;
mod version;

pub use host::{
    HostApi, ModInfo, graphics_backend, host_api, is_mod_loaded, is_plugin_loaded, mod_info,
    nams_version, readable,
};
pub use plugin_api::PluginApi;
pub use trampolines::{PUBLISH_GAME_VALUES, write_camera_tick_config};
pub use version::{SDK_CORE_VERSION, SDK_VERSION, packed_version, refusal, version_string};

use host::set_host;
use plugin_api::{build_plugin_api, refused_plugin_api};

static PLUGIN_API: OnceLock<PluginApi> = OnceLock::new();

/// Entry point NAMS resolves from every plugin DLL. A plugin that cannot work with this NAMS
/// returns a table whose [`PluginApi::refusal`] says why, before it publishes anything. A
/// `host` that does not point to readable memory gets null, like a null `host`.
#[unsafe(no_mangle)]
pub extern "C" fn nams_plugin_entry(host: *const HostApi) -> *const PluginApi {
    catch_unwind(AssertUnwindSafe(|| plugin_entry_inner(host))).unwrap_or(null())
}

fn plugin_entry_inner(host: *const HostApi) -> *const PluginApi {
    if host.is_null()
        || !host.is_aligned()
        || !readable(host.cast(), offset_of!(HostApi, install_hook))
    {
        return null();
    }
    // SAFETY: `readable` verified the header (`size`, `version`, `sdk_version`) is mapped.
    let (host_size, host_version, host_sdk_version) = unsafe {
        (
            read_unaligned(&raw const (*host).size) as usize,
            read_unaligned(&raw const (*host).version),
            read_unaligned(&raw const (*host).sdk_version),
        )
    };
    if host_version != SDK_CORE_VERSION {
        return PLUGIN_API.get_or_init(|| refused_plugin_api(refusal::CORE, 0));
    }
    if host_sdk_version < SDK_VERSION
        || host_size < size_of::<HostApi>()
        || !readable(host.cast(), size_of::<HostApi>())
    {
        return PLUGIN_API.get_or_init(|| refused_plugin_api(refusal::NAMS_OLDER, 0));
    }
    // SAFETY: `readable` verified `size_of::<HostApi>()` bytes are mapped and `host` is aligned.
    let host = unsafe { &*host };
    let services = host.services;
    if services.is_null()
        || !services.is_aligned()
        || !readable(services.cast(), HOST_SERVICES_HEAD)
    {
        return PLUGIN_API.get_or_init(|| refused_plugin_api(refusal::NAMS_OLDER, 0));
    }
    // SAFETY: `services` is aligned and readable for at least `HOST_SERVICES_HEAD` bytes.
    let (services_size, services_version, registry_ptr) =
        unsafe { ((*services).size as usize, (*services).version, (*services).registry) };
    if services_version != SDK_CORE_VERSION {
        return PLUGIN_API.get_or_init(|| refused_plugin_api(refusal::CORE, 0));
    }
    if services_size < HOST_SERVICES_HEAD
        || registry_ptr.is_null()
        || !registry_ptr.is_aligned()
        || !readable(registry_ptr.cast(), size_of::<u32>() * 2)
    {
        return PLUGIN_API.get_or_init(|| refused_plugin_api(refusal::NAMS_OLDER, 0));
    }
    // SAFETY: `registry_ptr` is aligned and its leading `size` and `version` fields are readable.
    let (registry_size, registry_version) =
        unsafe { ((*registry_ptr).size as usize, (*registry_ptr).version) };
    if registry_version != REGISTRY_VERSION {
        return PLUGIN_API.get_or_init(|| refused_plugin_api(refusal::CORE, 0));
    }
    if registry_size < size_of::<RegistryApi>()
        || !readable(registry_ptr.cast(), size_of::<RegistryApi>())
    {
        return PLUGIN_API.get_or_init(|| refused_plugin_api(refusal::NAMS_OLDER, 0));
    }
    if try_registration().is_none() {
        return PLUGIN_API.get_or_init(|| refused_plugin_api(refusal::CORE, 0));
    }
    // SAFETY: `registry_ptr` is aligned and readable for `size_of::<RegistryApi>()` bytes.
    let registry = unsafe { &*registry_ptr };
    set_host(host);
    init_plugin_logging();
    init_services(host);
    init_game_at(host.game_base);
    set_hook_installer(host.install_hook);
    let unresolved = resolve_bindings(|id| (host.resolve_address)(id));
    if unresolved > 0 {
        return PLUGIN_API.get_or_init(|| refused_plugin_api(refusal::UNRESOLVED, unresolved));
    }
    if !adopt_registry(registry) {
        return PLUGIN_API.get_or_init(|| refused_plugin_api(refusal::NAMS_OLDER, 0));
    }
    let classes = publish_classes();
    let states = PlayerState::publish_all();
    let act_events = publish_act_events();
    let options = plugin_startup();
    for class in classes {
        warn!("behavior class {class:?} is already published by another image; this one is ignored");
    }
    for state in states {
        warn!("player state {state:?} is already published by another image; this one is ignored");
    }
    for event_type in act_events {
        warn!(
            "act event type {} is already published by another image; this one is ignored",
            u32::from(event_type)
        );
    }
    PLUGIN_API.get_or_init(|| build_plugin_api(options, unresolved))
}
