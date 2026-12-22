//! `PSSA` — EffectPosSinAnimation.

use crate::gameext::bytes::{Patch, Reader};
use crate::gameext::est::effect_size_sin_animation::SinAxis;
use crate::gameext::est::{Entry, byte_array};

#[derive(Debug, Clone, Copy, Default)]
pub struct EffectPosSinAnimation {
    pub flag: u32,
    pub x: SinAxis,
    pub y: SinAxis,
    pub z: SinAxis,
    pub u_0x58: [u8; 8],
}

impl Entry for EffectPosSinAnimation {
    const SIZE: usize = 0x60;
    const SLOT: usize = 5;

    fn write(&self, out: &mut Patch<'_>) {
        out.u32(0x00, self.flag);
        self.x.write_at(out, 0x04);
        self.y.write_at(out, 0x20);
        self.z.write_at(out, 0x3c);
        out.bytes(0x58, &self.u_0x58);
    }

    fn read(data: &[u8]) -> Self {
        let r = Reader::new(data);
        Self {
            flag: r.u32_at(0x00).unwrap_or(0),
            x: SinAxis::read_at(&r, 0x04),
            y: SinAxis::read_at(&r, 0x20),
            z: SinAxis::read_at(&r, 0x3c),
            u_0x58: byte_array(&r, 0x58),
        }
    }
}

crate::est_entry_layout!(EffectPosSinAnimation, last: 0x58, 8);
