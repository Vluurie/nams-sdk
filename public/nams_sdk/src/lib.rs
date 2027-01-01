//! Plugin SDK for NAMS.
//!
//! A plugin is a `cdylib` that NAMS loads at startup. It declares itself with
//! [`plugin_config!`] and registers its callbacks on [`InitOptions`]. What NAMS offers
//! plugins at runtime is reached through [`services::host_services`].
//!
//! ```toml
//! [lib]
//! crate-type = ["cdylib"]
//! ```
//!
//! ```ignore
//! use nams_sdk::prelude::*;
//! use nams_sdk::threads::PluginLoad;
//! use nams_sdk::ui::sLogCtrlType;
//!
//! plugin_config!(env!("CARGO_PKG_NAME"), |options| {
//!     options.set_on_init(init);
//!     options.set_on_weapon_equipped(weapon_equipped);
//! });
//!
//! fn init(_load: &mut PluginLoad) {
//!     host_services()
//!         .text
//!         .register_tmd("MY_PLUGIN_WEAPON_EQUIPPED", "Weapon equipped");
//! }
//!
//! fn weapon_equipped(_weapon_id: i32) {
//!     host_services()
//!         .text
//!         .show_log("MY_PLUGIN_WEAPON_EQUIPPED", 240.0, sLogCtrlType::ItemObtained);
//! }
//! ```
//!
//! Plugins target Windows x64 (`x86_64-pc-windows-msvc`).

pub mod abi;
pub mod camera;
pub mod combat;
pub mod entities;
pub mod events;
pub mod hacking;
pub mod navigation;
pub mod physics;
pub mod plugin;
pub mod prelude;
pub mod rng;
pub mod services;
pub mod world;

pub mod types {
    pub use nierbindings::bindings::{
        Animation, App, BOOL, CRITICAL_SECTION, Effect, EnemyHacking, Event, FileRead, Font, Fw,
        GameGlobals, HANDLE, Hw, LPCRITICAL_SECTION, Managers, Math, OVERLAPPED, ObjReadSystem,
        Shader, UI, app, b32, cModel, c_char, criware, func_ptr, hap, job_manager, lib, mruby,
        online, steam, sys, void, zlib,
    };
}

pub mod animations {
    pub use nierbindings::bindings::Animation::Motion::MotionNodeFlags;
    pub use nierbindings::bindings::app::Enums::AnimationState;
    pub use nierbindings::gameext::animations::*;
}

pub mod audio {
    pub use nierbindings::bindings::cModel::Behavior::SoundEventFlags;
    pub use nierbindings::gameext::audio::*;
}

pub mod binary_files {
    pub use nierbindings::gameext::binary_files::*;
}

pub mod constants {
    pub use nierbindings::gameext::constants::*;
}

pub mod custom_action {
    pub use nierbindings::gameext::custom_action::*;
}

pub mod custom_behavior {
    pub use nierbindings::gameext::custom_behavior::*;
    pub use nierbindings::gameext::object::act_event;
    pub use nierbindings::gameext::object::act_event::*;
}

pub mod custom_class {
    pub use nierbindings::gameext::custom_class::*;
}

pub mod effects {
    pub use nierbindings::bindings::Effect::EffectContainerId;
    pub use nierbindings::gameext::effects::*;
}

pub mod enemy {
    pub use nierbindings::gameext::enemy::*;
}

pub mod event {
    pub use nierbindings::gameext::event::*;
}

pub mod extension {
    pub use nierbindings::gameext::extension::*;
}

pub mod file_system {
    pub use nierbindings::gameext::file_system::*;
}

pub mod hap {
    pub use nierbindings::bindings::hap::{CoreLanguage, EntityLayoutAction, Puid};
    pub use nierbindings::gameext::hap::*;
    pub use nierbindings::hap_command;
}

pub mod hw {
    pub use nierbindings::gameext::hw::*;
}

pub mod input {
    pub use nierbindings::bindings::cModel::CharaterController::{GamePadButton, MenuInputState};
    pub use nierbindings::bindings::cModel::MouseButton;
    pub use nierbindings::gameext::input::*;
}

pub mod items {
    pub use nierbindings::bindings::Hw::SaveData::{EPodProgram, EWeapon};
    pub use nierbindings::bindings::cModel::Behavior::BAB::EItemId;
    pub use nierbindings::gameext::inventory::*;
}

pub mod light_manager {
    pub use nierbindings::gameext::light_manager::*;
}

pub mod math {
    pub use nierbindings::bindings::Hw::{cVec3, cVec3Unaligned};
    pub use nierbindings::bindings::Math::{Matrix4x4f, cVec4};
    pub use nierbindings::gameext::math::*;
}

pub mod models {
    pub use nierbindings::gameext::models::*;
}

pub mod mruby {
    pub use nierbindings::gameext::mruby::*;
}

pub mod object {
    pub use nierbindings::gameext::object::*;
}

pub mod player {
    pub use nierbindings::gameext::player::*;
}

pub mod progress {
    pub use nierbindings::bindings::Fw::MainSceneState;
    pub use nierbindings::bindings::app::Enums::Difficulty;
    pub use nierbindings::gameext::progress::*;
}

pub mod quest {
    pub use nierbindings::bindings::app::QuestManager::{QuestID, QuestStateValue, QuestStats};
    pub use nierbindings::bindings::hap::QuestCategories::QuestCategory;
    pub use nierbindings::gameext::quest::*;
}

pub mod runtime {
    pub use nierbindings::gameext::runtime::*;
}

pub mod textures {
    pub use nierbindings::gameext::textures::*;
}

pub mod threads {
    pub use nierbindings::gameext::runtime::threads::*;
}

pub mod ui {
    pub use nierbindings::bindings::UI::MainMenuTabs::MainMenuTab;
    pub use nierbindings::bindings::UI::{
        Achievement_ALL, OptionId, UIDHeader, UIGroupMask, sLogCtrlType,
    };
    pub use nierbindings::gameext::ui::*;
}

pub use arc_swap;
#[doc(hidden)]
pub use ctor;
pub use events::{
    BackBufferView, CameraMode, CameraTickConfig, CanDamageEvent, CharacterInput,
    CharacterInputResult, CharacterKind, D3d11Frame, D3d12Frame, DamageEvent, DeathEvent,
    EnemyDamageEvent, ExpModifyEvent, FileEvent, FootstepEvent, FootstepFoot, FootstepKind,
    GraphicsBackend, HitEvent, ItemAcquireDecision, ItemAcquireEvent, ItemAcquireResult,
    ItemAcquireSource, MoneyChangeEvent, MoneyChangeSource, OnUpdateResult, PlayerDamageEvent,
    PresentFrame, ReadRgbaSink, ShaderCreate, ShaderCreateEvent, ShaderOverrideError,
    ShaderOverrideSink, ShaderStage, ShopCanTransactEvent, ShopMode, ShopTransactionDecision,
    ShopTransactionEvent, ShopTransactionResult, WndprocEvent,
};
pub use nierbindings::bindings::{BOOL, GameGlobals};
pub use nierbindings::gameext::runtime::game_state::hud_shown;
pub use nierbindings::gameext::{
    CWcharArrayExt, HashedStr, can_read_player_data, get_player, play_sound, play_sound_event,
    queue_main, spawn_entity_ex,
};
pub use nierbindings::rtti::ClassOf;
pub use nierbindings::{
    AsCString, CCharArrayExt, CStrPtr, NAMSToString, VTClass, game_globals, gameext, generics,
    hap_command, inventory, shared_state,
};
pub use plugin::InitOptions;
pub use services::graphics;
pub use services::signals;
pub use services::{
    AnimationStateEvent, CustomPlayerState, D3d12DrawAction, D3d12DrawCallbackDesc,
    D3d12DrawCallbackHandle, D3d12DrawView, D3d12PassView, D3d12RenderPass, D3d12RtInstanceInfo,
    D3d12RtTextureInfo, D3d12TargetView, D3d12TlasView, FrameCameraInfo, FrameStage,
    FrameTargetId, GraphicsCapabilities, GraphicsOverride, GraphicsOverrideDesc, PassAt, PassPoint,
    SaveProfileError, SignalEnvelope, SignalHandle, SignalTopic, StateAction, StateOverride,
    StateTransition, TransitionAction, material_name_hash, shader_bytecode_hash,
};
pub use tracing;
