//! Camera overrides, graphic-adjust room filters, dynamic point lights, and particle effects.
//!
//! How to try it:
//! - Wire `options.set_on_camera_tick(world::camera_and_lighting::on_camera_tick)` in `plugin_config!`
//!   and call `set_freecam(true)` from a hotkey or menu toggle to activate freecam.
//! - Wire `world::camera_and_lighting::update_player_lantern` from `set_pre_update` and always pair
//!   it with `world::camera_and_lighting::release_player_lantern` in `set_on_scene_cleanup`.
//! - Call `log_room_filters(scene)` or `play_player_spark()` from any scene-thread callback.

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use nams_sdk::events::{CameraMode, CameraTickConfig};
use nams_sdk::tracing::info;
use nierbindings::gameext::effects::bank::{Bank, GlobalBank};
use nierbindings::gameext::effects::{Attach, HangOn};
use nierbindings::gameext::get_player;
use nierbindings::gameext::light_manager::runtime_lights::{
    init_light_slot, is_slot_free, reset_light_slot, set_light_color, set_light_distance,
    set_light_position,
};
use nierbindings::gameext::threads::Scene;
use nierbindings::gameext::world::gad_area::MapFilterRef;

/// Sentinel value stored in `LIGHT_SLOT` while no runtime point light is claimed.
const NO_SLOT: usize = usize::MAX;

/// Toggled through `set_freecam` to enable or disable freecam in `on_camera_tick`.
static FREECAM_ENABLED: AtomicBool = AtomicBool::new(false);

/// Index of the runtime light slot (`0..1024`) currently owned by `update_player_lantern`.
static LIGHT_SLOT: AtomicUsize = AtomicUsize::new(NO_SLOT);

/// Enables or disables the freecam override checked in `on_camera_tick` (call from a hotkey or menu toggle).
pub fn set_freecam(enabled: bool) {
    FREECAM_ENABLED.store(enabled, Ordering::Relaxed);
}

/// Returns whether the freecam override is currently enabled.
pub fn is_freecam_enabled() -> bool {
    FREECAM_ENABLED.load(Ordering::Relaxed)
}

/// Runs each camera tick when wired with `options.set_on_camera_tick(...)`.
///
/// Return `Some(CameraTickConfig)` to override camera control for this frame, or `None` to leave
/// normal camera behavior active.
pub fn on_camera_tick() -> Option<CameraTickConfig> {
    if FREECAM_ENABLED.load(Ordering::Relaxed) {
        Some(CameraTickConfig::new(CameraMode::Freecam, 0, false))
    } else {
        None
    }
}

/// Logs all currently loaded room graphic-adjust filters (lighting/color-grading volumes).
///
/// `MapFilterRef` is a borrowed read view tied to the `&Scene` thread token, so it cannot outlive
/// the scene callback.
pub fn log_room_filters(scene: &Scene) {
    for filter in MapFilterRef::all(scene) {
        let count = filter.entries().count();
        info!("room {:#x}: {count} graphic adjust area(s)", filter.room_id());
    }
}

/// Keeps a warm dynamic point light hovering 1.8 meters above the player.
///
/// Call once per frame from `set_pre_update` and release the slot in `set_on_scene_cleanup`.
pub fn update_player_lantern() {
    let Some(player) = get_player() else {
        return;
    };

    let mut slot = LIGHT_SLOT.load(Ordering::Relaxed);
    if slot == NO_SLOT {
        // The runtime light table has 1024 slots; claim the first free one before configuring it.
        let Some(free) = (0..1024).find(|&idx| is_slot_free(idx)) else {
            return;
        };
        init_light_slot(free, false);
        // RGB tint plus intensity multiplier (warm amber lantern glow).
        set_light_color(free, 1.0, 0.85, 0.6, 2.5);
        // Distance parameters: `(slot, inner, outer, range, falloff)`.
        set_light_distance(free, 1.0, 6.0, 10.0, 1.5);
        LIGHT_SLOT.store(free, Ordering::Relaxed);
        slot = free;
    }

    let pos = player.get_pos();
    set_light_position(slot, pos.x, pos.y + 1.8, pos.z);
}

/// Releases the claimed runtime light slot when a scene unloads.
///
/// Wire this into `set_on_scene_cleanup` so slots are always returned across map transitions or
/// title-screen reloads.
pub fn release_player_lantern(_scene: &mut Scene) {
    let slot = LIGHT_SLOT.swap(NO_SLOT, Ordering::Relaxed);
    if slot != NO_SLOT {
        reset_light_slot(slot);
    }
}

/// Spawns a particle effect from `GlobalBank::Core` attached 1 meter above the player for 3 seconds.
///
/// Must be called on the scene thread (for example inside `set_pre_update` or a command handler).
pub fn play_player_spark() {
    let Some(player) = get_player() else {
        return;
    };
    let effect = GlobalBank::Core.effect(42);
    // `HangOn::play_for` binds the effect to an entity handle for `(seconds, fade)` seconds.
    player
        .get_handle()
        .play_for(&effect, Attach::entity().lifted(1.0), 3.0, 0.5);
}
