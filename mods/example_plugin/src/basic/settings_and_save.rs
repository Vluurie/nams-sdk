//! Adding native in-game Options menu settings and persisting them per save slot.
//!
//! Demonstrates:
//! - Building an options page with a toggle, a slider, and a multi-choice list (`SettingsPage`).
//! - Saving and loading plugin-owned bytes alongside each save slot (`host_services().save`).
//! - Switching to a separate save profile at startup or on the title screen (`set_profile`).
//! - Disabling Chapter Select in the active save (`SaveDataMut::of(scene)`).
//! - Applying those live settings inside `on_player_damage`.
//!
//! How to try it:
//! - Call `basic::settings_and_save::on_init(load)` inside `set_on_init`.
//! - Register `on_save_write`, `on_save_loaded`, and `on_player_damage` in `plugin_config!`.
//! - Open Options -> NAMS in-game to see "Combat Settings Example".

use std::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering};

use nams_sdk::events::PlayerDamageEvent;
use nams_sdk::services::{
    ModMenuCard, ModMenuText, SaveProfileError, SettingsCategory, SettingsPage, host_services,
};
use nams_sdk::tracing::{info, warn};
use nierbindings::gameext::progress::save::SaveDataMut;
use nierbindings::gameext::threads::{PluginLoad, Scene};

/// Unique section name inside the NAMS companion save file (prefix with your plugin name).
const SAVE_SECTION: &str = "example_plugin.combat_settings";
/// Bump this version whenever the binary layout of `SAVE_SECTION` changes; old versions return `None`.
const SAVE_VERSION: u16 = 1;

const CARD_TITLE: ModMenuText = ModMenuText::new("Combat Settings Example");
const CARD_SUBTITLE: ModMenuText = ModMenuText::new("Adjust incoming player damage");
const CARD_NO_DAMAGE: ModMenuText = ModMenuText::new("Negate Damage");
const CARD_DAMAGE_SCALE: ModMenuText = ModMenuText::new("Damage Scale");
const CARD_PRESET: ModMenuText = ModMenuText::new("Preset");
const PRESET_LABELS: [ModMenuText; 3] = [
    ModMenuText::new("Relaxed"),
    ModMenuText::new("Standard"),
    ModMenuText::new("Hardcore"),
];

static NO_DAMAGE: AtomicBool = AtomicBool::new(false);
static DAMAGE_SCALE_STEP: AtomicU32 = AtomicU32::new(10);
static PRESET: AtomicUsize = AtomicUsize::new(1);

pub fn on_init(_load: &mut PluginLoad) {
    // `get` is called whenever the menu renders a row; `set` runs when the player changes it.
    // The plugin owns the backing values (atomics here) and persists them itself.
    let page = SettingsPage::new(
        "combat_settings",
        "Combat Settings Example",
        "Adjust incoming damage and keep settings per save slot.",
    )
    .toggle(
        "no_damage",
        "Negate Damage",
        "Prevent incoming hits from reducing player HP.",
        || NO_DAMAGE.load(Ordering::Relaxed),
        |enabled| NO_DAMAGE.store(enabled, Ordering::Relaxed),
    )
    .slider(
        "damage_scale",
        "Damage Scale (x10%)",
        "Scale incoming damage from 0% (step 0) to 200% (step 20).",
        20,
        || DAMAGE_SCALE_STEP.load(Ordering::Relaxed),
        |step| DAMAGE_SCALE_STEP.store(step, Ordering::Relaxed),
    )
    .list(
        "preset",
        "Preset",
        "Quick multiplier preset combined with the slider.",
        ["Relaxed", "Standard", "Hardcore"],
        || PRESET.load(Ordering::Relaxed),
        |index| PRESET.store(index, Ordering::Relaxed),
    );

    host_services()
        .native_menu_settings
        .add(SettingsCategory::Nams, page);

    let card = ModMenuCard::new(CARD_TITLE)
        .subtitle(CARD_SUBTITLE)
        .switch(
            CARD_NO_DAMAGE,
            || NO_DAMAGE.load(Ordering::Relaxed),
            |enabled| NO_DAMAGE.store(enabled, Ordering::Relaxed),
        )
        .slider(
            CARD_DAMAGE_SCALE,
            || DAMAGE_SCALE_STEP.load(Ordering::Relaxed) as f32 * 0.1,
            |scale| {
                let step = (scale * 10.0).round().clamp(0.0, 20.0) as u32;
                DAMAGE_SCALE_STEP.store(step, Ordering::Relaxed);
            },
            0.0,
            2.0,
            0.1,
        )
        .unit("x")
        .choice(
            CARD_PRESET,
            || PRESET.load(Ordering::Relaxed),
            |index| PRESET.store(index.min(2), Ordering::Relaxed),
            &PRESET_LABELS,
        );
    host_services().mod_menu.add(card);
}

fn reset_defaults() {
    NO_DAMAGE.store(false, Ordering::Relaxed);
    DAMAGE_SCALE_STEP.store(10, Ordering::Relaxed);
    PRESET.store(1, Ordering::Relaxed);
}

/// Runs right before a save slot is written to disk. Store our 3-byte payload alongside `slot`.
pub fn on_save_write(slot: i32) {
    let bytes = [
        u8::from(NO_DAMAGE.load(Ordering::Relaxed)),
        DAMAGE_SCALE_STEP.load(Ordering::Relaxed).min(20) as u8,
        PRESET.load(Ordering::Relaxed).min(2) as u8,
    ];
    if host_services()
        .save
        .write(slot, SAVE_SECTION, SAVE_VERSION, &bytes)
    {
        info!("saved settings to slot {slot}: {:?}", bytes);
    } else {
        warn!("failed to save settings to slot {slot}");
    }
}

/// Runs after a save slot finishes loading. Restore our settings if that slot has a matching record.
pub fn on_save_loaded(slot: i32) {
    let Some(bytes) = host_services().save.read(slot, SAVE_SECTION, SAVE_VERSION) else {
        reset_defaults();
        return;
    };
    // Pattern-matching the slice avoids any panicking indexing on unexpected byte lengths.
    if let [no_damage, step, preset] = bytes.as_slice() {
        NO_DAMAGE.store(*no_damage != 0, Ordering::Relaxed);
        DAMAGE_SCALE_STEP.store(u32::from((*step).min(20)), Ordering::Relaxed);
        PRESET.store(usize::from((*preset).min(2)), Ordering::Relaxed);
        info!("loaded settings from slot {slot}: {:?}", bytes);
    } else {
        reset_defaults();
    }
}

/// Switches to a separate save folder (`Some("my_run_1")`) or back to the default saves (`None`).
///
/// Only works at startup (`set_on_init`) or on the title screen. Keeps both the game's save slots
/// and this plugin's `save.write(...)` data separate, and refreshes the Load menu.
pub fn switch_save_profile(profile: Option<&str>) {
    let save = host_services().save;
    match save.set_profile(profile) {
        Ok(()) => info!("active save profile: {:?}", save.current_profile()),
        Err(SaveProfileError::NotOnTitleScreen) => {
            warn!("save profiles can only be switched at startup or on the title screen");
        }
        Err(SaveProfileError::InvalidName) => {
            warn!("profile name must be 1..=32 ASCII letters, digits, '-' or '_'");
        }
        Err(err) => warn!("failed to switch save profile: {err:?}"),
    }
}

/// Progress flag bit 5 unlocks Chapter Select on the title screen and at access point terminals.
const CHAPTER_SELECT_PROGRESS_BIT: usize = 5;

/// Disables Chapter Select in the loaded save slot (call from a `&mut Scene` callback like `set_pre_update`).
 fn _disable_chapter_select(scene: &mut Scene) {
    SaveDataMut::of(scene)
        .extras_mut()
        .set_progress_flag(CHAPTER_SELECT_PROGRESS_BIT, false);
}

pub fn on_player_damage(event: &PlayerDamageEvent) -> i32 {
    if NO_DAMAGE.load(Ordering::Relaxed) {
        return 0;
    }
    let slider_factor = DAMAGE_SCALE_STEP.load(Ordering::Relaxed) as f32 * 0.1;
    let preset_factor = match PRESET.load(Ordering::Relaxed) {
        0 => 0.75,
        2 => 1.5,
        _ => 1.0,
    };
    ((event.damage as f32) * slider_factor * preset_factor).round() as i32
}
