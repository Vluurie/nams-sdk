//! `REND` — EffectRenderSetting.

use crate::gameext::bytes::{Patch, Reader};
use crate::gameext::est::{Entry, byte_array};

#[derive(Debug, Clone, Copy, Default)]
pub struct EffectRenderSetting {
    pub primitive_type: u16,
    pub blend_type: u8,
    pub u_0x03: u8,
    pub center_x: f32,
    pub center_y: f32,
    pub center_z: f32,
    pub alpha_near: f32,
    pub alpha_far: f32,
    pub alpha_near_lod: f32,
    pub alpha_far_lod: f32,
    pub u_0x20: [u8; 16],
}

impl Entry for EffectRenderSetting {
    const SIZE: usize = 0x30;
    const SLOT: usize = 18;

    fn write(&self, out: &mut Patch<'_>) {
        out.u16(0x00, self.primitive_type)
            .u8(0x02, self.blend_type)
            .u8(0x03, self.u_0x03)
            .f32(0x04, self.center_x)
            .f32(0x08, self.center_y)
            .f32(0x0c, self.center_z)
            .f32(0x10, self.alpha_near)
            .f32(0x14, self.alpha_far)
            .f32(0x18, self.alpha_near_lod)
            .f32(0x1c, self.alpha_far_lod)
            .bytes(0x20, &self.u_0x20);
    }

    fn read(data: &[u8]) -> Self {
        let r = Reader::new(data);
        let f = |at: usize| r.f32_at(at).unwrap_or(0.0);
        Self {
            primitive_type: r.u16_at(0x00).unwrap_or(0),
            blend_type: r.u8_at(0x02).unwrap_or(0),
            u_0x03: r.u8_at(0x03).unwrap_or(0),
            center_x: f(0x04),
            center_y: f(0x08),
            center_z: f(0x0c),
            alpha_near: f(0x10),
            alpha_far: f(0x14),
            alpha_near_lod: f(0x18),
            alpha_far_lod: f(0x1c),
            u_0x20: byte_array(&r, 0x20),
        }
    }
}

crate::est_entry_layout!(EffectRenderSetting, last: 0x20, 16);
