# `nierbindings::gameext::bnk`

_Generated from the comments in the source._

## `nierbindings::gameext::bnk`

Wwise soundbank (`.bnk`) reading and building.

Source: [mod.rs](../../../../nams/nierbindings/src/gameext/bnk/mod.rs)

| Item | What it does |
| --- | --- |
| `const HIRC_FX_SHARESET` |  |

## `nierbindings::gameext::bnk::builder`

Source: [builder.rs](../../../../nams/nierbindings/src/gameext/bnk/builder.rs)

| Item | What it does |
| --- | --- |
| `const HIRC_SOUND` |  |
| `const HIRC_EVENT` |  |
| `const HIRC_ACTION` |  |
| `const HIRC_MUSIC_SEGMENT` |  |
| `const HIRC_MUSIC_TRACK` |  |
| `const HIRC_MUSIC_SWITCH` |  |
| `const HIRC_MUSIC_PLAYLIST` |  |
| `const ACTION_PLAY` |  |
| `const ACTION_STOP` |  |
| `const STOP_BIT_VECTOR` |  |
| `const PROP_VOLUME` |  |
| `const PROP_FADE_IN` |  |
| `const PROP_FADE_OUT` |  |
| `const PROP_LOOP` | `0` loops without end. |
| `const DEFAULT_FADE_MS` |  |
| `fn stop_event_name(play_event: &str) -> String` | Event that stops what `play_event` started. Generated into the same bank, because a bank of our own carries no StateChunk for the state groups the game's own stop events drive. |
| `fn kill_event_name(play_event: &str) -> String` | Stops without a fade, so the voice ends now instead of over `fade_ms`. |
| `const FADE_CURVE_SINE` |  |
| `const FADE_CURVE_LINEAR` |  |
| `const SYNC_TYPE_EXIT_CUE` |  |
| `const PLUGIN_VORBIS` |  |
| `const PLUGIN_VORBIS_STREAM` |  |
| `const PLUGIN_ADPCM` |  |
| `const PLUGIN_PCM` |  |
| `const STREAM_TYPE_DATA` |  |
| `const STREAM_TYPE_PREFETCH` |  |
| `const LOOK_AHEAD_MS` |  |
| `const PREFETCH_BYTES` |  |
| `const BGM_BUS_ID` |  |
| `const BGM_HACKING_BUS_ID` |  |
| `const BGM_MUSIC_BUS_ID` |  |
| `const AMBIENT_BUS_ID` |  |
| `const LIMIT_OVERRIDE_BIT` |  |
| `const POSITIONING_BITS` |  |
| `const VIRTUAL_QUEUE_BEHAVIOR` |  |
| `const SOUND_WORLD_BUS_ID` |  |
| `const SOUND_ENEMY_BUS_ID` |  |
| `const SOUND_WEAPON_BUS_ID` |  |
| `const SOUND_ITEM_BUS_ID` |  |
| `const SOUND_PLAYER_BUS_ID` |  |
| `const SOUND_MENU_BUS_ID` |  |
| `const MARKER_ENTRY` |  |
| `const MARKER_EXIT` |  |
| `const BNK_VERSION` |  |
| `const PROJECT_ID` |  |
| `const LOOP_INFINITE` |  |
| `const LOOP_ONCE` |  |
| `const GRID_PERIOD_MS` |  |
| `const TEMPO_BPM` |  |
| `const BEATS_PER_BAR` |  |
| `const BEAT_VALUE` |  |
| `const DEFAULT_WEIGHT` |  |
| `struct MusicBankSpec` |  |
| `struct PlayRange` |  |
| `struct SoundBankSpec` | One `.wem` carried in the bank, played by `event` and stopped by `stop_event_name`. |
| `fn sound_plugin(format_tag: u16) -> Option<u32>` | The plugin that decodes a `.wem` whose `fmt ` chunk has `format_tag`. |
| `const fn wwise_fnv1_hash(name: &str) -> u32` | The Wwise id of `name`: FNV-1 (multiply, then XOR) over the lowercased bytes. Usable in `const` items, so a fixed list of names can carry its ids from compile time. |
| `fn build_music_bank(spec: &MusicBankSpec) -> Vec<u8>` | A Wwise `.bnk` whose event `spec.event` plays `.wem` `spec.wem_id` as music from 0 to `duration_ms`, once or endlessly with `loop_forever`, fading in over `fade_ms`; `<event>_Stop` stops it over `fade_ms`, `<event>_Kill` at once, and `spec.effects` entries are embedded only in host builds when matching a known FX ShareSet (otherwise dropped). |
| `fn build_music_bank_range(spec: &MusicBankSpec, range: &PlayRange) -> Vec<u8>` | As `build_music_bank`, but the music plays from `start_ms` to `end_ms` once and then from `loop_start_ms` to `end_ms`, once or endlessly with `loop_forever`; when `loop_start_ms` equals `start_ms` there is only the one section from `start_ms` to `end_ms`, all in milliseconds of the `.wem`. |
| `fn build_sound_bank(spec: &SoundBankSpec, wem: &[u8]) -> Option<Vec<u8>>` | `None` when `format_tag` names no known codec or `wem` is 4 GiB or larger. |

## `nierbindings::gameext::bnk::reader`

Source: [reader.rs](../../../../nams/nierbindings/src/gameext/bnk/reader.rs)

| Item | What it does |
| --- | --- |
| `struct BankSummary` |  |
| `fn parse_bank(bytes: &[u8]) -> Option<BankSummary>` | Summarizes a Wwise `.bnk`: id and version from `BKHD`, and from `HIRC` its events, `.wem` id, music segment, playlist and switch and FX ShareSets; `None` without a `HIRC` chunk, when a chunk or object reaches past the end, or on an object this reader does not follow, such as an event with several actions or a node with state groups, RTPCs or stingers. |
