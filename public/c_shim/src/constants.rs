use std::mem::{align_of, size_of};

use nams_sdk::events::CharacterInputResult;
use nams_sdk::math::{Matrix4x4f, cVec3, cVec4};
use nams_sdk::services::signals::{
    AccessPointSignal, AchievementSignal, BackToTitleSignal, DifficultyChangedSignal, EndingSignal,
    HapSignalEvent, LanguageChangedSignal, PauseSignal, QuestStateSignal, SaveSlotSignal,
    ScenarioFlagSignal, ScenarioVarSignal, SceneStateSignal, SessionLaunchSignal, ShopStockSignal,
    SignalPayload,
};
use nams_sdk::services::{
    CustomFstApi, EffectsApi, FpsApi, FrameStage, GraphicsApi, HapCommandsApi, MessagingApi,
    ModMenuApi, ModMenuTextDesc, NativeMenuSettingsApi, PassAt, PlayerStatesApi, RenderApi,
    SaveApi, ScriptApi, Service, ServiceId, SignalsApi, TaskApi, TextApi, TimeApi, UiApi,
    UiClassDesc, UiWidgetVTable,
};

pub const NAMS_C_SDK_BRIDGE_VERSION: u32 = 1;

pub const NAMS_C_LOG_ERROR: u32 = 0;
pub const NAMS_C_LOG_WARN: u32 = 1;
pub const NAMS_C_LOG_INFO: u32 = 2;
pub const NAMS_C_LOG_DEBUG: u32 = 3;
pub const NAMS_C_LOG_TRACE: u32 = 4;

pub const NAMS_SERVICE_ID_TEXT: u32 = 1;
pub const NAMS_SERVICE_ID_CUSTOM_FST: u32 = 2;
pub const NAMS_SERVICE_ID_EFFECTS: u32 = 3;
pub const NAMS_SERVICE_ID_SAVE: u32 = 4;
pub const NAMS_SERVICE_ID_MESSAGING: u32 = 5;
pub const NAMS_SERVICE_ID_TASKS: u32 = 6;
pub const NAMS_SERVICE_ID_RENDER: u32 = 7;
pub const NAMS_SERVICE_ID_SCRIPT: u32 = 8;
pub const NAMS_SERVICE_ID_UI: u32 = 9;
pub const NAMS_SERVICE_ID_TIME: u32 = 10;
pub const NAMS_SERVICE_ID_FPS: u32 = 11;
pub const NAMS_SERVICE_ID_HAP_COMMANDS: u32 = 12;
pub const NAMS_SERVICE_ID_NATIVE_MENU_SETTINGS: u32 = 13;
pub const NAMS_SERVICE_ID_MOD_MENU: u32 = 14;
pub const NAMS_SERVICE_ID_PLAYER_STATES: u32 = 15;
pub const NAMS_SERVICE_ID_SIGNALS: u32 = 16;
pub const NAMS_SERVICE_ID_GRAPHICS: u32 = 17;

pub const NAMS_SERVICE_VERSION_TEXT: u32 = 1;
pub const NAMS_SERVICE_VERSION_CUSTOM_FST: u32 = 1;
pub const NAMS_SERVICE_VERSION_EFFECTS: u32 = 1;
pub const NAMS_SERVICE_VERSION_SAVE: u32 = 1;
pub const NAMS_SERVICE_VERSION_MESSAGING: u32 = 1;
pub const NAMS_SERVICE_VERSION_TASKS: u32 = 1;
pub const NAMS_SERVICE_VERSION_RENDER: u32 = 1;
pub const NAMS_SERVICE_VERSION_SCRIPT: u32 = 1;
pub const NAMS_SERVICE_VERSION_UI: u32 = 1;
pub const NAMS_SERVICE_VERSION_TIME: u32 = 1;
pub const NAMS_SERVICE_VERSION_FPS: u32 = 1;
pub const NAMS_SERVICE_VERSION_HAP_COMMANDS: u32 = 1;
pub const NAMS_SERVICE_VERSION_NATIVE_MENU_SETTINGS: u32 = 1;
pub const NAMS_SERVICE_VERSION_MOD_MENU: u32 = 1;
pub const NAMS_SERVICE_VERSION_PLAYER_STATES: u32 = 1;
pub const NAMS_SERVICE_VERSION_SIGNALS: u32 = 1;
pub const NAMS_SERVICE_VERSION_GRAPHICS: u32 = 1;

pub const NAMS_CHARACTER_INPUT_NORMAL: u32 = 0;
pub const NAMS_CHARACTER_INPUT_SKIP_MOUSE: u32 = 1;
pub const NAMS_CHARACTER_INPUT_SKIP_KEYBOARD: u32 = 2;
pub const NAMS_CHARACTER_INPUT_SKIP_GAMEPAD: u32 = 4;

pub const NAMS_SIGNAL_HANDLE_INVALID: u64 = 0;

pub const NAMS_RENDER_TASK_OK: u32 = 0;
pub const NAMS_RENDER_TASK_UNSUPPORTED_BACKEND: u32 = 1;
pub const NAMS_RENDER_TASK_UNAVAILABLE: u32 = 2;
pub const NAMS_RENDER_TASK_QUEUE_FULL: u32 = 3;
pub const NAMS_RENDER_TASK_CANCELLED: u32 = 4;

pub const NAMS_UI_LOAD_DONE: u32 = 0;
pub const NAMS_UI_LOAD_RETRY: u32 = 1;
pub const NAMS_UI_LOAD_CLOSE: u32 = 2;
pub const NAMS_UI_TICK_KEEP: u32 = 0;
pub const NAMS_UI_TICK_CLOSE: u32 = 1;
pub const NAMS_UI_UPDATE_OK: u32 = 0;
pub const NAMS_UI_UPDATE_CLOSE: u32 = 1;

pub const NAMS_MOD_MENU_LANG_JP: usize = 0;
pub const NAMS_MOD_MENU_LANG_US: usize = 1;
pub const NAMS_MOD_MENU_LANG_FR: usize = 2;
pub const NAMS_MOD_MENU_LANG_IT: usize = 3;
pub const NAMS_MOD_MENU_LANG_DE: usize = 4;
pub const NAMS_MOD_MENU_LANG_ES: usize = 5;
pub const NAMS_MOD_MENU_LANG_KR: usize = 6;
pub const NAMS_MOD_MENU_LANG_CN: usize = 7;
pub const NAMS_MOD_MENU_LANG_TW: usize = 8;

pub const NAMS_DEFAULT_FONT_ID: u32 = u32::MAX;
pub const NAMS_UAV_BARRIER_ALL: u32 = u32::MAX;
pub const NAMS_ITEM_ID_INVALID: u32 = u32::MAX;

pub const NAMS_RAYCAST_STATIC: u32 = 1;
pub const NAMS_RAYCAST_DYNAMIC: u32 = 2;

pub const NAMS_QUEST_STATE_SIGNAL_SCHEMA_HASH: u64 = 0xc877_f064_6970_747a;
pub const NAMS_SCENE_STATE_SIGNAL_SCHEMA_HASH: u64 = 0x759a_784a_a61a_5250;
pub const NAMS_SCENARIO_FLAG_SIGNAL_SCHEMA_HASH: u64 = 0xcbff_4be0_02d8_d03f;
pub const NAMS_SCENARIO_VAR_SIGNAL_SCHEMA_HASH: u64 = 0x1007_9041_9c09_bcfa;
pub const NAMS_HAP_SIGNAL_EVENT_SCHEMA_HASH: u64 = 0x7e1f_6eac_2938_fc32;
pub const NAMS_ACCESS_POINT_SIGNAL_SCHEMA_HASH: u64 = 0x98b3_4964_a7e4_e52f;
pub const NAMS_ENDING_SIGNAL_SCHEMA_HASH: u64 = 0xb59f_07d8_1c8e_6cbe;
pub const NAMS_ACHIEVEMENT_SIGNAL_SCHEMA_HASH: u64 = 0x8630_17b0_30c5_8f62;
pub const NAMS_SESSION_LAUNCH_SIGNAL_SCHEMA_HASH: u64 = 0x46d2_1515_1600_9d9a;
pub const NAMS_BACK_TO_TITLE_SIGNAL_SCHEMA_HASH: u64 = 0xb13e_8386_b551_33eb;
pub const NAMS_SAVE_SLOT_SIGNAL_SCHEMA_HASH: u64 = 0xd696_b3c2_f047_a41c;
pub const NAMS_PAUSE_SIGNAL_SCHEMA_HASH: u64 = 0x6384_f327_4def_4fb5;
pub const NAMS_DIFFICULTY_CHANGED_SIGNAL_SCHEMA_HASH: u64 = 0x44cf_b283_7a2e_aaa2;
pub const NAMS_SHOP_STOCK_SIGNAL_SCHEMA_HASH: u64 = 0x872f_8fff_6bdf_23d5;
pub const NAMS_LANGUAGE_CHANGED_SIGNAL_SCHEMA_HASH: u64 = 0x8a89_46ae_fdc2_57b1;

const _: () = assert!(NAMS_QUEST_STATE_SIGNAL_SCHEMA_HASH == QuestStateSignal::SCHEMA_HASH);
const _: () = assert!(NAMS_SCENE_STATE_SIGNAL_SCHEMA_HASH == SceneStateSignal::SCHEMA_HASH);
const _: () = assert!(NAMS_SCENARIO_FLAG_SIGNAL_SCHEMA_HASH == ScenarioFlagSignal::SCHEMA_HASH);
const _: () = assert!(NAMS_SCENARIO_VAR_SIGNAL_SCHEMA_HASH == ScenarioVarSignal::SCHEMA_HASH);
const _: () = assert!(NAMS_HAP_SIGNAL_EVENT_SCHEMA_HASH == HapSignalEvent::SCHEMA_HASH);
const _: () = assert!(NAMS_ACCESS_POINT_SIGNAL_SCHEMA_HASH == AccessPointSignal::SCHEMA_HASH);
const _: () = assert!(NAMS_ENDING_SIGNAL_SCHEMA_HASH == EndingSignal::SCHEMA_HASH);
const _: () = assert!(NAMS_ACHIEVEMENT_SIGNAL_SCHEMA_HASH == AchievementSignal::SCHEMA_HASH);
const _: () = assert!(NAMS_SESSION_LAUNCH_SIGNAL_SCHEMA_HASH == SessionLaunchSignal::SCHEMA_HASH);
const _: () = assert!(NAMS_BACK_TO_TITLE_SIGNAL_SCHEMA_HASH == BackToTitleSignal::SCHEMA_HASH);
const _: () = assert!(NAMS_SAVE_SLOT_SIGNAL_SCHEMA_HASH == SaveSlotSignal::SCHEMA_HASH);
const _: () = assert!(NAMS_PAUSE_SIGNAL_SCHEMA_HASH == PauseSignal::SCHEMA_HASH);
const _: () =
    assert!(NAMS_DIFFICULTY_CHANGED_SIGNAL_SCHEMA_HASH == DifficultyChangedSignal::SCHEMA_HASH);
const _: () = assert!(NAMS_SHOP_STOCK_SIGNAL_SCHEMA_HASH == ShopStockSignal::SCHEMA_HASH);
const _: () =
    assert!(NAMS_LANGUAGE_CHANGED_SIGNAL_SCHEMA_HASH == LanguageChangedSignal::SCHEMA_HASH);

pub const NAMS_STAGE_DEPTH_PREPASS_BEFORE_SLOT: u8 = 0x25;
pub const NAMS_STAGE_DEPTH_PREPASS_BEFORE_POINT: u8 = 0;
pub const NAMS_STAGE_DEPTH_PREPASS_AFTER_SLOT: u8 = 0x29;
pub const NAMS_STAGE_DEPTH_PREPASS_AFTER_POINT: u8 = 2;
pub const NAMS_STAGE_SHADOWS_BEFORE_SLOT: u8 = 0x2d;
pub const NAMS_STAGE_SHADOWS_BEFORE_POINT: u8 = 0;
pub const NAMS_STAGE_SHADOWS_AFTER_SLOT: u8 = 0x46;
pub const NAMS_STAGE_SHADOWS_AFTER_POINT: u8 = 0;
pub const NAMS_STAGE_SSAO_BEFORE_SLOT: u8 = 0x46;
pub const NAMS_STAGE_SSAO_BEFORE_POINT: u8 = 0;
pub const NAMS_STAGE_SSAO_AFTER_SLOT: u8 = 0x46;
pub const NAMS_STAGE_SSAO_AFTER_POINT: u8 = 2;
pub const NAMS_STAGE_OPAQUE_MESHES_BEFORE_SLOT: u8 = 0x4c;
pub const NAMS_STAGE_OPAQUE_MESHES_BEFORE_POINT: u8 = 0;
pub const NAMS_STAGE_OPAQUE_MESHES_AFTER_SLOT: u8 = 0x4f;
pub const NAMS_STAGE_OPAQUE_MESHES_AFTER_POINT: u8 = 2;
pub const NAMS_STAGE_ALPHA_MESHES_BEFORE_SLOT: u8 = 0x55;
pub const NAMS_STAGE_ALPHA_MESHES_BEFORE_POINT: u8 = 0;
pub const NAMS_STAGE_ALPHA_MESHES_AFTER_SLOT: u8 = 0x55;
pub const NAMS_STAGE_ALPHA_MESHES_AFTER_POINT: u8 = 2;
pub const NAMS_STAGE_ANTI_ALIASING_BEFORE_SLOT: u8 = 0x58;
pub const NAMS_STAGE_ANTI_ALIASING_BEFORE_POINT: u8 = 2;
pub const NAMS_STAGE_ANTI_ALIASING_AFTER_SLOT: u8 = 0x59;
pub const NAMS_STAGE_ANTI_ALIASING_AFTER_POINT: u8 = 2;
pub const NAMS_STAGE_FILTERS_BEFORE_SLOT: u8 = 0x60;
pub const NAMS_STAGE_FILTERS_BEFORE_POINT: u8 = 2;
pub const NAMS_STAGE_FILTERS_AFTER_SLOT: u8 = 0x61;
pub const NAMS_STAGE_FILTERS_AFTER_POINT: u8 = 2;
pub const NAMS_STAGE_TONE_MAP_BEFORE_SLOT: u8 = 0x63;
pub const NAMS_STAGE_TONE_MAP_BEFORE_POINT: u8 = 2;
pub const NAMS_STAGE_TONE_MAP_AFTER_SLOT: u8 = 0x64;
pub const NAMS_STAGE_TONE_MAP_AFTER_POINT: u8 = 2;
pub const NAMS_STAGE_UI_BEFORE_SLOT: u8 = 0x67;
pub const NAMS_STAGE_UI_BEFORE_POINT: u8 = 2;
pub const NAMS_STAGE_UI_AFTER_SLOT: u8 = 0x6b;
pub const NAMS_STAGE_UI_AFTER_POINT: u8 = 2;

const _: () = assert!(NAMS_SERVICE_ID_TEXT == ServiceId::TEXT.0);
const _: () = assert!(NAMS_SERVICE_ID_CUSTOM_FST == ServiceId::CUSTOM_FST.0);
const _: () = assert!(NAMS_SERVICE_ID_EFFECTS == ServiceId::EFFECTS.0);
const _: () = assert!(NAMS_SERVICE_ID_SAVE == ServiceId::SAVE.0);
const _: () = assert!(NAMS_SERVICE_ID_MESSAGING == ServiceId::MESSAGING.0);
const _: () = assert!(NAMS_SERVICE_ID_TASKS == ServiceId::TASKS.0);
const _: () = assert!(NAMS_SERVICE_ID_RENDER == ServiceId::RENDER.0);
const _: () = assert!(NAMS_SERVICE_ID_SCRIPT == ServiceId::SCRIPT.0);
const _: () = assert!(NAMS_SERVICE_ID_UI == ServiceId::UI.0);
const _: () = assert!(NAMS_SERVICE_ID_TIME == ServiceId::TIME.0);
const _: () = assert!(NAMS_SERVICE_ID_FPS == ServiceId::FPS.0);
const _: () = assert!(NAMS_SERVICE_ID_HAP_COMMANDS == ServiceId::HAP_COMMANDS.0);
const _: () = assert!(NAMS_SERVICE_ID_NATIVE_MENU_SETTINGS == ServiceId::NATIVE_MENU_SETTINGS.0);
const _: () = assert!(NAMS_SERVICE_ID_MOD_MENU == ServiceId::MOD_MENU.0);
const _: () = assert!(NAMS_SERVICE_ID_PLAYER_STATES == ServiceId::PLAYER_STATES.0);
const _: () = assert!(NAMS_SERVICE_ID_SIGNALS == ServiceId::SIGNALS.0);
const _: () = assert!(NAMS_SERVICE_ID_GRAPHICS == ServiceId::GRAPHICS.0);

const _: () = assert!(NAMS_SERVICE_VERSION_TEXT == TextApi::VERSION);
const _: () = assert!(NAMS_SERVICE_VERSION_CUSTOM_FST == CustomFstApi::VERSION);
const _: () = assert!(NAMS_SERVICE_VERSION_EFFECTS == EffectsApi::VERSION);
const _: () = assert!(NAMS_SERVICE_VERSION_SAVE == SaveApi::VERSION);
const _: () = assert!(NAMS_SERVICE_VERSION_MESSAGING == MessagingApi::VERSION);
const _: () = assert!(NAMS_SERVICE_VERSION_TASKS == TaskApi::VERSION);
const _: () = assert!(NAMS_SERVICE_VERSION_RENDER == RenderApi::VERSION);
const _: () = assert!(NAMS_SERVICE_VERSION_SCRIPT == ScriptApi::VERSION);
const _: () = assert!(NAMS_SERVICE_VERSION_UI == UiApi::VERSION);
const _: () = assert!(NAMS_SERVICE_VERSION_TIME == TimeApi::VERSION);
const _: () = assert!(NAMS_SERVICE_VERSION_FPS == FpsApi::VERSION);
const _: () = assert!(NAMS_SERVICE_VERSION_HAP_COMMANDS == HapCommandsApi::VERSION);
const _: () =
    assert!(NAMS_SERVICE_VERSION_NATIVE_MENU_SETTINGS == NativeMenuSettingsApi::VERSION);
const _: () = assert!(NAMS_SERVICE_VERSION_MOD_MENU == ModMenuApi::VERSION);
const _: () = assert!(NAMS_SERVICE_VERSION_PLAYER_STATES == PlayerStatesApi::VERSION);
const _: () = assert!(NAMS_SERVICE_VERSION_SIGNALS == SignalsApi::VERSION);
const _: () = assert!(NAMS_SERVICE_VERSION_GRAPHICS == GraphicsApi::VERSION);

const _: () = assert!(NAMS_CHARACTER_INPUT_NORMAL == CharacterInputResult::NORMAL.raw());
const _: () =
    assert!(NAMS_CHARACTER_INPUT_SKIP_MOUSE == CharacterInputResult::SKIP_MOUSE_INPUT.raw());
const _: () =
    assert!(NAMS_CHARACTER_INPUT_SKIP_KEYBOARD == CharacterInputResult::SKIP_KEYBOARD_INPUT.raw());
const _: () =
    assert!(NAMS_CHARACTER_INPUT_SKIP_GAMEPAD == CharacterInputResult::SKIP_GAMEPAD_INPUT.raw());

const _: () = assert!(size_of::<UiClassDesc>() == 56);
const _: () = assert!(size_of::<UiWidgetVTable>() == 32);
const _: () = assert!(size_of::<UiApi>() == 48);
const _: () = assert!(size_of::<cVec3>() == 16);
const _: () = assert!(align_of::<cVec3>() == 16);
const _: () = assert!(size_of::<cVec4>() == 16);
const _: () = assert!(align_of::<cVec4>() == 16);
const _: () = assert!(size_of::<Matrix4x4f>() == 64);
const _: () = assert!(align_of::<Matrix4x4f>() == 16);
const _: () = assert!(size_of::<ModMenuTextDesc>() == 144);

const _: () = {
    let s = PassAt::Before(FrameStage::DepthPrepass).slot();
    assert!(s.0 == NAMS_STAGE_DEPTH_PREPASS_BEFORE_SLOT);
    assert!(s.1 as u8 == NAMS_STAGE_DEPTH_PREPASS_BEFORE_POINT);
    let s = PassAt::After(FrameStage::DepthPrepass).slot();
    assert!(s.0 == NAMS_STAGE_DEPTH_PREPASS_AFTER_SLOT);
    assert!(s.1 as u8 == NAMS_STAGE_DEPTH_PREPASS_AFTER_POINT);
    let s = PassAt::Before(FrameStage::Shadows).slot();
    assert!(s.0 == NAMS_STAGE_SHADOWS_BEFORE_SLOT);
    assert!(s.1 as u8 == NAMS_STAGE_SHADOWS_BEFORE_POINT);
    let s = PassAt::After(FrameStage::Shadows).slot();
    assert!(s.0 == NAMS_STAGE_SHADOWS_AFTER_SLOT);
    assert!(s.1 as u8 == NAMS_STAGE_SHADOWS_AFTER_POINT);
    let s = PassAt::Before(FrameStage::Ssao).slot();
    assert!(s.0 == NAMS_STAGE_SSAO_BEFORE_SLOT);
    assert!(s.1 as u8 == NAMS_STAGE_SSAO_BEFORE_POINT);
    let s = PassAt::After(FrameStage::Ssao).slot();
    assert!(s.0 == NAMS_STAGE_SSAO_AFTER_SLOT);
    assert!(s.1 as u8 == NAMS_STAGE_SSAO_AFTER_POINT);
    let s = PassAt::Before(FrameStage::OpaqueMeshes).slot();
    assert!(s.0 == NAMS_STAGE_OPAQUE_MESHES_BEFORE_SLOT);
    assert!(s.1 as u8 == NAMS_STAGE_OPAQUE_MESHES_BEFORE_POINT);
    let s = PassAt::After(FrameStage::OpaqueMeshes).slot();
    assert!(s.0 == NAMS_STAGE_OPAQUE_MESHES_AFTER_SLOT);
    assert!(s.1 as u8 == NAMS_STAGE_OPAQUE_MESHES_AFTER_POINT);
    let s = PassAt::Before(FrameStage::AlphaMeshes).slot();
    assert!(s.0 == NAMS_STAGE_ALPHA_MESHES_BEFORE_SLOT);
    assert!(s.1 as u8 == NAMS_STAGE_ALPHA_MESHES_BEFORE_POINT);
    let s = PassAt::After(FrameStage::AlphaMeshes).slot();
    assert!(s.0 == NAMS_STAGE_ALPHA_MESHES_AFTER_SLOT);
    assert!(s.1 as u8 == NAMS_STAGE_ALPHA_MESHES_AFTER_POINT);
    let s = PassAt::Before(FrameStage::AntiAliasing).slot();
    assert!(s.0 == NAMS_STAGE_ANTI_ALIASING_BEFORE_SLOT);
    assert!(s.1 as u8 == NAMS_STAGE_ANTI_ALIASING_BEFORE_POINT);
    let s = PassAt::After(FrameStage::AntiAliasing).slot();
    assert!(s.0 == NAMS_STAGE_ANTI_ALIASING_AFTER_SLOT);
    assert!(s.1 as u8 == NAMS_STAGE_ANTI_ALIASING_AFTER_POINT);
    let s = PassAt::Before(FrameStage::Filters).slot();
    assert!(s.0 == NAMS_STAGE_FILTERS_BEFORE_SLOT);
    assert!(s.1 as u8 == NAMS_STAGE_FILTERS_BEFORE_POINT);
    let s = PassAt::After(FrameStage::Filters).slot();
    assert!(s.0 == NAMS_STAGE_FILTERS_AFTER_SLOT);
    assert!(s.1 as u8 == NAMS_STAGE_FILTERS_AFTER_POINT);
    let s = PassAt::Before(FrameStage::ToneMap).slot();
    assert!(s.0 == NAMS_STAGE_TONE_MAP_BEFORE_SLOT);
    assert!(s.1 as u8 == NAMS_STAGE_TONE_MAP_BEFORE_POINT);
    let s = PassAt::After(FrameStage::ToneMap).slot();
    assert!(s.0 == NAMS_STAGE_TONE_MAP_AFTER_SLOT);
    assert!(s.1 as u8 == NAMS_STAGE_TONE_MAP_AFTER_POINT);
    let s = PassAt::Before(FrameStage::Ui).slot();
    assert!(s.0 == NAMS_STAGE_UI_BEFORE_SLOT);
    assert!(s.1 as u8 == NAMS_STAGE_UI_BEFORE_POINT);
    let s = PassAt::After(FrameStage::Ui).slot();
    assert!(s.0 == NAMS_STAGE_UI_AFTER_SLOT);
    assert!(s.1 as u8 == NAMS_STAGE_UI_AFTER_POINT);
};
