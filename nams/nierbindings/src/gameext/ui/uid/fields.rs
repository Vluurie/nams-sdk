use crate::gameext::bytes::{Patch, Reader};
use crate::gameext::ui::core::LayerType;
use crate::gameext::ui::extension::ExtensionType;

use super::{
    EXTENSION_BYTES, OFFSET_DEPTH, OFFSET_PARENT, OFFSET_TYPE, UidExtension, UidLayer,
    file_blob_size,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FieldGroup {
    Transform,
    Color,
    Layout,
    Random,
    Container,
    Image,
    NineGrid,
    Message,
    Counter,
    Text,
    Mask,
    Extension,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FieldKind {
    F32,
    I32,
    U32,
    I16,
    U16,
    I8,
    U8,
    Bool8,
    Bool32,
    /// A NUL-terminated string; `components` is its capacity in bytes, terminator included.
    Text,
    /// A string of up to `components` bytes that may fill them all, zero-padded otherwise.
    Chars,
}

impl FieldKind {
    /// The bytes one component of this kind takes; a text takes one per character.
    pub const fn size(self) -> usize {
        match self {
            Self::F32 | Self::I32 | Self::U32 | Self::Bool32 => 4,
            Self::I16 | Self::U16 => 2,
            Self::I8 | Self::U8 | Self::Bool8 | Self::Text | Self::Chars => 1,
        }
    }

    /// Whether the kind holds a string, `Text` or `Chars`, rather than a number.
    pub const fn is_text(self) -> bool {
        matches!(self, Self::Text | Self::Chars)
    }

    /// Whether `value` can be stored as this kind without changing it.
    fn holds(self, value: f64) -> bool {
        if !value.is_finite() {
            return false;
        }
        let whole = value.fract() == 0.0;
        match self {
            Self::F32 => value.abs() <= f64::from(f32::MAX),
            Self::I32 => whole && (f64::from(i32::MIN)..=f64::from(i32::MAX)).contains(&value),
            Self::U32 => whole && (0.0..=f64::from(u32::MAX)).contains(&value),
            Self::I16 => whole && (f64::from(i16::MIN)..=f64::from(i16::MAX)).contains(&value),
            Self::U16 => whole && (0.0..=f64::from(u16::MAX)).contains(&value),
            Self::I8 => whole && (f64::from(i8::MIN)..=f64::from(i8::MAX)).contains(&value),
            Self::U8 => whole && (0.0..=f64::from(u8::MAX)).contains(&value),
            Self::Bool8 | Self::Bool32 => true,
            Self::Text | Self::Chars => false,
        }
    }
}

/// Where a field lives: in the layer's entry, in its type data or in its extension words.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    Entry,
    Blob,
    Extension,
}

/// The layer types that carry a field.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LayerSet(u8);

impl LayerSet {
    pub const ALL: Self = Self(0x7f);

    const fn bit(kind: LayerType) -> u8 {
        match kind {
            LayerType::Loc => 1,
            LayerType::Img => 2,
            LayerType::NineGrid => 4,
            LayerType::Msg => 8,
            LayerType::Str => 16,
            LayerType::Txt => 32,
            LayerType::Msk => 64,
            LayerType::Unknown => 0,
        }
    }

    /// The set holding only `kind`; empty for `Unknown`.
    pub const fn of(kind: LayerType) -> Self {
        Self(Self::bit(kind))
    }

    /// Whether `kind` is in the set; never for `Unknown`.
    pub const fn contains(self, kind: LayerType) -> bool {
        self.0 & Self::bit(kind) != 0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FieldName {
    Translation,
    Rotation,
    Scale,
    Color,
    Alpha,
    /// The gradient's target color and the value of channels 12 to 15.
    GradientColor,
    Visible,
    GradientMode,
    GradientOffset,
    GradientLength,
    /// Bits 6 and 7 the horizontal anchor, 4 and 5 the vertical anchor, 2 and 3 the pivot mode.
    AnchorPivot,
    ZOrder,
    IgnoreParentPosition,
    IgnoreParentRotation,
    IgnoreParentScale,
    IgnoreParentColor,
    /// Per group (translation, rotation, scale, color): whether tracks of that group play.
    Animate,
    /// Per group (translation, rotation, scale, color): whether its random units run.
    RandomEnabled,
    RandomDuration,
    RandomCycles,
    RandomAmplitude,
    /// 0 linear, 1 catmull-rom, 2 step; channels 8 to 15 always run linear.
    RandomInterpolation,
    EmbeddedName,
    EmbeddedPart,
    DefaultAnimation,
    Width,
    Height,
    AnchorX,
    AnchorY,
    /// The blend state the quad draws with.
    BlendStateIndex,
    /// 0, 1 or 2: how the texture blends at the pivot.
    PivotBlendMode,
    RenderMode,
    TextureHash,
    SpriteId,
    UseCrop,
    TextureFlags,
    TileMode,
    FlipX,
    FlipY,
    Crop,
    FrameCount,
    Center,
    Border,
    UseSpriteSize,
    AlphaFlag,
    ScaleMode,
    MessageFlags,
    McdName,
    MessageIds,
    Paragraph,
    /// Per message slot.
    SlotSpacing,
    AnchorPacked,
    ShadowOffset,
    LetterSpacing,
    LineSpacing,
    RenderAlign,
    ShadowColor,
    MainColor,
    AnchorH,
    AnchorV,
    /// The glyph set of the message font the digits come from.
    FontId,
    ShadowPivotBlendMode,
    MainPivotBlendMode,
    ShadowBlendStateIndex,
    MainBlendStateIndex,
    ShadowTextureFlags,
    MainTextureFlags,
    FontGuid,
    Position,
    TextScale,
    AlignH,
    AlignV,
    OffsetAlign,
    Enabled,
    CenterLines,
    WrapMode,
    WrapMode2,
    Justify,
    AutoShrink,
    /// Masks with a rectangle instead of a texture.
    MaskRect,
    /// Masks with the full color, alpha included, instead of the color alone.
    MaskFullAlpha,
    /// Which mask texture.
    MaskTexture,
    /// Degrees.
    PieStartAngle,
    /// Degrees.
    PieEndAngle,
    PieUsePivot,
    TilingMode,
    WaveSegments,
    WaveUpdateFrames,
    /// Percent.
    WaveLargeProbability,
    WaveSmallShift,
    WaveLargeShift,
    /// 0 default, 1 blur layer, 2 first capture.
    BlurMode,
    BlurUseAlpha,
    BlurStrength,
    PunchPattern,
    PunchStartFrame,
    PunchEndFrame,
    PunchReversed,
    PunchEdgeMode,
    /// Percent.
    PunchEdgeAmount,
    /// 0 to 255 per component.
    PunchEdgeColor,
    /// Percent.
    PunchEdgeAlpha,
    /// 1 to 200.
    GlitchBlocks,
    GlitchLifetimeFrames,
    GlitchLifetimeRandom,
    GlitchUvFlip,
    GlitchTextureSource,
    /// Percent.
    GlitchSpawnRate,
    /// Percent of the screen per axis; negative spreads both ways.
    GlitchPositionRate,
    /// Percent of the screen per axis; negative spreads both ways.
    GlitchSizeRate,
    /// Per channel; negative spreads both ways.
    GlitchColorShift,
    ChromMode,
    ChromUseColorAnim2,
    ChromShift,
    LensMode,
    LensDistortion,
    LensVignette,
    LensStretch,
    LensRedShift,
    LensGreenShift,
    LensBlueShift,
    LensMonochrome,
    NoiseGrid,
    NoiseColor,
    NoiseMonochrome,
    RetroMode,
    RetroGridSize,
    RetroMonochrome,
    /// 0 to 4.
    RetroPalette,
    RetroTone,
    RetroVShift,
    FloatDebug,
    FloatAppearFrames,
    FloatShift,
    FloatDisplayFrames,
    FloatDisappearFrames,
    AudioCount,
    AudioInterval,
    ScrambleUpdateFrames,
    /// Percent.
    ScrambleSpawnRate,
}

/// One value of a layer: where it lives and how it is stored. Its index in [`FIELDS`] names it.
#[derive(Clone, Copy, Debug)]
pub struct FieldDef {
    pub name: FieldName,
    pub group: FieldGroup,
    pub layers: LayerSet,
    pub place: Place,
    /// The extension type an extension field belongs to.
    pub extension: Option<ExtensionType>,
    pub offset: usize,
    pub kind: FieldKind,
    /// Values side by side, `stride` bytes apart; the capacity for a text.
    pub components: u8,
    pub stride: usize,
}

impl FieldDef {
    const fn entry(
        name: FieldName,
        group: FieldGroup,
        offset: usize,
        kind: FieldKind,
        components: u8,
    ) -> Self {
        Self {
            name,
            group,
            layers: LayerSet::ALL,
            place: Place::Entry,
            extension: None,
            offset,
            kind,
            components,
            stride: kind.size(),
        }
    }

    const fn blob(
        name: FieldName,
        group: FieldGroup,
        layer: LayerType,
        offset: usize,
        kind: FieldKind,
        components: u8,
    ) -> Self {
        Self {
            name,
            group,
            layers: LayerSet::of(layer),
            place: Place::Blob,
            extension: None,
            offset,
            kind,
            components,
            stride: kind.size(),
        }
    }

    const fn extension(
        name: FieldName,
        extension: ExtensionType,
        offset: usize,
        kind: FieldKind,
        components: u8,
    ) -> Self {
        Self {
            name,
            group: FieldGroup::Extension,
            layers: LayerSet::ALL,
            place: Place::Extension,
            extension: Some(extension),
            offset,
            kind,
            components,
            stride: kind.size(),
        }
    }

    const fn stride(mut self, stride: usize) -> Self {
        self.stride = stride;
        self
    }

    /// The byte after the field's last component.
    const fn end(&self) -> usize {
        self.offset + (self.components as usize - 1) * self.stride + self.kind.size()
    }

    /// Whether a change reaches a part that is already on screen: the layout values of the part
    /// are read again every tick and render, a layer's values every render, an extension's words
    /// through its parser. What the parser resolves into other objects when the UI is created
    /// (embedded UIs, textures, fonts, message texts), the random units, the tracks and the
    /// text layer's font layout change only when the UI is created again.
    pub const fn live(&self) -> bool {
        match self.place {
            Place::Extension => true,
            Place::Entry => matches!(
                self.name,
                FieldName::Translation
                    | FieldName::Rotation
                    | FieldName::Scale
                    | FieldName::Color
                    | FieldName::Alpha
                    | FieldName::GradientColor
                    | FieldName::Visible
                    | FieldName::GradientMode
                    | FieldName::GradientOffset
                    | FieldName::GradientLength
                    | FieldName::AnchorPivot
                    | FieldName::ZOrder
                    | FieldName::IgnoreParentPosition
                    | FieldName::IgnoreParentRotation
                    | FieldName::IgnoreParentScale
                    | FieldName::IgnoreParentColor
            ),
            Place::Blob => matches!(
                self.name,
                FieldName::Width
                    | FieldName::Height
                    | FieldName::AnchorX
                    | FieldName::AnchorY
                    | FieldName::BlendStateIndex
                    | FieldName::PivotBlendMode
                    | FieldName::RenderMode
                    | FieldName::UseCrop
                    | FieldName::TextureFlags
                    | FieldName::AlphaFlag
                    | FieldName::TileMode
                    | FieldName::FlipX
                    | FieldName::FlipY
                    | FieldName::Crop
                    | FieldName::FrameCount
                    | FieldName::Center
                    | FieldName::Border
                    | FieldName::UseSpriteSize
                    | FieldName::ScaleMode
                    | FieldName::Paragraph
                    | FieldName::SlotSpacing
                    | FieldName::AnchorPacked
                    | FieldName::ShadowOffset
                    | FieldName::LetterSpacing
                    | FieldName::LineSpacing
                    | FieldName::ShadowColor
                    | FieldName::MainColor
                    | FieldName::AnchorH
                    | FieldName::AnchorV
                    | FieldName::FontId
                    | FieldName::ShadowPivotBlendMode
                    | FieldName::MainPivotBlendMode
                    | FieldName::ShadowBlendStateIndex
                    | FieldName::MainBlendStateIndex
                    | FieldName::ShadowTextureFlags
                    | FieldName::MainTextureFlags
                    | FieldName::MaskRect
                    | FieldName::MaskFullAlpha
                    | FieldName::MaskTexture
            ),
        }
    }

    /// Whether `layer` carries this field.
    pub fn applies(&self, layer: &UidLayer) -> bool {
        if !self.layers.contains(layer.layer_type()) {
            return false;
        }
        match self.place {
            Place::Entry => true,
            // A container that embeds nothing has no data block; naming a UID gives it one.
            Place::Blob => !layer.blob().is_empty() || self.name == FieldName::EmbeddedName,
            Place::Extension => match (layer.extension(), self.extension) {
                (Some(extension), Some(kind)) => extension.kind() == kind,
                _ => false,
            },
        }
    }

    fn bytes<'a>(&self, layer: &'a UidLayer) -> &'a [u8] {
        match self.place {
            Place::Entry => layer.entry().as_slice(),
            Place::Blob => layer.blob(),
            Place::Extension => layer.extension().map_or(&[], UidExtension::bytes),
        }
    }

    fn bytes_mut<'a>(&self, layer: &'a mut UidLayer) -> &'a mut [u8] {
        match self.place {
            Place::Entry => layer.entry_mut().as_mut_slice(),
            Place::Blob => layer.blob_mut(),
            Place::Extension => layer
                .extension_mut()
                .map_or(Default::default(), UidExtension::bytes_mut),
        }
    }

    fn at(&self, component: u8) -> Option<usize> {
        (component < self.components).then(|| self.offset + component as usize * self.stride)
    }

    /// Component `component` as a number, `None` for a text, a layer without the field or a
    /// component past the last.
    pub fn get(&self, layer: &UidLayer, component: u8) -> Option<f64> {
        if !self.applies(layer) {
            return None;
        }
        self.read(self.bytes(layer), component)
    }

    /// Component `component` read from `bytes`, the bytes of the field's place; `None` for a
    /// text or a component past the last.
    pub(crate) fn read(&self, bytes: &[u8], component: u8) -> Option<f64> {
        if self.kind.is_text() {
            return None;
        }
        let at = self.at(component)?;
        let reader = Reader::new(bytes);
        Some(match self.kind {
            FieldKind::F32 => f64::from(reader.f32_at(at)?),
            FieldKind::I32 => f64::from(reader.i32_at(at)?),
            FieldKind::U32 => f64::from(reader.u32_at(at)?),
            FieldKind::I16 => f64::from(reader.i16_at(at)?),
            FieldKind::U16 => f64::from(reader.u16_at(at)?),
            FieldKind::I8 => f64::from(reader.i8_at(at)?),
            FieldKind::U8 => f64::from(reader.u8_at(at)?),
            FieldKind::Bool8 => f64::from(u8::from(reader.u8_at(at)? != 0)),
            FieldKind::Bool32 => f64::from(u8::from(reader.u32_at(at)? != 0)),
            FieldKind::Text | FieldKind::Chars => return None,
        })
    }

    /// Writes `value` as the field's type; `false` when it does not fit. The caller checked the
    /// field applies.
    pub(crate) fn set(&self, layer: &mut UidLayer, component: u8, value: f64) -> bool {
        self.write(self.bytes_mut(layer), component, value)
    }

    /// Writes `value` as the field's type into `bytes`, the bytes of the field's place; `false`
    /// when it does not fit.
    pub(crate) fn write(&self, bytes: &mut [u8], component: u8, value: f64) -> bool {
        let Some(at) = self.at(component) else {
            return false;
        };
        if !self.kind.holds(value) {
            return false;
        }
        let mut patch = Patch::new(bytes);
        match self.kind {
            FieldKind::F32 => patch.f32(at, value as f32),
            FieldKind::I32 => patch.i32(at, value as i32),
            FieldKind::U32 => patch.u32(at, value as u32),
            FieldKind::I16 => patch.i16(at, value as i16),
            FieldKind::U16 => patch.u16(at, value as u16),
            FieldKind::I8 => patch.i8(at, value as i8),
            FieldKind::U8 => patch.u8(at, value as u8),
            FieldKind::Bool8 => patch.u8(at, u8::from(value != 0.0)),
            FieldKind::Bool32 => patch.u32(at, u32::from(value != 0.0)),
            FieldKind::Text | FieldKind::Chars => return false,
        };
        true
    }

    /// The text of a text field, `None` for a number or a layer without the field.
    pub fn text(&self, layer: &UidLayer) -> Option<String> {
        if !self.kind.is_text() || !self.applies(layer) {
            return None;
        }
        self.read_text(self.bytes(layer))
    }

    /// The text in `bytes`, the bytes of the field's place.
    pub(crate) fn read_text(&self, bytes: &[u8]) -> Option<String> {
        Reader::new(bytes)
            .cstr_at(self.offset, self.components as usize)
            .map(str::to_owned)
    }

    /// The longest text the field takes.
    pub fn text_capacity(&self) -> usize {
        let cap = self.components as usize;
        match self.kind {
            FieldKind::Chars => cap,
            _ => cap.saturating_sub(1),
        }
    }

    /// Writes `text` zero-padded into the field; the caller checked it fits.
    pub(crate) fn set_text(&self, layer: &mut UidLayer, text: &str) {
        self.write_text(self.bytes_mut(layer), text);
    }

    /// Writes `text` zero-padded into `bytes`, the bytes of the field's place; the caller checked
    /// it fits.
    pub(crate) fn write_text(&self, bytes: &mut [u8], text: &str) {
        let mut padded = vec![0u8; self.components as usize];
        let len = text.len().min(self.text_capacity());
        padded[..len].copy_from_slice(&text.as_bytes()[..len]);
        Patch::new(bytes).bytes(self.offset, &padded);
    }
}

use ExtensionType as X;
use FieldGroup as G;
use FieldKind as K;
use FieldName as N;
use LayerType as L;

pub(super) const FIELD_TABLE: &[FieldDef] = &[
    FieldDef::entry(N::Translation, G::Transform, 0x00, K::F32, 3),
    FieldDef::entry(N::Rotation, G::Transform, 0x0c, K::F32, 3),
    FieldDef::entry(N::Scale, G::Transform, 0x18, K::F32, 3),
    FieldDef::entry(N::Color, G::Color, 0x24, K::F32, 3),
    FieldDef::entry(N::Alpha, G::Color, 0x30, K::F32, 1),
    FieldDef::entry(N::GradientColor, G::Color, 0x34, K::F32, 4),
    FieldDef::entry(N::Visible, G::Layout, 0x4c, K::Bool32, 1),
    FieldDef::entry(N::GradientMode, G::Color, 0x58, K::U16, 1),
    FieldDef::entry(N::GradientOffset, G::Color, 0x5a, K::U16, 1),
    FieldDef::entry(N::GradientLength, G::Color, 0x5c, K::U16, 1),
    FieldDef::entry(N::AnchorPivot, G::Layout, 0x60, K::U32, 1),
    FieldDef::entry(N::ZOrder, G::Layout, 0x64, K::F32, 1),
    FieldDef::entry(N::IgnoreParentPosition, G::Layout, 0x68, K::Bool32, 1),
    FieldDef::entry(N::IgnoreParentRotation, G::Layout, 0x74, K::Bool32, 1),
    FieldDef::entry(N::IgnoreParentScale, G::Layout, 0x80, K::Bool32, 1),
    FieldDef::entry(N::IgnoreParentColor, G::Layout, 0x8c, K::Bool32, 1),
    FieldDef::entry(N::Animate, G::Transform, 0x6c, K::Bool32, 4).stride(12),
    FieldDef::entry(N::RandomEnabled, G::Random, 0x70, K::Bool32, 4).stride(12),
    FieldDef::entry(N::RandomDuration, G::Random, 0x98, K::F32, 16).stride(16),
    FieldDef::entry(N::RandomCycles, G::Random, 0x9c, K::I32, 16).stride(16),
    FieldDef::entry(N::RandomAmplitude, G::Random, 0xa0, K::F32, 16).stride(16),
    FieldDef::entry(N::RandomInterpolation, G::Random, 0xa4, K::U32, 16).stride(16),
    FieldDef::blob(N::EmbeddedName, G::Container, L::Loc, 0x00, K::Text, 16),
    FieldDef::blob(N::EmbeddedPart, G::Container, L::Loc, 0x10, K::U8, 1),
    FieldDef::blob(N::DefaultAnimation, G::Container, L::Loc, 0x14, K::I32, 1),
    FieldDef::blob(N::Width, G::Image, L::Img, 0x00, K::F32, 1),
    FieldDef::blob(N::Height, G::Image, L::Img, 0x04, K::F32, 1),
    FieldDef::blob(N::AnchorX, G::Image, L::Img, 0x08, K::I32, 1),
    FieldDef::blob(N::AnchorY, G::Image, L::Img, 0x0c, K::I32, 1),
    FieldDef::blob(N::BlendStateIndex, G::Image, L::Img, 0x10, K::I32, 1),
    FieldDef::blob(N::PivotBlendMode, G::Image, L::Img, 0x14, K::I32, 1),
    FieldDef::blob(N::RenderMode, G::Image, L::Img, 0x18, K::I32, 1),
    FieldDef::blob(N::TextureHash, G::Image, L::Img, 0x1c, K::U32, 1),
    FieldDef::blob(N::SpriteId, G::Image, L::Img, 0x20, K::U32, 1),
    FieldDef::blob(N::UseCrop, G::Image, L::Img, 0x24, K::Bool8, 1),
    FieldDef::blob(N::TextureFlags, G::Image, L::Img, 0x25, K::Bool8, 1),
    FieldDef::blob(N::AlphaFlag, G::Image, L::Img, 0x26, K::Bool8, 1),
    FieldDef::blob(N::TileMode, G::Image, L::Img, 0x27, K::U8, 1),
    FieldDef::blob(N::FlipX, G::Image, L::Img, 0x28, K::Bool8, 1),
    FieldDef::blob(N::FlipY, G::Image, L::Img, 0x29, K::Bool8, 1),
    FieldDef::blob(N::Crop, G::Image, L::Img, 0x2c, K::F32, 4),
    FieldDef::blob(N::FrameCount, G::Image, L::Img, 0x40, K::F32, 1),
    FieldDef::blob(N::Center, G::NineGrid, L::NineGrid, 0x00, K::F32, 2),
    FieldDef::blob(N::Border, G::NineGrid, L::NineGrid, 0x08, K::F32, 2),
    FieldDef::blob(N::AnchorX, G::NineGrid, L::NineGrid, 0x10, K::I32, 1),
    FieldDef::blob(N::AnchorY, G::NineGrid, L::NineGrid, 0x14, K::I32, 1),
    FieldDef::blob(N::BlendStateIndex, G::NineGrid, L::NineGrid, 0x18, K::I32, 1),
    FieldDef::blob(N::PivotBlendMode, G::NineGrid, L::NineGrid, 0x1c, K::I32, 1),
    FieldDef::blob(N::TextureHash, G::NineGrid, L::NineGrid, 0x20, K::U32, 1),
    FieldDef::blob(N::SpriteId, G::NineGrid, L::NineGrid, 0x24, K::U32, 1),
    FieldDef::blob(N::UseSpriteSize, G::NineGrid, L::NineGrid, 0x28, K::Bool8, 1),
    FieldDef::blob(N::TextureFlags, G::NineGrid, L::NineGrid, 0x29, K::Bool8, 1),
    FieldDef::blob(N::FlipX, G::NineGrid, L::NineGrid, 0x2a, K::Bool8, 1),
    FieldDef::blob(N::FlipY, G::NineGrid, L::NineGrid, 0x2b, K::Bool8, 1),
    FieldDef::blob(N::AlphaFlag, G::NineGrid, L::NineGrid, 0x2c, K::Bool8, 1),
    FieldDef::blob(N::ScaleMode, G::NineGrid, L::NineGrid, 0x2d, K::Bool8, 1),
    FieldDef::blob(N::MessageFlags, G::Message, L::Msg, 0x00, K::U32, 1),
    FieldDef::blob(N::McdName, G::Message, L::Msg, 0x04, K::Text, 16),
    FieldDef::blob(N::MessageIds, G::Message, L::Msg, 0x14, K::U32, 8),
    FieldDef::blob(N::Paragraph, G::Message, L::Msg, 0x34, K::I32, 1),
    FieldDef::blob(N::SlotSpacing, G::Message, L::Msg, 0x38, K::F32, 8),
    FieldDef::blob(N::AnchorPacked, G::Message, L::Msg, 0x58, K::U8, 1),
    FieldDef::blob(N::ShadowOffset, G::Message, L::Msg, 0x5a, K::I8, 2),
    FieldDef::blob(N::LetterSpacing, G::Message, L::Msg, 0x5c, K::F32, 1),
    FieldDef::blob(N::LineSpacing, G::Message, L::Msg, 0x60, K::F32, 1),
    FieldDef::blob(N::RenderAlign, G::Message, L::Msg, 0x70, K::U16, 2),
    FieldDef::blob(N::ShadowColor, G::Message, L::Msg, 0x74, K::F32, 4),
    FieldDef::blob(N::MainColor, G::Message, L::Msg, 0x84, K::F32, 4),
    FieldDef::blob(N::AnchorH, G::Counter, L::Str, 0x08, K::U32, 1),
    FieldDef::blob(N::AnchorV, G::Counter, L::Str, 0x0c, K::U32, 1),
    FieldDef::blob(N::LetterSpacing, G::Counter, L::Str, 0x10, K::F32, 1),
    FieldDef::blob(N::FontId, G::Counter, L::Str, 0x1c, K::U32, 1),
    FieldDef::blob(N::ShadowPivotBlendMode, G::Counter, L::Str, 0x24, K::U32, 1),
    FieldDef::blob(N::MainPivotBlendMode, G::Counter, L::Str, 0x28, K::U32, 1),
    FieldDef::blob(N::ShadowBlendStateIndex, G::Counter, L::Str, 0x2c, K::U32, 1),
    FieldDef::blob(N::MainBlendStateIndex, G::Counter, L::Str, 0x30, K::U32, 1),
    FieldDef::blob(N::ShadowColor, G::Counter, L::Str, 0x34, K::F32, 4),
    FieldDef::blob(N::MainColor, G::Counter, L::Str, 0x44, K::F32, 4),
    FieldDef::blob(N::ShadowTextureFlags, G::Counter, L::Str, 0x54, K::I16, 1),
    FieldDef::blob(N::MainTextureFlags, G::Counter, L::Str, 0x56, K::I16, 1),
    FieldDef::blob(N::ShadowOffset, G::Counter, L::Str, 0x58, K::F32, 2),
    FieldDef::blob(N::FontGuid, G::Text, L::Txt, 0x00, K::Chars, 36),
    FieldDef::blob(N::Position, G::Text, L::Txt, 0x30, K::I16, 4),
    FieldDef::blob(N::TextScale, G::Text, L::Txt, 0x38, K::F32, 2),
    FieldDef::blob(N::AlignH, G::Text, L::Txt, 0x40, K::U8, 1),
    FieldDef::blob(N::AlignV, G::Text, L::Txt, 0x41, K::U8, 1),
    FieldDef::blob(N::OffsetAlign, G::Text, L::Txt, 0x42, K::U8, 2),
    FieldDef::blob(N::Enabled, G::Text, L::Txt, 0x44, K::Bool8, 1),
    FieldDef::blob(N::CenterLines, G::Text, L::Txt, 0x46, K::Bool8, 1),
    FieldDef::blob(N::WrapMode, G::Text, L::Txt, 0x4c, K::U8, 1),
    FieldDef::blob(N::WrapMode2, G::Text, L::Txt, 0x54, K::U8, 1),
    FieldDef::blob(N::Justify, G::Text, L::Txt, 0x57, K::Bool8, 1),
    FieldDef::blob(N::AutoShrink, G::Text, L::Txt, 0x58, K::Bool8, 1),
    FieldDef::blob(N::MaskRect, G::Mask, L::Msk, 0x00, K::Bool8, 1),
    FieldDef::blob(N::MaskFullAlpha, G::Mask, L::Msk, 0x01, K::Bool8, 1),
    FieldDef::blob(N::MaskTexture, G::Mask, L::Msk, 0x02, K::U8, 1),
    FieldDef::blob(N::AnchorX, G::Mask, L::Msk, 0x04, K::I32, 1),
    FieldDef::blob(N::AnchorY, G::Mask, L::Msk, 0x08, K::I32, 1),
    FieldDef::blob(N::Width, G::Mask, L::Msk, 0x0c, K::F32, 1),
    FieldDef::blob(N::Height, G::Mask, L::Msk, 0x10, K::F32, 1),
    FieldDef::extension(N::PieStartAngle, X::Pie, 0x00, K::I32, 1),
    FieldDef::extension(N::PieEndAngle, X::Pie, 0x04, K::I32, 1),
    FieldDef::extension(N::PieUsePivot, X::Pie, 0x08, K::Bool32, 1),
    FieldDef::extension(N::TilingMode, X::Tiling, 0x00, K::Bool32, 1),
    FieldDef::extension(N::WaveSegments, X::Wave, 0x00, K::I32, 1),
    FieldDef::extension(N::WaveUpdateFrames, X::Wave, 0x04, K::I32, 1),
    FieldDef::extension(N::WaveLargeProbability, X::Wave, 0x08, K::I32, 1),
    FieldDef::extension(N::WaveSmallShift, X::Wave, 0x18, K::F32, 1),
    FieldDef::extension(N::WaveLargeShift, X::Wave, 0x1c, K::F32, 1),
    FieldDef::extension(N::BlurMode, X::Blur, 0x00, K::I32, 1),
    FieldDef::extension(N::BlurUseAlpha, X::Blur, 0x04, K::Bool32, 1),
    FieldDef::extension(N::BlurStrength, X::Blur, 0x18, K::F32, 1),
    FieldDef::extension(N::PunchPattern, X::Punchthrough, 0x00, K::I32, 1),
    FieldDef::extension(N::PunchStartFrame, X::Punchthrough, 0x04, K::I32, 1),
    FieldDef::extension(N::PunchEndFrame, X::Punchthrough, 0x08, K::I32, 1),
    FieldDef::extension(N::PunchReversed, X::Punchthrough, 0x0c, K::Bool32, 1),
    FieldDef::extension(N::PunchEdgeMode, X::Punchthrough, 0x10, K::Bool32, 1),
    FieldDef::extension(N::PunchEdgeAmount, X::Punchthrough, 0x18, K::F32, 1),
    FieldDef::extension(N::PunchEdgeColor, X::Punchthrough, 0x1c, K::F32, 3),
    FieldDef::extension(N::PunchEdgeAlpha, X::Punchthrough, 0x28, K::F32, 1),
    FieldDef::extension(N::GlitchBlocks, X::GlitchBlock, 0x00, K::I32, 1),
    FieldDef::extension(N::GlitchLifetimeFrames, X::GlitchBlock, 0x04, K::I32, 1),
    FieldDef::extension(N::GlitchLifetimeRandom, X::GlitchBlock, 0x08, K::I32, 1),
    FieldDef::extension(N::GlitchUvFlip, X::GlitchBlock, 0x0c, K::I32, 1),
    FieldDef::extension(N::GlitchTextureSource, X::GlitchBlock, 0x10, K::I32, 1),
    FieldDef::extension(N::GlitchSpawnRate, X::GlitchBlock, 0x14, K::I32, 1),
    FieldDef::extension(N::GlitchPositionRate, X::GlitchBlock, 0x18, K::F32, 2),
    FieldDef::extension(N::GlitchSizeRate, X::GlitchBlock, 0x20, K::F32, 2),
    FieldDef::extension(N::GlitchColorShift, X::GlitchBlock, 0x28, K::F32, 3),
    FieldDef::extension(N::ChromMode, X::ChromAber, 0x00, K::Bool32, 1),
    FieldDef::extension(N::ChromUseColorAnim2, X::ChromAber, 0x04, K::Bool32, 1),
    FieldDef::extension(N::ChromShift, X::ChromAber, 0x18, K::F32, 3),
    FieldDef::extension(N::LensMode, X::LensDistort, 0x00, K::Bool32, 1),
    FieldDef::extension(N::LensDistortion, X::LensDistort, 0x04, K::I32, 3),
    FieldDef::extension(N::LensVignette, X::LensDistort, 0x10, K::I32, 1),
    FieldDef::extension(N::LensStretch, X::LensDistort, 0x18, K::F32, 1),
    FieldDef::extension(N::LensRedShift, X::LensDistort, 0x1c, K::F32, 2),
    FieldDef::extension(N::LensGreenShift, X::LensDistort, 0x24, K::F32, 2),
    FieldDef::extension(N::LensBlueShift, X::LensDistort, 0x2c, K::F32, 2),
    FieldDef::extension(N::LensMonochrome, X::LensDistort, 0x34, K::F32, 1),
    FieldDef::extension(N::NoiseGrid, X::GridNoise, 0x00, K::I32, 2),
    FieldDef::extension(N::NoiseColor, X::GridNoise, 0x08, K::I32, 1),
    FieldDef::extension(N::NoiseMonochrome, X::GridNoise, 0x18, K::F32, 1),
    FieldDef::extension(N::RetroMode, X::RetroGrid, 0x00, K::I32, 1),
    FieldDef::extension(N::RetroGridSize, X::RetroGrid, 0x04, K::I32, 2),
    FieldDef::extension(N::RetroMonochrome, X::RetroGrid, 0x0c, K::I32, 1),
    FieldDef::extension(N::RetroPalette, X::RetroGrid, 0x10, K::I32, 1),
    FieldDef::extension(N::RetroTone, X::RetroGrid, 0x18, K::F32, 1),
    FieldDef::extension(N::RetroVShift, X::RetroGrid, 0x1c, K::F32, 1),
    FieldDef::extension(N::FloatDebug, X::FloatValue, 0x00, K::Bool32, 1),
    FieldDef::extension(N::FloatAppearFrames, X::FloatValue, 0x18, K::F32, 1),
    FieldDef::extension(N::FloatShift, X::FloatValue, 0x1c, K::F32, 1),
    FieldDef::extension(N::FloatDisplayFrames, X::FloatValue, 0x20, K::F32, 1),
    FieldDef::extension(N::FloatDisappearFrames, X::FloatValue, 0x24, K::F32, 1),
    FieldDef::extension(N::AudioCount, X::AudioVis, 0x00, K::I32, 1),
    FieldDef::extension(N::AudioInterval, X::AudioVis, 0x18, K::F32, 1),
    FieldDef::extension(N::ScrambleUpdateFrames, X::TextScramble, 0x00, K::I32, 1),
    FieldDef::extension(N::ScrambleSpawnRate, X::TextScramble, 0x04, K::I32, 1),
];

pub const FIELDS: &[FieldDef] = FIELD_TABLE;

const fn overlaps(start: usize, end: usize, at: usize, len: usize) -> bool {
    start < at + len && at < end
}

const _: () = {
    let kinds = [L::Loc, L::Img, L::NineGrid, L::Msg, L::Str, L::Txt, L::Msk];
    let mut i = 0;
    while i < FIELD_TABLE.len() {
        let field = &FIELD_TABLE[i];
        assert!(field.components > 0);
        let end = field.end();
        match field.place {
            Place::Entry => {
                assert!(end <= OFFSET_TYPE);
                assert!(!overlaps(field.offset, end, OFFSET_PARENT, 8));
                assert!(!overlaps(field.offset, end, OFFSET_DEPTH, 4));
            }
            Place::Blob => {
                let mut k = 0;
                while k < kinds.len() {
                    if field.layers.contains(kinds[k]) {
                        let size = match file_blob_size(kinds[k]) {
                            Some(size) => size,
                            None => 0,
                        };
                        assert!(end <= size);
                    }
                    k += 1;
                }
            }
            Place::Extension => {
                assert!(field.extension.is_some());
                assert!(end <= EXTENSION_BYTES);
            }
        }
        i += 1;
    }
};
