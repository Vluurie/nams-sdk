//! Token-scoped save data, game data, and graphics configuration views.

#![deny(unsafe_op_in_unsafe_fn)]

use nams_sdk_derive::with_unchecked;

#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    GetDifficulty, hap_SaveState_saveToMemory, hap_SaveState_saveToMemoryPoint,
};
use crate::bindings::hap::{HashedString, SaveState};
use crate::gameext::threads::Scene;

mod data;
mod extras;
mod files;
mod global;
mod phase;
mod player;
mod settings;

pub use data::{SaveDataMut, SaveDataRef};
pub use extras::{SaveBodyMut, SaveBodyRef, SaveExtrasMut, SaveExtrasRef};
pub use files::{
    GameDataFile, SaveDataFile, SaveSlotSummarySnapshot, SystemDataFile,
    arm_save_restore_on_scene_cleanup, current_slot, is_save_load_busy, latest_slot,
    load_save_data, request_load_save_slot, request_slot_rewrite, reset_save_data, save_data,
    save_directory, save_loading_state, set_game_difficulty, slot_file_summary, slot_settings,
};
pub use global::{
    GameDataMut, GameDataRef, GraphicsConfigMut, GraphicsConfigRef, SaveSlotSummaryMut,
    SaveSlotSummaryRef,
};
pub use phase::{SavePhaseMut, SavePhaseRef};
pub use player::{SavePlayerMut, SavePlayerRef};
pub use settings::{SaveKeybindsMut, SaveKeybindsRef, SaveSettingsMut, SaveSettingsRef};

/// Active combat difficulty level (`0` = Easy, `1` = Normal, `2` = Hard, `3` = Very Hard).
#[with_unchecked]
#[allow(deprecated)]
pub fn current_difficulty(_scene: &Scene<'_>) -> i32 {
    // SAFETY: reads active difficulty state through `GetDifficulty`.
    unsafe { GetDifficulty() }
}

impl SaveState {
    /// Writes the current runtime state to the memory save buffer.
    #[allow(deprecated)]
    pub fn save_to_memory(&mut self, should_save: bool) -> bool {
        // SAFETY: `self` is exclusively borrowed.
        unsafe { hap_SaveState_saveToMemory(self, should_save) }
    }

    /// Writes the current runtime state at named memory point `point`.
    #[allow(deprecated)]
    pub fn save_to_memory_point(&mut self, point: &mut HashedString) -> bool {
        // SAFETY: `self` and `point` are exclusively borrowed.
        unsafe { hap_SaveState_saveToMemoryPoint(self, point) }
    }
}
