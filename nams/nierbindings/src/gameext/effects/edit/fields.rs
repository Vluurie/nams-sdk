use crate::gameext::est::Record;

use super::super::EffectError;
use super::field::{Field, FieldKind, Fields};
use super::slots::{
    EMIF, FVWK, FWK, MOVE, OptionalSlots, PART, PSSA, RTSA, SZSA, TEX, TSC, TSM, TSN,
};
use FieldGroup::{
    Basics, ClassValues, ClassVectors, ColorLayer, Emission, Look, MaskLayer, Motion,
    NormalLayer, PositionWobble, Rotation as RotationGroup, RotationWobble, Size, SizeWobble,
};
use FieldKind::{F32, I8, I16, I32, U8, U16, U32};
use FieldName as N;

/// The part of the editor a field is shown in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldGroup {
    Basics,
    Emission,
    Motion,
    Rotation,
    Size,
    Color,
    Look,
    SizeWobble,
    PositionWobble,
    RotationWobble,
    ColorLayer,
    MaskLayer,
    NormalLayer,
    ClassValues,
    ClassVectors,
}

impl FieldGroup {
    /// The optional slot the group edits; `None` for the groups every record has.
    pub const fn slot(self) -> Option<usize> {
        match self {
            FieldGroup::SizeWobble => Some(SZSA),
            FieldGroup::PositionWobble => Some(PSSA),
            FieldGroup::RotationWobble => Some(RTSA),
            FieldGroup::ColorLayer => Some(TSC),
            FieldGroup::MaskLayer => Some(TSM),
            FieldGroup::NormalLayer => Some(TSN),
            FieldGroup::ClassValues => Some(FWK),
            FieldGroup::ClassVectors => Some(FVWK),
            _ => None,
        }
    }

    /// Copies the group from `from` into `to`. An optional group copies its whole slot, or
    /// removes the slot when `from` has none.
    pub fn copy(self, from: &Record, to: &mut Record) -> Result<(), EffectError> {
        if let Some(slot) = self.slot() {
            return match from.raw(slot) {
                Some(bytes) => {
                    to.add_slot(slot)?;
                    to.set_raw(slot, bytes.to_vec());
                    Ok(())
                }
                None => to.remove_slot(slot),
            };
        }
        for def in FIELDS.iter().filter(|def| def.group == self) {
            if to.has(def.field.slot) {
                def.copy(from, to)?;
            }
        }
        Ok(())
    }
}

/// How the editor shows the numbers of a field.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldUnit {
    Number,
    Frames,
    /// Stored in radians, shown in degrees.
    Radians,
    /// Red, green, blue and alpha; above 1 brightens.
    Color,
    /// One bit of the field, shown as a switch.
    Toggle(u32),
}

/// What a field means; the editor names it after this.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldName {
    Class,
    Life,
    Layer,
    Anchor,
    ReleaseTime,
    Priority,
    FogType,
    TimeScale,
    Muted,
    Count,
    Interval,
    StartFrame,
    EndFrame,
    CountStep,
    CountRandom,
    IntervalStep,
    IntervalRandom,
    EmitterType,
    Position,
    RandomPosition,
    RandomPositionType,
    Speed,
    RandomSpeed,
    SpeedKeep,
    Acceleration,
    AccelerationStart,
    AccelerationKeep,
    Gravity,
    MinSpeed,
    WindPower,
    WindType,
    Rotation,
    RandomRotation,
    Spin,
    RandomSpin,
    SpinKeep,
    NonUniformSize,
    Width,
    Height,
    Depth,
    Scale,
    RandomWidth,
    RandomHeight,
    RandomDepth,
    RandomScale,
    SizeAnimation,
    WidthGrowth,
    HeightGrowth,
    WidthFactor,
    HeightFactor,
    ScaleGrowth,
    ScaleFactor,
    RandomScaleGrowth,
    DepthGrowth,
    DepthFactor,
    RandomGrowth,
    SizeKeyTimes,
    SizeKeyValues,
    SizeKeyLength,
    Color,
    RandomColor,
    ColorStart,
    ColorPeak,
    ColorFadeStart,
    VanishStart,
    VanishLength,
    ColorAnimation,
    ColorChange,
    RandomAlphaChange,
    ColorKeyTimes,
    ColorKey,
    ColorKeyLength,
    Texture,
    MaskTexture,
    SeparateMask,
    TextureAnimSpeed,
    FirstPattern,
    PatternCount,
    TextureLoop,
    TextureHold,
    RandomPattern,
    Blend,
    Primitive,
    Shader,
    ShaderVariant,
    ShaderValues,
    Pivot,
    NearFade,
    FarFade,
    Softness,
    Luminance,
    Monochrome,
    PositionOffset,
    VanishAngle,
    FadeAngle,
    WobbleStart,
    WobbleRandomStart,
    WobbleCycle,
    WobbleRange,
    WobbleCycleStep,
    WobbleRangeStep,
    WobbleRangeScale,
    LayerTexture,
    LayerPatterns,
    LayerAnimSpeed,
    LayerLoop,
    LayerHold,
    LayerBlend,
    LayerTile,
    LayerScroll,
    LayerRoll,
    ClassValue,
    ClassVector,
}

/// One field of the editor: one or more values of a record, shown in a row.
#[derive(Debug, Clone, Copy)]
pub struct FieldDef {
    pub name: FieldName,
    /// Tells apart the fields of one name, such as the class values.
    pub index: u8,
    pub group: FieldGroup,
    /// The first value.
    pub field: Field,
    /// How many values the row has.
    pub components: u8,
    /// Bytes from one value to the next.
    pub stride: u16,
    pub unit: FieldUnit,
    /// The field shows only while this field holds this value.
    pub shown_when: Option<(Field, i64)>,
}

const SIZE_ANIMATION: Field = Field::new(MOVE, 0x78, FieldKind::I8);
const COLOR_ANIMATION: Field = Field::new(MOVE, 0x79, FieldKind::I8);
const NORMAL_ANIMATION: i64 = 0;
const KEY_FRAME_ANIMATION: i64 = 1;
/// `PART.flag[0]`: the record is never emitted.
const MUTED: u32 = 0x2000_0000;
/// `PART.flag[0]`: the mask has its own texture instead of reusing the colour texture.
const SEPARATE_MASK: u32 = 0x0800_0000;
/// `MOVE.flag`: width, height and depth are used each; without it the particle is square.
const NON_UNIFORM: u32 = 0x0010_0000;
/// An anim flag: the pattern animation starts over at its end.
const ANIM_LOOP: u32 = 0x8000_0000;
/// An anim flag: the pattern animation holds its last pattern. With neither this nor
/// [`ANIM_LOOP`] the particle dies when the animation ends.
const ANIM_HOLD: u32 = 0x4000_0000;
/// The anim flag of a texture layer: blends each pattern into the next.
const FRAME_BLEND: u32 = 0x2000_0000;

const fn def(
    name: FieldName,
    group: FieldGroup,
    slot: usize,
    offset: usize,
    kind: FieldKind,
    unit: FieldUnit,
) -> FieldDef {
    FieldDef {
        name,
        index: 0,
        group,
        field: Field::new(slot, offset, kind),
        components: 1,
        stride: 0,
        unit,
        shown_when: None,
    }
}

const fn num(
    name: FieldName,
    group: FieldGroup,
    slot: usize,
    offset: usize,
    kind: FieldKind,
) -> FieldDef {
    def(name, group, slot, offset, kind, FieldUnit::Number)
}

const fn frames(
    name: FieldName,
    group: FieldGroup,
    slot: usize,
    offset: usize,
    kind: FieldKind,
) -> FieldDef {
    def(name, group, slot, offset, kind, FieldUnit::Frames)
}

const fn float(name: FieldName, group: FieldGroup, slot: usize, offset: usize) -> FieldDef {
    num(name, group, slot, offset, FieldKind::F32)
}

const fn vec3(name: FieldName, group: FieldGroup, slot: usize, offset: usize) -> FieldDef {
    float(name, group, slot, offset).row(3, 4)
}

const fn angles(name: FieldName, group: FieldGroup, slot: usize, offset: usize) -> FieldDef {
    def(name, group, slot, offset, FieldKind::F32, FieldUnit::Radians).row(3, 4)
}

const fn color(name: FieldName, group: FieldGroup, slot: usize, offset: usize) -> FieldDef {
    def(name, group, slot, offset, FieldKind::F32, FieldUnit::Color).row(4, 4)
}

const fn wobble(name: FieldName, group: FieldGroup, slot: usize, offset: usize) -> FieldDef {
    float(name, group, slot, offset).row(3, 0x1c)
}

impl FieldDef {
    const fn row(self, components: u8, stride: u16) -> Self {
        Self {
            components,
            stride,
            ..self
        }
    }

    const fn nth(self, index: u8) -> Self {
        Self { index, ..self }
    }

    const fn when(self, field: Field, value: i64) -> Self {
        Self {
            shown_when: Some((field, value)),
            ..self
        }
    }

    /// The field of value `component` in the row.
    pub fn component(&self, component: u8) -> Option<Field> {
        (component < self.components).then(|| {
            Field::new(
                self.field.slot,
                self.field.offset + usize::from(component) * usize::from(self.stride),
                self.field.kind,
            )
        })
    }

    /// Whether `record` shows the field: its slot is there and the condition holds.
    pub fn shown(&self, record: &Record) -> bool {
        record.has(self.field.slot)
            && self.shown_when.is_none_or(|(field, value)| {
                record
                    .field(field)
                    .is_some_and(|held| held.number() == value as f64)
            })
    }

    /// The numbers `record` holds for the row; a switch reads 1 or 0.
    pub fn numbers(&self, record: &Record) -> Option<Vec<f64>> {
        (0..self.components)
            .map(|component| {
                let value = record.field(self.component(component)?)?;
                Some(match self.unit {
                    FieldUnit::Toggle(mask) => {
                        let on = value.number() as u64 & u64::from(mask) != 0;
                        f64::from(u8::from(on))
                    }
                    _ => value.number(),
                })
            })
            .collect()
    }

    /// Copies the row's values from `from` into `to`; a switch copies only its bit.
    pub fn copy(&self, from: &Record, to: &mut Record) -> Result<(), EffectError> {
        for component in 0..self.components {
            let Some(field) = self.component(component) else {
                continue;
            };
            let Some(value) = from.field(field) else {
                continue;
            };
            match self.unit {
                FieldUnit::Toggle(mask) => {
                    let on = value.number() as u64 & u64::from(mask) != 0;
                    to.set_bits(field, mask, on)?;
                }
                _ => to.set_field(field, value)?,
            }
        }
        Ok(())
    }

    /// Writes `number` into value `component` of the row; a switch turns on for anything but 0.
    pub fn set(&self, record: &mut Record, component: u8, number: f64) -> Result<(), EffectError> {
        let field = self.component(component).ok_or(EffectError::FieldOutOfRange {
            slot: self.field.slot,
            offset: self.field.offset,
        })?;
        match self.unit {
            FieldUnit::Toggle(mask) => record.set_bits(field, mask, number != 0.0),
            _ => record.set_field(field, field.kind.value(number)),
        }
    }
}

/// Every field the editor shows, in the order it shows them.
pub const FIELDS: &[FieldDef] = &[
    num(N::Class, Basics, PART, 0x00, U16),
    frames(N::Life, Basics, PART, 0x02, U16),
    num(N::Layer, Basics, PART, 0x14, U8),
    num(N::Anchor, Basics, PART, 0x0e, I16),
    frames(N::ReleaseTime, Basics, PART, 0x10, I16),
    num(N::Priority, Basics, PART, 0x16, I8),
    num(N::FogType, Basics, PART, 0x17, U8),
    float(N::TimeScale, Basics, TEX, 0x00),
    def(N::Muted, Basics, PART, 0x04, U32, FieldUnit::Toggle(MUTED)),
    num(N::Count, Emission, EMIF, 0x00, U16),
    frames(N::Interval, Emission, EMIF, 0x02, U16),
    frames(N::StartFrame, Emission, EMIF, 0x08, U16),
    frames(N::EndFrame, Emission, EMIF, 0x0a, U16),
    num(N::CountStep, Emission, EMIF, 0x0c, I8),
    num(N::CountRandom, Emission, EMIF, 0x0d, I8),
    num(N::IntervalStep, Emission, EMIF, 0x0e, I8),
    num(N::IntervalRandom, Emission, EMIF, 0x0f, U8),
    num(N::EmitterType, Emission, EMIF, 0x04, U16),
    vec3(N::Position, Motion, MOVE, 0x04),
    vec3(N::RandomPosition, Motion, MOVE, 0x10),
    num(N::RandomPositionType, Motion, MOVE, 0x151, U8),
    vec3(N::Speed, Motion, MOVE, 0x1c),
    vec3(N::RandomSpeed, Motion, MOVE, 0x28),
    float(N::SpeedKeep, Motion, MOVE, 0x34),
    vec3(N::Acceleration, Motion, MOVE, 0x38),
    frames(N::AccelerationStart, Motion, MOVE, 0x7c, I32),
    float(N::AccelerationKeep, Motion, MOVE, 0x178),
    vec3(N::Gravity, Motion, MOVE, 0x154),
    float(N::MinSpeed, Motion, MOVE, 0x16c),
    float(N::WindPower, Motion, MOVE, 0x14c),
    num(N::WindType, Motion, MOVE, 0x168, I32),
    angles(N::Rotation, RotationGroup, MOVE, 0x44),
    angles(N::RandomRotation, RotationGroup, MOVE, 0x50),
    angles(N::Spin, RotationGroup, MOVE, 0x5c),
    angles(N::RandomSpin, RotationGroup, MOVE, 0x68),
    float(N::SpinKeep, RotationGroup, MOVE, 0x74),
    def(N::NonUniformSize, Size, MOVE, 0x00, U32, FieldUnit::Toggle(NON_UNIFORM)),
    float(N::Width, Size, MOVE, 0x84),
    float(N::Height, Size, MOVE, 0x80),
    float(N::Depth, Size, MOVE, 0x170),
    float(N::Scale, Size, MOVE, 0x160),
    float(N::RandomWidth, Size, MOVE, 0x8c),
    float(N::RandomHeight, Size, MOVE, 0x88),
    float(N::RandomDepth, Size, MOVE, 0x174),
    float(N::RandomScale, Size, MOVE, 0x164),
    num(N::SizeAnimation, Size, MOVE, 0x78, I8),
    float(N::WidthGrowth, Size, MOVE, 0x90).when(SIZE_ANIMATION, NORMAL_ANIMATION),
    float(N::HeightGrowth, Size, MOVE, 0x94).when(SIZE_ANIMATION, NORMAL_ANIMATION),
    float(N::WidthFactor, Size, MOVE, 0x98).when(SIZE_ANIMATION, NORMAL_ANIMATION),
    float(N::HeightFactor, Size, MOVE, 0x9c).when(SIZE_ANIMATION, NORMAL_ANIMATION),
    float(N::ScaleGrowth, Size, MOVE, 0xa0).when(SIZE_ANIMATION, NORMAL_ANIMATION),
    float(N::ScaleFactor, Size, MOVE, 0xa4).when(SIZE_ANIMATION, NORMAL_ANIMATION),
    float(N::RandomScaleGrowth, Size, MOVE, 0xa8).when(SIZE_ANIMATION, NORMAL_ANIMATION),
    float(N::DepthGrowth, Size, MOVE, 0xac).when(SIZE_ANIMATION, NORMAL_ANIMATION),
    float(N::DepthFactor, Size, MOVE, 0xb0).when(SIZE_ANIMATION, NORMAL_ANIMATION),
    vec3(N::RandomGrowth, Size, MOVE, 0xb4).when(SIZE_ANIMATION, NORMAL_ANIMATION),
    frames(N::SizeKeyTimes, Size, MOVE, 0x90, F32)
        .row(5, 4)
        .when(SIZE_ANIMATION, KEY_FRAME_ANIMATION),
    float(N::SizeKeyValues, Size, MOVE, 0xa4)
        .row(5, 4)
        .when(SIZE_ANIMATION, KEY_FRAME_ANIMATION),
    frames(N::SizeKeyLength, Size, MOVE, 0xb8, U16).when(SIZE_ANIMATION, KEY_FRAME_ANIMATION),
    color(N::Color, FieldGroup::Color, MOVE, 0xc8),
    color(N::RandomColor, FieldGroup::Color, MOVE, 0xd8),
    frames(N::ColorStart, FieldGroup::Color, MOVE, 0xe8, I16),
    frames(N::ColorPeak, FieldGroup::Color, MOVE, 0xea, I16),
    frames(N::ColorFadeStart, FieldGroup::Color, MOVE, 0x17c, I16),
    frames(N::VanishStart, FieldGroup::Color, MOVE, 0x152, U8),
    frames(N::VanishLength, FieldGroup::Color, MOVE, 0x153, U8),
    num(N::ColorAnimation, FieldGroup::Color, MOVE, 0x79, I8),
    color(N::ColorChange, FieldGroup::Color, MOVE, 0xec).when(COLOR_ANIMATION, NORMAL_ANIMATION),
    float(N::RandomAlphaChange, FieldGroup::Color, MOVE, 0xfc)
        .when(COLOR_ANIMATION, NORMAL_ANIMATION),
    frames(N::ColorKeyTimes, FieldGroup::Color, MOVE, 0xec, F32)
        .row(4, 4)
        .when(COLOR_ANIMATION, KEY_FRAME_ANIMATION),
    color(N::ColorKey, FieldGroup::Color, MOVE, 0xfc).when(COLOR_ANIMATION, KEY_FRAME_ANIMATION),
    color(N::ColorKey, FieldGroup::Color, MOVE, 0x10c)
        .nth(1)
        .when(COLOR_ANIMATION, KEY_FRAME_ANIMATION),
    color(N::ColorKey, FieldGroup::Color, MOVE, 0x11c)
        .nth(2)
        .when(COLOR_ANIMATION, KEY_FRAME_ANIMATION),
    color(N::ColorKey, FieldGroup::Color, MOVE, 0x12c)
        .nth(3)
        .when(COLOR_ANIMATION, KEY_FRAME_ANIMATION),
    frames(N::ColorKeyLength, FieldGroup::Color, MOVE, 0x13c, U16)
        .when(COLOR_ANIMATION, KEY_FRAME_ANIMATION),
    num(N::Texture, Look, TEX, 0x04, U16),
    num(N::MaskTexture, Look, TEX, 0x06, U16),
    def(N::SeparateMask, Look, PART, 0x04, U32, FieldUnit::Toggle(SEPARATE_MASK)),
    num(N::TextureAnimSpeed, Look, TEX, 0x1c, I16),
    num(N::FirstPattern, Look, TEX, 0x1e, U8),
    num(N::PatternCount, Look, TEX, 0x1f, U8),
    def(N::TextureLoop, Look, TEX, 0x20, U32, FieldUnit::Toggle(ANIM_LOOP)),
    def(N::TextureHold, Look, TEX, 0x20, U32, FieldUnit::Toggle(ANIM_HOLD)),
    num(N::RandomPattern, Look, TEX, 0x24, U8),
    num(N::Blend, Look, TEX, 0x25, U8),
    num(N::Primitive, Look, TEX, 0x2c, I16),
    num(N::Shader, Look, TEX, 0x2e, U8),
    num(N::ShaderVariant, Look, TEX, 0x2f, U8),
    float(N::ShaderValues, Look, TEX, 0x30).row(4, 4),
    float(N::ShaderValues, Look, TEX, 0x40).row(4, 4).nth(1),
    float(N::Pivot, Look, TEX, 0x14).row(2, 4),
    float(N::NearFade, Look, TEX, 0x0c),
    float(N::FarFade, Look, TEX, 0x10),
    float(N::Softness, Look, TEX, 0x54),
    float(N::Luminance, Look, TEX, 0x6c),
    float(N::Monochrome, Look, TEX, 0x70),
    float(N::PositionOffset, Look, TEX, 0x08),
    num(N::VanishAngle, Look, PART, 0x1c, U8),
    num(N::FadeAngle, Look, PART, 0x1d, U8),
    wobble(N::WobbleStart, SizeWobble, SZSA, 0x04),
    wobble(N::WobbleRandomStart, SizeWobble, SZSA, 0x08),
    wobble(N::WobbleCycle, SizeWobble, SZSA, 0x0c),
    wobble(N::WobbleRange, SizeWobble, SZSA, 0x10),
    wobble(N::WobbleCycleStep, SizeWobble, SZSA, 0x14),
    wobble(N::WobbleRangeStep, SizeWobble, SZSA, 0x18),
    wobble(N::WobbleRangeScale, SizeWobble, SZSA, 0x1c),
    wobble(N::WobbleStart, PositionWobble, PSSA, 0x04),
    wobble(N::WobbleRandomStart, PositionWobble, PSSA, 0x08),
    wobble(N::WobbleCycle, PositionWobble, PSSA, 0x0c),
    wobble(N::WobbleRange, PositionWobble, PSSA, 0x10),
    wobble(N::WobbleCycleStep, PositionWobble, PSSA, 0x14),
    wobble(N::WobbleRangeStep, PositionWobble, PSSA, 0x18),
    wobble(N::WobbleRangeScale, PositionWobble, PSSA, 0x1c),
    wobble(N::WobbleStart, RotationWobble, RTSA, 0x04),
    wobble(N::WobbleRandomStart, RotationWobble, RTSA, 0x08),
    wobble(N::WobbleCycle, RotationWobble, RTSA, 0x0c),
    wobble(N::WobbleRange, RotationWobble, RTSA, 0x10),
    wobble(N::WobbleCycleStep, RotationWobble, RTSA, 0x14),
    wobble(N::WobbleRangeStep, RotationWobble, RTSA, 0x18),
    wobble(N::WobbleRangeScale, RotationWobble, RTSA, 0x1c),
    num(N::LayerTexture, ColorLayer, TSC, 0x00, U16),
    num(N::LayerPatterns, ColorLayer, TSC, 0x02, I16),
    num(N::LayerAnimSpeed, ColorLayer, TSC, 0x08, I16),
    def(N::LayerLoop, ColorLayer, TSC, 0x0c, U32, FieldUnit::Toggle(ANIM_LOOP)),
    def(N::LayerHold, ColorLayer, TSC, 0x0c, U32, FieldUnit::Toggle(ANIM_HOLD)),
    def(N::LayerBlend, ColorLayer, TSC, 0x0c, U32, FieldUnit::Toggle(FRAME_BLEND)),
    float(N::LayerTile, ColorLayer, TSC, 0x14).row(2, 4),
    float(N::LayerScroll, ColorLayer, TSC, 0x1c).row(2, 4),
    float(N::LayerRoll, ColorLayer, TSC, 0x44),
    num(N::LayerTexture, MaskLayer, TSM, 0x00, U16),
    num(N::LayerPatterns, MaskLayer, TSM, 0x02, I16),
    num(N::LayerAnimSpeed, MaskLayer, TSM, 0x08, I16),
    def(N::LayerLoop, MaskLayer, TSM, 0x0c, U32, FieldUnit::Toggle(ANIM_LOOP)),
    def(N::LayerHold, MaskLayer, TSM, 0x0c, U32, FieldUnit::Toggle(ANIM_HOLD)),
    def(N::LayerBlend, MaskLayer, TSM, 0x0c, U32, FieldUnit::Toggle(FRAME_BLEND)),
    float(N::LayerTile, MaskLayer, TSM, 0x14).row(2, 4),
    float(N::LayerScroll, MaskLayer, TSM, 0x1c).row(2, 4),
    float(N::LayerRoll, MaskLayer, TSM, 0x44),
    num(N::LayerTexture, NormalLayer, TSN, 0x00, U16),
    num(N::LayerPatterns, NormalLayer, TSN, 0x02, I16),
    num(N::LayerAnimSpeed, NormalLayer, TSN, 0x08, I16),
    def(N::LayerLoop, NormalLayer, TSN, 0x0c, U32, FieldUnit::Toggle(ANIM_LOOP)),
    def(N::LayerHold, NormalLayer, TSN, 0x0c, U32, FieldUnit::Toggle(ANIM_HOLD)),
    def(N::LayerBlend, NormalLayer, TSN, 0x0c, U32, FieldUnit::Toggle(FRAME_BLEND)),
    float(N::LayerTile, NormalLayer, TSN, 0x14).row(2, 4),
    float(N::LayerScroll, NormalLayer, TSN, 0x1c).row(2, 4),
    float(N::LayerRoll, NormalLayer, TSN, 0x44),
    num(N::ClassValue, ClassValues, FWK, 0x00, I16),
    num(N::ClassValue, ClassValues, FWK, 0x02, I16).nth(1),
    num(N::ClassValue, ClassValues, FWK, 0x04, I16).nth(2),
    num(N::ClassValue, ClassValues, FWK, 0x06, I16).nth(3),
    num(N::ClassValue, ClassValues, FWK, 0x08, I16).nth(4),
    num(N::ClassValue, ClassValues, FWK, 0x0a, I16).nth(5),
    num(N::ClassValue, ClassValues, FWK, 0x0c, I16).nth(6),
    num(N::ClassValue, ClassValues, FWK, 0x0e, I16).nth(7),
    num(N::ClassValue, ClassValues, FWK, 0x10, I8).nth(8),
    num(N::ClassValue, ClassValues, FWK, 0x11, I8).nth(9),
    num(N::ClassValue, ClassValues, FWK, 0x12, I8).nth(10),
    num(N::ClassValue, ClassValues, FWK, 0x13, I8).nth(11),
    num(N::ClassValue, ClassValues, FWK, 0x14, I8).nth(12),
    num(N::ClassValue, ClassValues, FWK, 0x15, I8).nth(13),
    num(N::ClassValue, ClassValues, FWK, 0x16, I8).nth(14),
    num(N::ClassValue, ClassValues, FWK, 0x17, I8).nth(15),
    num(N::ClassValue, ClassValues, FWK, 0x18, I8).nth(16),
    num(N::ClassValue, ClassValues, FWK, 0x19, I8).nth(17),
    num(N::ClassValue, ClassValues, FWK, 0x1a, I8).nth(18),
    num(N::ClassValue, ClassValues, FWK, 0x1b, I8).nth(19),
    num(N::ClassValue, ClassValues, FWK, 0x1c, I8).nth(20),
    num(N::ClassValue, ClassValues, FWK, 0x1d, I8).nth(21),
    num(N::ClassValue, ClassValues, FWK, 0x1e, I8).nth(22),
    num(N::ClassValue, ClassValues, FWK, 0x1f, I8).nth(23),
    vec3(N::ClassVector, ClassVectors, FVWK, 0x00),
    vec3(N::ClassVector, ClassVectors, FVWK, 0x0c).nth(1),
    vec3(N::ClassVector, ClassVectors, FVWK, 0x18).nth(2),
    vec3(N::ClassVector, ClassVectors, FVWK, 0x24).nth(3),
    vec3(N::ClassVector, ClassVectors, FVWK, 0x30).nth(4),
    vec3(N::ClassVector, ClassVectors, FVWK, 0x3c).nth(5),
];
