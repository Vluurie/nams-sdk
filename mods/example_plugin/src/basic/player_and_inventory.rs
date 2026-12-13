//! Reading and changing player state, inventory items, gold, EXP, audio, and phases.
//!
//! What it does once enabled:
//! - Hands the player 3 Small Recovery items, 500 G, and 100 EXP once gameplay becomes active.
//! - Plays an item-pickup sound and shows a HUD log message.
//! - Gently regenerates 5% of max HP every 120 frames (2 seconds at 60 fps).
//!
//! How to try it:
//! - Call `basic::player_and_inventory::on_init(load)` inside `set_on_init`.
//! - Register `options.set_pre_update(basic::player_and_inventory::on_pre_update)`.

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use nams_sdk::events::OnUpdateResult;
use nams_sdk::services::host_services;
use nams_sdk::tracing::info;
use nierbindings::bindings::UI::sLogCtrlType;
use nierbindings::bindings::cModel::Behavior::SoundEventFlags;
use nierbindings::gameext::inventory::items::{add_exp, add_gold, item_manager};
use nierbindings::gameext::progress::phase::PhaseRef;
use nierbindings::gameext::threads::{PluginLoad, Scene};
use nierbindings::gameext::{can_read_player_data, get_player, play_sound_event};

const WELCOME_MSG: &str = "EXAMPLE_PLAYER_WELCOME";
const REGEN_INTERVAL_FRAMES: u32 = 120;

// Use atomics for shared plugin state instead of locks (`Mutex`/`RwLock`).
static STARTER_GIVEN: AtomicBool = AtomicBool::new(false);
static FRAME_COUNTER: AtomicU32 = AtomicU32::new(0);

pub fn on_init(_load: &mut PluginLoad) {
    host_services()
        .text
        .register_tmd(WELCOME_MSG, "Received starter supplies and 500 G");
}

/// Runs once per frame on the scene thread before entities update.
/// The `&mut Scene` token proves we are on the scene thread and safe to read/write scene state.
pub fn on_pre_update(scene: &mut Scene) -> OnUpdateResult {
    // Wait until a playable phase is active (skip title screen, loading screens, and teardown).
    if !can_read_player_data() {
        return OnUpdateResult::Normal;
    }

    // Always resolve the player fresh each frame — never store a `&mut Pl0000` across frames.
    let Some(player) = get_player() else {
        return OnUpdateResult::Normal;
    };

    if !STARTER_GIVEN.swap(true, Ordering::Relaxed) {
        // `PhaseRef::current(scene)` borrows the current phase safely using the scene token.
        let phase = PhaseRef::current(scene);
        info!(
            "entering phase {} ({}) at {:?}",
            phase.group(),
            phase.subphase_name(),
            player.get_pos()
        );

        // Give items by internal item name, add gold/EXP, play a sound, and notify the HUD.
        item_manager().add_item_by_name(c"item_rec_S", 3);
        add_gold(500);
        add_exp(100);
        play_sound_event(
            c"core_se_sys_item_get",
            SoundEventFlags::SOUND_EVENT_FLAG_NONE,
        );
        host_services()
            .text
            .show_log(WELCOME_MSG, 240.0, sLogCtrlType::ItemObtained);
    }

    // Simple periodic HP regeneration: 5% of max HP every 120 frames while alive and injured.
    let frame = FRAME_COUNTER.fetch_add(1, Ordering::Relaxed) + 1;
    if frame % REGEN_INTERVAL_FRAMES == 0 {
        let hp = player.health();
        let max_hp = player.get_max_health();
        if hp > 0 && hp < max_hp {
            player.heal((max_hp / 20).max(1));
        }
    }

    // Returning `Normal` lets the frame update and render as usual.
    OnUpdateResult::Normal
}
