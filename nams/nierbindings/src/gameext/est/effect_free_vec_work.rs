//! `FVWK` — EffectFreeVecWork.
//!
//! Per-particle rotation and wiggle. Model effects read the same first 52
//! bytes as a [`UvAnim`](crate::gameext::est::UvAnim) instead, so the two
//! readings share one slot.

use crate::gameext::bytes::{Patch, Reader};
use crate::gameext::est::{Entry, byte_array, f32_array};

#[derive(Debug, Clone, Copy, Default)]
pub struct EffectFreeVecWork {
    pub vec0: [f32; 3],
    pub vec1: [f32; 3],
    pub vec2: [f32; 3],
    pub vec3: [f32; 3],
    pub vec4: [f32; 3],
    pub vec5: [f32; 3],
    pub u_0x48: [u8; 8],
}

impl Entry for EffectFreeVecWork {
    const SIZE: usize = 0x50;
    const SLOT: usize = 7;

    fn write(&self, out: &mut Patch<'_>) {
        out.f32s(0x00, &self.vec0)
            .f32s(0x0c, &self.vec1)
            .f32s(0x18, &self.vec2)
            .f32s(0x24, &self.vec3)
            .f32s(0x30, &self.vec4)
            .f32s(0x3c, &self.vec5)
            .bytes(0x48, &self.u_0x48);
    }

    fn read(data: &[u8]) -> Self {
        let r = Reader::new(data);
        Self {
            vec0: f32_array(&r, 0x00),
            vec1: f32_array(&r, 0x0c),
            vec2: f32_array(&r, 0x18),
            vec3: f32_array(&r, 0x24),
            vec4: f32_array(&r, 0x30),
            vec5: f32_array(&r, 0x3c),
            u_0x48: byte_array(&r, 0x48),
        }
    }
}

crate::est_entry_layout!(EffectFreeVecWork, last: 0x48, 8);
