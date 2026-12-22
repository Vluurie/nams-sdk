//! `SZSA` — EffectSizeSinAnimation.

use crate::gameext::bytes::{Patch, Reader};
use crate::gameext::est::{Entry, byte_array};

/// One axis of a sin animation.
#[derive(Debug, Clone, Copy)]
pub struct SinAxis {
    pub start: f32,
    pub r_start: f32,
    pub cycle: f32,
    pub range: f32,
    pub cycle_add: f32,
    pub range_add: f32,
    pub range_mul: f32,
}

impl Default for SinAxis {
    fn default() -> Self {
        Self {
            start: 0.0,
            r_start: 0.0,
            cycle: 0.0,
            range: 0.0,
            cycle_add: 0.0,
            range_add: 0.0,
            range_mul: 1.0,
        }
    }
}

impl SinAxis {
    pub const SIZE: usize = 0x1c;

    pub(crate) fn read_at(r: &Reader<'_>, at: usize) -> Self {
        let f = |i: usize| r.f32_at(at + i * 4).unwrap_or(0.0);
        Self {
            start: f(0),
            r_start: f(1),
            cycle: f(2),
            range: f(3),
            cycle_add: f(4),
            range_add: f(5),
            range_mul: f(6),
        }
    }

    pub(crate) fn write_at(&self, out: &mut Patch<'_>, at: usize) {
        out.f32s(
            at,
            &[
                self.start,
                self.r_start,
                self.cycle,
                self.range,
                self.cycle_add,
                self.range_add,
                self.range_mul,
            ],
        );
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct EffectSizeSinAnimation {
    /// Bit 31 couples [`Self::width`] to [`Self::height`], bit 30 [`Self::height`] to
    /// [`Self::depth`], each by a quarter turn.
    pub flag: u32,
    pub width: SinAxis,
    pub height: SinAxis,
    pub depth: SinAxis,
    pub u_0x58: [u8; 8],
}

impl Entry for EffectSizeSinAnimation {
    const SIZE: usize = 0x60;
    const SLOT: usize = 4;

    fn write(&self, out: &mut Patch<'_>) {
        out.u32(0x00, self.flag);
        self.width.write_at(out, 0x04);
        self.height.write_at(out, 0x20);
        self.depth.write_at(out, 0x3c);
        out.bytes(0x58, &self.u_0x58);
    }

    fn read(data: &[u8]) -> Self {
        let r = Reader::new(data);
        Self {
            flag: r.u32_at(0x00).unwrap_or(0),
            width: SinAxis::read_at(&r, 0x04),
            height: SinAxis::read_at(&r, 0x20),
            depth: SinAxis::read_at(&r, 0x3c),
            u_0x58: byte_array(&r, 0x58),
        }
    }
}

crate::est_entry_layout!(EffectSizeSinAnimation, last: 0x58, 8);
