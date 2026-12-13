//! `EMFW` — Emitter_EffectFreeWork.
//!
//! [`EffectFreeWork`] applied to the emitter instead of the particles; same
//! 32-byte layout.

use crate::gameext::bytes::Patch;
use crate::gameext::est::effect_free_work::EffectFreeWork;
use crate::gameext::est::Entry;

#[derive(Debug, Clone, Copy, Default)]
pub struct EmitterEffectFreeWork(pub EffectFreeWork);

impl Entry for EmitterEffectFreeWork {
    const SIZE: usize = EffectFreeWork::SIZE;
    const SLOT: usize = 14;

    fn write(&self, out: &mut Patch<'_>) {
        self.0.write(out);
    }

    fn read(data: &[u8]) -> Self {
        Self(EffectFreeWork::read(data))
    }
}

crate::est_entry_layout!(EmitterEffectFreeWork, last: 0x1f, 1);
