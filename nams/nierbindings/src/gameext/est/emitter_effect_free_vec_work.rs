//! `EMFV` — Emitter_EffectFreeVecWork.
//!
//! [`EffectFreeVecWork`] applied to the emitter instead of the particles;
//! same 80-byte layout.

use crate::gameext::bytes::Patch;
use crate::gameext::est::Entry;
use crate::gameext::est::effect_free_vec_work::EffectFreeVecWork;

#[derive(Debug, Clone, Copy, Default)]
pub struct EmitterEffectFreeVecWork(pub EffectFreeVecWork);

impl Entry for EmitterEffectFreeVecWork {
    const SIZE: usize = EffectFreeVecWork::SIZE;
    const SLOT: usize = 13;

    fn write(&self, out: &mut Patch<'_>) {
        self.0.write(out);
    }

    fn read(data: &[u8]) -> Self {
        Self(EffectFreeVecWork::read(data))
    }
}

crate::est_entry_layout!(EmitterEffectFreeVecWork, last: 0x48, 8);
