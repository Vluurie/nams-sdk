use std::ffi::c_void;
use std::mem::size_of;

use crate::events::PresentFrame;

use super::{
    CustomFstApi, EffectsApi, FpsApi, HapCommandsApi, MessageFn, MessagingApi, ModMenuApi,
    ModMenuCardDesc, NativeMenuSettingsApi, RenderApi, RenderPassCallback, SaveApi, ScriptApi, ScriptFn,
    SettingsPageDesc, SettingsRowDesc, TaskApi, TextApi, TimeApi, UiApi, UiClassDesc,
    UiWidgetVTable,
};

extern "C" fn register_tmd(_: *const u8, _: usize, _: *const u8, _: usize) {}
extern "C" fn show_log(_: *const u8, _: usize, _: f32, _: u32) {}
extern "C" fn register_mcd_text(_: *const u8, _: usize, _: *const u8, _: usize, _: u32) {}

pub(super) static TEXT: TextApi = TextApi {
    size: size_of::<TextApi>() as u32,
    register_tmd,
    show_log,
    register_mcd_text,
};

extern "C" fn fst_register(_: *const u8, _: usize) -> u64 {
    0
}
extern "C" fn fst_unregister(_: u64) -> bool {
    false
}
extern "C" fn fst_create_slot() -> u64 {
    0
}
extern "C" fn fst_set_slot_path(_: u64, _: *const u8, _: usize) -> u64 {
    0
}
extern "C" fn fst_clear_slot(_: u64) -> bool {
    false
}

pub(super) static CUSTOM_FST: CustomFstApi = CustomFstApi {
    size: size_of::<CustomFstApi>() as u32,
    register: fst_register,
    unregister: fst_unregister,
    create_slot: fst_create_slot,
    set_slot_path: fst_set_slot_path,
    clear_slot: fst_clear_slot,
};

extern "C" fn flag(_: *const u8, _: usize) -> bool {
    false
}
extern "C" fn number(_: *const u8, _: usize, base: f32) -> f32 {
    base
}
extern "C" fn resource(_: *const u8, _: usize, _: *mut i32) -> bool {
    false
}
extern "C" fn resource_max(_: *const u8, _: usize, _: *mut i64) -> bool {
    false
}
extern "C" fn add_resource(_: *const u8, _: usize, _: f64) -> bool {
    false
}
extern "C" fn set_resource(_: *const u8, _: usize, _: f64) -> bool {
    false
}

pub(super) static EFFECTS: EffectsApi = EffectsApi {
    size: size_of::<EffectsApi>() as u32,
    flag,
    number,
    resource,
    resource_max,
    add_resource,
    set_resource,
};

extern "C" fn save_write(_: i32, _: *const u8, _: usize, _: u16, _: *const u8, _: usize) -> bool {
    false
}
extern "C" fn save_read(_: i32, _: *const u8, _: usize, _: u16, _: *mut u8, _: usize) -> usize {
    usize::MAX
}
extern "C" fn save_delete(_: i32, _: *const u8, _: usize) -> bool {
    false
}

pub(super) static SAVE: SaveApi = SaveApi {
    size: size_of::<SaveApi>() as u32,
    write: save_write,
    read: save_read,
    delete: save_delete,
};

extern "C" fn register_listener(
    _: *const u8,
    _: usize,
    _: *const u8,
    _: usize,
    _: MessageFn,
    _: extern "C" fn(*mut c_void),
    _: *mut c_void,
) -> bool {
    false
}
extern "C" fn unregister_listener(_: *const u8, _: usize, _: *const u8, _: usize) -> bool {
    false
}
extern "C" fn dispatch(
    _: *const u8,
    _: usize,
    _: u32,
    _: *const u8,
    _: usize,
    _: *const u8,
    _: usize,
) -> u32 {
    0
}

pub(super) static MESSAGING: MessagingApi = MessagingApi {
    size: size_of::<MessagingApi>() as u32,
    register_listener,
    dispatch,
    unregister_listener,
};

extern "C" fn add_task(
    _: extern "C" fn(*mut c_void),
    _: extern "C" fn(*mut c_void),
    _: *mut c_void,
) -> bool {
    false
}
extern "C" fn add_render_task(
    _: extern "C" fn(*mut c_void, *const PresentFrame),
    _: extern "C" fn(*mut c_void),
    _: *mut c_void,
) -> u32 {
    2
}

pub(super) static TASKS: TaskApi = TaskApi {
    size: size_of::<TaskApi>() as u32,
    add_task,
    add_render_task,
};

extern "C" fn register_render_pass(
    _: *const u8,
    _: usize,
    _: u8,
    _: u8,
    _: u32,
    _: RenderPassCallback,
    _: extern "C" fn(*mut c_void),
    _: *mut c_void,
) -> u32 {
    0
}
extern "C" fn unregister_render_pass(_: *const u8, _: usize, _: u32) -> bool {
    false
}

pub(super) static RENDER: RenderApi = RenderApi {
    size: size_of::<RenderApi>() as u32,
    register_render_pass,
    unregister_render_pass,
};

extern "C" fn register_module_function(
    _: *const u8,
    _: usize,
    _: *const u8,
    _: usize,
    _: *const u8,
    _: usize,
    _: u32,
    _: ScriptFn,
    _: extern "C" fn(*mut c_void),
    _: *mut c_void,
) -> bool {
    false
}

extern "C" fn unregister_module_function(
    _: *const u8,
    _: usize,
    _: *const u8,
    _: usize,
    _: *const u8,
    _: usize,
) -> bool {
    false
}

pub(super) static SCRIPT: ScriptApi = ScriptApi {
    size: size_of::<ScriptApi>() as u32,
    register_module_function,
    unregister_module_function,
};

extern "C" fn register_class(_: *const UiClassDesc) -> u32 {
    0
}
extern "C" fn show(_: u32, _: *mut c_void, _: *const UiWidgetVTable) -> u32 {
    0
}
extern "C" fn update(
    _: u32,
    _: *mut c_void,
    _: extern "C" fn(*mut c_void, *mut c_void) -> u32,
    _: extern "C" fn(*mut c_void),
) -> bool {
    false
}
extern "C" fn is_open(_: u32) -> bool {
    false
}
extern "C" fn close(_: u32) {}

pub(super) static UI: UiApi = UiApi {
    size: size_of::<UiApi>() as u32,
    register_class,
    show,
    update,
    is_open,
    close,
};

extern "C" fn set_timescale(_: f32) {}
extern "C" fn get_timescale() -> f32 {
    1.0
}
extern "C" fn is_deterministic() -> bool {
    false
}

pub(super) static TIME: TimeApi = TimeApi {
    size: size_of::<TimeApi>() as u32,
    set_timescale,
    get_timescale,
    is_deterministic,
};

extern "C" fn set_target_fps(_: f32) {}
extern "C" fn get_target_fps() -> f32 {
    60.0
}
extern "C" fn is_uncapped() -> bool {
    false
}

pub(super) static FPS: FpsApi = FpsApi {
    size: size_of::<FpsApi>() as u32,
    set_target_fps,
    get_target_fps,
    is_uncapped,
};

extern "C" fn register_hap_command(_: *const u8, _: usize, _: *const u8, _: usize, _: *const ()) -> bool {
    false
}

pub(super) static HAP_COMMANDS: HapCommandsApi = HapCommandsApi {
    size: size_of::<HapCommandsApi>() as u32,
    register_fn: register_hap_command,
};

extern "C" fn create_settings_page(_: *const u8, _: usize, _: *const SettingsPageDesc) -> u32 {
    0
}
extern "C" fn add_settings_row(_: *const u8, _: usize, _: u32, _: *const SettingsRowDesc) -> bool {
    false
}
extern "C" fn show_settings_page(_: *const u8, _: usize, _: u32, _: u32) -> bool {
    false
}

pub(super) static NATIVE_MENU_SETTINGS: NativeMenuSettingsApi = NativeMenuSettingsApi {
    size: size_of::<NativeMenuSettingsApi>() as u32,
    create_page: create_settings_page,
    add_row: add_settings_row,
    show_page: show_settings_page,
};

extern "C" fn add_card(_: *const u8, _: usize, _: *const ModMenuCardDesc) -> bool {
    false
}

pub(super) static MOD_MENU: ModMenuApi = ModMenuApi {
    size: size_of::<ModMenuApi>() as u32,
    add: add_card,
};
