//! Custom player movement state registered into the shared player state table.
//!
//! How to use it:
//! - Define a `pub const` `PlayerState::new("unique_name", on_enter, on_update)` and publish it
//!   with `inventory::submit!` so NAMS collects it automatically at DLL load time.
//! - Put the player into this state from scene-thread code with
//!   `player.set_custom_state(&EXAMPLE_HOLD)`.
//! - While active, `on_enter` runs once on the first frame, and `on_update` runs every frame until
//!   it returns `StateOutcome::Neutral` (hand control back) or `StateOutcome::Switch(&NEXT_STATE)`.

use nams_sdk::tracing::info;
use nierbindings::bindings::cModel::Behavior::BAB::Pl0000::Pl0000;
use nierbindings::gameext::custom_behavior::{PlayerState, StateOutcome};
use nierbindings::inventory;

/// Custom state definition pairing a unique name with its entry and per-frame callbacks.
pub const EXAMPLE_HOLD: PlayerState = PlayerState::new("example_hold", hold, release);

// Auto-registers `EXAMPLE_HOLD` into the shared plugin registry when this DLL loads.
inventory::submit! { EXAMPLE_HOLD }

/// Runs once on the frame the player enters `EXAMPLE_HOLD` (for example, to start an animation).
fn hold(player: &mut Pl0000) {
    info!("example_hold entered at {:?}", player.get_pos());
}

/// Runs each frame while the player is in `EXAMPLE_HOLD`.
///
/// Return `StateOutcome::Continue` to stay in the state, `StateOutcome::Switch(&OTHER)` to chain
/// into another custom state, or `StateOutcome::Neutral` to release the player back to normal play.
fn release(_player: &mut Pl0000) -> StateOutcome {
    StateOutcome::Neutral
}
