//! Sound events.
//!
//! Every sound is a Wwise event, posted by name. The names of the core events are listed in
//! `SoundMacro.bxm` of the core files. An object that emits a sound has its character suffix added
//! to the name, so one event can have a version per kind of character.
//!
//! # Example
//!
//! The pod, when its flashlight is switched:
//!
//! ```ignore
//! pod.emit_sound(c"wp3000_light_on", pod, 0, 0, 0);
//! ```
//!
//! A mod brings its own bank and the names of the events inside it, in `entities/audio/sounds.toml`;
//! the events are then posted like any other:
//!
//! ```toml
//! [[sound]]
//! name = "creeper"
//! bank = "data/sound/creeper_sfx.bnk"
//! events = ["creeper_fuse", "creeper_death"]
//! ```

use std::collections::HashSet;
use std::ffi::CStr;

use crate::bindings::cModel::Behavior::{BAB::BehaviorAppBase, SoundEventFlags, cObj};
use crate::gameext::object::cobjext::IscObjChild;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    Audio_GetExpressionVolume, CreateSoundEvent, InitAudioBuffer, IsBgmBeatPhaseCrossedHalf,
    IsBgmBeatPhaseCrossedQuarter, PlaySound, PlaySoundByHash, SetSoundFloorMaterial,
    SetSoundVolume_1, SoundSource_IsAlive, Sound_GetIdFromHash, Sound_InitBgmEnv, Sound_StopEvent,
    call_background_music,
};
use crate::gameext::bnk::builder::wwise_fnv1_hash;
use crate::gameext::threads::Scene;
use crate::{AsCString, CStrPtr, game_globals};

/// Posts the sound event `name` with `flags` on a new sound source attached to no object and returns the non-zero handle of the playing sound, or 0 when it does not start.
#[allow(deprecated)]
pub fn play_sound_event(name: &CStr, flags: SoundEventFlags) -> i32 {
    // SAFETY: `name` is NUL-terminated and only read by `PlaySound`.
    unsafe { PlaySound(name.as_cptr(), flags) }
}

/// Posts the sound event `name` attached to `source` at `bone_index` with `flags`, returning the playing sound handle or 0 on failure.
#[allow(deprecated)]
pub fn create_sound_event_cobj(
    name: &CStr,
    source: &mut impl IscObjChild,
    bone_index: u32,
    flags: SoundEventFlags,
) -> u32 {
    // SAFETY: `name` is a C string and `CreateSoundEvent` forwards `source` opaquely as a `cObj*` to `Sound_RegisterEvent`.
    unsafe {
        CreateSoundEvent(
            name.as_cptr(),
            (source.as_cobj_mut() as *mut cObj).cast::<BehaviorAppBase>(),
            bone_index,
            flags,
        )
    }
}

#[allow(deprecated)]
pub fn create_sound_event(
    name: &CStr,
    source: &mut BehaviorAppBase,
    bone_index: u32,
    flags: SoundEventFlags,
) -> u32 {
    // SAFETY: `name` is NUL-terminated and `source` is a live `BehaviorAppBase`.
    unsafe { CreateSoundEvent(name.as_cptr(), source, bone_index, flags) }
}

/// Posts a Wwise sound event by its 32-bit FNV-1 hash and returns the playing handle, or 0 when it does not start.
#[allow(deprecated)]
pub fn play_sound_by_hash(hash: u32, flags: SoundEventFlags) -> u32 {
    // SAFETY: `PlaySoundByHash` takes only scalar arguments and handles unknown hashes safely.
    unsafe { PlaySoundByHash(hash, flags) }
}

/// Number of normalized frequency bands copied by [`read_audio_spectrum`].
pub const AUDIO_SPECTRUM_BANDS: usize = 120;

/// Stops a playing sound event handle, fading over `fade_frames` frames at 60 fps (`0.0` cuts immediately).
#[allow(deprecated)]
pub fn stop_sound_event(handle: u32, fade_frames: f32) {
    if handle <= 2 {
        return;
    }
    let frames = if fade_frames > 0.0 {
        fade_frames.min(1_000_000.0)
    } else {
        0.0
    };
    // SAFETY: `handle` is neither 1 nor 2 (global stop sentinels) and `Sound_StopEvent` holds the sound lock.
    unsafe { Sound_StopEvent(handle, frames) };
}

/// Stops all active sound events in the sound pool, fading over `fade_frames` frames at 60 fps (`0.0` cuts immediately).
#[allow(deprecated)]
pub fn stop_all_sound_events(fade_frames: f32) {
    let frames = if fade_frames > 0.0 {
        fade_frames.min(1_000_000.0)
    } else {
        0.0
    };
    // SAFETY: sentinel `1` stops every active event while holding the sound lock.
    unsafe { Sound_StopEvent(1, frames) };
}

/// Returns true while the sound event `handle` is still alive in the sound pool.
#[allow(deprecated)]
pub fn is_sound_event_alive(handle: u32) -> bool {
    if handle <= 2 {
        return false;
    }
    // SAFETY: `SoundSource_IsAlive` validates the handle index and generation under the sound lock.
    unsafe { SoundSource_IsAlive(handle) }.get()
}

/// Copies the latest 120-band normalized master audio spectrum (`0.0..=1.0`) into `out`.
#[allow(deprecated)]
pub fn read_audio_spectrum(out: &mut [f32; AUDIO_SPECTRUM_BANDS]) {
    // SAFETY: `InitAudioBuffer` copies 120 `f32` values into `out`, which has exact capacity `AUDIO_SPECTRUM_BANDS`.
    unsafe { InitAudioBuffer(out.as_mut_ptr().cast()) };
}

/// Sets the Wwise game parameter `name` for every sound at once, without a fade. The mixer's
/// own parameters are among them: `Volume_Master`, `Volume_BGM`, `Volume_SE`, `Volume_Voice`
/// and `Volume_Environment`. The parameter keeps the value until it is set again.
#[allow(deprecated)]
pub fn set_game_parameter(name: &CStr, value: f32) {
    // The name goes in as a pointer and is hashed there; the value is a float argument.
    unsafe { SetSoundVolume_1(name.as_ptr() as _, value) }
}

/// Posts the music event `track` on the listener and returns its music handle, 0 when no handle is free or there is no listener; when `track` is the `MacroName` of a sound macro, the macro's entries play instead and the return is 0.
#[allow(deprecated)]
pub fn play_background_music(track: &CStr, flags: i32) -> i32 {
    // SAFETY: `track` is NUL-terminated and only read by `call_background_music`.
    unsafe { call_background_music(track.as_cptr(), flags) }
}

/// Resets active BGM/environment state and posts `BGM_Initialize` and `BGM_Initialize_Env`.
#[allow(deprecated)]
pub fn init_bgm_env(_scene: &mut Scene<'_>) {
    // SAFETY: `&mut Scene` ensures exclusive scene-thread access while resetting audio state.
    unsafe { Sound_InitBgmEnv() };
}

/// Every sound event name in the `EventName` of the `Filter` entries of the core
/// `SoundMacro.bxm`, sorted and without duplicates. Names starting with `!` are left out.
/// Empty when the file cannot be read.
pub fn core_sound_event_names() -> Vec<String> {
    let core = &game_globals().CoreFileHandler.core_ext;
    // SAFETY: the core archive is loaded at startup and stays loaded, with its files inside it.
    let Some(root) = (unsafe { core.parse_game_bxm("SoundMacro.bxm") }) else {
        return Vec::new();
    };

    let mut events = HashSet::new();
    let mut stack = vec![&root];
    while let Some(node) = stack.pop() {
        if node.name == "Filter"
            && let Some(value) = node.get_attr("EventName")
        {
            for event in value.split_whitespace() {
                if !event.starts_with('!') {
                    events.insert(event.to_string());
                }
            }
        }
        for child in &node.children {
            stack.push(child);
        }
    }

    let mut sorted: Vec<String> = events.into_iter().collect();
    sorted.sort();
    sorted
}

/// Plays the sound event `command` with [`SoundEventFlags::SOUND_EVENT_FLAG_NONE`].
pub fn play_sound(command: &str) {
    // must stay in a local binding: a temporary would drop before PlaySound reads it
    let command = command.as_cstring();
    play_sound_event(&command, SoundEventFlags::SOUND_EVENT_FLAG_NONE);
}

/// Whether the sound event `name` is in the event table read from `WwiseInfo.wai`.
pub fn knows_sound_event(name: &str) -> bool {
    knows_sound_hash(wwise_fnv1_hash(name))
}

/// Whether the sound event with Wwise id `hash` is in the loaded `WwiseInfo.wai` table (main thread only).
#[allow(deprecated)]
pub fn knows_sound_hash(hash: u32) -> bool {
    // SAFETY: `Sound_GetIdFromHash` reads the main-thread sound bank table; callers must invoke on the main thread.
    unsafe { Sound_GetIdFromHash(hash) >= 0 }
}

/// Current audio expression volume level.
#[allow(deprecated)]
pub fn audio_expression_volume() -> i32 {
    // SAFETY: reads global audio expression volume state with no preconditions.
    unsafe { Audio_GetExpressionVolume() }
}

/// Whether the active BGM beat phase crossed a half-beat boundary this tick.
#[allow(deprecated)]
pub fn bgm_beat_crossed_half() -> bool {
    // SAFETY: reads global BGM beat phase state with no preconditions.
    unsafe { IsBgmBeatPhaseCrossedHalf() }.get()
}

/// Whether the active BGM beat phase crossed a quarter-beat boundary this tick.
#[allow(deprecated)]
pub fn bgm_beat_crossed_quarter() -> bool {
    // SAFETY: reads global BGM beat phase state with no preconditions.
    unsafe { IsBgmBeatPhaseCrossedQuarter() }.get()
}

/// Assigns `packed_floor_material` to a playing `sound_handle`, returning whether the handle was active.
#[allow(deprecated)]
pub fn set_sound_floor_material(sound_handle: u32, packed_floor_material: u32) -> bool {
    // SAFETY: validates `sound_handle` under the sound lock before applying the floor material switch.
    unsafe { SetSoundFloorMaterial(sound_handle, packed_floor_material) }.get()
}
