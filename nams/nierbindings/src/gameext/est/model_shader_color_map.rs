//! `MJCM` — ModelShaderColorMap.
//!
//! The same layout as `TSC `.

use crate::gameext::bytes::Patch;
use crate::gameext::est::{EffectTextureSetting, Entry};

#[derive(Debug, Clone, Copy, Default)]
pub struct ModelShaderColorMap(pub EffectTextureSetting);

impl Entry for ModelShaderColorMap {
    const SIZE: usize = EffectTextureSetting::SIZE;
    const SLOT: usize = 20;

    fn write(&self, out: &mut Patch<'_>) {
        self.0.write_fields(out);
    }

    fn read(data: &[u8]) -> Self {
        Self(EffectTextureSetting::read_fields(data))
    }
}

crate::est_entry_layout!(ModelShaderColorMap, last: 0x4c, 4);
