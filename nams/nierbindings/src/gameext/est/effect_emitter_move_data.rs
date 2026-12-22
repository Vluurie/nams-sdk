//! `EMMV` — EffectEmitterMoveData.
//!
//! Where the emitter itself sits and drifts, as opposed to the particles it
//! spawns. The leading 384 bytes carry the same fields as
//! [`EffectMoveData`](crate::gameext::est::EffectMoveData); the 48 bytes after
//! them are zero in every vanilla record.

use crate::gameext::bytes::{Patch, Reader};
use crate::gameext::est::effect_move_data::EffectMoveData;
use crate::gameext::est::{Entry, byte_array};

#[derive(Debug, Clone, Copy)]
pub struct EffectEmitterMoveData {
    pub move_data: EffectMoveData,
    pub u_0x180: [u8; 0x30],
}

impl Default for EffectEmitterMoveData {
    fn default() -> Self {
        Self {
            move_data: EffectMoveData::default(),
            u_0x180: [0; 0x30],
        }
    }
}

impl Entry for EffectEmitterMoveData {
    const SIZE: usize = 0x1b0;
    const SLOT: usize = 9;

    fn write(&self, out: &mut Patch<'_>) {
        self.move_data.write(out);
        out.bytes(0x180, &self.u_0x180);
    }

    fn read(data: &[u8]) -> Self {
        Self {
            move_data: EffectMoveData::read(data),
            u_0x180: byte_array(&Reader::new(data), 0x180),
        }
    }
}

crate::est_entry_layout!(EffectEmitterMoveData, last: 0x180, 0x30);
