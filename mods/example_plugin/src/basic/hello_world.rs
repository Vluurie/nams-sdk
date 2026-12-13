//! Minimal starter example: logging, mod folder paths, and showing a HUD notification.
//!
//! How to try it:
//! - Call `basic::hello_world::on_init(load)` from your `set_on_init` callback.
//! - Register `options.set_pre_update(basic::hello_world::on_pre_update)` in `plugin_config!`.
//!
//! Output appears in `logs/<plugin_name>.log` and as an on-screen HUD notification once gameplay
//! and the HUD are active.

use std::sync::atomic::{AtomicBool, Ordering};

use nams_sdk::abi::mod_info;
use nams_sdk::events::OnUpdateResult;
use nams_sdk::services::host_services;
use nams_sdk::tracing::info;
use nierbindings::bindings::UI::sLogCtrlType;
use nierbindings::gameext::runtime::game_state::{can_read_player_data, hud_shown};
use nierbindings::gameext::threads::{PluginLoad, Scene};

/// Unique key for our HUD text entry. Prefix keys with your plugin name so mods never collide.
const LOG_ID: &str = "EXAMPLE_HELLO_WORLD_LOADED";

static SHOWN: AtomicBool = AtomicBool::new(false);

/// Runs once at startup when NAMS initializes plugins.
pub fn on_init(_load: &mut PluginLoad) {
    // Register a text string under `LOG_ID` so `show_log` can display it on the HUD later.
    host_services()
        .text
        .register_tmd(LOG_ID, "Hello from example_plugin!");

    // `mod_info()` gives the paths to your mod folder (next to `mod.toml`) and its config folder.
    if let Some(info) = mod_info() {
        info!("mod folder: {:?}", info.mod_dir());
        info!("config folder: {:?}", info.config_dir());
    }
}

/// Runs once per frame on the scene thread; waits until a playable phase and HUD are active before
/// showing the welcome notification once.
pub fn on_pre_update(_scene: &mut Scene) -> OnUpdateResult {
    if !can_read_player_data() || !hud_shown() {
        return OnUpdateResult::Normal;
    }

    if !SHOWN.swap(true, Ordering::Relaxed) {
        info!("gameplay active, showing hello_world HUD notification");
        // Show the registered HUD notification for 240 frames (4 seconds at 60 fps).
        host_services()
            .text
            .show_log(LOG_ID, 240.0, sLogCtrlType::QuestNotificationMaybe);
    }

    OnUpdateResult::Normal
}
