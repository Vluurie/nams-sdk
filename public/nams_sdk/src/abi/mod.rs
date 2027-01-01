use std::ffi::CStr;
use std::mem::{offset_of, size_of};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::ptr::{null, read_unaligned};
use std::sync::OnceLock;

use nierbindings::gameext::act_event::publish_act_events;
use nierbindings::gameext::custom_behavior::{PlayerState, publish_classes};
use nierbindings::hooks::{resolve_bindings, set_hook_installer};
use nierbindings::init_game_at;
use nierbindings::shared_state::{
    REGISTRY_VERSION, RegistryApi, RegistryMismatchKind, adopt_registry,
};
use tracing::warn;

use crate::plugin::{init_plugin_logging, plugin_startup, try_registration};
use crate::services::{HOST_SERVICES_HEAD, init as init_services};

mod host;
mod plugin_api;
mod trampolines;
mod version;

pub(crate) use host::has_game_base;
pub use host::{
    HostApi, ModInfo, graphics_backend, host_api, is_mod_loaded, is_plugin_loaded, mod_info,
    nams_version, readable,
};
#[doc(hidden)]
pub use nierbindings::abi::{Abi, AbiField};
pub use plugin_api::PluginApi;
pub use trampolines::{PUBLISH_GAME_VALUES, write_camera_tick_config};
pub use version::{
    RefusalDetail, SDK_CORE_VERSION, SDK_VERSION, mismatch_kind, packed_version, refusal,
    version_string,
};

use host::{HOST_API_MIN_SIZE, adopt_host_api};
use plugin_api::{build_plugin_api, refused_plugin_api};

static PLUGIN_API: OnceLock<PluginApi> = OnceLock::new();

fn refuse(code: u32, unresolved: usize, detail: Option<RefusalDetail>) -> *const PluginApi {
    PLUGIN_API.get_or_init(|| refused_plugin_api(code, unresolved, detail))
}

fn refuse_detail(
    code: u32,
    component: &'static CStr,
    kind: u32,
    expected: u32,
    actual: u32,
) -> *const PluginApi {
    refuse(
        code,
        0,
        Some(RefusalDetail::new(component, kind, expected, actual)),
    )
}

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
        return refuse_detail(
            refusal::CORE,
            c"HostApi",
            mismatch_kind::VERSION,
            SDK_CORE_VERSION,
            host_version,
        );
    }
    if host_sdk_version < SDK_VERSION {
        return refuse_detail(
            refusal::SDK_VERSION_MISMATCH,
            c"HostApi",
            mismatch_kind::VERSION,
            SDK_VERSION,
            host_sdk_version,
        );
    }
    if host_size < HOST_API_MIN_SIZE || host_size % size_of::<usize>() != 0 {
        return refuse_detail(
            refusal::HOST_API_TOO_SMALL,
            c"HostApi",
            mismatch_kind::SIZE,
            HOST_API_MIN_SIZE as u32,
            host_size as u32,
        );
    }
    let copy_len = host_size.min(size_of::<HostApi>());
    if !readable(host.cast(), copy_len) {
        return refuse_detail(
            refusal::INVALID_POINTER,
            c"HostApi",
            mismatch_kind::POINTER,
            copy_len as u32,
            0,
        );
    }
    // SAFETY: `host` is aligned, readable for `copy_len`, and `copy_len >= HOST_API_MIN_SIZE`
    // lands on a pointer boundary.
    let host = unsafe { adopt_host_api(host, copy_len) };
    let services = host.services;
    if services.is_null()
        || !services.is_aligned()
        || !readable(services.cast(), HOST_SERVICES_HEAD)
    {
        return refuse_detail(
            refusal::INVALID_POINTER,
            c"HostServices",
            mismatch_kind::POINTER,
            HOST_SERVICES_HEAD as u32,
            0,
        );
    }
    // SAFETY: `services` is aligned and readable for at least `HOST_SERVICES_HEAD` bytes.
    let (services_size, services_version, registry_ptr) =
        unsafe { ((*services).size as usize, (*services).version, (*services).registry) };
    if services_version != SDK_CORE_VERSION {
        return refuse_detail(
            refusal::SERVICES_INCOMPATIBLE,
            c"HostServices",
            mismatch_kind::VERSION,
            SDK_CORE_VERSION,
            services_version,
        );
    }
    if services_size < HOST_SERVICES_HEAD {
        return refuse_detail(
            refusal::SERVICES_INCOMPATIBLE,
            c"HostServices",
            mismatch_kind::SIZE,
            HOST_SERVICES_HEAD as u32,
            services_size as u32,
        );
    }
    if registry_ptr.is_null()
        || !registry_ptr.is_aligned()
        || !readable(registry_ptr.cast(), size_of::<u32>() * 2)
    {
        return refuse_detail(
            refusal::INVALID_POINTER,
            c"RegistryApi",
            mismatch_kind::POINTER,
            size_of::<RegistryApi>() as u32,
            0,
        );
    }
    // SAFETY: `registry_ptr` is aligned and its leading `size` and `version` fields are readable.
    let (registry_size, registry_version) =
        unsafe { ((*registry_ptr).size as usize, (*registry_ptr).version) };
    if registry_version != REGISTRY_VERSION {
        return refuse_detail(
            refusal::REGISTRY_MISMATCH,
            c"RegistryApi",
            mismatch_kind::VERSION,
            REGISTRY_VERSION,
            registry_version,
        );
    }
    if registry_size < size_of::<RegistryApi>() {
        return refuse_detail(
            refusal::REGISTRY_MISMATCH,
            c"RegistryApi",
            mismatch_kind::SIZE,
            size_of::<RegistryApi>() as u32,
            registry_size as u32,
        );
    }
    if !readable(registry_ptr.cast(), size_of::<RegistryApi>()) {
        return refuse_detail(
            refusal::INVALID_POINTER,
            c"RegistryApi",
            mismatch_kind::POINTER,
            size_of::<RegistryApi>() as u32,
            0,
        );
    }
    if try_registration().is_none() {
        return refuse_detail(
            refusal::MISSING_REGISTRATION,
            c"PluginRegistration",
            mismatch_kind::POINTER,
            0,
            0,
        );
    }
    // SAFETY: `registry_ptr` is aligned and readable for `size_of::<RegistryApi>()` bytes.
    let registry = unsafe { &*registry_ptr };
    init_plugin_logging();
    init_services(host);
    init_game_at(host.game_base);
    set_hook_installer(host.install_hook);
    let unresolved = resolve_bindings(|id| (host.resolve_address)(id));
    if unresolved > 0 {
        return refuse(refusal::UNRESOLVED, unresolved, None);
    }
    if let Err(err) = adopt_registry(registry) {
        let kind = match err.kind {
            RegistryMismatchKind::Version => mismatch_kind::VERSION,
            RegistryMismatchKind::Size => mismatch_kind::SIZE,
            RegistryMismatchKind::NullPointer | RegistryMismatchKind::MisalignedPointer => {
                mismatch_kind::POINTER
            }
        };
        return refuse_detail(
            refusal::REGISTRY_TABLE_MISMATCH,
            err.table,
            kind,
            err.expected,
            err.actual,
        );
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
