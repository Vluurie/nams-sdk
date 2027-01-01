mod effects;
mod fst;
pub mod graphics;
mod hap_commands;
mod messaging;
mod mod_menu;
mod native_menu_settings;
mod player_states;
mod render;
mod save;
mod script;
pub mod signals;
mod stub;
mod tasks;
mod text;
mod time;
pub mod ui;

pub use effects::EffectsApi;
pub use fst::CustomFstApi;
pub use graphics::{
    D3D12_DRAW_CALLBACK_ALLOW_COMMAND_LIST, D3D12_DRAW_CALLBACK_MATCH_PIXEL_SHADER,
    D3D12_DRAW_CALLBACK_MATCH_SOURCE_HASH, D3D12_DRAW_CALLBACK_MATCH_VERTEX_SHADER,
    D3d12DrawAction, D3d12DrawCallback, D3d12DrawCallbackDesc, D3d12DrawCallbackHandle,
    D3d12DrawContext, D3d12DrawView, D3d12PassCallback, D3d12PassContext, D3d12PassView,
    D3d12RenderPass, D3d12RtInstanceInfo, D3d12RtTextureInfo, D3d12TargetInfo, D3d12TargetView,
    D3d12TlasInfo, D3d12TlasView, FrameCameraInfo, FrameTargetId, GRAPHICS_CULL_DISABLE_CAMERA,
    GRAPHICS_CULL_DISABLE_MANUAL, GRAPHICS_CULL_FORCE_ALL_SHADOW_CASTERS,
    GRAPHICS_CULL_FORCE_HQ_SHADOW_MESHES, GRAPHICS_JITTER_MODE_DEFAULT,
    GRAPHICS_JITTER_MODE_DISABLED, GRAPHICS_JITTER_MODE_PLUGIN, GRAPHICS_PIPELINE_FORCE_GBUFFER,
    GRAPHICS_PIPELINE_KEEP_VELOCITY_PASS, GRAPHICS_PIPELINE_USE_UPSCALED_OUTPUT,
    GRAPHICS_RT_SCENE_CAPTURE_MAIN_PASS, GRAPHICS_RT_SCENE_INCLUDE_NON_OPAQUE,
    GRAPHICS_RT_SCENE_KEEP_TLAS, GRAPHICS_SUPPRESS_BLOOM, GRAPHICS_SUPPRESS_DOF,
    GRAPHICS_SUPPRESS_FXAA, GRAPHICS_SUPPRESS_MAIN_OPAQUE_DRAWS, GRAPHICS_SUPPRESS_MOTION_BLUR,
    GRAPHICS_SUPPRESS_MSAA, GRAPHICS_SUPPRESS_RT_SUN_SHADOWS,
    GRAPHICS_SUPPRESS_RT_WATER_REFLECTIONS, GRAPHICS_SUPPRESS_RTAO,
    GRAPHICS_SUPPRESS_SHADOW_MAPS, GRAPHICS_SUPPRESS_SMAA, GRAPHICS_SUPPRESS_SSAO,
    GRAPHICS_SUPPRESS_SUBSURFACE, GRAPHICS_SUPPRESS_TONEMAP, GRAPHICS_SUPPRESS_UPSCALER,
    GRAPHICS_SUPPRESS_VOLUMETRIC_LIGHT, GraphicsApi, GraphicsCapabilities, GraphicsOverride,
    GraphicsOverrideDesc, RT_INSTANCE_FLAG_NON_OPAQUE, RT_INSTANCE_FLAG_NORMAL_IS_TANGENT,
    RT_INSTANCE_FLAG_OPAQUE, RT_INSTANCE_FLAG_SKINNED, RT_INSTANCE_MAX_TEXTURES,
    material_name_hash, shader_bytecode_hash,
};
pub use hap_commands::HapCommandsApi;
pub use messaging::{Message, MessageFn, MessagingApi};
pub use mod_menu::{
    ModMenuApi, ModMenuCard, ModMenuCardDesc, ModMenuEntryDesc, ModMenuText, ModMenuTextDesc,
};
pub use native_menu_settings::{
    MenuText, MenuTextEntry, NativeMenuSettingsApi, SettingsCategory, SettingsPage,
    SettingsPageDesc, SettingsRowDesc,
};
pub use player_states::{
    AnimationStateEvent, AnimationStateFn, AnimationStateObserverDesc, CustomPlayerState,
    CustomPlayerStateDesc, PlayerStateOverrideDesc, PlayerStatesApi, RawEdgeTrampoline,
    RawObserverTrampoline, RawStateAction, RawStepTrampoline, RawTransitionTrampoline,
    StateAction, StateEdgeFn, StateOverride, StateStepFn, StateTransition, StateTransitionFn,
    TransitionAction, TransitionInterceptorDesc,
};
pub use render::{
    FrameStage, PassAt, PassPoint, RenderApi, RenderPass, RenderPassCallback, RenderPassError,
    RenderPassInfo,
};
pub use save::{SaveApi, SaveProfileError};
pub use script::{ScriptApi, ScriptFn, ScriptReturn, ScriptValue, ScriptValueKind};
pub use signals::{
    HAP_SIGNAL_PREFIX, HAP_SIGNAL_WILDCARD, SIGNAL_FLAG_DEFERRED, SIGNAL_FLAG_SCENE_THREAD,
    SignalEnvelope, SignalFn, SignalHandle, SignalPayload, SignalTopic, SignalsApi, signal_hash,
};
pub use tasks::{RenderTaskError, TaskApi};
pub use text::TextApi;
pub use time::{FpsApi, FpsManager, TimeApi, TimeManager};
pub use ui::{UiApi, UiClassDesc, UiWidgetVTable};

use std::any::Any;
use std::ffi::c_void;
use std::mem::{offset_of, size_of};
use std::ptr::{copy_nonoverlapping, null, null_mut, read_unaligned};
use std::sync::OnceLock;

use nierbindings::abi::Abi;
use nierbindings::shared_state::RegistryApi;
use tracing::warn;

use crate::abi::{HostApi, readable};

#[doc(hidden)]
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ServiceId(pub u32);

#[doc(hidden)]
pub trait Service: Clone + Send + Sync + 'static {
    const ID: ServiceId;
    /// Bumped when the table changes other than by a function appended as `Option`.
    const VERSION: u32;
    fn stub() -> &'static Self;
}

macro_rules! define_services {
    ($(
        $(#[$doc:meta])*
        $field:ident : $api:ty => ($id:ident = $num:expr, $ver:expr, $stub:ident),
    )*) => {
        impl ServiceId {
            $(pub const $id: Self = Self($num);)*
        }

        $(
            impl Service for $api {
                const ID: ServiceId = ServiceId::$id;
                const VERSION: u32 = $ver;
                fn stub() -> &'static Self {
                    &stub::$stub
                }
            }
        )*

        const SERVICE_COUNT: usize = 0 $(+ {
            let _ = ServiceId::$id;
            1
        })*;

        /// What NAMS offers every plugin.
        #[repr(C)]
        #[derive(Clone, Abi)]
        pub struct HostServices {
            #[doc(hidden)]
            pub size: u32,
            #[doc(hidden)]
            pub version: u32,
            #[doc(hidden)]
            pub has_plugin_arg_fn: extern "C" fn(name: *const u8, name_len: usize) -> bool,
            #[doc(hidden)]
            pub get_plugin_arg_fn:
                extern "C" fn(name: *const u8, name_len: usize, buf: *mut u8, cap: usize) -> usize,
            #[doc(hidden)]
            pub registry: *const RegistryApi,
            $(
                $(#[$doc])*
                pub $field: &'static $api,
            )*
        }

        fn build_host_services(
            host: &HostApi,
            version: u32,
            has_plugin_arg_fn: extern "C" fn(name: *const u8, name_len: usize) -> bool,
            get_plugin_arg_fn: extern "C" fn(name: *const u8, name_len: usize, buf: *mut u8, cap: usize) -> usize,
            registry: *const RegistryApi,
            patched: &mut Vec<Box<dyn Any + Send + Sync>>,
        ) -> HostServices {
            HostServices {
                size: size_of::<HostServices>() as u32,
                version,
                has_plugin_arg_fn,
                get_plugin_arg_fn,
                registry,
                $($field: service(host, patched),)*
            }
        }

        /// Answers [`HostApi::get_service`] from `services`; `null` for a version NAMS does not offer.
        #[doc(hidden)]
        pub fn offered_service(services: &HostServices, id: ServiceId, version: u32) -> *const c_void {
            fn table<T: Service>(table: &'static T, version: u32) -> *const c_void {
                if version == T::VERSION {
                    (table as *const T).cast()
                } else {
                    null()
                }
            }
            match id {
                $(ServiceId::$id => table(services.$field, version),)*
                _ => null(),
            }
        }

        static STUB_SERVICES: HostServices = HostServices {
            size: size_of::<HostServices>() as u32,
            version: 0,
            has_plugin_arg_fn: no_plugin_arg,
            get_plugin_arg_fn: no_get_plugin_arg,
            registry: null(),
            $($field: &stub::$stub,)*
        };
    };
}

define_services! {
    /// HUD log messages and UI strings.
    text: TextApi => (TEXT = 1, 1, TEXT),
    /// Mounted folders of loose data files.
    custom_fst: CustomFstApi => (CUSTOM_FST = 2, 1, CUSTOM_FST),
    /// Effect rules and kept numbers declared by mods.
    effects: EffectsApi => (EFFECTS = 3, 1, EFFECTS),
    /// Per-slot plugin storage and isolated save profiles.
    save: SaveApi => (SAVE = 4, 1, SAVE),
    /// Messages between plugins.
    messaging: MessagingApi => (MESSAGING = 5, 1, MESSAGING),
    /// Closures queued for the scene task or presentation thread.
    tasks: TaskApi => (TASKS = 6, 1, TASKS),
    /// Commands in the frame's order table.
    render: RenderApi => (RENDER = 7, 1, RENDER),
    /// Ruby methods added to the scripting runtime.
    script: ScriptApi => (SCRIPT = 8, 1, SCRIPT),
    /// Custom UIs built from widgets.
    ui: UiApi => (UI = 9, 1, UI),
    /// The time scale.
    time: TimeApi => (TIME = 10, 1, TIME),
    /// The frame-rate limit.
    fps: FpsApi => (FPS = 11, 1, FPS),
    /// HAP commands registered on receiver classes.
    hap_commands: HapCommandsApi => (HAP_COMMANDS = 12, 1, HAP_COMMANDS),
    /// Pages of plugin settings in the options menu.
    native_menu_settings: NativeMenuSettingsApi => (NATIVE_MENU_SETTINGS = 13, 1, NATIVE_MENU_SETTINGS),
    /// Plugin cards in the mod menu.
    mod_menu: ModMenuApi => (MOD_MENU = 14, 1, MOD_MENU),
    /// Player animation state overrides, custom states, and state-change observers.
    player_states: PlayerStatesApi => (PLAYER_STATES = 15, 1, PLAYER_STATES),
    /// Typed event bus for NAMS signals, native HAP signals, and custom topics.
    signals: SignalsApi => (SIGNALS = 16, 1, SIGNALS),
    /// Native D3D12 passes, frame targets, DXR scene access, camera, and runtime overrides.
    graphics: GraphicsApi => (GRAPHICS = 17, 1, GRAPHICS),
}

/// The part of the host's [`HostServices`] a plugin reads; the services come from
/// [`HostApi::get_service`].
#[doc(hidden)]
pub const HOST_SERVICES_HEAD: usize = offset_of!(HostServices, text);

struct ServiceBundle {
    services: HostServices,
    _patched: Vec<Box<dyn Any + Send + Sync>>,
}

static SERVICES: OnceLock<ServiceBundle> = OnceLock::new();

fn service<T: Service>(host: &HostApi, patched: &mut Vec<Box<dyn Any + Send + Sync>>) -> &'static T {
    let table = (host.get_service)(T::ID, T::VERSION);
    let typed = table.cast::<T>();
    if table.is_null() || !typed.is_aligned() || !readable(table, size_of::<u32>()) {
        warn!(
            "NAMS does not offer service {} in version {}; it is switched off for this plugin",
            T::ID.0,
            T::VERSION
        );
        return T::stub();
    }
    // SAFETY: `readable` verified the leading `u32` size field at `table`.
    let reported = unsafe { read_unaligned(table.cast::<u32>()) } as usize;
    if reported >= size_of::<T>() && readable(table, size_of::<T>()) {
        // SAFETY: `table` is aligned, readable for `size_of::<T>()` bytes, and kept alive by the host.
        return unsafe { &*typed };
    }
    if reported >= size_of::<usize>()
        && reported < size_of::<T>()
        && reported % size_of::<usize>() == 0
        && readable(table, reported)
    {
        let mut owned = Box::new(T::stub().clone());
        // SAFETY: `reported` is a pointer-aligned prefix within `size_of::<T>()` and readable at
        // `table`; remaining tail slots stay populated with valid `T::stub()` pointers.
        unsafe {
            copy_nonoverlapping(table.cast::<u8>(), (&raw mut *owned).cast::<u8>(), reported);
            (&raw mut *owned)
                .cast::<u32>()
                .write_unaligned(size_of::<T>() as u32);
        }
        patched.push(owned);
        let ptr: *const T = patched
            .last()
            .and_then(|entry| entry.downcast_ref::<T>())
            .map_or(T::stub() as *const T, |entry| &raw const *entry);
        // SAFETY: `patched` is pre-allocated to `SERVICE_COUNT` inside `SERVICES` (`OnceLock`) and
        // stays pinned for the process lifetime without further moves or mutation.
        return unsafe { &*ptr };
    }
    warn!(
        "NAMS service {} v{} has incompatible size {} (expected {}); it is switched off for this plugin",
        T::ID.0,
        T::VERSION,
        reported,
        size_of::<T>()
    );
    T::stub()
}

pub(crate) fn init(host: &HostApi) {
    let core = host.services;
    // SAFETY: `nams_plugin_entry` verified the host's service header covers up to `HOST_SERVICES_HEAD`.
    let (version, has_plugin_arg_fn, get_plugin_arg_fn, registry) = unsafe {
        (
            (*core).version,
            (*core).has_plugin_arg_fn,
            (*core).get_plugin_arg_fn,
            (*core).registry,
        )
    };
    SERVICES.get_or_init(|| {
        let mut patched = Vec::with_capacity(SERVICE_COUNT);
        let services = build_host_services(
            host,
            version,
            has_plugin_arg_fn,
            get_plugin_arg_fn,
            registry,
            &mut patched,
        );
        ServiceBundle {
            services,
            _patched: patched,
        }
    });
}

unsafe impl Send for HostServices {}
unsafe impl Sync for HostServices {}

pub(crate) fn read_ffi_bytes(mut fetch: impl FnMut(*mut u8, usize) -> usize) -> Option<Vec<u8>> {
    let mut len = fetch(null_mut(), 0);
    loop {
        if len == usize::MAX {
            return None;
        }
        if len == 0 {
            return Some(Vec::new());
        }
        let mut buf = vec![0u8; len];
        let actual = fetch(buf.as_mut_ptr(), buf.len());
        if actual == usize::MAX {
            return None;
        }
        if actual <= buf.len() {
            buf.truncate(actual);
            return Some(buf);
        }
        len = actual;
    }
}

impl HostServices {
    /// Whether NAMS was started with `--plugin-arg <arg>` or `--plugin-arg <arg>=<val>`.
    pub fn has_plugin_arg(&self, arg: &str) -> bool {
        (self.has_plugin_arg_fn)(arg.as_ptr(), arg.len())
    }

    /// The string value of `--plugin-arg <arg>=<val>`, or None if not set.
    pub fn get_plugin_arg(&self, arg: &str) -> Option<String> {
        let bytes = read_ffi_bytes(|buf, cap| {
            (self.get_plugin_arg_fn)(arg.as_ptr(), arg.len(), buf, cap)
        })?;
        String::from_utf8(bytes).ok()
    }
}

extern "C" fn no_plugin_arg(_: *const u8, _: usize) -> bool {
    false
}

extern "C" fn no_get_plugin_arg(_: *const u8, _: usize, _: *mut u8, _: usize) -> usize {
    usize::MAX
}

/// The services NAMS handed this plugin; before `nams_plugin_entry` every call does nothing.
pub fn host_services() -> &'static HostServices {
    SERVICES.get().map_or(&STUB_SERVICES, |b| &b.services)
}

/// The time scale shared by NAMS and every plugin.
pub fn time_manager() -> &'static TimeApi {
    host_services().time
}

/// The frame-rate limit shared by NAMS and every plugin.
pub fn fps_manager() -> &'static FpsApi {
    host_services().fps
}

#[cfg(test)]
mod tests {
    use std::slice::from_raw_parts;

    use super::*;

    #[test]
    fn stub_services_returns_none() {
        assert!(!host_services().has_plugin_arg("test"));
        assert_eq!(host_services().get_plugin_arg("test"), None);
    }

    #[test]
    fn custom_get_plugin_arg() {
        extern "C" fn mock_get_plugin_arg(
            name_ptr: *const u8,
            name_len: usize,
            buf: *mut u8,
            cap: usize,
        ) -> usize {
            // SAFETY: test passes a valid UTF-8 byte slice.
            let slice = unsafe { from_raw_parts(name_ptr, name_len) };
            if slice == b"key" {
                let val = b"value123";
                if !buf.is_null() && cap >= val.len() {
                    unsafe {
                        copy_nonoverlapping(val.as_ptr(), buf, val.len());
                    }
                }
                val.len()
            } else {
                usize::MAX
            }
        }

        let hs = HostServices {
            get_plugin_arg_fn: mock_get_plugin_arg,
            ..STUB_SERVICES
        };

        assert_eq!(hs.get_plugin_arg("key"), Some("value123".to_string()));
        assert_eq!(hs.get_plugin_arg("other"), None);
    }
}
