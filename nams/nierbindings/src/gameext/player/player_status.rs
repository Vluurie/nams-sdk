//! Status abnormalities of a playable character.

use crate::bindings::cModel::Behavior::BAB::Pl0000::Pl0000;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    Pl0000_AddPlayerGauge, Pl0000_AddRandomDrugSFXDistortion, Pl0000_AddStateAbnormality,
    Pl0000_ClearAllAbnormalities, Pl0000_HasStateAbnormality,
    Pl0000_InflictRandomStateAbnormality,
};

/// One status abnormality the player has.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StateAbnormality {
    /// Abnormality id, never 0.
    pub id: i32,
    /// Seconds left, counted down by the character's time scale and freed at 0.
    pub remaining_secs: f32,
    /// Length in seconds the abnormality was added with; it does not change while it runs.
    pub duration_secs: f32,
}

impl Pl0000 {
    /// Abnormalities the player has, read from its 34 slots; free slots are skipped.
    pub fn state_abnormalities(&self) -> impl Iterator<Item = StateAbnormality> + '_ {
        self.state_abnormalities
            .as_slice()
            .iter()
            .filter(|slot| slot.abnormality_id != 0)
            .map(|slot| StateAbnormality {
                id: slot.abnormality_id,
                remaining_secs: slot.timer,
                duration_secs: slot.duration,
            })
    }

    /// Whether the player has abnormality `id`; with `id` 0 it reports whether a slot is free.
    #[allow(deprecated)]
    pub fn has_state_abnormality(&mut self, id: i32) -> bool {
        // SAFETY: `self` is a live `Pl0000`.
        unsafe { Pl0000_HasStateAbnormality(self, id) }.get()
    }

    /// Gives the player abnormality `id` for `duration_secs` seconds, at least 0, with its start effect; no-op while `id` is present, so its time is not refreshed, a visual, music or sound id first clears its whole group and sets the zone cooldown to 120 frames, control ids 13 to 19 get no group clear and no start effect, and ids 9 and 30 get their 8-bit music from the per-frame tick.
    #[allow(deprecated)]
    pub fn add_state_abnormality(&mut self, id: i32, duration_secs: f32) {
        // SAFETY: `self` is a live `Pl0000`.
        unsafe { Pl0000_AddStateAbnormality(self, id, duration_secs.max(0.0)) }
    }

    /// Gives the player one random abnormality for 30 seconds and sends the abnormality hap signal, even when the picked id is already present; no-op at health 0 or below or without player control, and it draws twice from the shared random generator, never the per-character one.
    #[allow(deprecated)]
    pub fn inflict_random_state_abnormality(&mut self) {
        // SAFETY: `self` is a live `Pl0000`.
        unsafe { Pl0000_InflictRandomStateAbnormality(self) }
    }

    /// Gives the player one of three drug sound distortions at random for 30 seconds; no-op when the picked one is present, otherwise it first clears the sound group, so only one runs at a time, and it draws once from the shared random generator, never the per-character one.
    #[allow(deprecated)]
    pub fn add_random_drug_sfx_distortion(&mut self) {
        // SAFETY: `self` is a live `Pl0000`.
        unsafe { Pl0000_AddRandomDrugSFXDistortion(self) }
    }

    /// Whether the 8-bit music filter is on; the per-frame tick switches it off while a pod appearance flag is set, so it can be off with abnormality 9 present.
    pub fn is_bgm_8bit_active(&self) -> bool {
        self.is_bgm_8bit_active.get()
    }

    /// Frames at 60 fps before an abnormality area can apply abnormalities again, counted down by the time scale; every cure, the expiry of a visual, music or sound abnormality and the group clear on add set it to 120, the expiry of control ids 13 to 19 does not.
    pub fn abnormality_zone_cooldown_frames(&self) -> f32 {
        self.abnormality_zone_cooldown
    }

    /// Sets the frames at 60 fps, at least 0, before an abnormality area can apply abnormalities again; the next abnormality clear sets it to 120.
    pub fn set_abnormality_zone_cooldown_frames(&mut self, frames: f32) {
        self.abnormality_zone_cooldown = frames.max(0.0);
    }

    /// Whether the player stood inside an abnormality area at the last zone check, which runs only at health above 0, under player control and with the zone cooldown run out; otherwise it keeps its last value, even after the player has left the area.
    pub fn is_in_abnormality_zone(&self) -> bool {
        self.is_in_abnormality_zone.get()
    }

    /// Clears all active visual, control, music, and sound abnormalities and resets the zone cooldown.
    #[allow(deprecated)]
    pub fn clear_all_abnormalities(&mut self) {
        unsafe { Pl0000_ClearAllAbnormalities(self) };
    }

    /// Adds `delta` to the player gauge clamped between zero and maximum, resetting regen delay on negative deltas.
    #[allow(deprecated)]
    pub fn add_player_gauge(&mut self, delta: f32) {
        if !delta.is_finite() {
            return;
        }
        unsafe { Pl0000_AddPlayerGauge(self, delta) };
    }
}
