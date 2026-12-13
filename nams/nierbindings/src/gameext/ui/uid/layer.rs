use std::cmp::Ordering;
use std::f32::consts::{PI, TAU};

use crate::bindings::UI::LayerType as RawLayerType;
use crate::gameext::bytes::{Patch, Reader};
use crate::gameext::ui::core::LayerType;
use crate::gameext::ui::extension::ExtensionType;
use crate::gameext::ui::uid_builder::{Anchor, EntryCommon, LayerData, UidBuilder};

use super::{
    Channel, ENTRY_SIZE, EXTENSION_BYTES, FIELDS, FieldName, OFFSET_LAYER_ID, OFFSET_PARENT,
    OFFSET_TYPE, OFFSET_VISIBLE, OFFSET_Z_ORDER, UidError, UidFile, file_blob_size,
};

/// The extension a layer carries: its type id and the fourteen words that type's parser reads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UidExtension {
    type_id: u32,
    data: [u8; EXTENSION_BYTES],
}

impl UidExtension {
    pub(crate) fn from_parts(type_id: u32, data: [u8; EXTENSION_BYTES]) -> Self {
        Self { type_id, data }
    }

    pub(crate) fn type_id(&self) -> u32 {
        self.type_id
    }

    /// The extension type the type id names; `Unknown` for an id no type has.
    pub fn kind(&self) -> ExtensionType {
        ExtensionType::from(self.type_id as i32)
    }

    pub(crate) fn bytes(&self) -> &[u8] {
        &self.data
    }

    pub(crate) fn bytes_mut(&mut self) -> &mut [u8] {
        &mut self.data
    }
}

/// Keys less than half a 60 Hz tick apart are one key to [`UidLayer::key_at`].
const SAME_KEY: f32 = 1.0 / 120.0;

/// One key of a track: a time in seconds and the value as a fraction of the track's range.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Key {
    pub time: f32,
    pub fraction: u16,
}

/// The keys of one channel of a layer, sampled at the part's clock in seconds. A key's value is a
/// 16-bit fraction of the range `min..=max`. Outside the keys the value clamps to the first or
/// last key; with `wrap` the sampled time wraps into `start..=end` instead.
#[derive(Debug, Clone)]
pub struct Track {
    pub channel: Channel,
    pub start: f32,
    pub end: f32,
    pub wrap: bool,
    pub keys: Vec<Key>,
    min: f32,
    scale: f32,
}

impl Track {
    /// An empty track of `channel` with the range `min..=max` and the window `start..=end` in seconds, not wrapping.
    pub fn new(channel: Channel, min: f32, max: f32, start: f32, end: f32) -> Self {
        Self {
            channel,
            start,
            end,
            wrap: false,
            keys: Vec::new(),
            min,
            scale: (max - min) / 65535.0,
        }
    }

    pub(crate) fn from_parts(
        channel: Channel,
        min: f32,
        scale: f32,
        start: f32,
        end: f32,
        wrap: bool,
        keys: Vec<Key>,
    ) -> Self {
        Self {
            channel,
            start,
            end,
            wrap,
            keys,
            min,
            scale,
        }
    }

    /// The low end of the range, the value of fraction 0.
    pub fn min(&self) -> f32 {
        self.min
    }

    /// The high end of the range, the value of fraction 65535.
    pub fn max(&self) -> f32 {
        self.min + self.scale * 65535.0
    }

    /// The value one fraction step stands for.
    pub(crate) fn scale(&self) -> f32 {
        self.scale
    }

    /// Changes the range; the keys keep their fractions, so their values move with it.
    pub fn set_range(&mut self, min: f32, max: f32) {
        self.min = min;
        self.scale = (max - min) / 65535.0;
    }

    /// The value `key` stands for: its fraction of this track's range.
    pub fn value(&self, key: &Key) -> f32 {
        self.min + f32::from(key.fraction) * self.scale
    }

    /// The nearest fraction of the range to `value`, clamped to the range.
    pub fn fraction_of(&self, value: f32) -> u16 {
        if self.scale == 0.0 {
            return 0;
        }
        (((value - self.min) / (self.scale * 65535.0)).clamp(0.0, 1.0) * 65535.0).round() as u16
    }

    /// The time the sampler reads the track at for a part whose clock shows `time`. Without
    /// `wrap`, or inside `start..=end`, that is `time`. Past the end it is folded back into the
    /// window by whole windows; before the start it lands in the window only when it is less than
    /// one window early.
    pub fn sample_time(&self, time: f32) -> f32 {
        if !self.wrap {
            return time;
        }
        let span = self.end - self.start;
        let (past, from) = if time >= self.start {
            if self.end >= time {
                return time;
            }
            (time - self.end, time - self.end + self.start)
        } else {
            (self.start - time, self.end - (self.start - time))
        };
        from - truncate(past / span) as f32 * span
    }

    /// Grows the range to hold `value`; the keys keep their values to the nearest step of the
    /// grown range.
    pub fn include(&mut self, value: f32) {
        let (min, max) = (self.min(), self.max());
        if (min..=max).contains(&value) {
            return;
        }
        let values: Vec<f32> = self.keys.iter().map(|key| self.value(key)).collect();
        self.set_range(min.min(value), max.max(value));
        let fractions: Vec<u16> = values.iter().map(|value| self.fraction_of(*value)).collect();
        for (key, fraction) in self.keys.iter_mut().zip(fractions) {
            key.fraction = fraction;
        }
    }

    /// The value the track gives a part whose clock shows `clock`: the first key's up to its
    /// time, the last key's from its time on, and between two keys a straight line. For the z
    /// rotation, two keys more than half a turn apart are each brought into `0..TAU` first.
    /// `None` for a track without keys.
    pub fn sample(&self, clock: f32) -> Option<f32> {
        let time = self.sample_time(clock);
        let (first, last) = (self.keys.first()?, self.keys.last()?);
        if !(first.time <= time && time != first.time) {
            return Some(self.value(first));
        }
        if time.partial_cmp(&last.time) != Some(Ordering::Less) {
            return Some(self.value(last));
        }
        let count = self.keys.len();
        let (mut low, mut high) = (0, count);
        for _ in 0..count {
            let middle = (high - low) / 2 + low;
            let (before, at) = (self.keys.get(middle.checked_sub(1)?)?, self.keys.get(middle)?);
            if before.time <= time && time <= at.time {
                return Some(self.between(before, at, time));
            }
            if at.time <= time {
                low = middle;
            } else {
                high = middle;
            }
        }
        None
    }

    fn between(&self, before: &Key, at: &Key, time: f32) -> f32 {
        let share = (time - before.time) / (at.time - before.time);
        if self.channel != Channel::RotationZ {
            let from = f32::from(before.fraction) * self.scale;
            return share * (f32::from(at.fraction) * self.scale - from) + from + self.min;
        }
        let (from, to) = (self.value(before), self.value(at));
        if (from - to).abs() <= PI {
            (to - from) * share + from
        } else {
            let (from, to) = (one_turn(from), one_turn(to));
            (to - from) * share + from
        }
    }
}

/// `angle` brought into `0..TAU` by whole turns.
fn one_turn(mut angle: f32) -> f32 {
    if !angle.is_finite() {
        return angle;
    }
    while angle >= TAU {
        angle -= TAU;
    }
    while angle < 0.0 {
        angle += TAU;
    }
    angle
}

/// `x` truncated toward zero, `i32::MIN` for a value out of range or not a number.
fn truncate(x: f32) -> i32 {
    if x.is_nan() || !(-2_147_483_648.0..2_147_483_648.0).contains(&x) {
        i32::MIN
    } else {
        x as i32
    }
}

/// One layer of a UID file: its entry and type data as stored, its extension words and tracks.
#[derive(Debug, Clone)]
pub struct UidLayer {
    entry: [u8; ENTRY_SIZE],
    blob: Vec<u8>,
    extension: Option<UidExtension>,
    pub tracks: Vec<Track>,
}

fn raw_type(kind: LayerType) -> Option<RawLayerType> {
    Some(match kind {
        LayerType::Loc => RawLayerType::LOC,
        LayerType::Img => RawLayerType::IMG,
        LayerType::NineGrid => RawLayerType::_9GD,
        LayerType::Msg => RawLayerType::MSG,
        LayerType::Str => RawLayerType::STR,
        LayerType::Txt => RawLayerType::TXT,
        LayerType::Msk => RawLayerType::MSK,
        LayerType::Unknown => return None,
    })
}

pub(crate) fn kind_of(raw: u32) -> LayerType {
    [
        LayerType::Loc,
        LayerType::Img,
        LayerType::NineGrid,
        LayerType::Msg,
        LayerType::Str,
        LayerType::Txt,
        LayerType::Msk,
    ]
    .into_iter()
    .find(|kind| raw_type(*kind).is_some_and(|value| u32::from(value) == raw))
    .unwrap_or(LayerType::Unknown)
}

/// The data block of a container that embeds a UID, as the builder writes it for part 0 and no
/// default animation; its name is set after.
fn embedding_blob() -> Option<Vec<u8>> {
    let mut builder = UidBuilder::new();
    builder.add(
        EntryCommon::default(),
        LayerData::Loc {
            uid_name: "_".to_owned(),
            part_index: 0,
            flag2: 0,
            default_anim_index: -1,
        },
    );
    let file = UidFile::open(&builder.build()).ok()?;
    let layer = file.take_layers().pop()?;
    (!layer.blob.is_empty()).then_some(layer.blob)
}

fn blank_data(kind: LayerType) -> Option<LayerData> {
    Some(match kind {
        LayerType::Loc => LayerData::Loc {
            uid_name: String::new(),
            part_index: 0,
            flag2: 0,
            default_anim_index: -1,
        },
        LayerType::Img => LayerData::Img {
            width: 64.0,
            height: 64.0,
            anchor_x: Anchor::Center,
            anchor_y: Anchor::Center,
            pivot_x: 0,
            pivot_y: 0,
            render_mode: 0,
            texture_hash: 0,
            sprite_id: 0,
            use_crop: 0,
            texture_flags: 1,
            flip_x: false,
            flip_y: false,
            crop: [0.0; 4],
            anim_speed: 0.0,
            frame_count: 1.0,
        },
        LayerType::NineGrid => LayerData::NineGrid {
            center: [32.0, 32.0],
            border: [8.0, 8.0],
            anchor_x: 1,
            anchor_y: 1,
            pivot_x: 0,
            pivot_y: 0,
            texture_hash: 0,
            sprite_id: 0,
            use_sprite_size: 0,
            texture_flags: 1,
            flip_x: 0,
            flip_y: 0,
            alpha_flag: 0,
            scale_mode: 0,
        },
        LayerType::Msg => LayerData::Msg {
            flags: 0,
            mcd_name: String::new(),
            msg_ids: [0; 8],
            paragraph_index: 0,
            anchor_packed: 0,
            shadow_offset: [0, 0],
            letter_spacing: 0.0,
            line_spacing: 0.0,
            render_align: [0, 0],
            shadow_color: [0.0, 0.0, 0.0, 1.0],
            main_color: [1.0; 4],
        },
        LayerType::Str => LayerData::Str {
            anchor_h: 0,
            anchor_v: 0,
            letter_spacing: 0.0,
            kerning: 0,
            shadow_mode: 0,
            main_mode: 0,
            shadow_color: [0.0, 0.0, 0.0, 1.0],
            main_color: [1.0; 4],
            shadow_field2: 0,
            main_field2: 0,
            offset: [0, 0],
        },
        LayerType::Txt => LayerData::Txt {
            font_guid: String::from("55d27151-b8d5-4421-9841-325a61f12d6b"),
            pos: [0, 40, -7, 0],
            scale: [1.0, 1.0],
            align_h: 0,
            align_v: 0,
            offset_align: [0, 1],
            is_enabled: 1,
            center_lines: 0,
            render_flags_pass1: 0xFFFF_FFFF,
            wrap_mode: 1,
            render_flags_pass0: 0xFF14_1414,
            wrap_mode2: 0,
            justify: 0,
            auto_shrink: 0,
        },
        LayerType::Msk => LayerData::Mask {
            mode: [0; 3],
            anchor_x: [0; 4],
            anchor_y: [0; 4],
            width: 64.0,
            height: 64.0,
        },
        LayerType::Unknown => return None,
    })
}

impl UidLayer {
    pub(crate) fn from_parts(
        entry: [u8; ENTRY_SIZE],
        blob: Vec<u8>,
        extension: Option<UidExtension>,
        tracks: Vec<Track>,
    ) -> Self {
        Self {
            entry,
            blob,
            extension,
            tracks,
        }
    }

    /// A layer of `kind` with neutral values, without parent and without id.
    pub fn blank(kind: LayerType) -> Option<Self> {
        let mut builder = UidBuilder::new();
        builder.add(EntryCommon::default(), blank_data(kind)?);
        let file = UidFile::open(&builder.build()).ok()?;
        let mut layer = file.take_layers().pop()?;
        layer.set_layer_id(0);
        Some(layer)
    }

    pub(crate) fn entry(&self) -> &[u8; ENTRY_SIZE] {
        &self.entry
    }

    pub(crate) fn entry_mut(&mut self) -> &mut [u8; ENTRY_SIZE] {
        &mut self.entry
    }

    pub(crate) fn blob(&self) -> &[u8] {
        &self.blob
    }

    pub(crate) fn blob_mut(&mut self) -> &mut [u8] {
        &mut self.blob
    }

    /// The layer's extension, `None` when it has none.
    pub fn extension(&self) -> Option<&UidExtension> {
        self.extension.as_ref()
    }

    pub(crate) fn extension_mut(&mut self) -> Option<&mut UidExtension> {
        self.extension.as_mut()
    }

    /// Gives the layer an extension of `kind` with every word zero, or none.
    pub(crate) fn set_extension(&mut self, kind: Option<ExtensionType>) {
        self.extension = kind.map(|kind| UidExtension {
            type_id: kind.id() as u32,
            data: [0; EXTENSION_BYTES],
        });
    }

    fn reader(&self) -> Reader<'_> {
        Reader::new(&self.entry)
    }

    /// The id animations and embedded lookups name the layer by; 0 for none.
    pub fn layer_id(&self) -> u32 {
        self.reader().u32_at(OFFSET_LAYER_ID).unwrap_or(0)
    }

    pub(crate) fn set_layer_id(&mut self, id: u32) {
        Patch::new(&mut self.entry).u32(OFFSET_LAYER_ID, id);
    }

    /// The index of the parent layer in the file, `None` for a root.
    pub fn parent(&self) -> Option<usize> {
        usize::try_from(self.reader().i32_at(OFFSET_PARENT)?).ok()
    }

    /// Points the layer at another layer as its parent, or at none; the file's
    /// [`UidFile::set_parent`](super::UidFile::set_parent) checks the order, this does not.
    pub fn set_parent(&mut self, parent: Option<usize>) {
        let value = parent
            .and_then(|parent| i32::try_from(parent).ok())
            .unwrap_or(-1);
        Patch::new(&mut self.entry).i32(OFFSET_PARENT, value);
    }

    /// The layer type the entry names; `Unknown` for a type value no layer type has.
    pub fn layer_type(&self) -> LayerType {
        kind_of(self.reader().u32_at(OFFSET_TYPE).unwrap_or(u32::MAX))
    }

    /// Whether a container layer names a UID file it embeds.
    pub fn embeds_uid(&self) -> bool {
        self.layer_type() == LayerType::Loc && self.blob.first().is_some_and(|first| *first != 0)
    }

    /// Whether the entry's visible word is non-zero, the condition for a part created from the layer to start with its visible flag set.
    pub fn visible(&self) -> bool {
        self.reader().u32_at(OFFSET_VISIBLE).unwrap_or(0) != 0
    }

    pub fn z_order(&self) -> f32 {
        self.reader().f32_at(OFFSET_Z_ORDER).unwrap_or(0.0)
    }

    /// Whether the type data has the length a file of this type carries.
    pub(crate) fn blob_fits(&self) -> bool {
        self.blob.is_empty() || file_blob_size(self.layer_type()) == Some(self.blob.len())
    }

    /// The index in [`FIELDS`] of the field `name` as this layer carries it.
    pub fn field(&self, name: FieldName) -> Option<usize> {
        FIELDS
            .iter()
            .position(|def| def.name == name && def.applies(self))
    }

    /// Component `component` of field `field` of [`FIELDS`], `None` for a field this layer
    /// does not carry.
    pub fn value(&self, field: usize, component: u8) -> Option<f64> {
        FIELDS.get(field)?.get(self, component)
    }

    /// Sets component `component` of field `field` of [`FIELDS`] to `value`; an error for an index past [`FIELDS`], a text field, a field this layer does not carry, a component past the last or a value the field's type cannot hold unchanged.
    pub fn set_value(&mut self, field: usize, component: u8, value: f64) -> Result<(), UidError> {
        let def = FIELDS.get(field).ok_or(UidError::NoSuchField { field })?;
        if def.kind.is_text() {
            return Err(UidError::NotAText { field });
        }
        if !def.applies(self) {
            return Err(UidError::NotOnThisLayer { field });
        }
        if component >= def.components {
            return Err(UidError::NoSuchComponent { field, component });
        }
        if !def.set(self, component, value) {
            return Err(UidError::ValueOutOfRange { field });
        }
        Ok(())
    }

    /// Component `component` of the field `name` as this layer carries it.
    pub fn get(&self, name: FieldName, component: u8) -> Option<f64> {
        self.value(self.field(name)?, component)
    }

    /// Sets component `component` of the field `name` as this layer carries it, with the errors of [`Self::set_value`]; `NotOnThisLayer` when the layer carries no such field.
    pub fn set(&mut self, name: FieldName, component: u8, value: f64) -> Result<(), UidError> {
        let field = self
            .field(name)
            .ok_or(UidError::NotOnThisLayer { field: usize::MAX })?;
        self.set_value(field, component, value)
    }

    /// Keys `channel` to `value` for a part whose clock shows `time`, and switches the channel's
    /// tracks on. The key goes into the channel's last track, which the sampler applies over the
    /// others, or into a new one, at the time the sampler reads that track at; a key less than
    /// half a tick from that time takes the value instead. The track's range grows to hold
    /// `value`.
    pub fn key_at(&mut self, channel: Channel, time: f32, value: f32) -> Result<(), UidError> {
        let last = self.tracks.iter().rposition(|track| track.channel == channel);
        if !(time.is_finite() && value.is_finite()) {
            return Err(UidError::NotFinite {
                layer: usize::MAX,
                track: last.unwrap_or(self.tracks.len()),
            });
        }
        if let Some(group) = channel.animate_group() {
            self.set(FieldName::Animate, group, 1.0)?;
        }
        let at = match last {
            Some(at) => at,
            None => {
                self.tracks
                    .push(Track::new(channel, value, value, time, time));
                self.tracks.len() - 1
            }
        };
        let track = &mut self.tracks[at];
        track.include(value);
        let time = track.sample_time(time);
        let fraction = track.fraction_of(value);
        match track
            .keys
            .iter()
            .position(|key| (key.time - time).abs() < SAME_KEY)
        {
            Some(key) => track.keys[key].fraction = fraction,
            None => {
                let key = track.keys.partition_point(|key| key.time <= time);
                track.keys.insert(key, Key { time, fraction });
            }
        }
        Ok(())
    }

    /// Whether a track of the layer moves `channel`: the layer has one, and the channel's tracks
    /// are switched on. Always `false` for a text channel.
    pub fn animates(&self, channel: Channel) -> bool {
        channel.animate_group().is_some_and(|group| {
            self.get(FieldName::Animate, group)
                .is_some_and(|on| on != 0.0)
        }) && self.tracks.iter().any(|track| track.channel == channel)
    }

    /// The value the layer's tracks give `channel` for a part whose clock shows `clock`: that of
    /// the last of them, each laid over the one before. `None` when no track moves `channel`.
    pub fn value_at(&self, channel: Channel, clock: f32) -> Option<f32> {
        if !self.animates(channel) {
            return None;
        }
        self.tracks
            .iter()
            .filter(|track| track.channel == channel)
            .filter_map(|track| track.sample(clock))
            .next_back()
    }

    /// The text of a text field of [`FIELDS`], `None` for a field this layer does not carry.
    pub fn text(&self, field: usize) -> Option<String> {
        FIELDS.get(field)?.text(self)
    }

    /// Sets text field `field` of [`FIELDS`] to `text`, plain ASCII without NUL up to the field's capacity; an empty embedded UID name drops a container's type data, and a non-empty one gives it type data when it has none.
    pub fn set_text(&mut self, field: usize, text: &str) -> Result<(), UidError> {
        let def = FIELDS.get(field).ok_or(UidError::NoSuchField { field })?;
        if !def.kind.is_text() {
            return Err(UidError::NotAText { field });
        }
        if !def.applies(self) {
            return Err(UidError::NotOnThisLayer { field });
        }
        if !text.bytes().all(|byte| byte != 0 && byte.is_ascii()) {
            return Err(UidError::TextNotPlain { field });
        }
        let cap = def.text_capacity();
        if text.len() > cap {
            return Err(UidError::TextTooLong { field, cap });
        }
        if def.name == FieldName::EmbeddedName {
            if text.is_empty() {
                self.blob.clear();
                return Ok(());
            }
            if self.blob.is_empty() {
                self.blob = embedding_blob().ok_or(UidError::NotOnThisLayer { field })?;
            }
        }
        def.set_text(self, text);
        Ok(())
    }
}
