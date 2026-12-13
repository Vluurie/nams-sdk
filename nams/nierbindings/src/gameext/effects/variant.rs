use std::num::NonZeroU16;

use crate::gameext::est::validate::validate_est;
use crate::gameext::est::{
    self, EffectFreeWork, EffectMoveData, EffectParticleGenerationData, Record,
};

use super::{EffectError, EffectName, ModEffectHandle, Readable};

/// The layer a call from code starts. The records on other layers start when a record of the
/// same file plays it again on their layer.
pub const OUTER_LAYER: u8 = EffectParticleGenerationData::OUTER_LAYER;

/// The nested-effect spawner: in category 0 it plays its own file again on layer `wk2`, or a
/// layer up to `wk5` above it.
const ESP_SPAWNER: u16 = 0x1;
/// The model effect: with `wk11` set and category `wk1` 0 it plays its own file again on layer
/// `wk12` when it appears.
const ESP_MODEL: u16 = 0x2;

/// What a record follows, read from its bone number.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Anchor {
    /// The entity the effect plays on; the record needs an entity to start.
    Entity,
    /// One of the entity's bones, counted from 0.
    Bone(u16),
    /// World space, -2 or -3; the only records that start without an entity.
    World(i16),
    /// A capture record, -4 to -8.
    Capture(i16),
    /// Any other value.
    Other(i16),
}

impl Anchor {
    /// The anchor a record's bone number stands for.
    pub fn of(parts_no: i16) -> Self {
        match parts_no {
            -1 => Self::Entity,
            bone @ 0.. => Self::Bone(bone.unsigned_abs()),
            -3..=-2 => Self::World(parts_no),
            -8..=-4 => Self::Capture(parts_no),
            _ => Self::Other(parts_no),
        }
    }

    /// Whether the record follows the entity or one of its bones.
    pub fn follows_entity(self) -> bool {
        matches!(self, Self::Entity | Self::Bone(_))
    }
}

/// A changed copy of an effect file.
///
/// The records of a file form layers: a call starts the records on [`OUTER_LAYER`], and some of
/// those play the file again on another layer, whose records then follow them. Choosing, moving
/// and shifting work on the outer records, and the records they start come along. A record left
/// in whose starter is gone stays in the file and, as in the engine, starts only when something
/// still plays its layer. Indices always count the records of the file as it was read.
///
/// # Example
///
/// The glow ball of core effect 226 moved onto bone 12:
/// ```ignore
/// let glow = Variant::of(&GlobalBank::Core.effect(0xe2))?.attached().on_bone(12)?.build()?;
/// ```
#[must_use = "a variant changes nothing until it is built"]
#[derive(Debug, Clone)]
pub struct Variant {
    records: Vec<Record>,
    /// Which records were left out, by their index in the file.
    left_out: Vec<bool>,
}

impl Variant {
    /// The records of the effect file `source` gives.
    pub fn of(source: &(impl Readable + ?Sized)) -> Result<Self, EffectError> {
        let bytes = source.read()?;
        validate_est(&bytes).map_err(|reason| EffectError::InvalidEst { reason })?;
        let records = est::parse(&bytes).ok_or(EffectError::NotAnEst)?;
        let left_out = vec![false; records.len()];
        Ok(Self { records, left_out })
    }

    /// How many records the file has.
    pub fn len(&self) -> usize {
        self.records.len()
    }

    /// Whether the file has no records.
    pub fn is_empty(&self) -> bool {
        self.records.is_empty()
    }

    /// What record `index` follows.
    pub fn anchor(&self, index: usize) -> Option<Anchor> {
        part(self.records.get(index)?).map(|part| Anchor::of(part.parts_no))
    }

    /// The layer record `index` is on.
    pub fn layer(&self, index: usize) -> Option<u8> {
        part(self.records.get(index)?).map(|part| part.call_id)
    }

    /// The layers record `index` starts by playing the file again. Known for the nested-effect
    /// spawner and the model effect; other effect classes that call layers give none here.
    pub fn starts(&self, index: usize) -> Option<Vec<u8>> {
        self.records.get(index).map(starts)
    }

    /// Leaves out the records at `indices`.
    pub fn without(mut self, indices: &[usize]) -> Result<Self, EffectError> {
        for &index in indices {
            *self
                .left_out
                .get_mut(index)
                .ok_or(EffectError::RecordOutOfRange { index })? = true;
        }
        Ok(self)
    }

    /// Keeps only the outer records that follow the entity or a bone.
    pub fn attached(self) -> Self {
        self.keep_outer(Anchor::follows_entity)
    }

    /// Keeps only the outer records in world space, the ones that start without an entity.
    pub fn world(self) -> Self {
        self.keep_outer(|anchor| matches!(anchor, Anchor::World(_)))
    }

    /// Moves every outer record that follows the entity or a bone onto `bone`. The records they
    /// start stay on the entity: those follow their starter, and with a bone of their own they
    /// never start.
    pub fn on_bone(self, bone: u16) -> Result<Self, EffectError> {
        let parts_no = i16::try_from(bone).map_err(|_| EffectError::BoneOutOfRange { bone })?;
        Ok(self.rebind(parts_no))
    }

    /// Moves every outer record that follows a bone onto the entity itself.
    pub fn on_entity(self) -> Self {
        self.rebind(-1)
    }

    /// Moves every outer record that follows the entity or a bone into world space, so the file
    /// starts without an entity.
    pub fn in_world(self) -> Self {
        self.rebind(-2)
    }

    /// Moves every outer record by `by` metres in the space it follows; the records they start
    /// move with them.
    pub fn shifted(mut self, by: [f32; 3]) -> Self {
        for record in &mut self.records {
            if !is_outer(record) {
                continue;
            }
            if let Some(mut movement) = record.get::<EffectMoveData>() {
                for (pos, shift) in movement.pos.iter_mut().zip(by) {
                    *pos += shift;
                }
                record.set(&movement);
            }
        }
        self
    }

    /// Lets every record emit for `frames` at most, also the ones that would emit forever.
    pub fn stopping_after(mut self, frames: NonZeroU16) -> Self {
        let frames = frames.get();
        for record in &mut self.records {
            if let Some(mut part) = part(record)
                && (part.life == 0 || part.life > frames)
            {
                part.life = frames;
                record.set(&part);
            }
        }
        self
    }

    /// The bytes of the changed file.
    pub fn build(&self) -> Result<Vec<u8>, EffectError> {
        let records: Vec<Record> = self
            .records
            .iter()
            .zip(&self.left_out)
            .filter(|(_, left_out)| !**left_out)
            .map(|(record, _)| record.clone())
            .collect();
        if records.is_empty() {
            return Err(EffectError::NoRecordsLeft);
        }
        Ok(est::build(&records))
    }

    /// Builds the changed file and puts it into the editor bank under `name` at the next safe
    /// point.
    pub fn provide(&self, name: &EffectName) -> Result<ModEffectHandle, EffectError> {
        Ok(name.provide(self.build()?))
    }

    fn keep_outer(mut self, keep: impl Fn(Anchor) -> bool) -> Self {
        for (record, left_out) in self.records.iter().zip(&mut self.left_out) {
            if let Some(part) = part(record)
                && part.call_id == OUTER_LAYER
                && !keep(Anchor::of(part.parts_no))
            {
                *left_out = true;
            }
        }
        self
    }

    fn rebind(mut self, parts_no: i16) -> Self {
        for record in &mut self.records {
            if let Some(mut part) = part(record)
                && part.call_id == OUTER_LAYER
                && Anchor::of(part.parts_no).follows_entity()
            {
                part.parts_no = parts_no;
                record.set(&part);
            }
        }
        self
    }
}

fn part(record: &Record) -> Option<EffectParticleGenerationData> {
    record.get::<EffectParticleGenerationData>()
}

fn is_outer(record: &Record) -> bool {
    part(record).is_some_and(|part| part.call_id == OUTER_LAYER)
}

/// The layers `record` starts by playing its own file again, for the effect classes where that is
/// known. A record never starts its own layer: the engine refuses that start.
fn starts(record: &Record) -> Vec<u8> {
    let (Some(part), Some(work)) = (part(record), record.get::<EffectFreeWork>()) else {
        return Vec::new();
    };
    let layers: Vec<u8> = match part.esp_id {
        ESP_SPAWNER if work.wk0 == 0 => {
            let first = i32::from(work.wk2);
            let last = first.saturating_add(i32::from(work.wk5.max(0)));
            (first.max(0)..=last.min(i32::from(u8::MAX)))
                .filter_map(|layer| u8::try_from(layer).ok())
                .collect()
        }
        ESP_MODEL if work.wk11 != 0 && work.wk1 == 0 => {
            u8::try_from(work.wk12).into_iter().collect()
        }
        _ => Vec::new(),
    };
    layers
        .into_iter()
        .filter(|&layer| layer != part.call_id)
        .collect()
}
