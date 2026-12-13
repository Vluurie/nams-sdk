use crate::gameext::est::{
    EffectEmitterMoveData, EffectMoveData, EffectParticleGenerationData, Record,
};

use super::super::EffectError;
use super::blank::BlankSlot;
use super::field::{Field, FieldKind, Fields, Value};
use super::slots::{ANNOUNCED, EMMV_FLAG, MOVE, MOVE_FLAG, PART, SZSA};

const PART_FLAG: Field = Field::new(PART, 0x04, FieldKind::U32);
/// Two bytes of MOVE that are cleared while the record has no size sine animation.
const MOVE_0X7A: Field = Field::new(MOVE, 0x7a, FieldKind::U16);

/// `PART.flag[0]`: set on every record of a saved file.
const SWITCHED_ON: u32 = 0x8000_0000;
/// `PART.flag[0]`: the texture and primitive setup is skipped.
const SKIPS_TEXTURE_SETUP: u32 = 0x1;
/// `PART.flag[0]`: the colour texture setup is skipped.
const SKIPS_COLOR_TEXTURE: u32 = 0x20_0000;

/// The classes whose records carry [`SKIPS_TEXTURE_SETUP`].
const SKIP_TEXTURE_SETUP_CLASSES: [u16; 15] = [
    2, 11, 12, 15, 16, 23, 32, 37, 38, 47, 60, 107, 108, 140, 161,
];
/// The classes whose records carry [`SKIPS_COLOR_TEXTURE`].
const SKIP_COLOR_TEXTURE_CLASSES: [u16; 25] = [
    2, 11, 12, 15, 16, 18, 20, 23, 25, 26, 32, 37, 38, 47, 51, 52, 60, 104, 105, 108, 114, 140,
    150, 160, 161,
];

/// MOVE flag bits set on every record.
const ALWAYS: u32 = 0x4400_0000;
/// MOVE flag: speed, acceleration, gravity or wind move the particles.
const MOVES: u32 = 0x2000_0000;
/// MOVE flag: a rotation speed turns the particles.
const SPINS: u32 = 0x1000_0000;
/// MOVE flag: the size animation is of type 0 or 1.
const SIMPLE_SIZE_ANIMATION: u32 = 0x0800_0000;
/// MOVE flag: wind pushes the particles.
const WIND: u32 = 0x0008_0000;
/// MOVE flag: gravity pulls the particles.
const FALLS: u32 = 0x0004_0000;
/// MOVE flag: the particles keep a minimum speed.
const MIN_SPEED: u32 = 0x0000_4000;

/// `flag` with `bit` set or cleared.
fn with(flag: u32, bit: u32, on: bool) -> u32 {
    if on { flag | bit } else { flag & !bit }
}

fn zero(values: &[f32]) -> bool {
    values.iter().all(|value| *value == 0.0)
}

/// The MOVE flag the values of `movement` call for.
fn derived_flag(movement: &EffectMoveData) -> u32 {
    let pushed = !(zero(&movement.spd)
        && zero(&movement.random_spd)
        && movement.decrease_spd == 1.0
        && zero(&movement.acceleration));
    let falls = !zero(&movement.gravity);
    let spins = !(zero(&movement.rot_spd)
        && zero(&movement.random_rot_spd)
        && movement.rot_decrease_spd == 1.0);
    let windy = !(movement.wind_pow == 0.0 && movement.wind_type == 0);
    let mut flag = movement.flag | ALWAYS;
    flag = with(flag, MOVES, pushed || falls);
    flag = with(flag, FALLS, falls);
    flag = with(flag, SPINS, spins);
    flag = if windy {
        flag | MOVES | WIND
    } else {
        flag & !WIND
    };
    flag = with(
        flag,
        SIMPLE_SIZE_ANIMATION,
        movement.size_anm.anm_type() as u8 <= 1,
    );
    with(flag, MIN_SPEED, movement.min_spd != 0.0)
}

/// Turning a record into the form a file is saved and played in.
pub trait Finalize {
    /// Switches the record on, sets the flags its class and values call for, and drops the sine
    /// animations still at their start values.
    fn finalize(&mut self) -> Result<(), EffectError>;
}

impl Finalize for Record {
    fn finalize(&mut self) -> Result<(), EffectError> {
        if let Some(movement) = self.get::<EffectMoveData>() {
            self.set_field(MOVE_FLAG, Value::Int(derived_flag(&movement).into()))?;
        }
        if let Some(emitter) = self.get::<EffectEmitterMoveData>() {
            self.set_field(
                EMMV_FLAG,
                Value::Int(derived_flag(&emitter.move_data).into()),
            )?;
        }
        if let Some(part) = self.get::<EffectParticleGenerationData>() {
            let class = part.esp_id;
            self.set_bits(PART_FLAG, SWITCHED_ON, true)?;
            self.set_bits(
                PART_FLAG,
                SKIPS_TEXTURE_SETUP,
                SKIP_TEXTURE_SETUP_CLASSES.contains(&class),
            )?;
            self.set_bits(
                PART_FLAG,
                SKIPS_COLOR_TEXTURE,
                SKIP_COLOR_TEXTURE_CLASSES.contains(&class),
            )?;
        }
        for announced in ANNOUNCED
            .iter()
            .filter(|announced| announced.flag == MOVE_FLAG || announced.flag == EMMV_FLAG)
        {
            let at_start = self
                .raw(announced.slot)
                .is_some_and(|bytes| Some(bytes) == Record::blank_slot(announced.slot).as_deref());
            if at_start {
                self.take(announced.slot);
            }
            let present = self.has(announced.slot);
            if self.has(announced.flag.slot) {
                self.set_bits(announced.flag, announced.bit, present)?;
            }
        }
        if !self.has(SZSA) && self.has(MOVE) {
            self.set_field(MOVE_0X7A, Value::Int(0))?;
        }
        Ok(())
    }
}
