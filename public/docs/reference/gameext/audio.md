# `nierbindings::gameext::audio`

_Generated from the comments in the source._

## `nierbindings::gameext::audio::sar_builder`

Sound areas.

Source: [sar_builder.rs](../../../../nams/nierbindings/src/gameext/audio/sar_builder.rs)

| Item | What it does |
| --- | --- |
| `const SHAPE_SPHERE` |  |
| `const SHAPE_LINE` |  |
| `const SHAPE_WALL` |  |
| `const SHAPE_BOX` |  |
| `const SHAPE_PRISM` |  |
| `const SHAPE_CYLINDER` |  |
| `const SHAPE_BORDER` |  |
| `const SHAPE_RAIL` |  |
| `const FIELD_SE` |  |
| `const FIELD_BGM` |  |
| `const FIELD_EFFECT` |  |
| `const CHECK_POS_PLAYER` |  |
| `const CHECK_POS_SE` |  |
| `enum SoundAreaShape` |  |
| `struct SoundAreaGroup` |  |
| `fn SoundAreaGroup::new(in_event: impl Into<String>, out_event: impl Into<String>) -> Self` | A shape group without shapes whose in event is `in_event` and out event `out_event`, with an empty parameter and sync state and the check position type `CHECK_POS_PLAYER`. |
| `fn SoundAreaGroup::with_shape(mut self, shape: SoundAreaShape) -> Self` | The group with `shape` added after its other shapes. |
| `struct SoundAreaLayer` |  |
| `fn build_sound_area_layers(field_type: u32, layers: &[SoundAreaLayer]) -> Vec<u8>` | Serializes `Field -> Layer -> ShapeGroup -> Shape` into the BXM a `.sar` holds, ready for `xml_Initialize` on a `SoundArea::FieldWork`. |
| `fn build_sound_area(field_type: u32, layer_name: &str, groups: &[SoundAreaGroup]) -> Vec<u8>` | The BXM a `.sar` holds, a `Field` of type `field_type` (`FIELD_SE`, `FIELD_BGM` or `FIELD_EFFECT`) with one enabled layer named `layer_name` that holds `groups`. |

## `nierbindings::gameext::audio::sound`

Sound events.

Source: [sound.rs](../../../../nams/nierbindings/src/gameext/audio/sound.rs)

| Item | What it does |
| --- | --- |
| `fn play_sound_event(name: &CStr, flags: SoundEventFlags) -> i32` | Posts the sound event `name` with `flags` on a new sound source attached to no object and returns the non-zero handle of the playing sound, or 0 when it does not start. |
| `fn create_sound_event_cobj(name: &CStr, source: &mut impl IscObjChild, bone_index: u32, flags: SoundEventFlags) -> u32` | Posts the sound event `name` attached to `source` at `bone_index` with `flags`, returning the playing sound handle or 0 on failure. |
| `fn create_sound_event(name: &CStr, source: &mut BehaviorAppBase, bone_index: u32, flags: SoundEventFlags) -> u32` |  |
| `fn play_sound_by_hash(hash: u32, flags: SoundEventFlags) -> u32` | Posts a Wwise sound event by its 32-bit FNV-1 hash and returns the playing handle, or 0 when it does not start. |
| `const AUDIO_SPECTRUM_BANDS` | Number of normalized frequency bands copied by `read_audio_spectrum`. |
| `fn stop_sound_event(handle: u32, fade_frames: f32)` | Stops a playing sound event handle, fading over `fade_frames` frames at 60 fps (`0.0` cuts immediately). |
| `fn stop_all_sound_events(fade_frames: f32)` | Stops all active sound events in the sound pool, fading over `fade_frames` frames at 60 fps (`0.0` cuts immediately). |
| `fn is_sound_event_alive(handle: u32) -> bool` | Returns true while the sound event `handle` is still alive in the sound pool. |
| `fn read_audio_spectrum(out: &mut [f32; AUDIO_SPECTRUM_BANDS])` | Copies the latest 120-band normalized master audio spectrum (`0.0..=1.0`) into `out`. |
| `fn set_game_parameter(name: &CStr, value: f32)` | Sets the Wwise game parameter `name` for every sound at once, without a fade. The mixer's own parameters are among them: `Volume_Master`, `Volume_BGM`, `Volume_SE`, `Volume_Voice` and `Volume_Environment`. The parameter keeps the value until it is set again. |
| `fn play_background_music(track: &CStr, flags: i32) -> i32` | Posts the music event `track` on the listener and returns its music handle, 0 when no handle is free or there is no listener; when `track` is the `MacroName` of a sound macro, the macro's entries play instead and the return is 0. |
| `fn init_bgm_env(_scene: &mut Scene<'_>)` | Resets active BGM/environment state and posts `BGM_Initialize` and `BGM_Initialize_Env`. |
| `fn core_sound_event_names() -> Vec<String>` | Every sound event name in the `EventName` of the `Filter` entries of the core `SoundMacro.bxm`, sorted and without duplicates. Names starting with `!` are left out. Empty when the file cannot be read. |
| `fn play_sound(command: &str)` | Plays the sound event `command` with `SoundEventFlags::SOUND_EVENT_FLAG_NONE`. |
| `fn knows_sound_event(name: &str) -> bool` | Whether the sound event `name` is in the event table read from `WwiseInfo.wai`. |
| `fn knows_sound_hash(hash: u32) -> bool` | Whether the sound event with Wwise id `hash` is in the loaded `WwiseInfo.wai` table (main thread only). |
| `fn audio_expression_volume() -> i32` | Current audio expression volume level. |
| `fn bgm_beat_crossed_half() -> bool` | Whether the active BGM beat phase crossed a half-beat boundary this tick. |
| `fn bgm_beat_crossed_quarter() -> bool` | Whether the active BGM beat phase crossed a quarter-beat boundary this tick. |
| `fn set_sound_floor_material(sound_handle: u32, packed_floor_material: u32) -> bool` | Assigns `packed_floor_material` to a playing `sound_handle`, returning whether the handle was active. |

## `nierbindings::gameext::audio::volume`

Live sound effect, voice and music volumes.

Source: [volume.rs](../../../../nams/nierbindings/src/gameext/audio/volume.rs)

| Item | What it does |
| --- | --- |
| `struct LiveVolumes` | Volumes the mixer got on the last audio tick, each 0 to 1 (1 with its slider at 10). |
| `fn live_volumes(_scene: &Scene<'_>) -> LiveVolumes` | Sound effect, voice and music volumes the mixer got on the last audio tick. |

## `nierbindings::gameext::audio::world_sound`

Sound events at points of the world.

Source: [world_sound.rs](../../../../nams/nierbindings/src/gameext/audio/world_sound.rs)

| Item | What it does |
| --- | --- |
| `struct WorldSound` | A sound event playing at a point of the world, not tied to an object; once it has ended its handle can be given to a later sound, so drop it then. |
| `fn WorldSound::play(_scene: &Scene<'_>, name: &CStr, position: cVec3) -> Option<Self>` | Starts the sound event `name` at `position` in world meters, where it stays until moved; it ends by itself, with `stop` or when the scene ends; `None` when none starts: an unknown name, a point too far from the listener for that event, the event's repeat limit, or no free sound slot. |
| `fn WorldSound::is_playing(&self, _scene: &Scene<'_>) -> bool` | Whether the sound system still holds the sound: true until it has ended or, after `stop`, faded out. |
| `fn WorldSound::set_position(&self, _scene: &Scene<'_>, position: cVec3)` | Moves the sound to `position` in world meters; nothing happens once it has ended. |
| `fn WorldSound::stop(self, _scene: &Scene<'_>, fade_frames: f32)` | Stops the sound, fading it out over `fade_frames` frames at 60 fps (0 to 1 000 000, 0 cuts it at once); nothing happens once it has ended. |
| `fn listener_position(_scene: &Scene<'_>) -> cVec3` | Where sounds are heard from, in world meters, placed by the sound system every frame; the reach of a sound at a point is measured from here. |
