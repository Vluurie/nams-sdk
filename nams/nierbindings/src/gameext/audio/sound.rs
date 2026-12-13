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

use crate::bindings::cModel::Behavior::SoundEventFlags;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    PlaySound, SetSoundVolume_1, Sound_GetIdFromHash, call_background_music,
};
use crate::gameext::bnk::builder::wwise_fnv1_hash;
use crate::{AsCString, c_str, game_globals};

/// Posts the sound event `name` with `flags` on a new sound source attached to no object and returns the non-zero handle of the playing sound, or 0 when it does not start.
#[allow(deprecated)]
pub fn play_sound_event(name: &CStr, flags: SoundEventFlags) -> i32 {
    // SAFETY: `name` is NUL-terminated and only read by `PlaySound`.
    unsafe { PlaySound(name.as_ptr().cast::<c_str>().cast_mut(), flags) }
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
    unsafe { call_background_music(track.as_ptr().cast::<c_str>().cast_mut(), flags) }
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

/// Whether the sound event with the Wwise id `hash` is in the event table read from
/// `WwiseInfo.wai`.
#[allow(deprecated)]
pub fn knows_sound_hash(hash: u32) -> bool {
    unsafe { Sound_GetIdFromHash(hash) >= 0 }
}
