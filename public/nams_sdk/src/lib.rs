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
//! use nierbindings::bindings::UI::sLogCtrlType;
//! use nierbindings::gameext::threads::PluginLoad;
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
pub use plugin::InitOptions;
pub use services::signals;
pub use services::{
    AnimationStateEvent, CustomPlayerState, SaveProfileError, SignalEnvelope, SignalHandle,
    SignalTopic, StateAction, StateOverride, StateTransition, TransitionAction,
};
pub use tracing;
