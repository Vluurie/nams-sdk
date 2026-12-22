use crate::gameext::bnk::HIRC_FX_SHARESET;
use crate::gameext::bytes::Writer;


fn resolve_effects(_uids: &[u32]) -> Vec<(u32, &'static [u8])> {
    Vec::new()
}

pub const HIRC_SOUND: u8 = 0x02;
pub const HIRC_EVENT: u8 = 0x04;
pub const HIRC_ACTION: u8 = 0x03;
pub const HIRC_MUSIC_SEGMENT: u8 = 0x0A;
pub const HIRC_MUSIC_TRACK: u8 = 0x0B;
pub const HIRC_MUSIC_SWITCH: u8 = 0x0C;
pub const HIRC_MUSIC_PLAYLIST: u8 = 0x0D;

pub const ACTION_PLAY: u16 = 0x0403;
pub const ACTION_STOP: u16 = 0x0102;
pub const STOP_BIT_VECTOR: u8 = 0x04;
pub const PROP_VOLUME: u8 = 0x00;
pub const PROP_FADE_IN: u8 = 0x0E;
pub const PROP_FADE_OUT: u8 = 0x0F;
/// `0` loops without end.
pub const PROP_LOOP: u8 = 0x3A;
pub const DEFAULT_FADE_MS: u32 = 3000;

/// Event that stops what `play_event` started. Generated into the same bank,
/// because a bank of our own carries no StateChunk for the state groups the
/// game's own stop events drive.
pub fn stop_event_name(play_event: &str) -> String {
    format!("{play_event}_Stop")
}

/// Stops without a fade, so the voice ends now instead of over `fade_ms`.
pub fn kill_event_name(play_event: &str) -> String {
    format!("{play_event}_Kill")
}

pub const FADE_CURVE_SINE: u8 = 1;
pub const FADE_CURVE_LINEAR: u8 = 4;
pub const SYNC_TYPE_EXIT_CUE: u32 = 7;

pub const PLUGIN_VORBIS: u32 = 0x00040001;
pub const PLUGIN_VORBIS_STREAM: u32 = PLUGIN_VORBIS;
pub const PLUGIN_ADPCM: u32 = 0x00020001;
pub const PLUGIN_PCM: u32 = 0x00010001;
pub const STREAM_TYPE_DATA: u8 = 0;
pub const STREAM_TYPE_PREFETCH: u8 = 2;
pub const LOOK_AHEAD_MS: u32 = 1000;
pub const PREFETCH_BYTES: u32 = 26009;
pub const BGM_BUS_ID: u32 = 357718954;
pub const BGM_HACKING_BUS_ID: u32 = 4228994330;
pub const BGM_MUSIC_BUS_ID: u32 = 1883596530;
pub const AMBIENT_BUS_ID: u32 = 668413115;
pub const LIMIT_OVERRIDE_BIT: u8 = 0x8;
pub const POSITIONING_BITS: u8 = 0xC0;
pub const VIRTUAL_QUEUE_BEHAVIOR: u8 = 1;

pub const SOUND_WORLD_BUS_ID: u32 = AMBIENT_BUS_ID;
pub const SOUND_ENEMY_BUS_ID: u32 = 1819748195;
pub const SOUND_WEAPON_BUS_ID: u32 = 1517750984;
pub const SOUND_ITEM_BUS_ID: u32 = 1752637622;
pub const SOUND_PLAYER_BUS_ID: u32 = 3491095551;
pub const SOUND_MENU_BUS_ID: u32 = 829076111;
pub const SOUND_SYSTEM_NO_FX_BUS_ID: u32 = 626766448;

pub const MARKER_ENTRY: u32 = 43573010;
pub const MARKER_EXIT: u32 = 1539036744;

pub const BNK_VERSION: u32 = 113;
pub const PROJECT_ID: u32 = 2317;

pub const LOOP_INFINITE: i16 = 0;
pub const LOOP_ONCE: i16 = 1;

pub const GRID_PERIOD_MS: f64 = 1000.0;
pub const TEMPO_BPM: f32 = 120.0;
pub const BEATS_PER_BAR: u8 = 4;
pub const BEAT_VALUE: u8 = 4;
pub const DEFAULT_WEIGHT: u32 = 50000;

pub struct MusicBankSpec {
    pub bank_id: u32,
    /// Offsets the generated object ids so a rebuilt bank does not reuse the previous ids.
    pub object_salt: u32,
    pub event: String,
    pub wem_id: u32,
    pub duration_ms: f64,
    pub loop_forever: bool,
    pub fade_ms: u32,
    pub effects: Vec<u32>,
    /// Negative is quieter, `0.0` leaves the game's own level alone.
    pub volume_db: f32,
    /// Crossfade at the loop point. `0` cuts straight back to the start.
    pub loop_fade_ms: u32,
    pub bus_id: u32,
}

pub struct PlayRange {
    pub start_ms: f64,
    pub loop_start_ms: f64,
    pub end_ms: f64,
}

/// One `.wem` carried in the bank, played by `event` and stopped by [`stop_event_name`].
pub struct SoundBankSpec {
    pub bank_id: u32,
    pub event: String,
    pub wem_id: u32,
    pub format_tag: u16,
    pub loop_forever: bool,
    /// `0` starts and stops at once.
    pub fade_ms: u32,
    pub effects: Vec<u32>,
    /// Negative is quieter.
    pub volume_db: f32,
    pub bus_id: u32,
}

/// One embedded `.wem` track inside a multi-track sound bank.
pub struct SoundTrackSpec {
    pub wem_id: u32,
    pub format_tag: u16,
    pub loop_forever: bool,
    pub fade_ms: u32,
    pub effects: Vec<u32>,
    pub volume_db: f32,
    pub bus_id: u32,
}

/// The plugin that decodes a `.wem` whose `fmt ` chunk has `format_tag`.
pub fn sound_plugin(format_tag: u16) -> Option<u32> {
    match format_tag {
        0xFFFF => Some(PLUGIN_VORBIS),
        0x0002 => Some(PLUGIN_ADPCM),
        0xFFFE => Some(PLUGIN_PCM),
        _ => None,
    }
}

/// The Wwise id of `name`: FNV-1 (multiply, then XOR) over the lowercased bytes. Usable in
/// `const` items, so a fixed list of names can carry its ids from compile time.
pub const fn wwise_fnv1_hash(name: &str) -> u32 {
    let bytes = name.as_bytes();
    let mut hash: u32 = 0x811C9DC5;
    let mut i = 0;
    while i < bytes.len() {
        hash = hash.wrapping_mul(0x01000193);
        hash ^= bytes[i].to_ascii_lowercase() as u32;
        i += 1;
    }
    hash
}

enum Prop {
    Volume(f32),
    Loop(u32),
}

impl Prop {
    fn id(&self) -> u8 {
        match self {
            Prop::Volume(_) => PROP_VOLUME,
            Prop::Loop(_) => PROP_LOOP,
        }
    }

    fn value(&self, b: &mut Writer) {
        match self {
            Prop::Volume(db) => b.f32(*db),
            Prop::Loop(count) => b.u32(*count),
        };
    }
}

fn volume_props(volume_db: f32) -> Vec<Prop> {
    if volume_db == 0.0 {
        Vec::new()
    } else {
        vec![Prop::Volume(volume_db)]
    }
}

fn node_base_params(
    b: &mut Writer,
    direct_parent_id: u32,
    override_bus_id: u32,
    max_instances: u16,
    effects: &[u32],
    props: &[Prop],
) {
    b.u8(!effects.is_empty() as u8);
    b.u8(effects.len() as u8);
    if !effects.is_empty() {
        b.u8(0);
        for (slot, fx_id) in effects.iter().enumerate() {
            b.u8(slot as u8);
            b.u32(*fx_id);
            b.u8(1);
            b.u8(0);
        }
    }
    b.u8(0);
    b.u32(override_bus_id);
    b.u32(direct_parent_id);
    b.u8(0);
    b.u8(props.len() as u8);
    for prop in props {
        b.u8(prop.id());
    }
    for prop in props {
        prop.value(b);
    }
    b.u8(0);
    b.u8(POSITIONING_BITS);
    b.u8(0);
    b.u8(if max_instances != 0 { LIMIT_OVERRIDE_BIT } else { 0 });
    b.u8(VIRTUAL_QUEUE_BEHAVIOR);
    b.u16(max_instances);
    b.u8(0);
    b.u8(0);
    b.u32(0);
    b.u16(0);
}

fn music_node_params(
    b: &mut Writer,
    direct_parent_id: u32,
    children: &[u32],
    override_bus_id: u32,
    max_instances: u16,
    effects: &[u32],
    volume_db: f32,
) {
    b.u8(0);
    node_base_params(
        b,
        direct_parent_id,
        override_bus_id,
        max_instances,
        effects,
        &volume_props(volume_db),
    );
    b.u32(children.len() as u32);
    for id in children {
        b.u32(*id);
    }
    b.f64(GRID_PERIOD_MS);
    b.f64(0.0);
    b.f32(TEMPO_BPM);
    b.u8(BEATS_PER_BAR);
    b.u8(BEAT_VALUE);
    b.u8(0);
    b.u32(0);
}

fn hirc_object(out: &mut Writer, kind: u8, uid: u32, body: &[u8]) {
    out.u8(kind);
    out.u32(4 + body.len() as u32);
    out.u32(uid);
    out.bytes(body);
}

fn music_track(
    segment_id: u32,
    wem_id: u32,
    source_ms: f64,
    begin_ms: f64,
    end_ms: f64,
) -> Vec<u8> {
    let mut b = Writer::new();
    b.u8(0);
    b.u32(1);
    b.u32(PLUGIN_VORBIS_STREAM);
    b.u8(STREAM_TYPE_PREFETCH);
    b.u32(wem_id);
    b.u32(PREFETCH_BYTES);
    b.u8(0);
    b.u32(1);
    b.u32(0);
    b.u32(wem_id);
    b.f64(0.0 - begin_ms);
    b.f64(begin_ms);
    b.f64(end_ms - source_ms);
    b.f64(source_ms);
    b.u32(1);
    b.u32(0);
    node_base_params(&mut b, segment_id, 0, 0, &[], &[]);
    b.u8(0);
    b.u32(LOOK_AHEAD_MS);
    b.finish()
}

fn music_segment(playlist_id: u32, track_id: u32, duration_ms: f64) -> Vec<u8> {
    let mut b = Writer::new();
    music_node_params(&mut b, playlist_id, &[track_id], 0, 0, &[], 0.0);
    b.f64(duration_ms);
    b.u32(2);
    b.u32(MARKER_ENTRY);
    b.f64(0.0);
    b.u32(0);
    b.u32(MARKER_EXIT);
    b.f64(duration_ms);
    b.u32(0);
    b.finish()
}

struct PlaylistItem {
    segment_id: u32,
    item_id: u32,
    children: u32,
    rs_type: i32,
    loop_count: i16,
    avoid_repeat: u16,
    using_weight: u8,
}

fn playlist_item(b: &mut Writer, item: PlaylistItem) {
    b.u32(item.segment_id);
    b.u32(item.item_id);
    b.u32(item.children);
    b.i32(item.rs_type);
    b.i16(item.loop_count);
    b.i16(0);
    b.i16(0);
    b.u32(DEFAULT_WEIGHT);
    b.u16(item.avoid_repeat);
    b.u8(item.using_weight);
    b.u8(0);
}

/// Rule for going from one segment to the next, which is what a loop does at the exit cue.
///
/// `loop_fade_ms` fades the ending pass out and the new one in over that many milliseconds.
/// At `0` the switch is a hard cut, which is how the game does it.
fn transition_rule(b: &mut Writer, loop_fade_ms: u32) {
    let fade = loop_fade_ms as i32;
    let (curve, play_pre_entry) = if fade == 0 {
        (FADE_CURVE_LINEAR, 0xFF)
    } else {
        (FADE_CURVE_SINE, 0)
    };

    b.u32(1);
    b.i32(-1);
    b.u32(1);
    b.i32(-1);

    b.i32(fade);
    b.u32(curve as u32);
    b.i32(fade);
    b.u32(SYNC_TYPE_EXIT_CUE);
    b.u32(0);
    b.u8(0xFF);

    b.i32(fade);
    b.u32(curve as u32);
    b.i32(0);
    b.u32(0);
    b.u32(0);
    b.u16(0);
    b.u8(play_pre_entry);
    b.u8(0);

    b.u8(0);
}

fn music_playlist(
    segments: &[(u32, u32, i16)],
    group_item_id: u32,
    switch_id: u32,
    loop_fade_ms: u32,
) -> Vec<u8> {
    let mut b = Writer::new();
    let children: Vec<u32> = segments.iter().map(|(segment_id, _, _)| *segment_id).collect();
    music_node_params(&mut b, switch_id, &children, 0, 1, &[], 0.0);
    b.u32(1);
    transition_rule(&mut b, loop_fade_ms);
    b.u32(1 + segments.len() as u32);
    playlist_item(
        &mut b,
        PlaylistItem {
            segment_id: 0,
            item_id: group_item_id,
            children: segments.len() as u32,
            rs_type: 0,
            loop_count: LOOP_ONCE,
            avoid_repeat: 1,
            using_weight: 1,
        },
    );
    for (segment_id, item_id, loop_count) in segments {
        playlist_item(
            &mut b,
            PlaylistItem {
                segment_id: *segment_id,
                item_id: *item_id,
                children: 0,
                rs_type: -1,
                loop_count: *loop_count,
                avoid_repeat: 0,
                using_weight: 0,
            },
        );
    }
    b.finish()
}

fn music_switch(
    children: &[u32],
    first_child: u32,
    effects: &[u32],
    volume_db: f32,
    bus_id: u32,
) -> Vec<u8> {
    let mut b = Writer::new();
    music_node_params(&mut b, 0, children, bus_id, 1, effects, volume_db);
    b.u32(1);
    transition_rule(&mut b, 0);
    b.u8(1);
    b.u32(0);
    b.u32(12);
    b.u8(0);
    b.u32(0);
    b.u32(first_child);
    b.u16(0);
    b.u16(100);
    b.finish()
}

fn sound_body(
    wem_id: u32,
    bus_id: u32,
    volume_db: f32,
    loop_forever: bool,
    plugin: u32,
    size: u32,
    effects: &[u32],
) -> Vec<u8> {
    let mut b = Writer::new();
    b.u32(plugin);
    b.u8(STREAM_TYPE_DATA);
    b.u32(wem_id);
    b.u32(size);
    b.u8(0);
    let mut props = volume_props(volume_db);
    if loop_forever {
        props.push(Prop::Loop(0));
    }
    node_base_params(&mut b, 0, bus_id, 0, effects, &props);
    b.finish()
}

fn sound(spec: &SoundBankSpec, plugin: u32, size: u32, effects: &[u32]) -> Vec<u8> {
    sound_body(
        spec.wem_id,
        spec.bus_id,
        spec.volume_db,
        spec.loop_forever,
        plugin,
        size,
        effects,
    )
}

fn stop_action(target_id: u32, fade_ms: u32) -> Vec<u8> {
    let mut b = Writer::new();
    b.u16(ACTION_STOP);
    b.u32(target_id);
    b.u8(0);
    if fade_ms == 0 {
        b.u8(0);
    } else {
        b.u8(1);
        b.u8(PROP_FADE_OUT);
        b.u32(fade_ms);
    }
    b.u8(0);
    b.u8(STOP_BIT_VECTOR);
    b.u32(0);
    b.finish()
}

fn play_action(target_id: u32, bank_id: u32, fade_ms: u32) -> Vec<u8> {
    let mut b = Writer::new();
    b.u16(ACTION_PLAY);
    b.u32(target_id);
    b.u8(0);
    if fade_ms == 0 {
        b.u8(0);
    } else {
        b.u8(1);
        b.u8(PROP_FADE_IN);
        b.u32(fade_ms);
    }
    b.u8(0);
    b.u8(FADE_CURVE_LINEAR);
    b.u32(bank_id);
    b.finish()
}

fn event_actions(action_ids: &[u32]) -> Vec<u8> {
    let mut b = Writer::new();
    b.u32(action_ids.len() as u32);
    for &action_id in action_ids {
        b.u32(action_id);
    }
    b.finish()
}

fn event(action_id: u32) -> Vec<u8> {
    event_actions(&[action_id])
}

fn chunk(out: &mut Writer, tag: &[u8; 4], body: &[u8]) {
    out.bytes(tag);
    out.u32(body.len() as u32);
    out.bytes(body);
}

fn bank_header(bank_id: u32) -> Vec<u8> {
    let mut b = Writer::new();
    b.u32(BNK_VERSION);
    b.u32(bank_id);
    b.u32(0);
    b.u32(0);
    b.u32(PROJECT_ID);
    b.u32(0);
    b.finish()
}

/// A Wwise `.bnk` whose event `spec.event` plays `.wem` `spec.wem_id` as music from 0 to `duration_ms`, once or endlessly with `loop_forever`, fading in over `fade_ms`; `<event>_Stop` stops it over `fade_ms`, `<event>_Kill` at once, and `spec.effects` entries are embedded only in host builds when matching a known FX ShareSet (otherwise dropped).
pub fn build_music_bank(spec: &MusicBankSpec) -> Vec<u8> {
    build_music_bank_range(
        spec,
        &PlayRange {
            start_ms: 0.0,
            loop_start_ms: 0.0,
            end_ms: spec.duration_ms,
        },
    )
}

/// As [`build_music_bank`], but the music plays from `start_ms` to `end_ms` once and then from `loop_start_ms` to `end_ms`, once or endlessly with `loop_forever`; when `loop_start_ms` equals `start_ms` there is only the one section from `start_ms` to `end_ms`, all in milliseconds of the `.wem`.
pub fn build_music_bank_range(spec: &MusicBankSpec, range: &PlayRange) -> Vec<u8> {
    let event_id = wwise_fnv1_hash(&spec.event);
    let stop_event_id = wwise_fnv1_hash(&stop_event_name(&spec.event));

    let base = event_id.wrapping_add(spec.object_salt.wrapping_mul(0x10));
    let action_id = base.wrapping_add(1);
    let playlist_id = base.wrapping_add(2);
    let segment_id = base.wrapping_add(3);
    let track_id = base.wrapping_add(4);
    let group_item_id = base.wrapping_add(5);
    let leaf_item_id = base.wrapping_add(6);
    let switch_id = base.wrapping_add(7);
    let loop_track_id = base.wrapping_add(8);
    let loop_segment_id = base.wrapping_add(9);
    let loop_item_id = base.wrapping_add(10);
    let stop_action_id = stop_event_id
        .wrapping_add(spec.object_salt.wrapping_mul(0x10))
        .wrapping_add(1);
    let kill_event_id = wwise_fnv1_hash(&kill_event_name(&spec.event));
    let kill_action_id = kill_event_id
        .wrapping_add(spec.object_salt.wrapping_mul(0x10))
        .wrapping_add(1);

    let effects = resolve_effects(&spec.effects);
    let fx_ids: Vec<u32> = effects.iter().map(|(uid, _)| *uid).collect();

    let has_intro = range.loop_start_ms != range.start_ms;
    let leaf_loop = if spec.loop_forever {
        LOOP_INFINITE
    } else {
        LOOP_ONCE
    };
    let segments = if has_intro {
        vec![
            (segment_id, leaf_item_id, LOOP_ONCE),
            (loop_segment_id, loop_item_id, leaf_loop),
        ]
    } else {
        vec![(segment_id, leaf_item_id, leaf_loop)]
    };

    let mut hirc = Writer::new();
    hirc.u32(10 + 2 * has_intro as u32 + effects.len() as u32);
    for (uid, body) in &effects {
        hirc_object(&mut hirc, HIRC_FX_SHARESET, *uid, body);
    }
    hirc_object(
        &mut hirc,
        HIRC_MUSIC_TRACK,
        track_id,
        &music_track(
            segment_id,
            spec.wem_id,
            spec.duration_ms,
            range.start_ms,
            range.end_ms,
        ),
    );
    hirc_object(
        &mut hirc,
        HIRC_MUSIC_SEGMENT,
        segment_id,
        &music_segment(playlist_id, track_id, range.end_ms - range.start_ms),
    );
    if has_intro {
        hirc_object(
            &mut hirc,
            HIRC_MUSIC_TRACK,
            loop_track_id,
            &music_track(
                loop_segment_id,
                spec.wem_id,
                spec.duration_ms,
                range.loop_start_ms,
                range.end_ms,
            ),
        );
        hirc_object(
            &mut hirc,
            HIRC_MUSIC_SEGMENT,
            loop_segment_id,
            &music_segment(
                playlist_id,
                loop_track_id,
                range.end_ms - range.loop_start_ms,
            ),
        );
    }
    hirc_object(
        &mut hirc,
        HIRC_MUSIC_PLAYLIST,
        playlist_id,
        &music_playlist(&segments, group_item_id, switch_id, spec.loop_fade_ms),
    );
    hirc_object(
        &mut hirc,
        HIRC_MUSIC_SWITCH,
        switch_id,
        &music_switch(
            &[playlist_id],
            playlist_id,
            &fx_ids,
            spec.volume_db,
            spec.bus_id,
        ),
    );
    hirc_object(
        &mut hirc,
        HIRC_ACTION,
        action_id,
        &play_action(switch_id, spec.bank_id, spec.fade_ms),
    );
    hirc_object(&mut hirc, HIRC_EVENT, event_id, &event(action_id));
    hirc_object(
        &mut hirc,
        HIRC_ACTION,
        stop_action_id,
        &stop_action(switch_id, spec.fade_ms),
    );
    hirc_object(&mut hirc, HIRC_EVENT, stop_event_id, &event(stop_action_id));
    hirc_object(
        &mut hirc,
        HIRC_ACTION,
        kill_action_id,
        &stop_action(switch_id, 0),
    );
    hirc_object(&mut hirc, HIRC_EVENT, kill_event_id, &event(kill_action_id));

    let mut out = Writer::new();
    chunk(&mut out, b"BKHD", &bank_header(spec.bank_id));
    chunk(&mut out, b"HIRC", hirc.as_slice());
    out.finish()
}

/// `None` when `format_tag` names no known codec or `wem` is 4 GiB or larger.
pub fn build_sound_bank(spec: &SoundBankSpec, wem: &[u8]) -> Option<Vec<u8>> {
    let plugin = sound_plugin(spec.format_tag)?;
    let size = u32::try_from(wem.len()).ok()?;

    let event_id = wwise_fnv1_hash(&spec.event);
    let stop_event_id = wwise_fnv1_hash(&stop_event_name(&spec.event));
    let sound_id = event_id.wrapping_add(1);
    let action_id = event_id.wrapping_add(2);
    let stop_action_id = stop_event_id.wrapping_add(1);

    let effects = resolve_effects(&spec.effects);
    let fx_ids: Vec<u32> = effects.iter().map(|(uid, _)| *uid).collect();

    let mut hirc = Writer::new();
    hirc.u32(5 + effects.len() as u32);
    for (uid, body) in &effects {
        hirc_object(&mut hirc, HIRC_FX_SHARESET, *uid, body);
    }
    hirc_object(
        &mut hirc,
        HIRC_SOUND,
        sound_id,
        &sound(spec, plugin, size, &fx_ids),
    );
    hirc_object(
        &mut hirc,
        HIRC_ACTION,
        action_id,
        &play_action(sound_id, spec.bank_id, spec.fade_ms),
    );
    hirc_object(&mut hirc, HIRC_EVENT, event_id, &event(action_id));
    hirc_object(
        &mut hirc,
        HIRC_ACTION,
        stop_action_id,
        &stop_action(sound_id, spec.fade_ms),
    );
    hirc_object(&mut hirc, HIRC_EVENT, stop_event_id, &event(stop_action_id));

    let mut index = Writer::new();
    index.u32(spec.wem_id);
    index.u32(0);
    index.u32(size);

    let mut out = Writer::new();
    chunk(&mut out, b"BKHD", &bank_header(spec.bank_id));
    chunk(&mut out, b"DIDX", index.as_slice());
    chunk(&mut out, b"DATA", wem);
    chunk(&mut out, b"HIRC", hirc.as_slice());
    Some(out.finish())
}

/// Builds a Wwise `.bnk` whose single `event` starts every embedded track in `tracks` together.
pub fn build_multi_sound_bank(
    bank_id: u32,
    event_name: &str,
    tracks: &[(&SoundTrackSpec, &[u8])],
) -> Option<Vec<u8>> {
    if tracks.is_empty() {
        return None;
    }
    let event_id = wwise_fnv1_hash(event_name);
    let stop_event_id = wwise_fnv1_hash(&stop_event_name(event_name));

    let mut plugins = Vec::with_capacity(tracks.len());
    let mut unique_effects: Vec<(u32, &'static [u8])> = Vec::new();
    let mut track_fx_ids: Vec<Vec<u32>> = Vec::with_capacity(tracks.len());
    for (spec, wem) in tracks {
        let plugin = sound_plugin(spec.format_tag)?;
        let size = u32::try_from(wem.len()).ok()?;
        plugins.push((plugin, size));
        let resolved = resolve_effects(&spec.effects);
        let mut ids = Vec::with_capacity(resolved.len());
        for (uid, body) in resolved {
            ids.push(uid);
            if !unique_effects.iter().any(|(seen, _)| *seen == uid) {
                unique_effects.push((uid, body));
            }
        }
        track_fx_ids.push(ids);
    }

    let mut index = Writer::new();
    let mut data = Writer::new();
    for (idx, ((spec, wem), (_, size))) in tracks.iter().zip(&plugins).enumerate() {
        let offset = u32::try_from(data.as_slice().len()).ok()?;
        let _ = offset.checked_add(*size)?;
        index.u32(spec.wem_id);
        index.u32(offset);
        index.u32(*size);
        data.bytes(wem);
        if idx + 1 < tracks.len() {
            let rem = data.as_slice().len() & 15;
            if rem != 0 {
                let pad = 16 - rem;
                let _ = u32::try_from(data.as_slice().len().checked_add(pad)?).ok()?;
                data.zeros(pad);
            }
        }
    }

    let mut play_actions = Vec::with_capacity(tracks.len());
    let mut stop_actions = Vec::with_capacity(tracks.len());
    let obj_count = u32::try_from(tracks.len())
        .ok()?
        .checked_mul(3)?
        .checked_add(2)?
        .checked_add(u32::try_from(unique_effects.len()).ok()?)?;

    let mut hirc = Writer::new();
    hirc.u32(obj_count);
    for (uid, body) in &unique_effects {
        hirc_object(&mut hirc, HIRC_FX_SHARESET, *uid, body);
    }
    let id_base = event_id.wrapping_add(1);
    for (idx, (((spec, _), (plugin, size)), fx_ids)) in
        tracks.iter().zip(&plugins).zip(&track_fx_ids).enumerate()
    {
        let stride = (idx as u32).wrapping_mul(3);
        let sound_id = id_base.wrapping_add(stride);
        let play_action_id = id_base.wrapping_add(stride.wrapping_add(1));
        let stop_action_id = id_base.wrapping_add(stride.wrapping_add(2));
        play_actions.push(play_action_id);
        stop_actions.push(stop_action_id);
        hirc_object(
            &mut hirc,
            HIRC_SOUND,
            sound_id,
            &sound_body(
                spec.wem_id,
                spec.bus_id,
                spec.volume_db,
                spec.loop_forever,
                *plugin,
                *size,
                fx_ids,
            ),
        );
        hirc_object(
            &mut hirc,
            HIRC_ACTION,
            play_action_id,
            &play_action(sound_id, bank_id, spec.fade_ms),
        );
        hirc_object(
            &mut hirc,
            HIRC_ACTION,
            stop_action_id,
            &stop_action(sound_id, spec.fade_ms),
        );
    }
    hirc_object(&mut hirc, HIRC_EVENT, event_id, &event_actions(&play_actions));
    hirc_object(
        &mut hirc,
        HIRC_EVENT,
        stop_event_id,
        &event_actions(&stop_actions),
    );

    let mut out = Writer::new();
    chunk(&mut out, b"BKHD", &bank_header(bank_id));
    chunk(&mut out, b"DIDX", index.as_slice());
    chunk(&mut out, b"DATA", data.as_slice());
    chunk(&mut out, b"HIRC", hirc.as_slice());
    Some(out.finish())
}
