//! Reading and writing `.est`/`.sst` effect files.
//!
//! A file is a list of records, one per emitter. Each record carries up to 27
//! typed entries, addressed by a four-character tag. The slot order is fixed
//! and every slot is written even when a record does not use it, with size 0.

pub mod builder;
pub mod effect_emitter_data;
pub mod effect_emitter_move_data;
pub mod effect_free_vec_work;
pub mod effect_free_work;
pub mod effect_move_data;
pub mod effect_particle_generation_data;
pub mod effect_pos_sin_animation;
pub mod effect_render_setting;
pub mod effect_rot_sin_animation;
pub mod effect_size_sin_animation;
pub mod effect_texture_info_data;
pub mod effect_texture_setting;
pub mod emitter_effect_free_vec_work;
pub mod emitter_effect_free_work;
pub mod emitter_sin_animation;
pub mod header;
pub mod model_shader_color_map;
pub mod model_shader_jack;
pub mod model_shader_maps;
pub mod validate;

pub use builder::{Emitter, EstBuilder};
pub use effect_emitter_data::EffectEmitterData;
pub use effect_emitter_move_data::EffectEmitterMoveData;
pub use effect_free_vec_work::EffectFreeVecWork;
pub use effect_free_work::EffectFreeWork;
pub use effect_move_data::{
    ColorAnimation, ColorAnimationKeyFrame, ColorAnimationNormal, EffectMoveData, SizeAnimation,
    SizeAnimationKeyFrame, SizeAnimationNormal,
};
pub use effect_particle_generation_data::EffectParticleGenerationData;
pub use effect_pos_sin_animation::EffectPosSinAnimation;
pub use effect_render_setting::EffectRenderSetting;
pub use effect_rot_sin_animation::EffectRotSinAnimation;
pub use effect_size_sin_animation::{EffectSizeSinAnimation, SinAxis};
pub use effect_texture_info_data::EffectTextureInfoData;
pub use effect_texture_setting::{
    EffectTextureSetting, EffectTextureSettingColor, EffectTextureSettingMask,
    EffectTextureSettingNormal, UvAnim,
};
pub use emitter_effect_free_vec_work::EmitterEffectFreeVecWork;
pub use emitter_effect_free_work::EmitterEffectFreeWork;
pub use emitter_sin_animation::{
    EmitterEffectPosSinAnimation, EmitterEffectRotSinAnimation, EmitterEffectSizeSinAnimation,
};
pub use model_shader_color_map::ModelShaderColorMap;
pub use model_shader_jack::{
    CommonKeyFrame, ModelShaderJackFresnelData, ModelShaderJackSettingData,
};
pub use model_shader_maps::{
    ModelShaderJackCubeMapData, ModelShaderJackDistortionData, ModelShaderJackVertexAnimation,
    ModelShaderMaskMap, ModelShaderNormalMap,
};

use std::collections::BTreeMap;

use crate::gameext::bytes::{Patch, Reader};

pub const MAGIC: &[u8; 4] = b"EFF\0";
pub const HEADER_SIZE: usize = 28;
pub const TYPE_HEADER_SIZE: usize = 16;

/// One slot of a record from the slot definition table: tag, byte size, and offset into the
/// fully-populated record.
#[derive(Debug, Clone, Copy)]
pub struct Slot {
    pub tag: &'static [u8; 4],
    pub size: usize,
    pub offset: usize,
    pub class_name: &'static str,
}

pub const SLOTS: [Slot; 27] = [
    Slot {
        tag: b"PART",
        size: 0x40,
        offset: 0x000,
        class_name: "EffectParticleGenerationData",
    },
    Slot {
        tag: b"MOVE",
        size: 0x180,
        offset: 0x040,
        class_name: "EffectMoveData",
    },
    Slot {
        tag: b"EMIF",
        size: 0x30,
        offset: 0x1c0,
        class_name: "EffectEmitterData",
    },
    Slot {
        tag: b"TEX ",
        size: 0xb0,
        offset: 0x1f0,
        class_name: "EffectTextureInfoData",
    },
    Slot {
        tag: b"SZSA",
        size: 0x60,
        offset: 0x2a0,
        class_name: "EffectSizeSinAnimation",
    },
    Slot {
        tag: b"PSSA",
        size: 0x60,
        offset: 0x300,
        class_name: "EffectPosSinAnimation",
    },
    Slot {
        tag: b"RTSA",
        size: 0x60,
        offset: 0x360,
        class_name: "EffectRotSinAnimation",
    },
    Slot {
        tag: b"FVWK",
        size: 0x50,
        offset: 0x3c0,
        class_name: "EffectFreeVecWork",
    },
    Slot {
        tag: b"FWK ",
        size: 0x20,
        offset: 0x410,
        class_name: "EffectFreeWork",
    },
    Slot {
        tag: b"EMMV",
        size: 0x1b0,
        offset: 0x430,
        class_name: "EffectEmitterMoveData",
    },
    Slot {
        tag: b"EMSA",
        size: 0x60,
        offset: 0x5e0,
        class_name: "Emitter_EffectSizeSinAnimation",
    },
    Slot {
        tag: b"EMPA",
        size: 0x60,
        offset: 0x640,
        class_name: "Emitter_EffectPosSinAnimation",
    },
    Slot {
        tag: b"EMRA",
        size: 0x60,
        offset: 0x6a0,
        class_name: "Emitter_EffectRotSinAnimation",
    },
    Slot {
        tag: b"EMFV",
        size: 0x50,
        offset: 0x700,
        class_name: "Emitter_EffectFreeVecWork",
    },
    Slot {
        tag: b"EMFW",
        size: 0x20,
        offset: 0x750,
        class_name: "Emitter_EffectFreeWork",
    },
    Slot {
        tag: b"TSC ",
        size: 0x50,
        offset: 0x770,
        class_name: "EffectTextureSettingColor",
    },
    Slot {
        tag: b"TSM ",
        size: 0x50,
        offset: 0x7c0,
        class_name: "EffectTextureSettingMask",
    },
    Slot {
        tag: b"TSN ",
        size: 0x50,
        offset: 0x810,
        class_name: "EffectTextureSettingNormal",
    },
    Slot {
        tag: b"REND",
        size: 0x30,
        offset: 0x860,
        class_name: "EffectRenderSetting",
    },
    Slot {
        tag: b"MJSG",
        size: 0x20,
        offset: 0x890,
        class_name: "ModelShaderJackSettingData",
    },
    Slot {
        tag: b"MJCM",
        size: 0x50,
        offset: 0x8b0,
        class_name: "ModelShaderColorMap",
    },
    Slot {
        tag: b"MJNM",
        size: 0x50,
        offset: 0x900,
        class_name: "ModelShaderNormalMap",
    },
    Slot {
        tag: b"MJMM",
        size: 0x50,
        offset: 0x950,
        class_name: "ModelShaderMaskMap",
    },
    Slot {
        tag: b"MJDT",
        size: 0x50,
        offset: 0x9a0,
        class_name: "ModelShaderJackDistortionData",
    },
    Slot {
        tag: b"MJFN",
        size: 0x40,
        offset: 0x9f0,
        class_name: "ModelShaderJackFresnelData",
    },
    Slot {
        tag: b"MJCM",
        size: 0x10,
        offset: 0xa30,
        class_name: "ModelShaderJackCubeMapData",
    },
    Slot {
        tag: b"MJVA",
        size: 0x30,
        offset: 0xa40,
        class_name: "ModelShaderJackVertexAnimation",
    },
];

/// Writes a fixed-size entry into a record.
pub trait Entry {
    /// Byte size of this entry in a record.
    const SIZE: usize;
    /// The slot this entry belongs in.
    const SLOT: usize;

    fn write(&self, out: &mut Patch<'_>);

    /// Reads the entry back. Bytes past the end of `data` read as zero.
    /// Types that have not been mapped field-by-field keep their defaults.
    fn read(_data: &[u8]) -> Self
    where
        Self: Default,
    {
        Self::default()
    }
}

#[macro_export]
macro_rules! est_entry_layout {
    ($ty:ty, last: $off:expr, $width:expr) => {
        const _: () = {
            let slot = <$ty as $crate::gameext::est::Entry>::SLOT;
            let size = <$ty as $crate::gameext::est::Entry>::SIZE;
            assert!(
                slot < $crate::gameext::est::SLOTS.len(),
                "slot out of range"
            );
            assert!(
                size == $crate::gameext::est::SLOTS[slot].size,
                "entry size does not match the game's slot table",
            );
            let end: usize = $off + $width;
            assert!(end <= size, "last field runs past the entry");
        };
    };
}

/// `N` floats from `at`; floats past the end read as zero.
pub(crate) fn f32_array<const N: usize>(r: &Reader<'_>, at: usize) -> [f32; N] {
    std::array::from_fn(|i| r.f32_at(at + i * 4).unwrap_or(0.0))
}

/// `N` raw bytes from `at`; bytes past the end read as zero.
pub(crate) fn byte_array<const N: usize>(r: &Reader<'_>, at: usize) -> [u8; N] {
    std::array::from_fn(|i| r.u8_at(at + i).unwrap_or(0))
}

fn align16(value: usize) -> usize {
    value.div_ceil(16) * 16
}

/// One emitter: the entries it fills, keyed by slot.
#[derive(Debug, Clone, Default)]
pub struct Record {
    entries: BTreeMap<usize, Vec<u8>>,
}

impl Record {
    /// A record with no entries.
    pub fn new() -> Self {
        Self::default()
    }

    /// Places `entry` in its slot, replacing whatever was there.
    pub fn set<E: Entry>(&mut self, entry: &E) -> &mut Self {
        let mut bytes = vec![0u8; E::SIZE];
        entry.write(&mut Patch::new(&mut bytes));
        self.entries.insert(E::SLOT, bytes);
        self
    }

    /// Places raw bytes in `slot`, for the entry types with no typed writer.
    pub fn set_raw(&mut self, slot: usize, bytes: Vec<u8>) -> &mut Self {
        self.entries.insert(slot, bytes);
        self
    }

    /// Every entry the record holds, as its slot (an index into [`SLOTS`]) and its bytes, lowest slot first.
    pub fn slots(&self) -> impl Iterator<Item = (usize, &[u8])> {
        self.entries.iter().map(|(k, v)| (*k, v.as_slice()))
    }

    /// True when the record holds an entry in `slot`, an index into [`SLOTS`].
    pub fn has(&self, slot: usize) -> bool {
        self.entries.contains_key(&slot)
    }

    /// The bytes of the entry in `slot`, an index into [`SLOTS`]; `None` when the record holds none there.
    pub fn raw(&self, slot: usize) -> Option<&[u8]> {
        self.entries.get(&slot).map(Vec::as_slice)
    }

    /// The bytes of the entry in `slot`, an index into [`SLOTS`], to change in place; `None` when the record holds none there.
    pub fn raw_mut(&mut self, slot: usize) -> Option<&mut [u8]> {
        self.entries.get_mut(&slot).map(Vec::as_mut_slice)
    }

    /// Takes the entry out of `slot`.
    pub fn take(&mut self, slot: usize) -> Option<Vec<u8>> {
        self.entries.remove(&slot)
    }

    /// Reads the entry in `E`'s slot, if the record carries one.
    pub fn get<E: Entry + Default>(&self) -> Option<E> {
        self.entries.get(&E::SLOT).map(|b| E::read(b))
    }

    fn size(&self) -> usize {
        self.entries.values().map(Vec::len).sum()
    }
}

/// Splits a file into its records. Returns `None` when the header is not an
/// effect file.
pub fn parse(data: &[u8]) -> Option<Vec<Record>> {
    let r = Reader::new(data);
    if r.bytes_at(0, 4)? != MAGIC {
        return None;
    }
    let count = r.u32_at(4)? as usize;
    let offsets_at = r.u32_at(8)? as usize;
    let types_at = r.u32_at(12)? as usize;
    let header_size = r.u32_at(20)? as usize;
    let slot_count = r.u32_at(24)? as usize;
    if header_size != TYPE_HEADER_SIZE || slot_count != SLOTS.len() {
        return None;
    }
    let total_types = count.checked_mul(slot_count)?;
    if !r.fits(offsets_at, count, 4) || !r.fits(types_at, total_types, TYPE_HEADER_SIZE) {
        return None;
    }

    let mut records = Vec::with_capacity(count);
    for index in 0..count {
        let base = r.u32_at(offsets_at + index * 4)? as usize;
        let mut record = Record::new();
        for slot in 0..slot_count {
            let at = types_at + (index * slot_count + slot) * TYPE_HEADER_SIZE;
            let size = r.u32_at(at + 8)? as usize;
            if size == 0 {
                continue;
            }
            let local = r.u32_at(at + 12)? as usize;
            let bytes = r.bytes_at(base.checked_add(local)?, size)?;
            record.set_raw(slot, bytes.to_vec());
        }
        records.push(record);
    }
    Some(records)
}

/// Builds the file bytes for `records`.
pub fn build(records: &[Record]) -> Vec<u8> {
    if records.is_empty() {
        return Vec::new();
    }

    let offsets_at = align16(HEADER_SIZE);
    let types_at = align16(offsets_at + 4 * records.len());
    let records_at = align16(types_at + records.len() * SLOTS.len() * TYPE_HEADER_SIZE);

    let total: usize = records_at + records.iter().map(Record::size).sum::<usize>();
    let mut out = vec![0u8; total];
    let mut p = Patch::new(&mut out);

    p.bytes(0, MAGIC)
        .u32(4, records.len() as u32)
        .u32(8, offsets_at as u32)
        .u32(12, types_at as u32)
        .u32(16, records_at as u32)
        .u32(20, TYPE_HEADER_SIZE as u32)
        .u32(24, SLOTS.len() as u32);

    let mut base = records_at;
    for (index, record) in records.iter().enumerate() {
        p.u32(offsets_at + index * 4, base as u32);

        let mut local = 0usize;
        for (slot, def) in SLOTS.iter().enumerate() {
            let at = types_at + (index * SLOTS.len() + slot) * TYPE_HEADER_SIZE;
            p.bytes(at + 4, def.tag);

            let Some(bytes) = record.entries.get(&slot) else {
                continue;
            };
            p.u32(at + 8, bytes.len() as u32)
                .u32(at + 12, local as u32)
                .bytes(base + local, bytes);
            local += bytes.len();
        }
        base += local;
    }

    out
}
