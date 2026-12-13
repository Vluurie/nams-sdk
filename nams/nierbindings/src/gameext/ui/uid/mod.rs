mod build;
mod compat;
mod fields;
mod file;
mod layer;
mod live;
mod parse;
mod source;
mod sprites;
mod typed;
mod xml;

pub use compat::Incompatibility;
pub use sprites::{AtlasTexture, Sprite, SpriteError, SpriteRect, SpriteTable};
pub use fields::{FIELDS, FieldDef, FieldGroup, FieldKind, FieldName, LayerSet, Place};
pub use file::{Problem, UidAnimation, UidFile, UidPiece};
pub use layer::{Key, Track, UidExtension, UidLayer};
pub use live::ApplyError;
pub use source::{UiArchive, UiCatalog, UiCatalogEntry, UiLocation, UidSourceError};
pub use typed::{
    AudioVisFields, BlurFields, ChromAberFields, CounterFields, EntryFields, FloatValueFields,
    GlitchBlockFields, GridNoiseFields, ImageFields, LayerBytes, LayerBytesMut, LensDistortFields,
    LoadedLayer, LoadedLayerMut, LocFields, MaskFields, MessageFields, NineGridFields, PieFields,
    PunchthroughFields, RetroGridFields, TextFields, TextScrambleFields, TilingFields, WaveFields,
};
pub use xml::UidXmlError;

use crate::gameext::ui::core::LayerType;

#[cfg(not(target_pointer_width = "64"))]
compile_error!("the UID offsets are computed in usize and assume a 64-bit target");

pub(crate) const HEADER_SIZE: usize = 0x30;
pub(crate) const ENTRY_SIZE: usize = 0x1b4;
pub(crate) const ENTRY2_SIZE: usize = 0x8;
pub(crate) const ANIM_SIZE: usize = 0x40;
pub(crate) const TRACK_HEADER_SIZE: usize = 0x20;
pub(crate) const KEY_SIZE: usize = 0x8;
pub(crate) const LAYER_REFS: usize = 48;
/// Every layer's extension data is this many words long.
pub(crate) const EXTENSION_WORDS: usize = 14;
pub(crate) const EXTENSION_BYTES: usize = EXTENSION_WORDS * 4;
/// Layer ids are listed as bytes by the animations, and `0xff` marks an unused entry.
pub const MAX_LAYERS: usize = 254;
/// A layer id of 0 means the layer has none.
pub const MIN_LAYER_ID: u32 = 1;
/// The parser's id lookup covers ids up to 99.
pub const MAX_LAYER_ID: u32 = 99;
/// The parser refuses a layer nested deeper.
pub const MAX_DEPTH: u32 = 9;
/// The last layer index the controller's id lookup can hold: it stores entry indices as signed
/// bytes, so a layer with an id, or one an animation moves, past this is treated as missing.
pub const MAX_LOOKUP_INDEX: usize = 127;
/// The highest track channel the parser knows: 0 to 15 move the affine unit, 16 to 18 the text
/// of a message or counter layer.
pub const MAX_CHANNEL: u32 = 18;

pub(crate) const OFFSET_PARENT: usize = 0x44;
pub(crate) const OFFSET_LAYER_ID: usize = 0x48;
pub(crate) const OFFSET_VISIBLE: usize = 0x4c;
pub(crate) const OFFSET_DEPTH: usize = 0x50;
pub(crate) const OFFSET_Z_ORDER: usize = 0x64;
pub(crate) const OFFSET_RANDOMS: usize = 0x98;
pub(crate) const OFFSET_TYPE: usize = 0x198;
pub(crate) const OFFSET_EXT_TYPE: usize = 0x19c;
pub(crate) const OFFSET_TRACK_COUNT: usize = 0x1a0;
pub(crate) const OFFSET_BLOB: usize = 0x1a4;
pub(crate) const OFFSET_EXT: usize = 0x1a8;
pub(crate) const OFFSET_TRACKS: usize = 0x1ac;
/// Step-sampled texture swap keys; the shipped files never set it and the model does not carry
/// it.
pub(crate) const OFFSET_TEXTURE_SWAP: usize = 0x1b0;
pub(crate) const RANDOM_UNIT_SIZE: usize = 16;
pub(crate) const RANDOM_UNITS: usize = 16;

const _: () = assert!(HEADER_SIZE >= 0x20);
const _: () = assert!(TRACK_HEADER_SIZE >= 0x20);
const _: () = assert!(KEY_SIZE >= 6);
const _: () = assert!(ANIM_SIZE >= 0x10 + LAYER_REFS);
const _: () = assert!(OFFSET_RANDOMS + RANDOM_UNITS * RANDOM_UNIT_SIZE <= OFFSET_TYPE);
const _: () = assert!(OFFSET_TEXTURE_SWAP + 4 <= ENTRY_SIZE);
const _: () = assert!(OFFSET_TRACKS + 4 <= OFFSET_TEXTURE_SWAP);
const _: () = assert!(OFFSET_EXT + 4 <= OFFSET_TRACKS);
const _: () = assert!(OFFSET_BLOB + 4 <= OFFSET_EXT);
const _: () = assert!(OFFSET_TRACK_COUNT + 4 <= OFFSET_BLOB);
const _: () = assert!(OFFSET_EXT_TYPE + 4 <= OFFSET_TRACK_COUNT);
const _: () = assert!(OFFSET_TYPE + 4 <= OFFSET_EXT_TYPE);
const _: () = assert!(OFFSET_Z_ORDER + 4 <= OFFSET_RANDOMS);
const _: () = assert!(OFFSET_DEPTH + 4 <= OFFSET_Z_ORDER);
const _: () = assert!(OFFSET_VISIBLE + 4 <= OFFSET_DEPTH);
const _: () = assert!(OFFSET_LAYER_ID + 4 <= OFFSET_VISIBLE);
const _: () = assert!(OFFSET_PARENT + 4 <= OFFSET_LAYER_ID);
const _: () = assert!(MAX_LAYER_ID < 0xff);

/// The bytes a layer's type data takes in a file.
pub(crate) const fn file_blob_size(kind: LayerType) -> Option<usize> {
    Some(match kind {
        LayerType::Loc => 0x18,
        LayerType::Img => 0x4c,
        LayerType::NineGrid => 0x30,
        LayerType::Msg => 0x94,
        LayerType::Str => 0x60,
        LayerType::Txt => 0x60,
        LayerType::Msk => 0x14,
        LayerType::Unknown => return None,
    })
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UidError {
    TooShort,
    BadOffset {
        at: usize,
    },
    /// A section would not fit the file's 32-bit offsets.
    TooLarge,
    TooManyLayers {
        count: usize,
    },
    NoSuchLayer {
        index: usize,
    },
    UnknownLayerType {
        index: usize,
    },
    /// The type data is shorter than the parser reads.
    BlobTooShort {
        index: usize,
    },
    /// The extension data is not a known type with its fourteen words.
    BadExtension {
        index: usize,
    },
    /// The extension does not draw this layer type, so the layer would draw as usual or not at
    /// all.
    ExtensionNotForLayer {
        index: usize,
    },
    HasChildren {
        index: usize,
    },
    /// A parent has to come before its children.
    ParentAfterChild {
        index: usize,
    },
    WouldCycle {
        index: usize,
    },
    TooDeep {
        index: usize,
    },
    LayerIdOutOfRange {
        index: usize,
        id: u32,
    },
    /// A layer with an id, or one an animation moves, sits past the last index the controller's
    /// id lookup can hold ([`MAX_LOOKUP_INDEX`]); the engine treats it as missing.
    LayerBeyondLookup {
        index: usize,
    },
    DuplicateLayerId {
        id: u32,
    },
    NoFreeLayerId,
    BadFrameDuration,
    NoSuchAnimation {
        index: usize,
    },
    LayerRefsFull {
        animation: usize,
    },
    /// An animation lists a value no layer id can have.
    BadLayerRef {
        animation: usize,
        id: u32,
    },
    NoSuchTrack {
        layer: usize,
        track: usize,
    },
    EmptyTrack {
        layer: usize,
        track: usize,
    },
    BadChannel {
        layer: usize,
        track: usize,
        channel: u32,
    },
    KeysUnordered {
        layer: usize,
        track: usize,
    },
    NoSuchKey {
        layer: usize,
        track: usize,
        key: usize,
    },
    /// A frame, time or value is infinite or not a number.
    NotFinite {
        layer: usize,
        track: usize,
    },
    NoSuchField {
        field: usize,
    },
    NotOnThisLayer {
        field: usize,
    },
    NoSuchComponent {
        field: usize,
        component: u8,
    },
    /// The value does not fit the field's type.
    ValueOutOfRange {
        field: usize,
    },
    NotAText {
        field: usize,
    },
    TextTooLong {
        field: usize,
        cap: usize,
    },
    /// A text holds a NUL or a character outside ASCII.
    TextNotPlain {
        field: usize,
    },
    /// A frame of the animation is infinite or not a number.
    AnimationNotFinite {
        animation: usize,
    },
}

/// One animated value of a part: 0 to 15 in the order of the part's affine unit, 16 to 18 the
/// text spacing of a message or counter layer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Channel {
    TranslationX,
    TranslationY,
    TranslationZ,
    RotationX,
    RotationY,
    RotationZ,
    ScaleX,
    ScaleY,
    ColorR,
    ColorG,
    ColorB,
    Alpha,
    GradientColorR,
    GradientColorG,
    GradientColorB,
    GradientColorA,
    LetterSpacing,
    LineSpacing,
    TextSlot3,
    Other(u32),
}

impl Channel {
    /// The channel a track names by `index`, `Other` for an index past 18.
    pub const fn from_index(index: u32) -> Self {
        match index {
            0 => Self::TranslationX,
            1 => Self::TranslationY,
            2 => Self::TranslationZ,
            3 => Self::RotationX,
            4 => Self::RotationY,
            5 => Self::RotationZ,
            6 => Self::ScaleX,
            7 => Self::ScaleY,
            8 => Self::ColorR,
            9 => Self::ColorG,
            10 => Self::ColorB,
            11 => Self::Alpha,
            12 => Self::GradientColorR,
            13 => Self::GradientColorG,
            14 => Self::GradientColorB,
            15 => Self::GradientColorA,
            16 => Self::LetterSpacing,
            17 => Self::LineSpacing,
            18 => Self::TextSlot3,
            other => Self::Other(other),
        }
    }

    /// The index a track names the channel by; `Other` gives back its own number.
    pub const fn index(self) -> u32 {
        match self {
            Self::TranslationX => 0,
            Self::TranslationY => 1,
            Self::TranslationZ => 2,
            Self::RotationX => 3,
            Self::RotationY => 4,
            Self::RotationZ => 5,
            Self::ScaleX => 6,
            Self::ScaleY => 7,
            Self::ColorR => 8,
            Self::ColorG => 9,
            Self::ColorB => 10,
            Self::Alpha => 11,
            Self::GradientColorR => 12,
            Self::GradientColorG => 13,
            Self::GradientColorB => 14,
            Self::GradientColorA => 15,
            Self::LetterSpacing => 16,
            Self::LineSpacing => 17,
            Self::TextSlot3 => 18,
            Self::Other(other) => other,
        }
    }

    /// The channel that moves component `component` of the layer field `name`, which the sampler
    /// copies from the entry into the affine unit before it applies the tracks.
    pub fn of_field(name: FieldName, component: u8) -> Option<Self> {
        let component = u32::from(component);
        let index = match (name, component) {
            (FieldName::Translation, 0..=2) => component,
            (FieldName::Rotation, 0..=2) => 3 + component,
            (FieldName::Scale, 0..=1) => 6 + component,
            (FieldName::Color, 0..=2) => 8 + component,
            (FieldName::Alpha, 0) => 11,
            (FieldName::GradientColor, 0..=3) => 12 + component,
            _ => return None,
        };
        Some(Self::from_index(index))
    }

    /// The component of the layer's `Animate` field that switches the channel's tracks on; the
    /// sampler skips a track whose component is off. Text channels have none.
    pub const fn animate_group(self) -> Option<u8> {
        match self.index() {
            0..=2 => Some(0),
            3..=5 => Some(1),
            6..=7 => Some(2),
            8..=15 => Some(3),
            _ => None,
        }
    }
}

const _: () = assert!(Channel::TextSlot3.index() == MAX_CHANNEL);
