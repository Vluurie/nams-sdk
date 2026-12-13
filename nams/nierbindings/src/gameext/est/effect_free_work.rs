//! `FWK ` — EffectFreeWork.
//!
//! Particle count and the shape they spread over. Three effect classes read
//! this slot differently: particle effects take `wk0`..`wk3`, model effects
//! use the bytes from `wk9` on, and spawner effects read `wk0`..`wk7` as their
//! own eight shorts.

use crate::gameext::bytes::{Patch, Reader};
use crate::gameext::est::Entry;

#[derive(Debug, Clone, Copy, Default)]
pub struct EffectFreeWork {
    /// Particle effects: the particle count, capped at 1024.
    pub wk0: i16,
    /// Particle effects: the centre distance.
    pub wk1: i16,
    /// Particle effects: the spawn radius, or the imported effect id.
    pub wk2: i16,
    /// Particle effects: the edge fade range.
    pub wk3: i16,
    pub wk4: i16,
    pub wk5: i16,
    pub wk6: i16,
    pub wk7: i16,
    pub wk8: i8,
    /// Model effects: the mesh group.
    pub wk9: i8,
    pub wk10: i8,
    pub wk11: i8,
    pub wk12: i8,
    /// Model effects: the mesh flag.
    pub wk13: i8,
    /// Model effects: the first mesh.
    pub wk14: i8,
    /// Model effects: the mesh count, stored one lower; `-2` picks a mesh at random.
    pub wk15: i8,
    pub wk16: i8,
    pub wk17: i8,
    pub wk18: i8,
    pub wk19: i8,
    pub wk20: i8,
    /// Model effects: the fade time, scaled by 0.01.
    pub wk21: i8,
    /// Model effects: the mesh maximum.
    pub wk22: i8,
    pub wk23: i8,
}

impl Entry for EffectFreeWork {
    const SIZE: usize = 0x20;
    const SLOT: usize = 8;

    fn write(&self, out: &mut Patch<'_>) {
        out.i16(0x00, self.wk0)
            .i16(0x02, self.wk1)
            .i16(0x04, self.wk2)
            .i16(0x06, self.wk3)
            .i16(0x08, self.wk4)
            .i16(0x0a, self.wk5)
            .i16(0x0c, self.wk6)
            .i16(0x0e, self.wk7)
            .i8(0x10, self.wk8)
            .i8(0x11, self.wk9)
            .i8(0x12, self.wk10)
            .i8(0x13, self.wk11)
            .i8(0x14, self.wk12)
            .i8(0x15, self.wk13)
            .i8(0x16, self.wk14)
            .i8(0x17, self.wk15)
            .i8(0x18, self.wk16)
            .i8(0x19, self.wk17)
            .i8(0x1a, self.wk18)
            .i8(0x1b, self.wk19)
            .i8(0x1c, self.wk20)
            .i8(0x1d, self.wk21)
            .i8(0x1e, self.wk22)
            .i8(0x1f, self.wk23);
    }

    fn read(data: &[u8]) -> Self {
        let r = Reader::new(data);
        let s = |at: usize| r.i16_at(at).unwrap_or(0);
        let b = |at: usize| r.i8_at(at).unwrap_or(0);
        Self {
            wk0: s(0x00),
            wk1: s(0x02),
            wk2: s(0x04),
            wk3: s(0x06),
            wk4: s(0x08),
            wk5: s(0x0a),
            wk6: s(0x0c),
            wk7: s(0x0e),
            wk8: b(0x10),
            wk9: b(0x11),
            wk10: b(0x12),
            wk11: b(0x13),
            wk12: b(0x14),
            wk13: b(0x15),
            wk14: b(0x16),
            wk15: b(0x17),
            wk16: b(0x18),
            wk17: b(0x19),
            wk18: b(0x1a),
            wk19: b(0x1b),
            wk20: b(0x1c),
            wk21: b(0x1d),
            wk22: b(0x1e),
            wk23: b(0x1f),
        }
    }
}

crate::est_entry_layout!(EffectFreeWork, last: 0x1f, 1);
