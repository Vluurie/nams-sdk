use std::mem::size_of;

mod animations;
mod components;
mod rows;
pub use animations::AnimationBuilder;
pub use components::ComponentBuilder;
pub use rows::HorizontalRowBuilder;

use crate::bindings::UI::Layer::{
    IMGLayerData, LOCLayerData, MSGLayerData, MSKLayerData, NineGDLayerData, STRLayerData,
    TXTLayerData,
};
use crate::bindings::UI::{Entry2, LayerType, UIDHeader};

const HEADER_SIZE: usize = size_of::<UIDHeader>();
const ENTRY_SIZE: usize = 0x1b4;
const ENTRY2_SIZE: usize = size_of::<Entry2>();

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Anchor {
    Start = 0,
    Center = 1,
    End = 2,
}

/// Procedural random animation on one property channel. Active when duration, cycles and
/// amplitude are all positive; mode (0 linear, 1 catmull-rom, 2 step) only applies to
/// channels 0..=7.
#[derive(Clone, Copy, Debug, Default)]
pub struct RandomUnit {
    pub duration: f32,
    pub cycles: i32,
    pub amplitude: f32,
    pub mode: u32,
}

/// Shared transform/color/visibility for any layer entry.
#[derive(Clone, Copy, Debug)]
pub struct EntryCommon {
    pub parent: i32,
    pub z_order: f32,
    pub translation: [f32; 3],
    pub rotation: [f32; 3],
    pub scale: [f32; 3],
    pub color_rgb: [f32; 3],
    pub alpha: f32,
    pub effect_color: [f32; 4],
    pub layout_type: u32,
    pub visible_flags: u32,
    pub gradient_mode: u16,
    pub gradient_offset: u16,
    pub gradient_length: u16,
    pub ignore_parent_pos: bool,
    pub ignore_parent_rot: bool,
    pub ignore_parent_scale: bool,
    pub ignore_parent_color: bool,
    pub randoms: [RandomUnit; 16],
}

impl Default for EntryCommon {
    fn default() -> Self {
        Self {
            parent: -1,
            z_order: 0.0,
            translation: [0.0; 3],
            rotation: [0.0; 3],
            scale: [1.0; 3],
            color_rgb: [1.0; 3],
            alpha: 1.0,
            effect_color: [1.0; 4],
            layout_type: 0,
            visible_flags: 1,
            gradient_mode: 0,
            gradient_offset: 0,
            gradient_length: 0,
            ignore_parent_pos: false,
            ignore_parent_rot: false,
            ignore_parent_scale: false,
            ignore_parent_color: false,
            randoms: [RandomUnit::default(); 16],
        }
    }
}

/// Per-type layer payloads.
#[derive(Clone, Debug)]
pub enum LayerData {
    /// Container. `uid_name` empty = pure grouping container.
    Loc {
        uid_name: String,
        part_index: u8,
        flag2: u8,
        default_anim_index: i32,
    },
    Img {
        width: f32,
        height: f32,
        anchor_x: Anchor,
        anchor_y: Anchor,
        pivot_x: i32,
        pivot_y: i32,
        render_mode: i32,
        texture_hash: u32,
        sprite_id: u32,
        use_crop: u8,
        texture_flags: u8,
        flip_x: bool,
        flip_y: bool,
        crop: [f32; 4],
        anim_speed: f32,
        frame_count: f32,
    },
    NineGrid {
        center: [f32; 2],
        border: [f32; 2],
        anchor_x: i32,
        anchor_y: i32,
        pivot_x: i32,
        pivot_y: i32,
        texture_hash: u32,
        sprite_id: u32,
        use_sprite_size: u8,
        texture_flags: u8,
        flip_x: u8,
        flip_y: u8,
        alpha_flag: u8,
        scale_mode: u8,
    },
    Msg {
        flags: u32,
        mcd_name: String,
        msg_ids: [u32; 8],
        paragraph_index: i32,
        anchor_packed: u8,
        shadow_offset: [i8; 2],
        letter_spacing: f32,
        line_spacing: f32,
        render_align: [u16; 2],
        shadow_color: [f32; 4],
        main_color: [f32; 4],
    },
    Str {
        anchor_h: u32,
        anchor_v: u32,
        letter_spacing: f32,
        kerning: u32,
        shadow_mode: u32,
        main_mode: u32,
        shadow_color: [f32; 4],
        main_color: [f32; 4],
        shadow_field2: i16,
        main_field2: i16,
        offset: [u32; 2],
    },
    Txt {
        font_guid: String,
        pos: [i16; 4],
        scale: [f32; 2],
        align_h: u8,
        align_v: u8,
        offset_align: [u8; 2],
        is_enabled: u8,
        center_lines: u8,
        render_flags_pass1: u32,
        wrap_mode: u8,
        render_flags_pass0: u32,
        wrap_mode2: u8,
        justify: u8,
        auto_shrink: u8,
    },
    Mask {
        mode: [u8; 3],
        anchor_x: [u8; 4],
        anchor_y: [u8; 4],
        width: f32,
        height: f32,
    },
}

impl LayerData {
    fn layer_type(&self) -> LayerType {
        match self {
            LayerData::Loc { .. } => LayerType::LOC,
            LayerData::Img { .. } => LayerType::IMG,
            LayerData::NineGrid { .. } => LayerType::_9GD,
            LayerData::Msg { .. } => LayerType::MSG,
            LayerData::Str { .. } => LayerType::STR,
            LayerData::Txt { .. } => LayerType::TXT,
            LayerData::Mask { .. } => LayerType::MSK,
        }
    }

    /// Serialized blob size; LOC with empty name is a pure container (no blob).
    fn blob_size(&self) -> usize {
        match self {
            LayerData::Loc { uid_name, .. } if uid_name.is_empty() => 0,
            LayerData::Loc { .. } => size_of::<LOCLayerData>(),
            LayerData::Img { .. } => size_of::<IMGLayerData>(),
            LayerData::NineGrid { .. } => size_of::<NineGDLayerData>(),
            LayerData::Msg { .. } => size_of::<MSGLayerData>(),
            LayerData::Str { .. } => size_of::<STRLayerData>(),
            LayerData::Txt { .. } => size_of::<TXTLayerData>(),
            LayerData::Mask { .. } => size_of::<MSKLayerData>(),
        }
    }

    fn write_blob(&self, buf: &mut [u8], o: usize) {
        match self {
            LayerData::Loc {
                uid_name,
                part_index,
                flag2,
                default_anim_index,
            } => {
                write_cstr(buf, o, uid_name, 16);
                buf[o + 0x10] = *part_index;
                buf[o + 0x11] = *flag2;
                w_i32(buf, o + 0x14, *default_anim_index);
            }
            LayerData::Img {
                width,
                height,
                anchor_x,
                anchor_y,
                pivot_x,
                pivot_y,
                render_mode,
                texture_hash,
                sprite_id,
                use_crop,
                texture_flags,
                flip_x,
                flip_y,
                crop,
                anim_speed,
                frame_count,
            } => {
                w_f32(buf, o, *width);
                w_f32(buf, o + 0x04, *height);
                w_i32(buf, o + 0x08, *anchor_x as i32);
                w_i32(buf, o + 0x0c, *anchor_y as i32);
                w_i32(buf, o + 0x10, *pivot_x);
                w_i32(buf, o + 0x14, *pivot_y);
                w_i32(buf, o + 0x18, *render_mode);
                w_u32(buf, o + 0x1c, *texture_hash);
                w_u32(buf, o + 0x20, *sprite_id);
                buf[o + 0x24] = *use_crop;
                buf[o + 0x25] = *texture_flags;
                buf[o + 0x28] = *flip_x as u8;
                buf[o + 0x29] = *flip_y as u8;
                w_f32(buf, o + 0x2c, crop[0]);
                w_f32(buf, o + 0x30, crop[1]);
                w_f32(buf, o + 0x34, crop[2]);
                w_f32(buf, o + 0x38, crop[3]);
                w_f32(buf, o + 0x3c, *anim_speed);
                w_f32(buf, o + 0x40, *frame_count);
            }
            LayerData::NineGrid {
                center,
                border,
                anchor_x,
                anchor_y,
                pivot_x,
                pivot_y,
                texture_hash,
                sprite_id,
                use_sprite_size,
                texture_flags,
                flip_x,
                flip_y,
                alpha_flag,
                scale_mode,
            } => {
                w_f32(buf, o, center[0]);
                w_f32(buf, o + 0x04, center[1]);
                w_f32(buf, o + 0x08, border[0]);
                w_f32(buf, o + 0x0c, border[1]);
                w_i32(buf, o + 0x10, *anchor_x);
                w_i32(buf, o + 0x14, *anchor_y);
                w_i32(buf, o + 0x18, *pivot_x);
                w_i32(buf, o + 0x1c, *pivot_y);
                w_u32(buf, o + 0x20, *texture_hash);
                w_u32(buf, o + 0x24, *sprite_id);
                buf[o + 0x28] = *use_sprite_size;
                buf[o + 0x29] = *texture_flags;
                buf[o + 0x2a] = *flip_x;
                buf[o + 0x2b] = *flip_y;
                buf[o + 0x2c] = *alpha_flag;
                buf[o + 0x2d] = *scale_mode;
            }
            LayerData::Msg {
                flags,
                mcd_name,
                msg_ids,
                paragraph_index,
                anchor_packed,
                shadow_offset,
                letter_spacing,
                line_spacing,
                render_align,
                shadow_color,
                main_color,
            } => {
                w_u32(buf, o, *flags);
                write_cstr(buf, o + 0x04, mcd_name, 16);
                for (i, id) in msg_ids.iter().enumerate() {
                    w_u32(buf, o + 0x14 + i * 4, *id);
                }
                w_i32(buf, o + 0x34, *paragraph_index);
                buf[o + 0x58] = *anchor_packed;
                buf[o + 0x5a] = shadow_offset[0] as u8;
                buf[o + 0x5b] = shadow_offset[1] as u8;
                w_f32(buf, o + 0x5c, *letter_spacing);
                w_f32(buf, o + 0x60, *line_spacing);
                buf[o + 0x70..o + 0x72].copy_from_slice(&render_align[0].to_le_bytes());
                buf[o + 0x72..o + 0x74].copy_from_slice(&render_align[1].to_le_bytes());
                for (i, c) in shadow_color.iter().enumerate() {
                    w_f32(buf, o + 0x74 + i * 4, *c);
                }
                for (i, c) in main_color.iter().enumerate() {
                    w_f32(buf, o + 0x84 + i * 4, *c);
                }
            }
            LayerData::Str {
                anchor_h,
                anchor_v,
                letter_spacing,
                kerning,
                shadow_mode,
                main_mode,
                shadow_color,
                main_color,
                shadow_field2,
                main_field2,
                offset,
            } => {
                w_u32(buf, o + 0x08, *anchor_h);
                w_u32(buf, o + 0x0c, *anchor_v);
                w_f32(buf, o + 0x10, *letter_spacing);
                w_u32(buf, o + 0x1c, *kerning);
                w_u32(buf, o + 0x24, *shadow_mode);
                w_u32(buf, o + 0x28, *main_mode);
                for (i, c) in shadow_color.iter().enumerate() {
                    w_f32(buf, o + 0x34 + i * 4, *c);
                }
                for (i, c) in main_color.iter().enumerate() {
                    w_f32(buf, o + 0x44 + i * 4, *c);
                }
                w_i16(buf, o + 0x54, *shadow_field2);
                w_i16(buf, o + 0x56, *main_field2);
                w_u32(buf, o + 0x58, offset[0]);
                w_u32(buf, o + 0x5c, offset[1]);
            }
            LayerData::Txt {
                font_guid,
                pos,
                scale,
                align_h,
                align_v,
                offset_align,
                is_enabled,
                center_lines,
                render_flags_pass1,
                wrap_mode,
                render_flags_pass0,
                wrap_mode2,
                justify,
                auto_shrink,
            } => {
                write_cstr(buf, o, font_guid, 36);
                w_i16(buf, o + 0x30, pos[0]);
                w_i16(buf, o + 0x32, pos[1]);
                w_i16(buf, o + 0x34, pos[2]);
                w_i16(buf, o + 0x36, pos[3]);
                w_f32(buf, o + 0x38, scale[0]);
                w_f32(buf, o + 0x3c, scale[1]);
                buf[o + 0x40] = *align_h;
                buf[o + 0x41] = *align_v;
                buf[o + 0x42] = offset_align[0];
                buf[o + 0x43] = offset_align[1];
                buf[o + 0x44] = *is_enabled;
                buf[o + 0x45] = 1;
                buf[o + 0x46] = *center_lines;
                w_u32(buf, o + 0x48, *render_flags_pass1);
                buf[o + 0x4c] = *wrap_mode;
                w_u32(buf, o + 0x50, *render_flags_pass0);
                buf[o + 0x54] = *wrap_mode2;
                buf[o + 0x57] = *justify;
                buf[o + 0x58] = *auto_shrink;
            }
            LayerData::Mask {
                mode,
                anchor_x,
                anchor_y,
                width,
                height,
            } => {
                buf[o] = mode[0];
                buf[o + 0x01] = mode[1];
                buf[o + 0x02] = mode[2];
                buf[o + 0x04..o + 0x08].copy_from_slice(anchor_x);
                buf[o + 0x08..o + 0x0c].copy_from_slice(anchor_y);
                w_f32(buf, o + 0x0c, *width);
                w_f32(buf, o + 0x10, *height);
            }
        }
    }
}

#[derive(Clone, Debug)]
pub struct Extension {
    pub type_id: u32,
    pub slots: Vec<u32>,
}

/// One layer: shared entry fields + its typed payload.
pub struct Layer {
    pub common: EntryCommon,
    pub data: LayerData,
    pub extension: Option<Extension>,
}

/// Accumulates layers, then serializes a `.uid` byte buffer.
#[derive(Clone, Copy, Debug)]
pub struct AnimKeyframe {
    pub time: f32,
    pub value: f32,
}

#[derive(Clone, Debug)]
pub struct AnimProperty {
    pub layer: i32,
    pub property_index: u32,
    pub min_value: f32,
    pub max_value: f32,
    pub start_time: f32,
    pub end_time: f32,
    pub keys: Vec<AnimKeyframe>,
}

#[derive(Clone, Debug)]
pub struct Animation {
    pub index: u32,
    pub start_frame: f32,
    pub end_frame: f32,
    pub reverse: u32,
    pub properties: Vec<AnimProperty>,
    pub layer_refs: Vec<u8>,
}

#[derive(Default)]
pub struct UidBuilder {
    layers: Vec<Layer>,
    animations: Vec<Animation>,
    alignment_flags: u32,
    frame_duration: f32,
}

fn w_u32(buf: &mut [u8], off: usize, v: u32) {
    buf[off..off + 4].copy_from_slice(&v.to_le_bytes());
}
fn w_i32(buf: &mut [u8], off: usize, v: i32) {
    buf[off..off + 4].copy_from_slice(&v.to_le_bytes());
}
fn w_i16(buf: &mut [u8], off: usize, v: i16) {
    buf[off..off + 2].copy_from_slice(&v.to_le_bytes());
}
fn w_f32(buf: &mut [u8], off: usize, v: f32) {
    buf[off..off + 4].copy_from_slice(&v.to_le_bytes());
}
fn write_cstr(buf: &mut [u8], off: usize, s: &str, cap: usize) {
    let bytes = s.as_bytes();
    for i in 0..cap {
        buf[off + i] = if i < bytes.len() { bytes[i] } else { 0 };
    }
}

impl UidBuilder {
    /// A builder with no layers and no animations whose header carries a frame time of 1/60 s and the alignment flags 0x11.
    pub fn new() -> Self {
        Self {
            layers: Vec::new(),
            animations: Vec::new(),
            alignment_flags: 0x11,
            frame_duration: 1.0 / 60.0,
        }
    }

    /// Sets the alignment flags the header carries; [`Self::new`] starts with 0x11.
    pub fn with_alignment(mut self, flags: u32) -> Self {
        self.alignment_flags = flags;
        self
    }

    /// Register an animation playable via `cUICtrl::play_animation(index)`.
    pub fn add_animation(&mut self, anim: Animation) {
        self.animations.push(anim);
    }

    /// Add a layer; returns its 0-based index for use as a `parent`.
    pub fn add(&mut self, common: EntryCommon, data: LayerData) -> i32 {
        let idx = self.layers.len() as i32;
        self.layers.push(Layer {
            common,
            data,
            extension: None,
        });
        idx
    }

    /// Add a layer with an attached effect extension; returns its 0-based index.
    pub fn add_ext(&mut self, common: EntryCommon, data: LayerData, extension: Extension) -> i32 {
        let idx = self.layers.len() as i32;
        self.layers.push(Layer {
            common,
            data,
            extension: Some(extension),
        });
        idx
    }

    /// Container (LOC) with no sub-UID.
    pub fn add_container(&mut self, parent: i32, z_order: f32) -> i32 {
        self.add(
            EntryCommon {
                parent,
                z_order,
                ..Default::default()
            },
            LayerData::Loc {
                uid_name: String::new(),
                part_index: 0,
                flag2: 0,
                default_anim_index: 0,
            },
        )
    }

    /// IMG in No-Texture Mode (`texture_hash = 0`): the layer's `->texture` is
    /// set at runtime.
    #[allow(clippy::too_many_arguments)]
    pub fn add_runtime_image(
        &mut self,
        parent: i32,
        z_order: f32,
        width: f32,
        height: f32,
        anchor_x: Anchor,
        anchor_y: Anchor,
        translation: [f32; 3],
    ) -> i32 {
        self.add(
            EntryCommon {
                parent,
                z_order,
                translation,
                ..Default::default()
            },
            LayerData::Img {
                width,
                height,
                anchor_x,
                anchor_y,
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
        )
    }

    /// IMG in fullscreen render mode (renderMode = 1): the game draws it at
    /// SCREEN_WIDTH x SCREEN_HEIGHT and ignores anchor/position.
    pub fn add_fullscreen_image(&mut self, parent: i32, z_order: f32) -> i32 {
        self.add(
            EntryCommon {
                parent,
                z_order,
                ..Default::default()
            },
            LayerData::Img {
                width: 0.0,
                height: 0.0,
                anchor_x: Anchor::Start,
                anchor_y: Anchor::Start,
                pivot_x: 0,
                pivot_y: 0,
                render_mode: 1,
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
        )
    }

    /// Serialize the `.uid`:
    ///   UIDHeader | EntryUILayer[] | Entry2[] | (no animations) | LayerData blobs
    /// All internal offsets are relative to offset 0.
    pub fn build(&self) -> Vec<u8> {
        const ANIM_SIZE: usize = 0x40;
        const PROP_HDR_SIZE: usize = 0x20;
        const KF_SIZE: usize = 0x08;

        let n = self.layers.len();
        let entries_off = HEADER_SIZE;
        let entry2_off = entries_off + n * ENTRY_SIZE;
        let anim_off = entry2_off + n * ENTRY2_SIZE;
        let data_off = anim_off + self.animations.len() * ANIM_SIZE;

        // Collect the animated properties targeting each layer index.
        let mut props_by_layer: Vec<Vec<&AnimProperty>> = vec![Vec::new(); n];
        for anim in &self.animations {
            for p in &anim.properties {
                if (p.layer as usize) < n {
                    props_by_layer[p.layer as usize].push(p);
                }
            }
        }

        let total_data: usize = self.layers.iter().map(|l| l.data.blob_size()).sum();
        let keyframe_off = data_off + total_data;
        let total_keyframe: usize = props_by_layer
            .iter()
            .filter(|ps| !ps.is_empty())
            .map(|ps| {
                ps.len() * PROP_HDR_SIZE + ps.iter().map(|p| p.keys.len() * KF_SIZE).sum::<usize>()
            })
            .sum();

        let ext_off = keyframe_off + total_keyframe;
        let total_ext: usize = self
            .layers
            .iter()
            .filter_map(|l| l.extension.as_ref())
            .map(|e| e.slots.len() * 4)
            .sum();

        let mut buf = vec![0u8; ext_off + total_ext];

        let mut ext_running = ext_off;
        let mut data_offset2 = vec![0usize; n];
        for (i, layer) in self.layers.iter().enumerate() {
            if let Some(ext) = &layer.extension {
                data_offset2[i] = ext_running;
                for (s, slot) in ext.slots.iter().enumerate() {
                    w_u32(&mut buf, ext_running + s * 4, *slot);
                }
                ext_running += ext.slots.len() * 4;
            }
        }

        // Header (UIDHeader, 0x30)
        w_u32(&mut buf, 0x00, n as u32);
        w_u32(&mut buf, 0x04, n as u32); // entry2 count
        w_u32(&mut buf, 0x08, self.animations.len() as u32);
        w_u32(&mut buf, 0x0c, entries_off as u32);
        w_u32(&mut buf, 0x10, entry2_off as u32);
        w_u32(
            &mut buf,
            0x14,
            if self.animations.is_empty() {
                0
            } else {
                anim_off as u32
            },
        );
        w_f32(&mut buf, 0x18, self.frame_duration);
        w_u32(&mut buf, 0x1c, self.alignment_flags);

        // Per-layer keyframe blocks; record each layer's dataOffset3.
        let mut kf_running = keyframe_off;
        let mut data_offset3 = vec![0usize; n];
        for (i, ps) in props_by_layer.iter().enumerate() {
            if ps.is_empty() {
                continue;
            }
            let hdr_start = kf_running;
            data_offset3[i] = hdr_start;
            let mut kf_data = hdr_start + ps.len() * PROP_HDR_SIZE;
            for (j, p) in ps.iter().enumerate() {
                let h = hdr_start + j * PROP_HDR_SIZE;
                let span = p.max_value - p.min_value;
                // Runtime computes: value = rawValue16 * scale + offset.
                // So offset = min_value, scale = span / 65535.
                let scale = span / 65535.0;
                w_u32(&mut buf, h, kf_data as u32);
                w_u32(&mut buf, h + 0x04, p.keys.len() as u32);
                w_u32(&mut buf, h + 0x08, p.property_index);
                w_f32(&mut buf, h + 0x0c, p.min_value);
                w_f32(&mut buf, h + 0x10, scale);
                w_f32(&mut buf, h + 0x14, p.start_time);
                w_f32(&mut buf, h + 0x18, p.end_time);
                w_u32(&mut buf, h + 0x1c, 0);
                for (k, key) in p.keys.iter().enumerate() {
                    let ko = kf_data + k * KF_SIZE;
                    w_f32(&mut buf, ko, key.time);
                    let raw = if span.abs() < f32::EPSILON {
                        0
                    } else {
                        (((key.value - p.min_value) / span).clamp(0.0, 1.0) * 65535.0).round()
                            as u16
                    };
                    buf[ko + 0x04..ko + 0x06].copy_from_slice(&raw.to_le_bytes());
                }
                kf_data += p.keys.len() * KF_SIZE;
            }
            kf_running = kf_data;
        }

        // Entry 0x50 holds the layer's tree depth (root 0); the game only
        // validates it (parse fails above 9) and never reads it again.
        let mut depths = vec![0u32; n];
        for (i, layer) in self.layers.iter().enumerate() {
            let p = layer.common.parent;
            if p >= 0 && (p as usize) < i {
                depths[i] = depths[p as usize] + 1;
            }
        }

        // Layer entries + data blobs
        let mut running = data_off;
        for (i, layer) in self.layers.iter().enumerate() {
            let e = entries_off + i * ENTRY_SIZE;
            let c = &layer.common;

            w_f32(&mut buf, e, c.translation[0]);
            w_f32(&mut buf, e + 0x04, c.translation[1]);
            w_f32(&mut buf, e + 0x08, c.translation[2]);
            w_f32(&mut buf, e + 0x0c, c.rotation[0]);
            w_f32(&mut buf, e + 0x10, c.rotation[1]);
            w_f32(&mut buf, e + 0x14, c.rotation[2]);
            w_f32(&mut buf, e + 0x18, c.scale[0]);
            w_f32(&mut buf, e + 0x1c, c.scale[1]);
            w_f32(&mut buf, e + 0x20, c.scale[2]);
            w_f32(&mut buf, e + 0x24, c.color_rgb[0]);
            w_f32(&mut buf, e + 0x28, c.color_rgb[1]);
            w_f32(&mut buf, e + 0x2c, c.color_rgb[2]);
            w_f32(&mut buf, e + 0x30, c.alpha);
            w_f32(&mut buf, e + 0x34, c.effect_color[0]);
            w_f32(&mut buf, e + 0x38, c.effect_color[1]);
            w_f32(&mut buf, e + 0x3c, c.effect_color[2]);
            w_f32(&mut buf, e + 0x40, c.effect_color[3]);
            for (r, unit) in c.randoms.iter().enumerate() {
                let ro = e + 0x98 + r * 16;
                w_f32(&mut buf, ro, unit.duration);
                w_i32(&mut buf, ro + 0x04, unit.cycles);
                w_f32(&mut buf, ro + 0x08, unit.amplitude);
                w_u32(&mut buf, ro + 0x0c, unit.mode);
            }
            let rand_active = |lo: usize, hi: usize| {
                c.randoms[lo..=hi]
                    .iter()
                    .any(|u| u.duration > 0.0 && u.cycles > 0 && u.amplitude > 0.0)
            };
            w_i16(&mut buf, e + 0x58, c.gradient_mode as i16);
            w_i16(&mut buf, e + 0x5a, c.gradient_offset as i16);
            w_i16(&mut buf, e + 0x5c, c.gradient_length as i16);
            w_u32(&mut buf, e + 0x68, c.ignore_parent_pos as u32);
            w_u32(&mut buf, e + 0x70, rand_active(0, 2) as u32);
            w_u32(&mut buf, e + 0x74, c.ignore_parent_rot as u32);
            w_u32(&mut buf, e + 0x7c, rand_active(3, 5) as u32);
            w_u32(&mut buf, e + 0x80, c.ignore_parent_scale as u32);
            w_u32(&mut buf, e + 0x88, rand_active(6, 7) as u32);
            w_u32(&mut buf, e + 0x8c, c.ignore_parent_color as u32);
            w_u32(&mut buf, e + 0x94, rand_active(8, 15) as u32);
            w_i32(&mut buf, e + 0x44, c.parent);
            w_u32(&mut buf, e + 0x48, (i + 1) as u32); // layer_id (1-based)
            w_u32(&mut buf, e + 0x4c, c.visible_flags); // visibleFlags / const0_1
            w_u32(&mut buf, e + 0x50, depths[i].min(9));
            w_u32(&mut buf, e + 0x60, c.layout_type);
            w_f32(&mut buf, e + 0x64, c.z_order);
            w_u32(&mut buf, e + 0x198, u32::from(layer.data.layer_type()));

            let blob = layer.data.blob_size();
            if blob != 0 {
                w_u32(&mut buf, e + 0x1a4, running as u32); // dataOffset1
                layer.data.write_blob(&mut buf, running);
                running += blob;
            } else {
                w_u32(&mut buf, e + 0x1a4, 0);
            }
            w_u32(&mut buf, e + 0x1a0, props_by_layer[i].len() as u32); // keyframe property count
            w_u32(&mut buf, e + 0x1ac, data_offset3[i] as u32); // dataOffset3 (keyframes)
            if let Some(ext) = &layer.extension {
                w_u32(&mut buf, e + 0x19c, ext.type_id);
                w_u32(&mut buf, e + 0x1a8, data_offset2[i] as u32);
            }
            // Per-property-group animate-enable flags the interpolator gates on:
            // translation@0x6c, rotation@0x78, scale@0x84, color/alpha@0x90.
            for p in &props_by_layer[i] {
                let flag_off = match p.property_index {
                    0..=2 => 0x6c,
                    3..=5 => 0x78,
                    6..=7 => 0x84,
                    _ => 0x90,
                };
                w_u32(&mut buf, e + flag_off, 1);
            }
        }

        // Entry2 array (layer_id -> entry index), ascending layer_id = sorted.
        for i in 0..n {
            let e2 = entry2_off + i * ENTRY2_SIZE;
            w_u32(&mut buf, e2, (i + 1) as u32);
            w_u32(&mut buf, e2 + 0x04, i as u32);
        }

        // Animation array (0x40 each): index, start/end frame, reverse, layer_ids[48].
        for (a, anim) in self.animations.iter().enumerate() {
            let ao = anim_off + a * ANIM_SIZE;
            w_u32(&mut buf, ao, anim.index);
            w_f32(&mut buf, ao + 0x04, anim.start_frame);
            w_f32(&mut buf, ao + 0x08, anim.end_frame);
            w_u32(&mut buf, ao + 0x0c, anim.reverse);
            for k in 0..48 {
                buf[ao + 0x10 + k] = 0xff;
            }
            let mut seen: Vec<u8> = Vec::new();
            if anim.layer_refs.is_empty() {
                for p in &anim.properties {
                    let id = (p.layer + 1) as u8;
                    if !seen.contains(&id) {
                        seen.push(id);
                    }
                }
            } else {
                for id in &anim.layer_refs {
                    if !seen.contains(id) {
                        seen.push(*id);
                    }
                }
            }
            for (k, id) in seen.iter().take(48).enumerate() {
                buf[ao + 0x10 + k] = *id;
            }
        }

        debug_assert_eq!(ext_running, buf.len());
        buf
    }
}
