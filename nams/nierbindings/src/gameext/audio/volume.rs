//! Live sound effect, voice and music volumes.

#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    Sound_GetEffectVolume, Sound_GetMusicVolume, Sound_GetVoiceVolume,
};
use crate::gameext::threads::Scene;

/// Volumes the mixer got on the last audio tick, each 0 to 1 (1 with its slider at 10).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LiveVolumes {
    /// Sound effects, which environment sounds follow: the sound effects slider (0 to 10) over 10, times the hacking sound level (1, 0.66, 0.33 or 0).
    pub sound_effects: f32,
    /// Voices: the voice slider (0 to 10) over 10, times the hacking sound level (1, 0.66, 0.33 or 0).
    pub voice: f32,
    /// Music: the music slider (0 to 10) over 10, times the hacking music level (1, 0.33 or 0).
    pub music: f32,
}

/// Sound effect, voice and music volumes the mixer got on the last audio tick.
#[allow(deprecated)]
pub fn live_volumes(_scene: &Scene<'_>) -> LiveVolumes {
    // SAFETY: each getter reads one float, and `&Scene` runs while the audio thread waits.
    unsafe {
        LiveVolumes {
            sound_effects: Sound_GetEffectVolume(),
            voice: Sound_GetVoiceVolume(),
            music: Sound_GetMusicVolume(),
        }
    }
}
