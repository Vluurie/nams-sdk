//! `MJSG` — ModelShaderJackSettingData, `MJFN` — ModelShaderJackFresnelData.

use crate::gameext::bytes::{Patch, Reader};
use crate::gameext::est::{Entry, byte_array, f32_array};

/// A five-key curve, shared by `MJFN` and `MJDT`.
#[derive(Debug, Clone, Copy, Default)]
pub struct CommonKeyFrame {
    pub key_frame: [f32; 5],
    pub key_frame_value: [f32; 5],
    pub max_frame: u16,
    pub rand_frame: u16,
    pub flag: u32,
}

impl CommonKeyFrame {
    pub const SIZE: usize = 0x30;

    pub(crate) fn read_at(r: &Reader<'_>, at: usize) -> Self {
        Self {
            key_frame: f32_array(r, at),
            key_frame_value: f32_array(r, at + 0x14),
            max_frame: r.u16_at(at + 0x28).unwrap_or(0),
            rand_frame: r.u16_at(at + 0x2a).unwrap_or(0),
            flag: r.u32_at(at + 0x2c).unwrap_or(0),
        }
    }

    pub(crate) fn write_at(&self, out: &mut Patch<'_>, at: usize) {
        out.f32s(at, &self.key_frame)
            .f32s(at + 0x14, &self.key_frame_value)
            .u16(at + 0x28, self.max_frame)
            .u16(at + 0x2a, self.rand_frame)
            .u32(at + 0x2c, self.flag);
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct ModelShaderJackSettingData {
    pub flag: u32,
    pub center_x: f32,
    pub center_y: f32,
    pub center_z: f32,
    pub soft_edge_value: f32,
    pub model_no: u16,
    pub blend_type: u8,
    pub u_0x17: [u8; 9],
}

impl Entry for ModelShaderJackSettingData {
    const SIZE: usize = 0x20;
    const SLOT: usize = 19;

    fn write(&self, out: &mut Patch<'_>) {
        out.u32(0x00, self.flag)
            .f32(0x04, self.center_x)
            .f32(0x08, self.center_y)
            .f32(0x0c, self.center_z)
            .f32(0x10, self.soft_edge_value)
            .u16(0x14, self.model_no)
            .u8(0x16, self.blend_type)
            .bytes(0x17, &self.u_0x17);
    }

    fn read(data: &[u8]) -> Self {
        let r = Reader::new(data);
        let f = |at: usize| r.f32_at(at).unwrap_or(0.0);
        Self {
            flag: r.u32_at(0x00).unwrap_or(0),
            center_x: f(0x04),
            center_y: f(0x08),
            center_z: f(0x0c),
            soft_edge_value: f(0x10),
            model_no: r.u16_at(0x14).unwrap_or(0),
            blend_type: r.u8_at(0x16).unwrap_or(0),
            u_0x17: byte_array(&r, 0x17),
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct ModelShaderJackFresnelData {
    pub value: f32,
    pub decay_rate: f32,
    pub decay_start_frame: i16,
    pub appearance_frame: i16,
    pub anim_type: u8,
    pub u_0x0d: [u8; 3],
    pub key_frame: CommonKeyFrame,
}

impl Entry for ModelShaderJackFresnelData {
    const SIZE: usize = 0x40;
    const SLOT: usize = 24;

    fn write(&self, out: &mut Patch<'_>) {
        out.f32(0x00, self.value)
            .f32(0x04, self.decay_rate)
            .i16(0x08, self.decay_start_frame)
            .i16(0x0a, self.appearance_frame)
            .u8(0x0c, self.anim_type)
            .bytes(0x0d, &self.u_0x0d);
        self.key_frame.write_at(out, 0x10);
    }

    fn read(data: &[u8]) -> Self {
        let r = Reader::new(data);
        Self {
            value: r.f32_at(0x00).unwrap_or(0.0),
            decay_rate: r.f32_at(0x04).unwrap_or(0.0),
            decay_start_frame: r.i16_at(0x08).unwrap_or(0),
            appearance_frame: r.i16_at(0x0a).unwrap_or(0),
            anim_type: r.u8_at(0x0c).unwrap_or(0),
            u_0x0d: byte_array(&r, 0x0d),
            key_frame: CommonKeyFrame::read_at(&r, 0x10),
        }
    }
}

crate::est_entry_layout!(ModelShaderJackSettingData, last: 0x17, 9);
crate::est_entry_layout!(ModelShaderJackFresnelData, last: 0x3c, 4);
