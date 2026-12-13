mod effects;
mod fst;
mod hap_commands;
mod messaging;
mod mod_menu;
mod native_menu_settings;
mod render;
mod save;
mod script;
mod stub;
mod tasks;
mod text;
mod time;
pub mod ui;

pub use effects::EffectsApi;
pub use fst::CustomFstApi;
pub use hap_commands::HapCommandsApi;
pub use messaging::{Message, MessageFn, MessagingApi};
pub use mod_menu::{
    ModMenuApi, ModMenuCard, ModMenuCardDesc, ModMenuEntryDesc, ModMenuText, ModMenuTextDesc,
};
pub use native_menu_settings::{
    MenuText, MenuTextEntry, NativeMenuSettingsApi, SettingsCategory, SettingsPage,
    SettingsPageDesc, SettingsRowDesc,
};
pub use render::{
    FrameStage, PassAt, PassPoint, RenderApi, RenderPass, RenderPassCallback, RenderPassError,
    RenderPassInfo,
};
pub use save::SaveApi;
pub use script::{ScriptApi, ScriptFn, ScriptReturn, ScriptValue, ScriptValueKind};
pub use tasks::{RenderTaskError, TaskApi};
pub use text::TextApi;
pub use time::{FpsApi, FpsManager, TimeApi, TimeManager};
pub use ui::{UiApi, UiClassDesc, UiWidgetVTable};

use std::ffi::c_void;
use std::mem::{offset_of, size_of};
use std::ptr::read_unaligned;
use std::sync::OnceLock;

use nierbindings::abi::Abi;
use nierbindings::shared_state::RegistryApi;
use tracing::warn;

use crate::abi::{HostApi, readable};

#[doc(hidden)]
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ServiceId(pub u32);

impl ServiceId {
    pub const TEXT: Self = Self(1);
    pub const CUSTOM_FST: Self = Self(2);
    pub const EFFECTS: Self = Self(3);
    pub const SAVE: Self = Self(4);
    pub const MESSAGING: Self = Self(5);
    pub const TASKS: Self = Self(6);
    pub const RENDER: Self = Self(7);
    pub const SCRIPT: Self = Self(8);
    pub const UI: Self = Self(9);
    pub const TIME: Self = Self(10);
    pub const FPS: Self = Self(11);
    pub const HAP_COMMANDS: Self = Self(12);
    pub const NATIVE_MENU_SETTINGS: Self = Self(13);
    pub const MOD_MENU: Self = Self(14);
}

#[doc(hidden)]
pub trait Service: Sync + 'static {
    const ID: ServiceId;
    /// Bumped when the table changes other than by a function appended as `Option`.
    const VERSION: u32;
    fn stub() -> &'static Self;
}

macro_rules! service {
    ($api:ty, $id:ident, $stub:ident) => {
        impl Service for $api {
            const ID: ServiceId = ServiceId::$id;
            const VERSION: u32 = 1;
            fn stub() -> &'static Self {
                &stub::$stub
            }
        }
    };
}

service!(TextApi, TEXT, TEXT);
service!(CustomFstApi, CUSTOM_FST, CUSTOM_FST);
service!(EffectsApi, EFFECTS, EFFECTS);
service!(SaveApi, SAVE, SAVE);
service!(MessagingApi, MESSAGING, MESSAGING);
service!(TaskApi, TASKS, TASKS);
service!(RenderApi, RENDER, RENDER);
service!(ScriptApi, SCRIPT, SCRIPT);
service!(UiApi, UI, UI);
service!(TimeApi, TIME, TIME);
service!(FpsApi, FPS, FPS);
service!(HapCommandsApi, HAP_COMMANDS, HAP_COMMANDS);
service!(
    NativeMenuSettingsApi,
    NATIVE_MENU_SETTINGS,
    NATIVE_MENU_SETTINGS
);
service!(ModMenuApi, MOD_MENU, MOD_MENU);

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
    /// HUD log messages and UI strings.
    pub text: &'static TextApi,
    /// Mounted folders of loose data files.
    pub custom_fst: &'static CustomFstApi,
    /// Effect rules and kept numbers declared by mods.
    pub effects: &'static EffectsApi,
    /// The plugin's own records in a save slot.
    pub save: &'static SaveApi,
    /// Messages between plugins.
    pub messaging: &'static MessagingApi,
    /// Work to run on the game or render thread.
    pub tasks: &'static TaskApi,
    /// Commands in the frame's order table.
    pub render: &'static RenderApi,
    /// Ruby methods added to the game's scripting engine.
    pub script: &'static ScriptApi,
    /// Custom UIs built from widgets.
    pub ui: &'static UiApi,
    /// The time scale.
    pub time: &'static TimeApi,
    /// The frame-rate limit.
    pub fps: &'static FpsApi,
    /// HAP commands registered on built-in receiver classes.
    pub hap_commands: &'static HapCommandsApi,
    /// Pages of the plugin's own settings in the options menu.
    pub native_menu_settings: &'static NativeMenuSettingsApi,
    /// The plugin's card in the mod menu.
    pub mod_menu: &'static ModMenuApi,
}

/// The part of the host's [`HostServices`] a plugin reads; the services come from
/// [`HostApi::get_service`].
#[doc(hidden)]
pub const HOST_SERVICES_HEAD: usize = offset_of!(HostServices, text);

static SERVICES: OnceLock<HostServices> = OnceLock::new();

fn service<T: Service>(host: &HostApi) -> &'static T {
    let table = (host.get_service)(T::ID, T::VERSION);
    let typed = table.cast::<T>();
    if table.is_null()
        || !typed.is_aligned()
        || !readable(table, size_of::<u32>())
        || (unsafe { read_unaligned(table.cast::<u32>()) } as usize) < size_of::<T>()
        || !readable(table, size_of::<T>())
    {
        warn!(
            "NAMS does not offer service {} in version {}; it is switched off for this plugin",
            T::ID.0,
            T::VERSION
        );
        return T::stub();
    }
    // SAFETY: `table` is aligned, readable for `size_of::<T>()` bytes, and its leading `size`
    // field covers this layout; the host keeps service tables alive for the whole process.
    unsafe { &*typed }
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
    SERVICES.get_or_init(|| HostServices {
        size: size_of::<HostServices>() as u32,
        version,
        has_plugin_arg_fn,
        get_plugin_arg_fn,
        registry,
        text: service(host),
        custom_fst: service(host),
        effects: service(host),
        save: service(host),
        messaging: service(host),
        tasks: service(host),
        render: service(host),
        script: service(host),
        ui: service(host),
        time: service(host),
        fps: service(host),
        hap_commands: service(host),
        native_menu_settings: service(host),
        mod_menu: service(host),
    });
}

/// Answers [`HostApi::get_service`] from `services`; `null` for a version NAMS does not offer.
#[doc(hidden)]
pub fn offered_service(services: &HostServices, id: ServiceId, version: u32) -> *const c_void {
    fn table<T: Service>(table: &'static T, version: u32) -> *const c_void {
        if version == T::VERSION {
            (table as *const T).cast()
        } else {
            std::ptr::null()
        }
    }
    match id {
        ServiceId::TEXT => table(services.text, version),
        ServiceId::CUSTOM_FST => table(services.custom_fst, version),
        ServiceId::EFFECTS => table(services.effects, version),
        ServiceId::SAVE => table(services.save, version),
        ServiceId::MESSAGING => table(services.messaging, version),
        ServiceId::TASKS => table(services.tasks, version),
        ServiceId::RENDER => table(services.render, version),
        ServiceId::SCRIPT => table(services.script, version),
        ServiceId::UI => table(services.ui, version),
        ServiceId::TIME => table(services.time, version),
        ServiceId::FPS => table(services.fps, version),
        ServiceId::HAP_COMMANDS => table(services.hap_commands, version),
        ServiceId::NATIVE_MENU_SETTINGS => table(services.native_menu_settings, version),
        ServiceId::MOD_MENU => table(services.mod_menu, version),
        _ => std::ptr::null(),
    }
}

unsafe impl Send for HostServices {}
unsafe impl Sync for HostServices {}

impl HostServices {
    /// Whether NAMS was started with `--plugin-arg <arg>` or `--plugin-arg <arg>=<val>`.
    pub fn has_plugin_arg(&self, arg: &str) -> bool {
        (self.has_plugin_arg_fn)(arg.as_ptr(), arg.len())
    }

    /// The string value of `--plugin-arg <arg>=<val>`, or None if not set.
    pub fn get_plugin_arg(&self, arg: &str) -> Option<String> {
        let mut len =
            (self.get_plugin_arg_fn)(arg.as_ptr(), arg.len(), std::ptr::null_mut(), 0);
        loop {
            if len == usize::MAX {
                return None;
            }
            if len == 0 {
                return Some(String::new());
            }
            let mut buf = vec![0u8; len];
            let actual =
                (self.get_plugin_arg_fn)(arg.as_ptr(), arg.len(), buf.as_mut_ptr(), buf.len());
            if actual == usize::MAX {
                return None;
            }
            if actual <= buf.len() {
                buf.truncate(actual);
                return String::from_utf8(buf).ok();
            }
            len = actual;
        }
    }
}

extern "C" fn no_plugin_arg(_: *const u8, _: usize) -> bool {
    false
}

extern "C" fn no_get_plugin_arg(_: *const u8, _: usize, _: *mut u8, _: usize) -> usize {
    usize::MAX
}

static STUB_SERVICES: HostServices = HostServices {
    size: size_of::<HostServices>() as u32,
    version: 0,
    has_plugin_arg_fn: no_plugin_arg,
    registry: std::ptr::null(),
    text: &stub::TEXT,
    custom_fst: &stub::CUSTOM_FST,
    effects: &stub::EFFECTS,
    save: &stub::SAVE,
    messaging: &stub::MESSAGING,
    tasks: &stub::TASKS,
    render: &stub::RENDER,
    script: &stub::SCRIPT,
    ui: &stub::UI,
    time: &stub::TIME,
    fps: &stub::FPS,
    get_plugin_arg_fn: no_get_plugin_arg,
    hap_commands: &stub::HAP_COMMANDS,
    native_menu_settings: &stub::NATIVE_MENU_SETTINGS,
    mod_menu: &stub::MOD_MENU,
};

/// The services NAMS handed this plugin; before `nams_plugin_entry` every call does nothing.
pub fn host_services() -> &'static HostServices {
    SERVICES.get().unwrap_or(&STUB_SERVICES)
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
            let slice = unsafe { std::slice::from_raw_parts(name_ptr, name_len) };
            if slice == b"key" {
                let val = b"value123";
                if !buf.is_null() && cap >= val.len() {
                    unsafe {
                        std::ptr::copy_nonoverlapping(val.as_ptr(), buf, val.len());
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
