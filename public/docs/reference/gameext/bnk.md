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
| `const SOUND_SYSTEM_NO_FX_BUS_ID` |  |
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
| `struct SoundTrackSpec` | One embedded `.wem` track inside a multi-track sound bank. |
| `fn sound_plugin(format_tag: u16) -> Option<u32>` | The plugin that decodes a `.wem` whose `fmt ` chunk has `format_tag`. |
| `const fn wwise_fnv1_hash(name: &str) -> u32` | The Wwise id of `name`: FNV-1 (multiply, then XOR) over the lowercased bytes. Usable in `const` items, so a fixed list of names can carry its ids from compile time. |
| `fn build_music_bank(spec: &MusicBankSpec) -> Vec<u8>` | A Wwise `.bnk` whose event `spec.event` plays `.wem` `spec.wem_id` as music from 0 to `duration_ms`, once or endlessly with `loop_forever`, fading in over `fade_ms`; `<event>_Stop` stops it over `fade_ms`, `<event>_Kill` at once, and `spec.effects` entries are embedded only in host builds when matching a known FX ShareSet (otherwise dropped). |
| `fn build_music_bank_range(spec: &MusicBankSpec, range: &PlayRange) -> Vec<u8>` | As `build_music_bank`, but the music plays from `start_ms` to `end_ms` once and then from `loop_start_ms` to `end_ms`, once or endlessly with `loop_forever`; when `loop_start_ms` equals `start_ms` there is only the one section from `start_ms` to `end_ms`, all in milliseconds of the `.wem`. |
| `fn build_sound_bank(spec: &SoundBankSpec, wem: &[u8]) -> Option<Vec<u8>>` | `None` when `format_tag` names no known codec or `wem` is 4 GiB or larger. |
| `fn build_multi_sound_bank(bank_id: u32, event_name: &str, tracks: &[(&SoundTrackSpec, &[u8])]) -> Option<Vec<u8>>` | Builds a Wwise `.bnk` whose single `event` starts every embedded track in `tracks` together. |

## `nierbindings::gameext::bnk::reader`

Source: [reader.rs](../../../../nams/nierbindings/src/gameext/bnk/reader.rs)

| Item | What it does |
| --- | --- |
| `struct BankSummary` |  |
| `fn parse_bank(bytes: &[u8]) -> Option<BankSummary>` | Summarizes a Wwise `.bnk`: id and version from `BKHD`, and from `HIRC` its events, `.wem` id, music segment, playlist and switch and FX ShareSets; `None` without a `HIRC` chunk, when a chunk or object reaches past the end, or on an object this reader does not follow, such as an event with several actions or a node with state groups, RTPCs or stingers. |
| `struct HircObjectRef` | Borrowed view of one `HIRC` object inside a `BankView`. |
| `struct BankHircObjects` | Lazy iterator over `HIRC` objects in a `BankView`. |
| `const fn BankHircObjects::next_object(&mut self) -> Option<HircObjectRef<'a>>` | Advances to the next `HIRC` object; `None` at end or on truncation. |
| `struct BankChunkRef` | Borrowed view of one top-level chunk inside a `BankView`. |
| `struct EmbeddedWemRef` | Borrowed view of one embedded `.wem` entry inside a `BankView`. |
| `struct BankChunks` | Lazy iterator over top-level chunks in a `BankView`. |
| `const fn BankChunks::next_chunk(&mut self) -> Option<BankChunkRef<'a>>` | Advances to the next top-level chunk in file order; `None` at EOF or truncation. |
| `struct BankView` | Zero-copy read-only view of a Wwise `.bnk` over borrowed bytes. |
| `const fn BankView::parse(bytes: &'a [u8]) -> Option<Self>` | Validates every top-level chunk and `DIDX`/`DATA` span in `bytes` without allocating. |
| `const fn BankView::bytes(&self) -> &'a [u8]` | Underlying borrowed `.bnk` bytes. |
| `const fn BankView::version(&self) -> Option<u32>` | Bank format version from `BKHD`. |
| `const fn BankView::bank_id(&self) -> Option<u32>` | Bank identifier from `BKHD`. |
| `const fn BankView::wem_count(&self) -> usize` | Number of embedded `.wem` entries in `DIDX`. |
| `const fn BankView::chunks(&self) -> BankChunks<'a>` | Lazy iterator over all top-level chunks in file order. |
| `const fn BankView::wem(&self, index: usize) -> Option<EmbeddedWemRef<'a>>` | Borrowed embedded `.wem` entry `index`, or `None` when out of bounds or past `DATA`. |
| `fn BankView::wems(&self) -> impl Iterator<Item = EmbeddedWemRef<'a>> + 'a` | Lazy iterator over all valid embedded `.wem` entries in `DIDX` order. |
| `const fn BankView::hirc_objects(&self) -> BankHircObjects<'a>` | Permissive lazy iterator over all `HIRC` objects without rejecting complex nodes. |
| `fn BankView::summary(&self) -> Option<BankSummary>` | Parses the `HIRC` hierarchy summary on demand when supported by `parse_bank`. |
