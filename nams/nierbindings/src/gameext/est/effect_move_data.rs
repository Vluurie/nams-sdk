//! `MOVE` — EffectMoveData.
//!
//! Where particles spawn, how they travel, and what colour they are.

use crate::gameext::bytes::{Patch, Reader};
use crate::gameext::est::{Entry, byte_array, f32_array};

/// Bits of [`EffectMoveData::flag`] that announce an optional slot. The game
/// only reads the slot when its bit is set, so a record carrying one without
/// the bit is ignored.
pub mod flags {
    pub const HAS_RTSA: u32 = 0x0080_0000;
    pub const HAS_PSSA: u32 = 0x0100_0000;
    pub const HAS_SZSA: u32 = 0x0200_0000;
}

/// The size animation when `size_anm_type` is 0.
#[derive(Debug, Clone, Copy)]
pub struct SizeAnimationNormal {
    pub add_w: f32,
    pub add_h: f32,
    pub mul_w: f32,
    pub mul_h: f32,
    pub add_wh: f32,
    pub mul_wh: f32,
    pub rand_add_scale: f32,
    pub add_depth: f32,
    pub mul_depth: f32,
    pub rand_add_w: f32,
    pub rand_add_h: f32,
    pub rand_add_z: f32,
}

impl Default for SizeAnimationNormal {
    fn default() -> Self {
        Self {
            add_w: 0.0,
            add_h: 0.0,
            mul_w: 1.0,
            mul_h: 1.0,
            add_wh: 0.0,
            mul_wh: 1.0,
            rand_add_scale: 1.0,
            add_depth: 0.0,
            mul_depth: 1.0,
            rand_add_w: 0.0,
            rand_add_h: 0.0,
            rand_add_z: 0.0,
        }
    }
}

/// The size animation when `size_anm_type` is 1.
#[derive(Debug, Clone, Copy, Default)]
pub struct SizeAnimationKeyFrame {
    pub key_frame: [f32; 5],
    pub key_frame_value: [f32; 5],
    pub max_frame: u16,
    pub rnd_frame: u8,
    pub u_0xbb: u8,
    pub flag: u32,
}

/// `size_anm_type` together with the union it selects.
#[derive(Debug, Clone, Copy)]
pub enum SizeAnimation {
    Normal(SizeAnimationNormal),
    KeyFrame(SizeAnimationKeyFrame),
    /// Any other `size_anm_type`, kept as raw bytes.
    Other {
        anm_type: i8,
        raw: [u8; 0x30],
    },
}

impl Default for SizeAnimation {
    fn default() -> Self {
        Self::Normal(SizeAnimationNormal::default())
    }
}

impl SizeAnimation {
    /// The size animation type the `MOVE` entry stores for this animation: 0 for `Normal`, 1 for `KeyFrame`, the kept value for `Other`.
    pub fn anm_type(&self) -> i8 {
        match self {
            Self::Normal(_) => 0,
            Self::KeyFrame(_) => 1,
            Self::Other { anm_type, .. } => *anm_type,
        }
    }

    fn write(&self, out: &mut Patch<'_>) {
        out.i8(0x78, self.anm_type());
        match self {
            Self::Normal(n) => {
                out.f32s(
                    0x90,
                    &[
                        n.add_w,
                        n.add_h,
                        n.mul_w,
                        n.mul_h,
                        n.add_wh,
                        n.mul_wh,
                        n.rand_add_scale,
                        n.add_depth,
                        n.mul_depth,
                        n.rand_add_w,
                        n.rand_add_h,
                        n.rand_add_z,
                    ],
                );
            }
            Self::KeyFrame(k) => {
                out.f32s(0x90, &k.key_frame)
                    .f32s(0xa4, &k.key_frame_value)
                    .u16(0xb8, k.max_frame)
                    .u8(0xba, k.rnd_frame)
                    .u8(0xbb, k.u_0xbb)
                    .u32(0xbc, k.flag);
            }
            Self::Other { raw, .. } => {
                out.bytes(0x90, raw);
            }
        }
    }

    fn read(r: &Reader<'_>) -> Self {
        let f = |at: usize| r.f32_at(at).unwrap_or(0.0);
        match r.i8_at(0x78).unwrap_or(0) {
            0 => Self::Normal(SizeAnimationNormal {
                add_w: f(0x90),
                add_h: f(0x94),
                mul_w: f(0x98),
                mul_h: f(0x9c),
                add_wh: f(0xa0),
                mul_wh: f(0xa4),
                rand_add_scale: f(0xa8),
                add_depth: f(0xac),
                mul_depth: f(0xb0),
                rand_add_w: f(0xb4),
                rand_add_h: f(0xb8),
                rand_add_z: f(0xbc),
            }),
            1 => Self::KeyFrame(SizeAnimationKeyFrame {
                key_frame: f32_array(r, 0x90),
                key_frame_value: f32_array(r, 0xa4),
                max_frame: r.u16_at(0xb8).unwrap_or(0),
                rnd_frame: r.u8_at(0xba).unwrap_or(0),
                u_0xbb: r.u8_at(0xbb).unwrap_or(0),
                flag: r.u32_at(0xbc).unwrap_or(0),
            }),
            anm_type => Self::Other {
                anm_type,
                raw: byte_array(r, 0x90),
            },
        }
    }
}

/// The colour animation when `col_anm_type` is 0.
#[derive(Debug, Clone, Copy)]
pub struct ColorAnimationNormal {
    pub d_r: f32,
    pub d_g: f32,
    pub d_b: f32,
    pub d_a: f32,
    pub d_ra: f32,
    pub u_0x100: [u8; 0x48],
}

impl Default for ColorAnimationNormal {
    fn default() -> Self {
        Self {
            d_r: 1.0,
            d_g: 1.0,
            d_b: 1.0,
            d_a: 1.0,
            d_ra: 0.0,
            u_0x100: [0; 0x48],
        }
    }
}

/// The colour animation when `col_anm_type` is 1.
#[derive(Debug, Clone, Copy, Default)]
pub struct ColorAnimationKeyFrame {
    pub key_frame: [f32; 4],
    /// RGBA per key frame.
    pub key_frame_color_info: [[f32; 4]; 4],
    pub max_frame: u16,
    pub start_random_frame: u8,
    pub loop_rand_frame: u8,
    pub flag: u32,
    pub cnt_final_add: f32,
}

/// `col_anm_type` together with the union it selects.
#[derive(Debug, Clone, Copy)]
pub enum ColorAnimation {
    Normal(ColorAnimationNormal),
    KeyFrame(ColorAnimationKeyFrame),
    /// Any other `col_anm_type`, kept as raw bytes.
    Other {
        anm_type: i8,
        raw: [u8; 0x5c],
    },
}

impl Default for ColorAnimation {
    fn default() -> Self {
        Self::Normal(ColorAnimationNormal::default())
    }
}

impl ColorAnimation {
    /// The colour animation type the `MOVE` entry stores for this animation: 0 for `Normal`, 1 for `KeyFrame`, the kept value for `Other`.
    pub fn anm_type(&self) -> i8 {
        match self {
            Self::Normal(_) => 0,
            Self::KeyFrame(_) => 1,
            Self::Other { anm_type, .. } => *anm_type,
        }
    }

    fn write(&self, out: &mut Patch<'_>) {
        out.i8(0x79, self.anm_type());
        match self {
            Self::Normal(n) => {
                out.f32s(0xec, &[n.d_r, n.d_g, n.d_b, n.d_a, n.d_ra])
                    .bytes(0x100, &n.u_0x100);
            }
            Self::KeyFrame(k) => {
                out.f32s(0xec, &k.key_frame);
                for (i, rgba) in k.key_frame_color_info.iter().enumerate() {
                    out.f32s(0xfc + i * 0x10, rgba);
                }
                out.u16(0x13c, k.max_frame)
                    .u8(0x13e, k.start_random_frame)
                    .u8(0x13f, k.loop_rand_frame)
                    .u32(0x140, k.flag)
                    .f32(0x144, k.cnt_final_add);
            }
            Self::Other { raw, .. } => {
                out.bytes(0xec, raw);
            }
        }
    }

    fn read(r: &Reader<'_>) -> Self {
        let f = |at: usize| r.f32_at(at).unwrap_or(0.0);
        match r.i8_at(0x79).unwrap_or(0) {
            0 => Self::Normal(ColorAnimationNormal {
                d_r: f(0xec),
                d_g: f(0xf0),
                d_b: f(0xf4),
                d_a: f(0xf8),
                d_ra: f(0xfc),
                u_0x100: byte_array(r, 0x100),
            }),
            1 => Self::KeyFrame(ColorAnimationKeyFrame {
                key_frame: f32_array(r, 0xec),
                key_frame_color_info: std::array::from_fn(|i| f32_array(r, 0xfc + i * 0x10)),
                max_frame: r.u16_at(0x13c).unwrap_or(0),
                start_random_frame: r.u8_at(0x13e).unwrap_or(0),
                loop_rand_frame: r.u8_at(0x13f).unwrap_or(0),
                flag: r.u32_at(0x140).unwrap_or(0),
                cnt_final_add: f(0x144),
            }),
            anm_type => Self::Other {
                anm_type,
                raw: byte_array(r, 0xec),
            },
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct EffectMoveData {
    /// Bits 26, 27 and 30 are set in every vanilla record, 29 in all but a
    /// handful. See [`flags`] for the slot-presence bits.
    pub flag: u32,
    pub pos: [f32; 3],
    pub random_pos: [f32; 3],
    pub spd: [f32; 3],
    pub random_spd: [f32; 3],
    pub decrease_spd: f32,
    pub acceleration: [f32; 3],
    pub rot: [f32; 3],
    pub random_rot: [f32; 3],
    pub rot_spd: [f32; 3],
    pub random_rot_spd: [f32; 3],
    pub rot_decrease_spd: f32,
    pub u_0x7a: [u8; 2],
    pub acc_start_frame: i32,
    pub size_h: f32,
    pub size_w: f32,
    pub random_size_h: f32,
    pub random_size_w: f32,
    pub size_anm: SizeAnimation,
    pub u_0xc0: [u8; 8],
    /// RGBA.
    pub color: [f32; 4],
    /// RGBA.
    pub random_color: [f32; 4],
    pub col_start_frame: i16,
    pub col_max_frame: i16,
    pub col_anm: ColorAnimation,
    pub vec_offset: u16,
    pub wk_offset: u16,
    pub wind_pow: f32,
    pub u_0x150: u8,
    pub random_pos_type: u8,
    pub vanish_start_time: u8,
    pub vanish_delete_time: u8,
    pub gravity: [f32; 3],
    pub size_wh: f32,
    pub random_size_wh: f32,
    pub wind_type: i32,
    pub min_spd: f32,
    pub size_z: f32,
    pub random_size_z: f32,
    pub acc_decay: f32,
    pub col_d_start_frame: i16,
    /// Stands in for `TEX `'s `time_rate` when the record has no `TEX ` slot.
    pub time_rate: i16,
}

impl Default for EffectMoveData {
    fn default() -> Self {
        // Every value here is the most common one across the 59069 vanilla
        // records; a zero field is simply the majority there too.
        Self {
            flag: 0x6c08_0000,
            pos: [0.0; 3],
            random_pos: [0.0; 3],
            spd: [0.0; 3],
            random_spd: [0.0; 3],
            decrease_spd: 1.0,
            acceleration: [0.0; 3],
            rot: [0.0; 3],
            random_rot: [0.0; 3],
            rot_spd: [0.0; 3],
            random_rot_spd: [0.0; 3],
            rot_decrease_spd: 1.0,
            u_0x7a: [0; 2],
            acc_start_frame: 0,
            size_h: 1.0,
            size_w: 1.0,
            random_size_h: 0.0,
            random_size_w: 0.0,
            size_anm: SizeAnimation::default(),
            u_0xc0: [0; 8],
            color: [1.0; 4],
            random_color: [0.0; 4],
            col_start_frame: 0,
            col_max_frame: 0,
            col_anm: ColorAnimation::default(),
            vec_offset: 0,
            wk_offset: 0,
            wind_pow: 1.0,
            u_0x150: 0,
            random_pos_type: 0,
            vanish_start_time: 0,
            vanish_delete_time: 0,
            gravity: [0.0; 3],
            size_wh: 1.0,
            random_size_wh: 0.0,
            wind_type: 0,
            min_spd: 0.0,
            size_z: 1.0,
            random_size_z: 0.0,
            acc_decay: 1.0,
            col_d_start_frame: 0,
            time_rate: 0,
        }
    }
}

impl Entry for EffectMoveData {
    const SIZE: usize = 0x180;
    const SLOT: usize = 1;

    fn write(&self, out: &mut Patch<'_>) {
        out.u32(0x00, self.flag)
            .f32s(0x04, &self.pos)
            .f32s(0x10, &self.random_pos)
            .f32s(0x1c, &self.spd)
            .f32s(0x28, &self.random_spd)
            .f32(0x34, self.decrease_spd)
            .f32s(0x38, &self.acceleration)
            .f32s(0x44, &self.rot)
            .f32s(0x50, &self.random_rot)
            .f32s(0x5c, &self.rot_spd)
            .f32s(0x68, &self.random_rot_spd)
            .f32(0x74, self.rot_decrease_spd)
            .bytes(0x7a, &self.u_0x7a)
            .i32(0x7c, self.acc_start_frame)
            .f32(0x80, self.size_h)
            .f32(0x84, self.size_w)
            .f32(0x88, self.random_size_h)
            .f32(0x8c, self.random_size_w);
        self.size_anm.write(out);
        out.bytes(0xc0, &self.u_0xc0)
            .f32s(0xc8, &self.color)
            .f32s(0xd8, &self.random_color)
            .i16(0xe8, self.col_start_frame)
            .i16(0xea, self.col_max_frame);
        self.col_anm.write(out);
        out.u16(0x148, self.vec_offset)
            .u16(0x14a, self.wk_offset)
            .f32(0x14c, self.wind_pow)
            .u8(0x150, self.u_0x150)
            .u8(0x151, self.random_pos_type)
            .u8(0x152, self.vanish_start_time)
            .u8(0x153, self.vanish_delete_time)
            .f32s(0x154, &self.gravity)
            .f32(0x160, self.size_wh)
            .f32(0x164, self.random_size_wh)
            .i32(0x168, self.wind_type)
            .f32(0x16c, self.min_spd)
            .f32(0x170, self.size_z)
            .f32(0x174, self.random_size_z)
            .f32(0x178, self.acc_decay)
            .i16(0x17c, self.col_d_start_frame)
            .i16(0x17e, self.time_rate);
    }

    fn read(data: &[u8]) -> Self {
        let r = Reader::new(data);
        let f = |at: usize| r.f32_at(at).unwrap_or(0.0);
        Self {
            flag: r.u32_at(0x00).unwrap_or(0),
            pos: f32_array(&r, 0x04),
            random_pos: f32_array(&r, 0x10),
            spd: f32_array(&r, 0x1c),
            random_spd: f32_array(&r, 0x28),
            decrease_spd: f(0x34),
            acceleration: f32_array(&r, 0x38),
            rot: f32_array(&r, 0x44),
            random_rot: f32_array(&r, 0x50),
            rot_spd: f32_array(&r, 0x5c),
            random_rot_spd: f32_array(&r, 0x68),
            rot_decrease_spd: f(0x74),
            u_0x7a: byte_array(&r, 0x7a),
            acc_start_frame: r.i32_at(0x7c).unwrap_or(0),
            size_h: f(0x80),
            size_w: f(0x84),
            random_size_h: f(0x88),
            random_size_w: f(0x8c),
            size_anm: SizeAnimation::read(&r),
            u_0xc0: byte_array(&r, 0xc0),
            color: f32_array(&r, 0xc8),
            random_color: f32_array(&r, 0xd8),
            col_start_frame: r.i16_at(0xe8).unwrap_or(0),
            col_max_frame: r.i16_at(0xea).unwrap_or(0),
            col_anm: ColorAnimation::read(&r),
            vec_offset: r.u16_at(0x148).unwrap_or(0),
            wk_offset: r.u16_at(0x14a).unwrap_or(0),
            wind_pow: f(0x14c),
            u_0x150: r.u8_at(0x150).unwrap_or(0),
            random_pos_type: r.u8_at(0x151).unwrap_or(0),
            vanish_start_time: r.u8_at(0x152).unwrap_or(0),
            vanish_delete_time: r.u8_at(0x153).unwrap_or(0),
            gravity: f32_array(&r, 0x154),
            size_wh: f(0x160),
            random_size_wh: f(0x164),
            wind_type: r.i32_at(0x168).unwrap_or(0),
            min_spd: f(0x16c),
            size_z: f(0x170),
            random_size_z: f(0x174),
            acc_decay: f(0x178),
            col_d_start_frame: r.i16_at(0x17c).unwrap_or(0),
            time_rate: r.i16_at(0x17e).unwrap_or(0),
        }
    }
}

crate::est_entry_layout!(EffectMoveData, last: 0x17e, 2);
