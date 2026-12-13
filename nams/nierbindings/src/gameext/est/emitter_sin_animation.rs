//! `EMSA`, `EMPA`, `EMRA` — Emitter_Effect{Size,Pos,Rot}SinAnimation.
//!
//! The same layouts as `SZSA`, `PSSA` and `RTSA`, applied to the emitter.

use crate::gameext::bytes::Patch;
use crate::gameext::est::{
    EffectPosSinAnimation, EffectRotSinAnimation, EffectSizeSinAnimation, Entry,
};

#[derive(Debug, Clone, Copy, Default)]
pub struct EmitterEffectSizeSinAnimation(pub EffectSizeSinAnimation);

impl Entry for EmitterEffectSizeSinAnimation {
    const SIZE: usize = 0x60;
    const SLOT: usize = 10;

    fn write(&self, out: &mut Patch<'_>) {
        self.0.write(out);
    }

    fn read(data: &[u8]) -> Self {
        Self(EffectSizeSinAnimation::read(data))
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct EmitterEffectPosSinAnimation(pub EffectPosSinAnimation);

impl Entry for EmitterEffectPosSinAnimation {
    const SIZE: usize = 0x60;
    const SLOT: usize = 11;

    fn write(&self, out: &mut Patch<'_>) {
        self.0.write(out);
    }

    fn read(data: &[u8]) -> Self {
        Self(EffectPosSinAnimation::read(data))
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct EmitterEffectRotSinAnimation(pub EffectRotSinAnimation);

impl Entry for EmitterEffectRotSinAnimation {
    const SIZE: usize = 0x60;
    const SLOT: usize = 12;

    fn write(&self, out: &mut Patch<'_>) {
        self.0.write(out);
    }

    fn read(data: &[u8]) -> Self {
        Self(EffectRotSinAnimation::read(data))
    }
}

crate::est_entry_layout!(EmitterEffectSizeSinAnimation, last: 0x58, 8);
crate::est_entry_layout!(EmitterEffectPosSinAnimation, last: 0x58, 8);
crate::est_entry_layout!(EmitterEffectRotSinAnimation, last: 0x58, 8);
