//! `TSC `, `TSM `, `TSN ` — EffectTextureSetting{Color,Mask,Normal}.
//!
//! The model shader maps `MJCM`, `MJNM` and `MJMM` use the same layout.

use crate::gameext::bytes::{Patch, Reader};
use crate::gameext::est::{Entry, byte_array};

/// How the texture coordinates are tiled, scrolled and turned.
#[derive(Debug, Clone, Copy)]
pub struct UvAnim {
    /// A magnitude near zero is replaced by 1.0.
    pub tile_u: f32,
    pub tile_v: f32,
    pub speed_u: f32,
    pub speed_v: f32,
    pub initial_u: f32,
    pub initial_v: f32,
    pub initial_rand_u: f32,
    pub initial_rand_v: f32,
    pub speed_rand_u: f32,
    pub speed_rand_v: f32,
    /// 0.0 is replaced by 1.0.
    pub speed_decay_rate: f32,
    pub decay_start_frame: f32,
    pub roll_value: f32,
}

impl Default for UvAnim {
    fn default() -> Self {
        Self {
            tile_u: 1.0,
            tile_v: 1.0,
            speed_u: 0.0,
            speed_v: 0.0,
            initial_u: 0.0,
            initial_v: 0.0,
            initial_rand_u: 0.0,
            initial_rand_v: 0.0,
            speed_rand_u: 0.0,
            speed_rand_v: 0.0,
            speed_decay_rate: 1.0,
            decay_start_frame: 0.0,
            roll_value: 0.0,
        }
    }
}

impl UvAnim {
    pub const SIZE: usize = 0x34;

    fn read_at(r: &Reader<'_>, at: usize) -> Self {
        let f = |i: usize| r.f32_at(at + i * 4).unwrap_or(0.0);
        Self {
            tile_u: f(0),
            tile_v: f(1),
            speed_u: f(2),
            speed_v: f(3),
            initial_u: f(4),
            initial_v: f(5),
            initial_rand_u: f(6),
            initial_rand_v: f(7),
            speed_rand_u: f(8),
            speed_rand_v: f(9),
            speed_decay_rate: f(10),
            decay_start_frame: f(11),
            roll_value: f(12),
        }
    }

    fn write_at(&self, out: &mut Patch<'_>, at: usize) {
        out.f32s(
            at,
            &[
                self.tile_u,
                self.tile_v,
                self.speed_u,
                self.speed_v,
                self.initial_u,
                self.initial_v,
                self.initial_rand_u,
                self.initial_rand_v,
                self.speed_rand_u,
                self.speed_rand_v,
                self.speed_decay_rate,
                self.decay_start_frame,
                self.roll_value,
            ],
        );
    }
}

#[derive(Debug, Clone, Copy)]
pub struct EffectTextureSetting {
    pub texture_id: u16,
    pub anim_pattern_num: i16,
    pub anim_start_frame: i16,
    pub anim_start_rand: i16,
    pub anim_speed: i16,
    pub anim_speed_rand: i16,
    /// Without bit `0x20000000` the slot is ignored even when the record
    /// carries it and `PART` enables it.
    pub anim_flag: u32,
    pub anim_start_pattern: u8,
    pub u_0x11: [u8; 3],
    pub uv_anim: UvAnim,
    pub flag: u32,
    pub u_0x4c: [u8; 4],
}

impl Default for EffectTextureSetting {
    fn default() -> Self {
        Self {
            texture_id: 8,
            anim_pattern_num: 1,
            anim_start_frame: 0,
            anim_start_rand: 0,
            anim_speed: 100,
            anim_speed_rand: 0,
            anim_flag: 0,
            anim_start_pattern: 0,
            u_0x11: [0; 3],
            uv_anim: UvAnim::default(),
            flag: 0,
            u_0x4c: [0; 4],
        }
    }
}

impl EffectTextureSetting {
    pub const SIZE: usize = 0x50;

    pub(crate) fn write_fields(&self, out: &mut Patch<'_>) {
        out.u16(0x00, self.texture_id)
            .i16(0x02, self.anim_pattern_num)
            .i16(0x04, self.anim_start_frame)
            .i16(0x06, self.anim_start_rand)
            .i16(0x08, self.anim_speed)
            .i16(0x0a, self.anim_speed_rand)
            .u32(0x0c, self.anim_flag)
            .u8(0x10, self.anim_start_pattern)
            .bytes(0x11, &self.u_0x11);
        self.uv_anim.write_at(out, 0x14);
        out.u32(0x48, self.flag).bytes(0x4c, &self.u_0x4c);
    }

    pub(crate) fn read_fields(data: &[u8]) -> Self {
        let r = Reader::new(data);
        Self {
            texture_id: r.u16_at(0x00).unwrap_or(0),
            anim_pattern_num: r.i16_at(0x02).unwrap_or(0),
            anim_start_frame: r.i16_at(0x04).unwrap_or(0),
            anim_start_rand: r.i16_at(0x06).unwrap_or(0),
            anim_speed: r.i16_at(0x08).unwrap_or(0),
            anim_speed_rand: r.i16_at(0x0a).unwrap_or(0),
            anim_flag: r.u32_at(0x0c).unwrap_or(0),
            anim_start_pattern: r.u8_at(0x10).unwrap_or(0),
            u_0x11: byte_array(&r, 0x11),
            uv_anim: UvAnim::read_at(&r, 0x14),
            flag: r.u32_at(0x48).unwrap_or(0),
            u_0x4c: byte_array(&r, 0x4c),
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct EffectTextureSettingColor(pub EffectTextureSetting);

impl Entry for EffectTextureSettingColor {
    const SIZE: usize = EffectTextureSetting::SIZE;
    const SLOT: usize = 15;

    fn write(&self, out: &mut Patch<'_>) {
        self.0.write_fields(out);
    }

    fn read(data: &[u8]) -> Self {
        Self(EffectTextureSetting::read_fields(data))
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct EffectTextureSettingMask(pub EffectTextureSetting);

impl Entry for EffectTextureSettingMask {
    const SIZE: usize = EffectTextureSetting::SIZE;
    const SLOT: usize = 16;

    fn write(&self, out: &mut Patch<'_>) {
        self.0.write_fields(out);
    }

    fn read(data: &[u8]) -> Self {
        Self(EffectTextureSetting::read_fields(data))
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct EffectTextureSettingNormal(pub EffectTextureSetting);

impl Entry for EffectTextureSettingNormal {
    const SIZE: usize = EffectTextureSetting::SIZE;
    const SLOT: usize = 17;

    fn write(&self, out: &mut Patch<'_>) {
        self.0.write_fields(out);
    }

    fn read(data: &[u8]) -> Self {
        Self(EffectTextureSetting::read_fields(data))
    }
}

crate::est_entry_layout!(EffectTextureSettingColor, last: 0x4c, 4);
crate::est_entry_layout!(EffectTextureSettingMask, last: 0x4c, 4);
crate::est_entry_layout!(EffectTextureSettingNormal, last: 0x4c, 4);
