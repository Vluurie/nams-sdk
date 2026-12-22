//! Readable XML representation for UID layouts, round-tripping through [`UidFile`].

use std::borrow::Cow;
use std::error::Error;
use std::fmt::{self, Write as _};
use std::str;

use crate::gameext::bxm_parser::{BxmError, BxmNode, XmlWriter};
use crate::gameext::bytes::{Patch, Reader};
use crate::gameext::ui::core::LayerType;
use crate::gameext::ui::extension::ExtensionType;

use super::{
    Channel, EXTENSION_BYTES, FIELDS, FieldDef, FieldKind, FieldName, Key, OFFSET_DEPTH,
    OFFSET_LAYER_ID, OFFSET_PARENT, OFFSET_TYPE, Place, SpriteTable, Track, UidAnimation, UidError,
    UidExtension, UidFile, UidLayer,
};

const DEFAULT_FRAME_DURATION: f32 = 1.0 / 60.0;
const DEFAULT_ALIGNMENT: u32 = 0x11;
const LOC_FLAG2_OFFSET: usize = 0x11;
const IMG_ANIM_SPEED_OFFSET: usize = 0x3c;
const TXT_ENABLED2_OFFSET: usize = 0x45;
const TXT_RENDER_FLAGS_PASS1_OFFSET: usize = 0x48;
const TXT_RENDER_FLAGS_PASS0_OFFSET: usize = 0x50;
const DEFAULT_TXT_ENABLED2: u8 = 1;
const DEFAULT_TXT_PASS1: u32 = 0xffff_ffff;
const DEFAULT_TXT_PASS0: u32 = 0xff14_1414;

/// Failure while converting a [`UidFile`] to or from `.uid.xml`.
#[derive(Debug)]
pub enum UidXmlError {
    Xml(BxmError),
    Uid(UidError),
    Invalid(String),
}

impl fmt::Display for UidXmlError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Xml(err) => write!(f, "uid xml parse: {err}"),
            Self::Uid(err) => write!(f, "uid error: {err:?}"),
            Self::Invalid(msg) => write!(f, "invalid uid xml: {msg}"),
        }
    }
}

impl Error for UidXmlError {}

impl From<BxmError> for UidXmlError {
    fn from(err: BxmError) -> Self {
        Self::Xml(err)
    }
}

impl From<UidError> for UidXmlError {
    fn from(err: UidError) -> Self {
        Self::Uid(err)
    }
}

impl UidFile {
    /// Serializes the file as a readable `.uid.xml` document.
    pub fn to_xml(&self) -> Result<String, UidXmlError> {
        self.to_xml_with_sprites(&[])
    }

    /// Serializes the file as `.uid.xml`, adding sprite and texture name annotations from `sprites`.
    pub fn to_xml_with_sprites(&self, sprites: &[&SpriteTable]) -> Result<String, UidXmlError> {
        let mut writer =
            XmlWriter::with_prefix("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n", ' ', 2);

        let mut root = Tag::new("uid");
        if self.frame_duration.to_bits() == DEFAULT_FRAME_DURATION.to_bits() {
            push_attr(&mut root, "fps", "60");
        } else {
            push_attr(&mut root, "frameDuration", &self.frame_duration.to_string());
        }
        push_attr(
            &mut root,
            "alignment",
            &format!("{:#x}", self.alignment_flags),
        );
        let reserved = self.reserved();
        if *reserved != [0; 4] {
            let text = format!(
                "{} {} {} {}",
                reserved[0], reserved[1], reserved[2], reserved[3]
            );
            push_attr(&mut root, "reserved", &text);
        }

        let roots: Vec<usize> = self
            .layers()
            .iter()
            .enumerate()
            .filter(|(_, layer)| layer.parent().is_none())
            .map(|(index, _)| index)
            .collect();
        let mut dfs_order = Vec::with_capacity(self.layers().len());
        for &root_idx in &roots {
            collect_dfs_order(self, root_idx, &mut dfs_order);
        }
        let needs_order = dfs_order.len() != self.layers().len()
            || dfs_order.iter().enumerate().any(|(pos, &idx)| pos != idx);

        let has_children = !roots.is_empty() || !self.animations().is_empty();
        if !has_children {
            root.write_empty(&mut writer);
        } else {
            root.write_start(&mut writer);
            for &root_idx in &roots {
                write_layer(&mut writer, self, root_idx, needs_order, sprites)?;
            }
            if !self.animations().is_empty() {
                writer.start("animations", &[]);
                for anim in self.animations() {
                    let mut elem = Tag::new("anim");
                    push_attr(&mut elem, "index", &anim.index.to_string());
                    push_attr(&mut elem, "start", &anim.start_time.to_string());
                    push_attr(&mut elem, "end", &anim.end_time.to_string());
                    if anim.looped {
                        push_attr(&mut elem, "loop", "true");
                    }
                    if !anim.layers.is_empty() {
                        let list = anim
                            .layers
                            .iter()
                            .map(u32::to_string)
                            .collect::<Vec<_>>()
                            .join(" ");
                        push_attr(&mut elem, "layers", &list);
                    }
                    elem.write_empty(&mut writer);
                }
                writer.end("animations");
            }
            writer.end("uid");
        }

        let mut out = writer.into_string();
        if !out.ends_with('\n') {
            out.push('\n');
        }
        Ok(out)
    }

    /// Parses a `.uid.xml` document into a [`UidFile`].
    pub fn from_xml(xml: &str) -> Result<Self, UidXmlError> {
        let trimmed = xml.strip_prefix('\u{feff}').unwrap_or(xml);
        let root = BxmNode::from_xml_str(trimmed)?;
        if root.name != "uid" {
            return Err(UidXmlError::Invalid(format!(
                "expected <uid> root element, found <{}>",
                root.name
            )));
        }

        let frame_duration = if let Some(val) = root.get_attr("frameDuration") {
            parse_f32(val, "frameDuration")?
        } else if let Some(val) = root.get_attr("fps") {
            let fps = parse_f32(val, "fps")?;
            if !(fps.is_finite() && fps > 0.0) {
                return Err(UidXmlError::Invalid(
                    "fps must be finite and positive".into(),
                ));
            }
            if (fps - 60.0).abs() == 0.0 {
                DEFAULT_FRAME_DURATION
            } else {
                1.0 / fps
            }
        } else {
            DEFAULT_FRAME_DURATION
        };

        let alignment_flags = match root.get_attr("alignment") {
            Some(val) => parse_u32(val, "alignment")?,
            None => DEFAULT_ALIGNMENT,
        };

        let reserved = match root.get_attr("reserved") {
            Some(val) => {
                let parts: Vec<&str> = val.split_whitespace().collect();
                if parts.len() != 4 {
                    return Err(UidXmlError::Invalid(
                        "reserved expects 4 space-separated u32 values".into(),
                    ));
                }
                [
                    parse_u32(parts[0], "reserved[0]")?,
                    parse_u32(parts[1], "reserved[1]")?,
                    parse_u32(parts[2], "reserved[2]")?,
                    parse_u32(parts[3], "reserved[3]")?,
                ]
            }
            None => [0; 4],
        };

        let mut parsed: Vec<ParsedLayer> = Vec::new();
        let mut animations: Vec<UidAnimation> = Vec::new();

        for child in &root.children {
            match child.name.as_str() {
                "layer" => parse_layer_tree(child, None, &mut parsed)?,
                "animations" => {
                    for anim_node in &child.children {
                        if anim_node.name != "anim" {
                            return Err(UidXmlError::Invalid(format!(
                                "unexpected <{}> inside <animations>",
                                anim_node.name
                            )));
                        }
                        animations.push(parse_animation(anim_node)?);
                    }
                }
                other => {
                    return Err(UidXmlError::Invalid(format!(
                        "unexpected <{other}> inside <uid>"
                    )));
                }
            }
        }

        let layers = finalize_layer_order(parsed)?;
        Ok(Self::from_parts(
            frame_duration,
            alignment_flags,
            reserved,
            layers,
            animations,
        ))
    }

    /// Parses UTF-8 `.uid.xml` bytes into a [`UidFile`].
    pub fn from_xml_bytes(bytes: &[u8]) -> Result<Self, UidXmlError> {
        let text = str::from_utf8(bytes)
            .map_err(|err| UidXmlError::Invalid(format!("non-UTF-8 uid xml: {err}")))?;
        Self::from_xml(text)
    }

    /// Reads either binary `.uid` or text `.uid.xml` bytes.
    pub fn open_any(bytes: &[u8]) -> Result<Self, UidXmlError> {
        if looks_like_xml(bytes) {
            Self::from_xml_bytes(bytes)
        } else {
            Self::open(bytes).map_err(UidXmlError::Uid)
        }
    }
}

fn looks_like_xml(bytes: &[u8]) -> bool {
    let rest = bytes.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(bytes);
    rest.iter()
        .find(|b| !b.is_ascii_whitespace())
        .is_some_and(|&b| b == b'<')
}

fn collect_dfs_order(file: &UidFile, index: usize, out: &mut Vec<usize>) {
    out.push(index);
    for child in file.children(index) {
        collect_dfs_order(file, child, out);
    }
}

struct Tag {
    name: &'static str,
    attrs: Vec<(&'static str, String)>,
}

impl Tag {
    fn new(name: &'static str) -> Self {
        Self {
            name,
            attrs: Vec::new(),
        }
    }

    fn write_start(&self, writer: &mut XmlWriter) {
        let pairs: Vec<(&str, &str)> = self.attrs.iter().map(|(k, v)| (*k, v.as_str())).collect();
        writer.start(self.name, &pairs);
    }

    fn write_empty(&self, writer: &mut XmlWriter) {
        let pairs: Vec<(&str, &str)> = self.attrs.iter().map(|(k, v)| (*k, v.as_str())).collect();
        writer.empty(self.name, &pairs);
    }
}

fn push_attr(elem: &mut Tag, key: &'static str, value: &str) {
    elem.attrs.push((key, value.to_owned()));
}

fn layer_type_name(kind: LayerType) -> Option<&'static str> {
    Some(match kind {
        LayerType::Loc => "container",
        LayerType::Img => "image",
        LayerType::NineGrid => "nineGrid",
        LayerType::Msg => "message",
        LayerType::Str => "counter",
        LayerType::Txt => "text",
        LayerType::Msk => "mask",
        LayerType::Unknown => return None,
    })
}

fn parse_layer_type(name: &str) -> Result<LayerType, UidXmlError> {
    match name {
        "container" | "loc" | "LOC" => Ok(LayerType::Loc),
        "image" | "img" | "IMG" => Ok(LayerType::Img),
        "nineGrid" | "ninegrid" | "9gd" | "9GD" => Ok(LayerType::NineGrid),
        "message" | "msg" | "MSG" => Ok(LayerType::Msg),
        "counter" | "str" | "STR" => Ok(LayerType::Str),
        "text" | "txt" | "TXT" => Ok(LayerType::Txt),
        "mask" | "msk" | "MSK" => Ok(LayerType::Msk),
        other => Err(UidXmlError::Invalid(format!(
            "unknown layer type '{other}'"
        ))),
    }
}

fn extension_name(kind: ExtensionType) -> Option<&'static str> {
    Some(match kind {
        ExtensionType::Pie => "pie",
        ExtensionType::Tiling => "tiling",
        ExtensionType::Wave => "wave",
        ExtensionType::RenderMode => "renderMode",
        ExtensionType::Blur => "blur",
        ExtensionType::Punchthrough => "punchthrough",
        ExtensionType::GlitchBlock => "glitchBlock",
        ExtensionType::ChromAber => "chromAber",
        ExtensionType::LensDistort => "lensDistort",
        ExtensionType::GridNoise => "gridNoise",
        ExtensionType::RetroGrid => "retroGrid",
        ExtensionType::FloatValue => "floatValue",
        ExtensionType::MultiInst => "multiInst",
        ExtensionType::IconInstAlpha => "iconInstAlpha",
        ExtensionType::IconInst => "iconInst",
        ExtensionType::ColorInst => "colorInst",
        ExtensionType::AudioVis => "audioVis",
        ExtensionType::TextScramble => "textScramble",
        ExtensionType::WorldDamage => "worldDamage",
        ExtensionType::None | ExtensionType::Unknown => return None,
    })
}

fn parse_extension_type(name: &str) -> Result<u32, UidXmlError> {
    for kind in ExtensionType::KNOWN {
        if extension_name(kind) == Some(name) {
            return Ok(kind.id() as u32);
        }
    }
    parse_u32(name, "extension type")
}

fn channel_name(channel: Channel) -> Cow<'static, str> {
    Cow::Borrowed(match channel {
        Channel::TranslationX => "translation.x",
        Channel::TranslationY => "translation.y",
        Channel::TranslationZ => "translation.z",
        Channel::RotationX => "rotation.x",
        Channel::RotationY => "rotation.y",
        Channel::RotationZ => "rotation.z",
        Channel::ScaleX => "scale.x",
        Channel::ScaleY => "scale.y",
        Channel::ColorR => "color.r",
        Channel::ColorG => "color.g",
        Channel::ColorB => "color.b",
        Channel::Alpha => "alpha",
        Channel::GradientColorR => "gradient.r",
        Channel::GradientColorG => "gradient.g",
        Channel::GradientColorB => "gradient.b",
        Channel::GradientColorA => "gradient.a",
        Channel::LetterSpacing => "letterSpacing",
        Channel::LineSpacing => "lineSpacing",
        Channel::TextSlot3 => "textSlot3",
        Channel::Other(n) => return Cow::Owned(format!("other:{n}")),
    })
}

fn parse_channel(name: &str) -> Result<Channel, UidXmlError> {
    Ok(match name {
        "translation.x" => Channel::TranslationX,
        "translation.y" => Channel::TranslationY,
        "translation.z" => Channel::TranslationZ,
        "rotation.x" => Channel::RotationX,
        "rotation.y" => Channel::RotationY,
        "rotation.z" => Channel::RotationZ,
        "scale.x" => Channel::ScaleX,
        "scale.y" => Channel::ScaleY,
        "color.r" => Channel::ColorR,
        "color.g" => Channel::ColorG,
        "color.b" => Channel::ColorB,
        "alpha" => Channel::Alpha,
        "gradient.r" => Channel::GradientColorR,
        "gradient.g" => Channel::GradientColorG,
        "gradient.b" => Channel::GradientColorB,
        "gradient.a" => Channel::GradientColorA,
        "letterSpacing" => Channel::LetterSpacing,
        "lineSpacing" => Channel::LineSpacing,
        "textSlot3" => Channel::TextSlot3,
        other => {
            let num = other.strip_prefix("other:").unwrap_or(other);
            Channel::from_index(parse_u32(num, "channel")?)
        }
    })
}

fn field_attr_name(name: FieldName) -> &'static str {
    match name {
        FieldName::Translation => "translation",
        FieldName::Rotation => "rotation",
        FieldName::Scale => "scale",
        FieldName::Color => "color",
        FieldName::Alpha => "alpha",
        FieldName::GradientColor => "gradientColor",
        FieldName::Visible => "visible",
        FieldName::GradientMode => "gradientMode",
        FieldName::GradientOffset => "gradientOffset",
        FieldName::GradientLength => "gradientLength",
        FieldName::AnchorPivot => "anchorPivot",
        FieldName::ZOrder => "zOrder",
        FieldName::IgnoreParentPosition => "ignoreParentPosition",
        FieldName::IgnoreParentRotation => "ignoreParentRotation",
        FieldName::IgnoreParentScale => "ignoreParentScale",
        FieldName::IgnoreParentColor => "ignoreParentColor",
        FieldName::Animate => "animate",
        FieldName::RandomEnabled => "randomEnabled",
        FieldName::RandomDuration => "randomDuration",
        FieldName::RandomCycles => "randomCycles",
        FieldName::RandomAmplitude => "randomAmplitude",
        FieldName::RandomInterpolation => "randomInterpolation",
        FieldName::EmbeddedName => "embeddedName",
        FieldName::EmbeddedPart => "embeddedPart",
        FieldName::DefaultAnimation => "defaultAnimation",
        FieldName::Width => "width",
        FieldName::Height => "height",
        FieldName::AnchorX => "anchorX",
        FieldName::AnchorY => "anchorY",
        FieldName::BlendStateIndex => "blendStateIndex",
        FieldName::PivotBlendMode => "pivotBlendMode",
        FieldName::RenderMode => "renderMode",
        FieldName::TextureHash => "textureHash",
        FieldName::SpriteId => "spriteId",
        FieldName::UseCrop => "useCrop",
        FieldName::TextureFlags => "textureFlags",
        FieldName::TileMode => "tileMode",
        FieldName::FlipX => "flipX",
        FieldName::FlipY => "flipY",
        FieldName::Crop => "crop",
        FieldName::FrameCount => "frameCount",
        FieldName::Center => "center",
        FieldName::Border => "border",
        FieldName::UseSpriteSize => "useSpriteSize",
        FieldName::AlphaFlag => "alphaFlag",
        FieldName::ScaleMode => "scaleMode",
        FieldName::MessageFlags => "messageFlags",
        FieldName::McdName => "mcdName",
        FieldName::MessageIds => "messageIds",
        FieldName::Paragraph => "paragraph",
        FieldName::SlotSpacing => "slotSpacing",
        FieldName::AnchorPacked => "anchorPacked",
        FieldName::ShadowOffset => "shadowOffset",
        FieldName::LetterSpacing => "letterSpacing",
        FieldName::LineSpacing => "lineSpacing",
        FieldName::RenderAlign => "renderAlign",
        FieldName::ShadowColor => "shadowColor",
        FieldName::MainColor => "mainColor",
        FieldName::AnchorH => "anchorH",
        FieldName::AnchorV => "anchorV",
        FieldName::FontId => "fontId",
        FieldName::ShadowPivotBlendMode => "shadowPivotBlendMode",
        FieldName::MainPivotBlendMode => "mainPivotBlendMode",
        FieldName::ShadowBlendStateIndex => "shadowBlendStateIndex",
        FieldName::MainBlendStateIndex => "mainBlendStateIndex",
        FieldName::ShadowTextureFlags => "shadowTextureFlags",
        FieldName::MainTextureFlags => "mainTextureFlags",
        FieldName::FontGuid => "fontGuid",
        FieldName::Position => "position",
        FieldName::TextScale => "textScale",
        FieldName::AlignH => "alignH",
        FieldName::AlignV => "alignV",
        FieldName::OffsetAlign => "offsetAlign",
        FieldName::Enabled => "enabled",
        FieldName::CenterLines => "centerLines",
        FieldName::WrapMode => "wrapMode",
        FieldName::WrapMode2 => "wrapMode2",
        FieldName::Justify => "justify",
        FieldName::AutoShrink => "autoShrink",
        FieldName::MaskRect => "maskRect",
        FieldName::MaskFullAlpha => "maskFullAlpha",
        FieldName::MaskTexture => "maskTexture",
        FieldName::PieStartAngle => "pieStartAngle",
        FieldName::PieEndAngle => "pieEndAngle",
        FieldName::PieUsePivot => "pieUsePivot",
        FieldName::TilingMode => "tilingMode",
        FieldName::WaveSegments => "waveSegments",
        FieldName::WaveUpdateFrames => "waveUpdateFrames",
        FieldName::WaveLargeProbability => "waveLargeProbability",
        FieldName::WaveSmallShift => "waveSmallShift",
        FieldName::WaveLargeShift => "waveLargeShift",
        FieldName::BlurMode => "blurMode",
        FieldName::BlurUseAlpha => "blurUseAlpha",
        FieldName::BlurStrength => "blurStrength",
        FieldName::PunchPattern => "punchPattern",
        FieldName::PunchStartFrame => "punchStartFrame",
        FieldName::PunchEndFrame => "punchEndFrame",
        FieldName::PunchReversed => "punchReversed",
        FieldName::PunchEdgeMode => "punchEdgeMode",
        FieldName::PunchEdgeAmount => "punchEdgeAmount",
        FieldName::PunchEdgeColor => "punchEdgeColor",
        FieldName::PunchEdgeAlpha => "punchEdgeAlpha",
        FieldName::GlitchBlocks => "glitchBlocks",
        FieldName::GlitchLifetimeFrames => "glitchLifetimeFrames",
        FieldName::GlitchLifetimeRandom => "glitchLifetimeRandom",
        FieldName::GlitchUvFlip => "glitchUvFlip",
        FieldName::GlitchTextureSource => "glitchTextureSource",
        FieldName::GlitchSpawnRate => "glitchSpawnRate",
        FieldName::GlitchPositionRate => "glitchPositionRate",
        FieldName::GlitchSizeRate => "glitchSizeRate",
        FieldName::GlitchColorShift => "glitchColorShift",
        FieldName::ChromMode => "chromMode",
        FieldName::ChromUseColorAnim2 => "chromUseColorAnim2",
        FieldName::ChromShift => "chromShift",
        FieldName::LensMode => "lensMode",
        FieldName::LensDistortion => "lensDistortion",
        FieldName::LensVignette => "lensVignette",
        FieldName::LensStretch => "lensStretch",
        FieldName::LensRedShift => "lensRedShift",
        FieldName::LensGreenShift => "lensGreenShift",
        FieldName::LensBlueShift => "lensBlueShift",
        FieldName::LensMonochrome => "lensMonochrome",
        FieldName::NoiseGrid => "noiseGrid",
        FieldName::NoiseColor => "noiseColor",
        FieldName::NoiseMonochrome => "noiseMonochrome",
        FieldName::RetroMode => "retroMode",
        FieldName::RetroGridSize => "retroGridSize",
        FieldName::RetroMonochrome => "retroMonochrome",
        FieldName::RetroPalette => "retroPalette",
        FieldName::RetroTone => "retroTone",
        FieldName::RetroVShift => "retroVShift",
        FieldName::FloatDebug => "floatDebug",
        FieldName::FloatAppearFrames => "floatAppearFrames",
        FieldName::FloatShift => "floatShift",
        FieldName::FloatDisplayFrames => "floatDisplayFrames",
        FieldName::FloatDisappearFrames => "floatDisappearFrames",
        FieldName::AudioCount => "audioCount",
        FieldName::AudioInterval => "audioInterval",
        FieldName::ScrambleUpdateFrames => "scrambleUpdateFrames",
        FieldName::ScrambleSpawnRate => "scrambleSpawnRate",
    }
}

fn is_random_unit_field(name: FieldName) -> bool {
    matches!(
        name,
        FieldName::RandomDuration
            | FieldName::RandomCycles
            | FieldName::RandomAmplitude
            | FieldName::RandomInterpolation
    )
}

fn is_hex_hash_field(name: FieldName) -> bool {
    matches!(name, FieldName::TextureHash | FieldName::SpriteId)
}

fn is_hex_flag_field(name: FieldName) -> bool {
    matches!(name, FieldName::AnchorPivot | FieldName::MessageFlags)
}

fn blank_baseline(kind: LayerType, embeds_loc_blob: bool) -> Result<UidLayer, UidXmlError> {
    let mut layer = UidLayer::blank(kind)
        .ok_or_else(|| UidXmlError::Invalid(format!("unsupported layer type {kind:?}")))?;
    if kind == LayerType::Loc && embeds_loc_blob {
        if let Some(field) = layer.field(FieldName::EmbeddedName) {
            layer.set_text(field, "_")?;
        }
        if layer.blob().len() >= 16 {
            layer.blob_mut()[..16].fill(0);
        }
    }
    Ok(layer)
}

fn format_scalar(def: &FieldDef, value: f64) -> String {
    match def.kind {
        FieldKind::F32 => (value as f32).to_string(),
        FieldKind::Bool8 | FieldKind::Bool32 => {
            if value != 0.0 {
                "true".to_owned()
            } else {
                "false".to_owned()
            }
        }
        FieldKind::U32 if is_hex_hash_field(def.name) => format!("{:#010x}", value as u32),
        FieldKind::U32 if is_hex_flag_field(def.name) => format!("{:#x}", value as u32),
        FieldKind::I32 => (value as i32).to_string(),
        FieldKind::U32 => (value as u32).to_string(),
        FieldKind::I16 => (value as i16).to_string(),
        FieldKind::U16 => (value as u16).to_string(),
        FieldKind::I8 => (value as i8).to_string(),
        FieldKind::U8 => (value as u8).to_string(),
        FieldKind::Text | FieldKind::Chars => String::new(),
    }
}

fn field_differs(def: &FieldDef, actual: &UidLayer, base: &UidLayer) -> bool {
    if def.kind.is_text() {
        return def.text(actual) != def.text(base);
    }
    for comp in 0..def.components {
        let a = def.get(actual, comp);
        let b = def.get(base, comp);
        match (a, b) {
            (Some(av), Some(bv)) => {
                if def.kind == FieldKind::F32 {
                    if (av as f32).to_bits() != (bv as f32).to_bits() {
                        return true;
                    }
                } else if av != bv {
                    return true;
                }
            }
            (None, None) => {}
            _ => return true,
        }
    }
    false
}

fn format_field_value(def: &FieldDef, layer: &UidLayer) -> Option<String> {
    if def.kind.is_text() {
        return def.text(layer);
    }
    let mut parts = Vec::with_capacity(usize::from(def.components));
    for comp in 0..def.components {
        parts.push(format_scalar(def, def.get(layer, comp)?));
    }
    Some(parts.join(" "))
}

fn copy_field_to_rebuilt(def: &FieldDef, src: &UidLayer, dst: &mut UidLayer) {
    if def.kind.is_text() {
        if let Some(text) = def.text(src) {
            def.set_text(dst, &text);
        }
        return;
    }
    for comp in 0..def.components {
        if let Some(value) = def.get(src, comp) {
            let _ = def.set(dst, comp, value);
        }
    }
}

fn is_structural_entry_offset(offset: usize) -> bool {
    (OFFSET_PARENT..OFFSET_PARENT + 4).contains(&offset)
        || (OFFSET_LAYER_ID..OFFSET_LAYER_ID + 4).contains(&offset)
        || (OFFSET_DEPTH..OFFSET_DEPTH + 4).contains(&offset)
        || offset >= OFFSET_TYPE
}

fn encode_byte_diff(actual: &[u8], rebuilt: &[u8], skip: impl Fn(usize) -> bool) -> String {
    let mut out = String::new();
    let mut i = 0;
    while i < actual.len() {
        let expected = rebuilt.get(i).copied().unwrap_or(0);
        if skip(i) || actual[i] == expected {
            i += 1;
            continue;
        }
        let start = i;
        while i < actual.len() {
            let exp = rebuilt.get(i).copied().unwrap_or(0);
            if skip(i) || actual[i] == exp {
                break;
            }
            i += 1;
        }
        if !out.is_empty() {
            out.push(' ');
        }
        let _ = write!(out, "{start:x}:");
        for &byte in &actual[start..i] {
            let _ = write!(out, "{byte:02x}");
        }
    }
    out
}

fn apply_byte_diff(buf: &mut [u8], spec: &str, label: &str) -> Result<(), UidXmlError> {
    for token in spec.split_whitespace() {
        let Some((off_s, hex_s)) = token.split_once(':') else {
            return Err(UidXmlError::Invalid(format!(
                "{label} patch '{token}' expects offset:hex"
            )));
        };
        let off = usize::from_str_radix(off_s, 16)
            .map_err(|_| UidXmlError::Invalid(format!("{label} bad hex offset '{off_s}'")))?;
        if hex_s.is_empty() || hex_s.len() % 2 != 0 {
            return Err(UidXmlError::Invalid(format!(
                "{label} bad hex byte run '{hex_s}'"
            )));
        }
        let byte_count = hex_s.len() / 2;
        if off
            .checked_add(byte_count)
            .is_none_or(|end| end > buf.len())
        {
            return Err(UidXmlError::Invalid(format!(
                "{label} patch at 0x{off:x} (+{byte_count}) exceeds buffer ({})",
                buf.len()
            )));
        }
        for idx in 0..byte_count {
            let byte = u8::from_str_radix(&hex_s[idx * 2..idx * 2 + 2], 16)
                .map_err(|_| UidXmlError::Invalid(format!("{label} invalid hex in '{hex_s}'")))?;
            buf[off + idx] = byte;
        }
    }
    Ok(())
}

fn find_sprite_hints<'a>(
    sprites: &'a [&SpriteTable],
    texture_hash: u32,
    sprite_id: u32,
) -> (Option<&'a str>, Option<&'a str>) {
    if texture_hash == 0 || sprites.is_empty() {
        return (None, None);
    }
    let mut tex_name = None;
    let mut spr_name = None;
    for table in sprites {
        if tex_name.is_none() {
            tex_name = table
                .textures()
                .iter()
                .find(|t| t.id == texture_hash)
                .map(|t| t.name.as_str());
        }
        if spr_name.is_none() && sprite_id != 0 {
            spr_name = table.find(texture_hash, sprite_id).map(|s| s.name.as_str());
        }
        if tex_name.is_some() && (sprite_id == 0 || spr_name.is_some()) {
            break;
        }
    }
    (tex_name, spr_name)
}

fn write_layer(
    writer: &mut XmlWriter,
    file: &UidFile,
    index: usize,
    needs_order: bool,
    sprites: &[&SpriteTable],
) -> Result<(), UidXmlError> {
    let layer = file.layer(index)?;
    let kind = layer.layer_type();
    let type_name = layer_type_name(kind)
        .ok_or_else(|| UidXmlError::Invalid(format!("layer {index} has unknown type")))?;

    let embeds_loc = layer.embeds_uid();
    let baseline = blank_baseline(kind, embeds_loc)?;
    let mut rebuilt = baseline.clone();

    let mut elem = Tag::new("layer");
    push_attr(&mut elem, "type", type_name);
    if layer.layer_id() != 0 {
        push_attr(&mut elem, "id", &layer.layer_id().to_string());
    }
    if needs_order {
        push_attr(&mut elem, "order", &index.to_string());
    }

    for def in FIELDS {
        if matches!(def.place, Place::Extension) || is_random_unit_field(def.name) {
            continue;
        }
        if !def.applies(layer) {
            continue;
        }
        if def.name == FieldName::EmbeddedName && !layer.embeds_uid() {
            continue;
        }
        if field_differs(def, layer, &baseline)
            && let Some(formatted) = format_field_value(def, layer)
        {
            push_attr(&mut elem, field_attr_name(def.name), &formatted);
            copy_field_to_rebuilt(def, layer, &mut rebuilt);
        }
    }

    match kind {
        LayerType::Loc if embeds_loc && layer.blob().len() > LOC_FLAG2_OFFSET => {
            let flag2 = layer.blob()[LOC_FLAG2_OFFSET];
            if flag2 != 0 {
                push_attr(&mut elem, "flag2", &flag2.to_string());
                rebuilt.blob_mut()[LOC_FLAG2_OFFSET] = flag2;
            }
        }
        LayerType::Img if layer.blob().len() >= IMG_ANIM_SPEED_OFFSET + 4 => {
            let speed = Reader::new(layer.blob())
                .f32_at(IMG_ANIM_SPEED_OFFSET)
                .unwrap_or(0.0);
            if speed.to_bits() != 0.0f32.to_bits() {
                push_attr(&mut elem, "animSpeed", &speed.to_string());
                Patch::new(rebuilt.blob_mut()).f32(IMG_ANIM_SPEED_OFFSET, speed);
            }
        }
        LayerType::Txt if layer.blob().len() >= TXT_RENDER_FLAGS_PASS0_OFFSET + 4 => {
            let reader = Reader::new(layer.blob());
            let enabled2 = reader
                .u8_at(TXT_ENABLED2_OFFSET)
                .unwrap_or(DEFAULT_TXT_ENABLED2);
            if enabled2 != DEFAULT_TXT_ENABLED2 {
                push_attr(&mut elem, "enabled2", &enabled2.to_string());
                Patch::new(rebuilt.blob_mut()).u8(TXT_ENABLED2_OFFSET, enabled2);
            }
            let pass1 = reader
                .u32_at(TXT_RENDER_FLAGS_PASS1_OFFSET)
                .unwrap_or(DEFAULT_TXT_PASS1);
            if pass1 != DEFAULT_TXT_PASS1 {
                push_attr(&mut elem, "renderFlagsPass1", &format!("{pass1:#010x}"));
                Patch::new(rebuilt.blob_mut()).u32(TXT_RENDER_FLAGS_PASS1_OFFSET, pass1);
            }
            let pass0 = reader
                .u32_at(TXT_RENDER_FLAGS_PASS0_OFFSET)
                .unwrap_or(DEFAULT_TXT_PASS0);
            if pass0 != DEFAULT_TXT_PASS0 {
                push_attr(&mut elem, "renderFlagsPass0", &format!("{pass0:#010x}"));
                Patch::new(rebuilt.blob_mut()).u32(TXT_RENDER_FLAGS_PASS0_OFFSET, pass0);
            }
        }
        _ => {}
    }

    if matches!(kind, LayerType::Img | LayerType::NineGrid) {
        let tex = layer.get(FieldName::TextureHash, 0).unwrap_or(0.0) as u32;
        let spr = layer.get(FieldName::SpriteId, 0).unwrap_or(0.0) as u32;
        let (tex_name, spr_name) = find_sprite_hints(sprites, tex, spr);
        if let Some(name) = tex_name {
            push_attr(&mut elem, "textureName", name);
        }
        if let Some(name) = spr_name {
            push_attr(&mut elem, "spriteName", name);
        }
    }

    let mut random_slots = Vec::new();
    for slot in 0..16u8 {
        let dur = layer.get(FieldName::RandomDuration, slot).unwrap_or(0.0) as f32;
        let cyc = layer.get(FieldName::RandomCycles, slot).unwrap_or(0.0) as i32;
        let amp = layer.get(FieldName::RandomAmplitude, slot).unwrap_or(0.0) as f32;
        let mode = layer
            .get(FieldName::RandomInterpolation, slot)
            .unwrap_or(0.0) as u32;
        if dur.to_bits() != 0 || cyc != 0 || amp.to_bits() != 0 || mode != 0 {
            random_slots.push((slot, dur, cyc, amp, mode));
            let _ = rebuilt.set(FieldName::RandomDuration, slot, f64::from(dur));
            let _ = rebuilt.set(FieldName::RandomCycles, slot, f64::from(cyc));
            let _ = rebuilt.set(FieldName::RandomAmplitude, slot, f64::from(amp));
            let _ = rebuilt.set(FieldName::RandomInterpolation, slot, f64::from(mode));
        }
    }

    let entry_diff = encode_byte_diff(layer.entry(), rebuilt.entry(), is_structural_entry_offset);
    let blob_len_diff = layer.blob().len() != rebuilt.blob().len();
    let blob_diff = encode_byte_diff(layer.blob(), rebuilt.blob(), |_| false);
    let has_raw = !entry_diff.is_empty() || !blob_diff.is_empty() || blob_len_diff;

    let children = file.children(index);
    let has_body = layer.extension().is_some()
        || !random_slots.is_empty()
        || !layer.tracks.is_empty()
        || has_raw
        || !children.is_empty();

    if !has_body {
        elem.write_empty(writer);
        return Ok(());
    }

    elem.write_start(writer);

    if let Some(ext) = layer.extension() {
        write_extension(writer, ext);
    }

    for (slot, dur, cyc, amp, mode) in random_slots {
        let mut r = Tag::new("random");
        push_attr(
            &mut r,
            "channel",
            &channel_name(Channel::from_index(u32::from(slot))),
        );
        if dur.to_bits() != 0 {
            push_attr(&mut r, "duration", &dur.to_string());
        }
        if cyc != 0 {
            push_attr(&mut r, "cycles", &cyc.to_string());
        }
        if amp.to_bits() != 0 {
            push_attr(&mut r, "amplitude", &amp.to_string());
        }
        if mode != 0 {
            push_attr(&mut r, "mode", &mode.to_string());
        }
        r.write_empty(writer);
    }

    for track in &layer.tracks {
        write_track(writer, track);
    }

    if has_raw {
        let mut raw = Tag::new("raw");
        if !entry_diff.is_empty() {
            push_attr(&mut raw, "entry", &entry_diff);
        }
        if blob_len_diff {
            push_attr(&mut raw, "blobLen", &layer.blob().len().to_string());
        }
        if !blob_diff.is_empty() {
            push_attr(&mut raw, "blob", &blob_diff);
        }
        raw.write_empty(writer);
    }

    for child_idx in children {
        write_layer(writer, file, child_idx, needs_order, sprites)?;
    }

    writer.end("layer");
    Ok(())
}

fn write_extension(writer: &mut XmlWriter, ext: &UidExtension) {
    let kind = ext.kind();
    let mut elem = Tag::new("extension");
    let type_label = match extension_name(kind) {
        Some(name) => Cow::Borrowed(name),
        None => Cow::Owned(ext.type_id().to_string()),
    };
    push_attr(&mut elem, "type", &type_label);

    let mut rebuilt = [0u8; EXTENSION_BYTES];
    for def in FIELDS {
        if def.place != Place::Extension || def.extension != Some(kind) {
            continue;
        }
        let mut non_zero = false;
        let mut parts = Vec::with_capacity(usize::from(def.components));
        for comp in 0..def.components {
            let val = def.read(ext.bytes(), comp).unwrap_or(0.0);
            if def.kind == FieldKind::F32 {
                if (val as f32).to_bits() != 0 {
                    non_zero = true;
                }
            } else if val != 0.0 {
                non_zero = true;
            }
            parts.push(format_scalar(def, val));
        }
        if non_zero {
            push_attr(&mut elem, field_attr_name(def.name), &parts.join(" "));
            for comp in 0..def.components {
                if let Some(val) = def.read(ext.bytes(), comp) {
                    let _ = def.write(&mut rebuilt, comp, val);
                }
            }
        }
    }

    let raw_diff = encode_byte_diff(ext.bytes(), &rebuilt, |_| false);
    if !raw_diff.is_empty() {
        push_attr(&mut elem, "raw", &raw_diff);
    }
    elem.write_empty(writer);
}

fn write_track(writer: &mut XmlWriter, track: &Track) {
    let mut elem = Tag::new("track");
    push_attr(&mut elem, "channel", &channel_name(track.channel));
    push_attr(
        &mut elem,
        "window",
        &format!("{} {}", track.start, track.end),
    );
    if track.wrap {
        push_attr(&mut elem, "wrap", "true");
    }

    let values: Vec<f32> = track.keys.iter().map(|key| track.value(key)).collect();
    let (auto_min, auto_max) = values
        .iter()
        .copied()
        .fold((f32::INFINITY, f32::NEG_INFINITY), |(lo, hi), v| {
            (lo.min(v), hi.max(v))
        });
    let auto_exact = !values.is_empty() && {
        let auto_track = Track::new(track.channel, auto_min, auto_max, track.start, track.end);
        auto_track.min().to_bits() == track.min().to_bits()
            && auto_track.scale().to_bits() == track.scale().to_bits()
            && track
                .keys
                .iter()
                .zip(&values)
                .all(|(k, &v)| auto_track.fraction_of(v) == k.fraction)
    };

    let mut need_raw_fractions = false;
    if !auto_exact {
        let range_track = Track::new(
            track.channel,
            track.min(),
            track.max(),
            track.start,
            track.end,
        );
        let range_exact = range_track.scale().to_bits() == track.scale().to_bits()
            && track
                .keys
                .iter()
                .zip(&values)
                .all(|(k, &v)| range_track.fraction_of(v) == k.fraction);
        if range_exact {
            push_attr(
                &mut elem,
                "range",
                &format!("{} {}", track.min(), track.max()),
            );
        } else {
            push_attr(&mut elem, "min", &track.min().to_string());
            push_attr(&mut elem, "scale", &track.scale().to_string());
            need_raw_fractions = track
                .keys
                .iter()
                .zip(&values)
                .any(|(k, &v)| track.fraction_of(v) != k.fraction);
        }
    }

    let mut keys_str = String::new();
    for (idx, (key, &val)) in track.keys.iter().zip(&values).enumerate() {
        if idx > 0 {
            keys_str.push(' ');
        }
        let _ = write!(keys_str, "{}:{val}", key.time);
    }
    push_attr(&mut elem, "keys", &keys_str);

    if need_raw_fractions {
        let fracs = track
            .keys
            .iter()
            .map(|k| k.fraction.to_string())
            .collect::<Vec<_>>()
            .join(" ");
        push_attr(&mut elem, "fractions", &fracs);
    }

    elem.write_empty(writer);
}

struct ParsedLayer {
    order: Option<usize>,
    parent_dfs: Option<usize>,
    layer: UidLayer,
}

fn parse_layer_tree(
    node: &BxmNode,
    parent_dfs: Option<usize>,
    out: &mut Vec<ParsedLayer>,
) -> Result<(), UidXmlError> {
    let type_str = node
        .get_attr("type")
        .ok_or_else(|| UidXmlError::Invalid("<layer> missing 'type' attribute".into()))?;
    let kind = parse_layer_type(type_str)?;

    let mut layer = UidLayer::blank(kind)
        .ok_or_else(|| UidXmlError::Invalid(format!("unsupported layer type '{type_str}'")))?;
    let order = match node.get_attr("order") {
        Some(val) => Some(parse_u32(val, "order")? as usize),
        None => None,
    };

    if let Some(id_str) = node.get_attr("id") {
        layer.set_layer_id(parse_u32(id_str, "id")?);
    }

    // Apply embeddedName first on container layers so the blob is created before sibling blob attributes.
    if kind == LayerType::Loc
        && let Some(embed_name) = node.get_attr("embeddedName")
        && let Some(field_idx) = layer.field(FieldName::EmbeddedName)
    {
        layer.set_text(field_idx, embed_name)?;
    }

    for (attr, val) in &node.attributes {
        match attr.as_str() {
            "type" | "id" | "order" | "textureName" | "spriteName" => continue,
            "embeddedName" if kind == LayerType::Loc => continue,
            "flag2" if kind == LayerType::Loc => {
                let flag = parse_u32(val, "flag2")?;
                let flag = u8::try_from(flag)
                    .map_err(|_| UidXmlError::Invalid("flag2 out of u8 range".into()))?;
                if layer.blob().len() > LOC_FLAG2_OFFSET {
                    layer.blob_mut()[LOC_FLAG2_OFFSET] = flag;
                }
                continue;
            }
            "animSpeed" if kind == LayerType::Img => {
                let speed = parse_f32(val, "animSpeed")?;
                if layer.blob().len() >= IMG_ANIM_SPEED_OFFSET + 4 {
                    Patch::new(layer.blob_mut()).f32(IMG_ANIM_SPEED_OFFSET, speed);
                }
                continue;
            }
            "enabled2" if kind == LayerType::Txt => {
                let v = parse_u32(val, "enabled2")?;
                let v = u8::try_from(v)
                    .map_err(|_| UidXmlError::Invalid("enabled2 out of u8 range".into()))?;
                if layer.blob().len() > TXT_ENABLED2_OFFSET {
                    Patch::new(layer.blob_mut()).u8(TXT_ENABLED2_OFFSET, v);
                }
                continue;
            }
            "renderFlagsPass1" if kind == LayerType::Txt => {
                let v = parse_u32(val, "renderFlagsPass1")?;
                if layer.blob().len() >= TXT_RENDER_FLAGS_PASS1_OFFSET + 4 {
                    Patch::new(layer.blob_mut()).u32(TXT_RENDER_FLAGS_PASS1_OFFSET, v);
                }
                continue;
            }
            "renderFlagsPass0" if kind == LayerType::Txt => {
                let v = parse_u32(val, "renderFlagsPass0")?;
                if layer.blob().len() >= TXT_RENDER_FLAGS_PASS0_OFFSET + 4 {
                    Patch::new(layer.blob_mut()).u32(TXT_RENDER_FLAGS_PASS0_OFFSET, v);
                }
                continue;
            }
            _ => {}
        }

        let Some((field_idx, def)) = FIELDS.iter().enumerate().find(|(_, def)| {
            !matches!(def.place, Place::Extension)
                && field_attr_name(def.name) == attr.as_str()
                && def.applies(&layer)
        }) else {
            return Err(UidXmlError::Invalid(format!(
                "unknown attribute '{attr}' on <layer type=\"{type_str}\">"
            )));
        };

        apply_field_attr(&mut layer, field_idx, def, val)?;
    }

    let mut raw_nodes = Vec::new();
    let mut child_layers = Vec::new();

    for child in &node.children {
        match child.name.as_str() {
            "extension" => {
                let ext = parse_extension(child)?;
                layer.set_extension(None);
                let kind_ext = ext.kind();
                if matches!(kind_ext, ExtensionType::None | ExtensionType::Unknown) {
                    layer = UidLayer::from_parts(
                        *layer.entry(),
                        layer.blob().to_vec(),
                        Some(ext),
                        layer.tracks,
                    );
                } else {
                    layer.set_extension(Some(kind_ext));
                    if let Some(dst) = layer.extension_mut() {
                        dst.bytes_mut().copy_from_slice(ext.bytes());
                    }
                }
            }
            "random" => parse_random_unit(child, &mut layer)?,
            "track" => layer.tracks.push(parse_track(child)?),
            "raw" => raw_nodes.push(child),
            "layer" => child_layers.push(child),
            other => {
                return Err(UidXmlError::Invalid(format!(
                    "unexpected <{other}> inside <layer>"
                )));
            }
        }
    }

    for raw in raw_nodes {
        if let Some(len_str) = raw.get_attr("blobLen") {
            let target_len = parse_u32(len_str, "blobLen")? as usize;
            let mut blob = layer.blob().to_vec();
            blob.resize(target_len, 0);
            layer = UidLayer::from_parts(
                *layer.entry(),
                blob,
                layer.extension().cloned(),
                layer.tracks,
            );
        }
        if let Some(entry_spec) = raw.get_attr("entry") {
            apply_byte_diff(layer.entry_mut(), entry_spec, "raw.entry")?;
        }
        if let Some(blob_spec) = raw.get_attr("blob") {
            apply_byte_diff(layer.blob_mut(), blob_spec, "raw.blob")?;
        }
    }

    let my_dfs = out.len();
    out.push(ParsedLayer {
        order,
        parent_dfs,
        layer,
    });

    for child in child_layers {
        parse_layer_tree(child, Some(my_dfs), out)?;
    }

    Ok(())
}

fn finalize_layer_order(parsed: Vec<ParsedLayer>) -> Result<Vec<UidLayer>, UidXmlError> {
    let count = parsed.len();
    let any_order = parsed.iter().any(|p| p.order.is_some());
    if !any_order {
        let mut layers = Vec::with_capacity(count);
        for mut item in parsed {
            item.layer.set_parent(item.parent_dfs);
            layers.push(item.layer);
        }
        return Ok(layers);
    }

    let mut dfs_to_final = vec![0usize; count];
    let mut used = vec![false; count];
    for (dfs_idx, item) in parsed.iter().enumerate() {
        let Some(pos) = item.order else {
            return Err(UidXmlError::Invalid(
                "mixed ordered and unordered <layer> elements".into(),
            ));
        };
        if pos >= count || used[pos] {
            return Err(UidXmlError::Invalid(format!(
                "duplicate or out-of-range layer order {pos}"
            )));
        }
        used[pos] = true;
        dfs_to_final[dfs_idx] = pos;
    }

    let mut slots: Vec<Option<UidLayer>> = (0..count).map(|_| None).collect();
    for (dfs_idx, mut item) in parsed.into_iter().enumerate() {
        let parent_final = item.parent_dfs.map(|p| dfs_to_final[p]);
        item.layer.set_parent(parent_final);
        slots[dfs_to_final[dfs_idx]] = Some(item.layer);
    }

    slots
        .into_iter()
        .map(|slot| slot.ok_or_else(|| UidXmlError::Invalid("missing ordered layer slot".into())))
        .collect()
}

fn apply_field_attr(
    layer: &mut UidLayer,
    field_idx: usize,
    def: &FieldDef,
    val: &str,
) -> Result<(), UidXmlError> {
    if def.kind.is_text() {
        layer.set_text(field_idx, val)?;
        return Ok(());
    }
    let tokens: Vec<&str> = val.split_whitespace().collect();
    if tokens.len() != usize::from(def.components) {
        return Err(UidXmlError::Invalid(format!(
            "attribute '{}' expects {} value(s), got {}",
            field_attr_name(def.name),
            def.components,
            tokens.len()
        )));
    }
    for (comp, token) in tokens.iter().enumerate() {
        let num = parse_field_scalar(def, token)?;
        layer.set_value(field_idx, comp as u8, num)?;
    }
    Ok(())
}

fn parse_field_scalar(def: &FieldDef, token: &str) -> Result<f64, UidXmlError> {
    let label = field_attr_name(def.name);
    match def.kind {
        FieldKind::F32 => Ok(f64::from(parse_f32(token, label)?)),
        FieldKind::Bool8 | FieldKind::Bool32 => Ok(f64::from(u8::from(parse_bool(token, label)?))),
        FieldKind::U32 => Ok(f64::from(parse_u32(token, label)?)),
        FieldKind::I32 => Ok(f64::from(parse_i32(token, label)?)),
        FieldKind::U16 => {
            let v = parse_u32(token, label)?;
            let v = u16::try_from(v).map_err(|_| {
                UidXmlError::Invalid(format!("{label}: '{token}' out of u16 range"))
            })?;
            Ok(f64::from(v))
        }
        FieldKind::I16 => {
            let v = parse_i32(token, label)?;
            let v = i16::try_from(v).map_err(|_| {
                UidXmlError::Invalid(format!("{label}: '{token}' out of i16 range"))
            })?;
            Ok(f64::from(v))
        }
        FieldKind::U8 => {
            let v = parse_u32(token, label)?;
            let v = u8::try_from(v)
                .map_err(|_| UidXmlError::Invalid(format!("{label}: '{token}' out of u8 range")))?;
            Ok(f64::from(v))
        }
        FieldKind::I8 => {
            let v = parse_i32(token, label)?;
            let v = i8::try_from(v)
                .map_err(|_| UidXmlError::Invalid(format!("{label}: '{token}' out of i8 range")))?;
            Ok(f64::from(v))
        }
        FieldKind::Text | FieldKind::Chars => {
            Err(UidXmlError::Invalid(format!("{label} is a text field")))
        }
    }
}

fn parse_extension(node: &BxmNode) -> Result<UidExtension, UidXmlError> {
    let type_str = node
        .get_attr("type")
        .ok_or_else(|| UidXmlError::Invalid("<extension> missing 'type'".into()))?;
    let type_id = parse_extension_type(type_str)?;
    let kind = ExtensionType::from(type_id as i32);
    let mut data = [0u8; EXTENSION_BYTES];

    for (attr, val) in &node.attributes {
        if attr == "type" || attr == "raw" {
            continue;
        }
        let Some(def) = FIELDS.iter().find(|def| {
            def.place == Place::Extension
                && def.extension == Some(kind)
                && field_attr_name(def.name) == attr.as_str()
        }) else {
            return Err(UidXmlError::Invalid(format!(
                "unknown attribute '{attr}' on <extension type=\"{type_str}\">"
            )));
        };
        let tokens: Vec<&str> = val.split_whitespace().collect();
        if tokens.len() != usize::from(def.components) {
            return Err(UidXmlError::Invalid(format!(
                "extension attribute '{attr}' expects {} value(s), got {}",
                def.components,
                tokens.len()
            )));
        }
        for (comp, token) in tokens.iter().enumerate() {
            let num = parse_field_scalar(def, token)?;
            if !def.write(&mut data, comp as u8, num) {
                return Err(UidXmlError::Invalid(format!(
                    "extension attribute '{attr}' value '{token}' out of range"
                )));
            }
        }
    }

    if let Some(raw_spec) = node.get_attr("raw") {
        apply_byte_diff(&mut data, raw_spec, "extension.raw")?;
    }

    Ok(UidExtension::from_parts(type_id, data))
}

fn parse_random_unit(node: &BxmNode, layer: &mut UidLayer) -> Result<(), UidXmlError> {
    let ch_str = node
        .get_attr("channel")
        .ok_or_else(|| UidXmlError::Invalid("<random> missing 'channel'".into()))?;
    let channel = parse_channel(ch_str)?;
    let slot = channel.index();
    if slot >= 16 {
        return Err(UidXmlError::Invalid(format!(
            "<random> channel '{ch_str}' out of 0..16 range"
        )));
    }
    let slot = slot as u8;
    if let Some(val) = node.get_attr("duration") {
        layer.set(
            FieldName::RandomDuration,
            slot,
            f64::from(parse_f32(val, "duration")?),
        )?;
    }
    if let Some(val) = node.get_attr("cycles") {
        layer.set(
            FieldName::RandomCycles,
            slot,
            f64::from(parse_i32(val, "cycles")?),
        )?;
    }
    if let Some(val) = node.get_attr("amplitude") {
        layer.set(
            FieldName::RandomAmplitude,
            slot,
            f64::from(parse_f32(val, "amplitude")?),
        )?;
    }
    if let Some(val) = node.get_attr("mode") {
        layer.set(
            FieldName::RandomInterpolation,
            slot,
            f64::from(parse_u32(val, "mode")?),
        )?;
    }
    Ok(())
}

fn parse_track(node: &BxmNode) -> Result<Track, UidXmlError> {
    let ch_str = node
        .get_attr("channel")
        .ok_or_else(|| UidXmlError::Invalid("<track> missing 'channel'".into()))?;
    let channel = parse_channel(ch_str)?;
    let keys_str = node
        .get_attr("keys")
        .ok_or_else(|| UidXmlError::Invalid("<track> missing 'keys'".into()))?;

    let mut pairs: Vec<(f32, f32)> = Vec::new();
    for token in keys_str.split_whitespace() {
        let Some((t_s, v_s)) = token.split_once(':') else {
            return Err(UidXmlError::Invalid(format!(
                "track key '{token}' expects time:value"
            )));
        };
        pairs.push((parse_f32(t_s, "key time")?, parse_f32(v_s, "key value")?));
    }

    let (start, end) = match node.get_attr("window") {
        Some(win) => {
            let parts: Vec<&str> = win.split_whitespace().collect();
            if parts.len() != 2 {
                return Err(UidXmlError::Invalid(
                    "<track> window expects 'start end'".into(),
                ));
            }
            (
                parse_f32(parts[0], "window.start")?,
                parse_f32(parts[1], "window.end")?,
            )
        }
        None => match (pairs.first(), pairs.last()) {
            (Some(&(first_t, _)), Some(&(last_t, _))) => (first_t, last_t),
            _ => (0.0, 0.0),
        },
    };

    let wrap = match node.get_attr("wrap") {
        Some(val) => parse_bool(val, "wrap")?,
        None => false,
    };

    let (min, scale) =
        if let (Some(min_s), Some(scale_s)) = (node.get_attr("min"), node.get_attr("scale")) {
            (
                parse_f32(min_s, "track.min")?,
                parse_f32(scale_s, "track.scale")?,
            )
        } else if let Some(range_s) = node.get_attr("range") {
            let parts: Vec<&str> = range_s.split_whitespace().collect();
            if parts.len() != 2 {
                return Err(UidXmlError::Invalid(
                    "<track> range expects 'min max'".into(),
                ));
            }
            let lo = parse_f32(parts[0], "range.min")?;
            let hi = parse_f32(parts[1], "range.max")?;
            (lo, (hi - lo) / 65535.0)
        } else if !pairs.is_empty() {
            let (lo, hi) = pairs
                .iter()
                .fold((f32::INFINITY, f32::NEG_INFINITY), |(lo, hi), &(_, v)| {
                    (lo.min(v), hi.max(v))
                });
            (lo, (hi - lo) / 65535.0)
        } else {
            (0.0, 0.0)
        };

    let helper = Track::from_parts(channel, min, scale, start, end, wrap, Vec::new());
    let raw_fracs: Option<Vec<u16>> = match node.get_attr("fractions") {
        Some(frac_s) => {
            let mut fracs = Vec::with_capacity(pairs.len());
            for tok in frac_s.split_whitespace() {
                let v = parse_u32(tok, "fraction")?;
                let v = u16::try_from(v)
                    .map_err(|_| UidXmlError::Invalid(format!("fraction '{tok}' out of u16")))?;
                fracs.push(v);
            }
            if fracs.len() != pairs.len() {
                return Err(UidXmlError::Invalid(
                    "<track> fractions count does not match keys count".into(),
                ));
            }
            Some(fracs)
        }
        None => None,
    };

    let keys = pairs
        .iter()
        .enumerate()
        .map(|(idx, &(time, value))| Key {
            time,
            fraction: raw_fracs
                .as_ref()
                .map_or_else(|| helper.fraction_of(value), |f| f[idx]),
        })
        .collect();

    Ok(Track::from_parts(
        channel, min, scale, start, end, wrap, keys,
    ))
}

fn parse_animation(node: &BxmNode) -> Result<UidAnimation, UidXmlError> {
    let index = parse_u32(
        node.get_attr("index")
            .ok_or_else(|| UidXmlError::Invalid("<anim> missing 'index'".into()))?,
        "anim.index",
    )?;
    let start_time = parse_f32(
        node.get_attr("start")
            .ok_or_else(|| UidXmlError::Invalid("<anim> missing 'start'".into()))?,
        "anim.start",
    )?;
    let end_time = parse_f32(
        node.get_attr("end")
            .ok_or_else(|| UidXmlError::Invalid("<anim> missing 'end'".into()))?,
        "anim.end",
    )?;
    let looped = match node.get_attr("loop") {
        Some(val) => parse_bool(val, "anim.loop")?,
        None => false,
    };
    let mut layers = Vec::new();
    if let Some(list) = node.get_attr("layers") {
        for tok in list.split_whitespace() {
            layers.push(parse_u32(tok, "anim.layers")?);
        }
    }
    Ok(UidAnimation {
        index,
        start_time,
        end_time,
        looped,
        layers,
    })
}

fn parse_f32(s: &str, label: &str) -> Result<f32, UidXmlError> {
    s.parse::<f32>()
        .map_err(|_| UidXmlError::Invalid(format!("{label}: invalid float '{s}'")))
}

fn parse_u32(s: &str, label: &str) -> Result<u32, UidXmlError> {
    if let Some(hex) = s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")) {
        u32::from_str_radix(hex, 16)
            .map_err(|_| UidXmlError::Invalid(format!("{label}: invalid hex u32 '{s}'")))
    } else {
        s.parse::<u32>()
            .map_err(|_| UidXmlError::Invalid(format!("{label}: invalid u32 '{s}'")))
    }
}

fn parse_i32(s: &str, label: &str) -> Result<i32, UidXmlError> {
    if let Some(hex) = s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")) {
        u32::from_str_radix(hex, 16)
            .map(|v| v as i32)
            .map_err(|_| UidXmlError::Invalid(format!("{label}: invalid hex i32 '{s}'")))
    } else {
        s.parse::<i32>()
            .map_err(|_| UidXmlError::Invalid(format!("{label}: invalid i32 '{s}'")))
    }
}

fn parse_bool(s: &str, label: &str) -> Result<bool, UidXmlError> {
    match s {
        "true" | "1" => Ok(true),
        "false" | "0" => Ok(false),
        _ => Err(UidXmlError::Invalid(format!("{label}: invalid bool '{s}'"))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_complex_uid_xml() {
        let mut file = UidFile::new();

        let mut root = UidLayer::blank(LayerType::Loc).unwrap();
        root.set_layer_id(99);
        file.insert_layer(0, root).unwrap();

        let mut img = UidLayer::blank(LayerType::Img).unwrap();
        img.set_parent(Some(0));
        img.set_layer_id(10);
        img.set(FieldName::Translation, 0, 120.0).unwrap();
        img.set(FieldName::Translation, 1, -40.5).unwrap();
        img.set(FieldName::Width, 0, 540.0).unwrap();
        img.set(FieldName::Height, 0, 44.0).unwrap();
        img.set(FieldName::TextureHash, 0, f64::from(0x0dcd_0e51u32))
            .unwrap();
        img.set(FieldName::SpriteId, 0, f64::from(0x6d5a_6fbdu32))
            .unwrap();
        img.set(FieldName::FlipX, 0, 1.0).unwrap();
        img.set(FieldName::RandomDuration, 0, 1.5).unwrap();
        img.set(FieldName::RandomCycles, 0, 3.0).unwrap();
        img.set(FieldName::RandomAmplitude, 0, 4.0).unwrap();
        img.key_at(Channel::Alpha, 0.0, 0.0).unwrap();
        img.key_at(Channel::Alpha, 0.25, 1.0).unwrap();
        file.insert_layer(1, img).unwrap();
        file.set_extension(1, Some(ExtensionType::Blur)).unwrap();
        file.layer_mut(1)
            .unwrap()
            .set(FieldName::BlurStrength, 0, 7.0)
            .unwrap();

        let mut embed = UidLayer::blank(LayerType::Loc).unwrap();
        embed.set_parent(Some(0));
        embed.set_layer_id(20);
        let embed_field = embed.field(FieldName::EmbeddedName).unwrap();
        embed.set_text(embed_field, "nams_mod_row").unwrap();
        embed.set(FieldName::DefaultAnimation, 0, 2.0).unwrap();
        file.insert_layer(2, embed).unwrap();

        let mut txt = UidLayer::blank(LayerType::Txt).unwrap();
        txt.set_parent(Some(0));
        txt.set_layer_id(40);
        txt.set(FieldName::TextScale, 0, 0.76).unwrap();
        txt.set(FieldName::TextScale, 1, 0.76).unwrap();
        txt.set(FieldName::AlignV, 0, 1.0).unwrap();
        file.insert_layer(3, txt).unwrap();

        file.add_animation(UidAnimation {
            index: 0,
            start_time: 0.0,
            end_time: 0.25,
            looped: false,
            layers: vec![99, 10, 20, 40],
        })
        .unwrap();

        let built_before = file.build().unwrap();
        let xml = file.to_xml().unwrap();
        assert!(
            !xml.contains("<raw"),
            "clean UID should emit no <raw>:\n{xml}"
        );

        let parsed = UidFile::from_xml(&xml).unwrap();
        let built_after = parsed.build().unwrap();
        assert_eq!(built_before, built_after);

        let auto = UidFile::open_any(xml.as_bytes()).unwrap();
        assert_eq!(built_before, auto.build().unwrap());
    }

    #[test]
    fn roundtrip_hand_authored_minimal_xml() {
        let xml = r#"
<uid>
  <layer type="container" id="1">
    <layer type="image" id="2" width="128" height="32" color="0.3 0.3 0.26">
      <track channel="alpha" keys="0:0 0.2:1"/>
    </layer>
  </layer>
  <animations>
    <anim index="0" start="0" end="0.2" layers="2"/>
  </animations>
</uid>
"#;
        let parsed = UidFile::from_xml(xml).unwrap();
        parsed.validate().unwrap();
        assert_eq!(parsed.layers().len(), 2);
        assert_eq!(parsed.layer(1).unwrap().parent(), Some(0));
        assert_eq!(parsed.layer(1).unwrap().tracks.len(), 1);
        assert_eq!(parsed.animations().len(), 1);
    }
}
