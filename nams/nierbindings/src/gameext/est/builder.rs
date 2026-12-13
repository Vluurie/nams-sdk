//! Assembling `.est`/`.sst` files.

use crate::gameext::est::effect_move_data::flags;
use crate::gameext::est::{
    build, parse, EffectEmitterData, EffectEmitterMoveData, EffectFreeVecWork, EffectFreeWork,
    EffectMoveData, EffectParticleGenerationData, EffectPosSinAnimation, EffectRotSinAnimation,
    EffectSizeSinAnimation, EffectTextureInfoData, EffectTextureSettingColor,
    EffectTextureSettingMask, EffectTextureSettingNormal, EmitterEffectFreeVecWork,
    EmitterEffectFreeWork, Entry, Record,
};

/// One emitter of an effect. `PART`, `MOVE`, `EMIF` and `TEX ` are always
/// written; the rest only when set.
#[derive(Debug, Clone, Default)]
pub struct Emitter {
    pub part: EffectParticleGenerationData,
    pub move_data: EffectMoveData,
    pub emitter: EffectEmitterData,
    pub texture: EffectTextureInfoData,
    pub size_anim: Option<EffectSizeSinAnimation>,
    pub pos_anim: Option<EffectPosSinAnimation>,
    pub rot_anim: Option<EffectRotSinAnimation>,
    pub free_vec: Option<EffectFreeVecWork>,
    pub free: Option<EffectFreeWork>,
    pub emitter_move: Option<EffectEmitterMoveData>,
    pub emitter_free_vec: Option<EmitterEffectFreeVecWork>,
    pub emitter_free: Option<EmitterEffectFreeWork>,
    pub texture_color: Option<EffectTextureSettingColor>,
    pub texture_mask: Option<EffectTextureSettingMask>,
    pub texture_normal: Option<EffectTextureSettingNormal>,
}

impl Emitter {
    /// An emitter with `PART`, `MOVE`, `EMIF` and `TEX ` at their defaults and no optional entry.
    pub fn new() -> Self {
        Self::default()
    }

    /// The emitter a record describes: `PART`, `MOVE`, `EMIF` and `TEX ` at their defaults when the record lacks them, each optional entry set only when the record holds it; the record's emitter sin animation, `REND` and model shader entries are dropped.
    pub fn from_record(r: &Record) -> Self {
        Self {
            part: r.get().unwrap_or_default(),
            move_data: r.get().unwrap_or_default(),
            emitter: r.get().unwrap_or_default(),
            texture: r.get().unwrap_or_default(),
            size_anim: r.get(),
            pos_anim: r.get(),
            rot_anim: r.get(),
            free_vec: r.get(),
            free: r.get(),
            emitter_move: r.get(),
            emitter_free_vec: r.get(),
            emitter_free: r.get(),
            texture_color: r.get(),
            texture_mask: r.get(),
            texture_normal: r.get(),
        }
    }

    /// Serializes into a [`Record`], announcing the optional sin-animation
    /// slots in `MOVE`'s flag so the game reads them.
    pub fn to_record(&self) -> Record {
        let mut move_data = self.move_data;
        move_data.flag &= !(flags::HAS_SZSA | flags::HAS_PSSA | flags::HAS_RTSA);
        if self.size_anim.is_some() {
            move_data.flag |= flags::HAS_SZSA;
        }
        if self.pos_anim.is_some() {
            move_data.flag |= flags::HAS_PSSA;
        }
        if self.rot_anim.is_some() {
            move_data.flag |= flags::HAS_RTSA;
        }

        let mut part = self.part;
        part.chunk_flag = u16::from(self.texture_color.is_some())
            | (u16::from(self.texture_mask.is_some()) << 1)
            | (u16::from(self.texture_normal.is_some()) << 2);

        let mut r = Record::new();
        r.set(&part)
            .set(&move_data)
            .set(&self.emitter)
            .set(&self.texture);

        set_opt(&mut r, self.size_anim.as_ref());
        set_opt(&mut r, self.pos_anim.as_ref());
        set_opt(&mut r, self.rot_anim.as_ref());
        set_opt(&mut r, self.free_vec.as_ref());
        set_opt(&mut r, self.free.as_ref());
        set_opt(&mut r, self.emitter_move.as_ref());
        set_opt(&mut r, self.emitter_free_vec.as_ref());
        set_opt(&mut r, self.emitter_free.as_ref());
        set_opt(&mut r, self.texture_color.as_ref());
        set_opt(&mut r, self.texture_mask.as_ref());
        set_opt(&mut r, self.texture_normal.as_ref());
        r
    }
}

fn set_opt<E: Entry>(record: &mut Record, entry: Option<&E>) {
    if let Some(e) = entry {
        record.set(e);
    }
}

#[derive(Debug, Clone, Default)]
pub struct EstBuilder {
    emitters: Vec<Emitter>,
}

impl EstBuilder {
    /// A builder with no emitters.
    pub fn new() -> Self {
        Self::default()
    }

    /// Loads every emitter of an existing file.
    pub fn from_bytes(data: &[u8]) -> Option<Self> {
        Some(Self {
            emitters: parse(data)?.iter().map(Emitter::from_record).collect(),
        })
    }

    /// The emitters, in the order they are written.
    pub fn emitters(&self) -> &[Emitter] {
        &self.emitters
    }

    /// Adds `emitter` after the others and returns its index.
    pub fn add(&mut self, emitter: Emitter) -> usize {
        self.emitters.push(emitter);
        self.emitters.len() - 1
    }

    /// Emitter drawing `tex_id` for `life` frames.
    pub fn add_billboard(&mut self, tex_id: u16, life: u16) -> usize {
        let mut e = Emitter::new();
        e.part.life = life;
        e.texture.tex_id = tex_id;
        self.add(e)
    }

    /// Emitter `index`, to change in place; `None` past the last one.
    pub fn get_mut(&mut self, index: usize) -> Option<&mut Emitter> {
        self.emitters.get_mut(index)
    }

    /// The number of emitters.
    pub fn len(&self) -> usize {
        self.emitters.len()
    }

    /// True when the builder holds no emitter.
    pub fn is_empty(&self) -> bool {
        self.emitters.is_empty()
    }

    /// The effect file of every emitter in order, each written as [`Emitter::to_record`] does; no emitter gives an empty file without even a header.
    pub fn build(&self) -> Vec<u8> {
        let records: Vec<Record> = self.emitters.iter().map(Emitter::to_record).collect();
        build(&records)
    }
}
