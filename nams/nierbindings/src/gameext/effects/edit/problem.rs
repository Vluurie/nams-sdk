use crate::gameext::est::{
    ColorAnimation, EffectEmitterData, EffectMoveData, EffectParticleGenerationData,
    EffectTextureInfoData, Record, SizeAnimation,
};

use super::classes::esp_class;
use super::slots::REQUIRED;

/// The highest emitter type with an emitter class.
const LAST_EMITTER_TYPE: u16 = 3;

/// Why a record of a file never starts, or never does what one of its parts says, found
/// without playing it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Problem {
    /// The record lacks one of the [`REQUIRED`] slots.
    MissingSlot { record: usize, slot: usize },
    /// No class has this id.
    UnknownClass { record: usize, esp_id: u16 },
    /// The class cannot start.
    DeadClass { record: usize, esp_id: u16 },
    /// Only the emitter types 0 to 3 have an emitter class.
    NoEmitterClass { record: usize, emt_id: u16 },
    /// The vanish angle is above the attenuation angle.
    VanishAboveAttenuation { record: usize },
    /// A division count and a division distance are both set.
    DivisionTwice { record: usize },
    /// Colour or size keys with no pass length and no life: the keys never run.
    KeysWithoutLength { record: usize },
    /// More than one pattern with an animation speed of 0: the patterns never advance.
    PatternsWithoutSpeed { record: usize },
    /// Only one of the near and far fade distances is set.
    FadeHalfSet { record: usize },
}

/// Adds the problems of the record at `index` to `out`.
pub(super) fn check(index: usize, record: &Record, out: &mut Vec<Problem>) {
    for slot in REQUIRED {
        if !record.has(slot) {
            out.push(Problem::MissingSlot {
                record: index,
                slot,
            });
        }
    }
    if let Some(part) = record.get::<EffectParticleGenerationData>() {
        let esp_id = part.esp_id;
        match esp_class(esp_id) {
            None => out.push(Problem::UnknownClass {
                record: index,
                esp_id,
            }),
            Some(class) if !class.live => out.push(Problem::DeadClass {
                record: index,
                esp_id,
            }),
            Some(_) => {}
        }
        if part.vanish_alpha_angle > part.attenuation_alpha_angle {
            out.push(Problem::VanishAboveAttenuation { record: index });
        }
    }
    if let Some(emitter) = record.get::<EffectEmitterData>() {
        if emitter.emt_id > LAST_EMITTER_TYPE {
            out.push(Problem::NoEmitterClass {
                record: index,
                emt_id: emitter.emt_id,
            });
        }
        if emitter.div_num != 0 && emitter.div_dist >= f32::EPSILON {
            out.push(Problem::DivisionTwice { record: index });
        }
    }
    let life = record
        .get::<EffectParticleGenerationData>()
        .map_or(0, |part| part.life);
    if let Some(move_data) = record.get::<EffectMoveData>() {
        let color_keys_still = matches!(
            &move_data.col_anm,
            ColorAnimation::KeyFrame(keys) if keys.max_frame == 0
        );
        let size_keys_still = matches!(
            &move_data.size_anm,
            SizeAnimation::KeyFrame(keys) if keys.max_frame == 0
        );
        if life == 0 && (color_keys_still || size_keys_still) {
            out.push(Problem::KeysWithoutLength { record: index });
        }
    }
    if let Some(texture) = record.get::<EffectTextureInfoData>() {
        if texture.anm_end > 1 && texture.anm_spd == 0 {
            out.push(Problem::PatternsWithoutSpeed { record: index });
        }
        if (texture.alpha_near != 0.0) != (texture.alpha_far != 0.0) {
            out.push(Problem::FadeHalfSet { record: index });
        }
    }
}
