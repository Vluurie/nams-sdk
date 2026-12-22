//! `MJNM`, `MJMM`, `MJDT`, `MJCM` (slot 25), `MJVA` — the remaining
//! ModelShader entries.

use crate::gameext::bytes::{Patch, Reader};
use crate::gameext::est::model_shader_jack::CommonKeyFrame;
use crate::gameext::est::{EffectTextureSetting, Entry, byte_array, f32_array};

/// The same layout as `TSN `.
#[derive(Debug, Clone, Copy, Default)]
pub struct ModelShaderNormalMap(pub EffectTextureSetting);

impl Entry for ModelShaderNormalMap {
    const SIZE: usize = EffectTextureSetting::SIZE;
    const SLOT: usize = 21;

    fn write(&self, out: &mut Patch<'_>) {
        self.0.write_fields(out);
    }

    fn read(data: &[u8]) -> Self {
        Self(EffectTextureSetting::read_fields(data))
    }
}

/// The same layout as `TSM `.
#[derive(Debug, Clone, Copy, Default)]
pub struct ModelShaderMaskMap(pub EffectTextureSetting);

impl Entry for ModelShaderMaskMap {
    const SIZE: usize = EffectTextureSetting::SIZE;
    const SLOT: usize = 22;

    fn write(&self, out: &mut Patch<'_>) {
        self.0.write_fields(out);
    }

    fn read(data: &[u8]) -> Self {
        Self(EffectTextureSetting::read_fields(data))
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct ModelShaderJackDistortionData {
    pub distortion_rate: f32,
    pub decay_rate: f32,
    pub refract_blend_rate: f32,
    pub decay_start_frame: i16,
    pub appearance_frame: i16,
    pub distortion_type: u8,
    pub anim_type: u8,
    pub u_0x12: [u8; 2],
    pub key_frame: CommonKeyFrame,
    pub u_0x44: [u8; 12],
}

impl Entry for ModelShaderJackDistortionData {
    const SIZE: usize = 0x50;
    const SLOT: usize = 23;

    fn write(&self, out: &mut Patch<'_>) {
        out.f32(0x00, self.distortion_rate)
            .f32(0x04, self.decay_rate)
            .f32(0x08, self.refract_blend_rate)
            .i16(0x0c, self.decay_start_frame)
            .i16(0x0e, self.appearance_frame)
            .u8(0x10, self.distortion_type)
            .u8(0x11, self.anim_type)
            .bytes(0x12, &self.u_0x12);
        self.key_frame.write_at(out, 0x14);
        out.bytes(0x44, &self.u_0x44);
    }

    fn read(data: &[u8]) -> Self {
        let r = Reader::new(data);
        Self {
            distortion_rate: r.f32_at(0x00).unwrap_or(0.0),
            decay_rate: r.f32_at(0x04).unwrap_or(0.0),
            refract_blend_rate: r.f32_at(0x08).unwrap_or(0.0),
            decay_start_frame: r.i16_at(0x0c).unwrap_or(0),
            appearance_frame: r.i16_at(0x0e).unwrap_or(0),
            distortion_type: r.u8_at(0x10).unwrap_or(0),
            anim_type: r.u8_at(0x11).unwrap_or(0),
            u_0x12: byte_array(&r, 0x12),
            key_frame: CommonKeyFrame::read_at(&r, 0x14),
            u_0x44: byte_array(&r, 0x44),
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct ModelShaderJackCubeMapData {
    pub cube_rate: f32,
    pub cube_blend: f32,
    pub type_: u8,
    pub u_0x09: [u8; 7],
}

impl Entry for ModelShaderJackCubeMapData {
    const SIZE: usize = 0x10;
    const SLOT: usize = 25;

    fn write(&self, out: &mut Patch<'_>) {
        out.f32(0x00, self.cube_rate)
            .f32(0x04, self.cube_blend)
            .u8(0x08, self.type_)
            .bytes(0x09, &self.u_0x09);
    }

    fn read(data: &[u8]) -> Self {
        let r = Reader::new(data);
        Self {
            cube_rate: r.f32_at(0x00).unwrap_or(0.0),
            cube_blend: r.f32_at(0x04).unwrap_or(0.0),
            type_: r.u8_at(0x08).unwrap_or(0),
            u_0x09: byte_array(&r, 0x09),
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct ModelShaderJackVertexAnimation {
    pub wave_gen_pos: [f32; 4],
    pub wave_gen_cycle: f32,
    pub wave_height: f32,
    pub wave_height_cycle: f32,
    pub wave_height_rand: f32,
    pub wave_gen_cycle_rand: f32,
    pub u_0x24: [u8; 12],
}

impl Entry for ModelShaderJackVertexAnimation {
    const SIZE: usize = 0x30;
    const SLOT: usize = 26;

    fn write(&self, out: &mut Patch<'_>) {
        out.f32s(0x00, &self.wave_gen_pos)
            .f32(0x10, self.wave_gen_cycle)
            .f32(0x14, self.wave_height)
            .f32(0x18, self.wave_height_cycle)
            .f32(0x1c, self.wave_height_rand)
            .f32(0x20, self.wave_gen_cycle_rand)
            .bytes(0x24, &self.u_0x24);
    }

    fn read(data: &[u8]) -> Self {
        let r = Reader::new(data);
        let f = |at: usize| r.f32_at(at).unwrap_or(0.0);
        Self {
            wave_gen_pos: f32_array(&r, 0x00),
            wave_gen_cycle: f(0x10),
            wave_height: f(0x14),
            wave_height_cycle: f(0x18),
            wave_height_rand: f(0x1c),
            wave_gen_cycle_rand: f(0x20),
            u_0x24: byte_array(&r, 0x24),
        }
    }
}

crate::est_entry_layout!(ModelShaderNormalMap, last: 0x4c, 4);
crate::est_entry_layout!(ModelShaderMaskMap, last: 0x4c, 4);
crate::est_entry_layout!(ModelShaderJackDistortionData, last: 0x44, 12);
crate::est_entry_layout!(ModelShaderJackCubeMapData, last: 0x09, 7);
crate::est_entry_layout!(ModelShaderJackVertexAnimation, last: 0x24, 12);
