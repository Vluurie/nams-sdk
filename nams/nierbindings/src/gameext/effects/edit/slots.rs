use crate::gameext::est::effect_move_data::flags;
use crate::gameext::est::{Record, SLOTS};

use super::super::EffectError;
use super::blank::BlankSlot;
use super::field::{Field, FieldKind, Fields};

pub const PART: usize = 0;
pub const MOVE: usize = 1;
pub const EMIF: usize = 2;
pub const TEX: usize = 3;
pub const SZSA: usize = 4;
pub const PSSA: usize = 5;
pub const RTSA: usize = 6;
pub const FVWK: usize = 7;
pub const FWK: usize = 8;
pub const EMMV: usize = 9;
pub const EMSA: usize = 10;
pub const EMPA: usize = 11;
pub const EMRA: usize = 12;
pub const EMFV: usize = 13;
pub const EMFW: usize = 14;
pub const TSC: usize = 15;
pub const TSM: usize = 16;
pub const TSN: usize = 17;
pub const REND: usize = 18;
pub const MJSG: usize = 19;
pub const MJCM: usize = 20;
pub const MJNM: usize = 21;
pub const MJMM: usize = 22;
pub const MJDT: usize = 23;
pub const MJFN: usize = 24;
pub const MJCB: usize = 25;
pub const MJVA: usize = 26;

/// The slots every record has.
pub const REQUIRED: [usize; 4] = [PART, MOVE, EMIF, TEX];

pub(super) const MOVE_FLAG: Field = Field::new(MOVE, 0x00, FieldKind::U32);
pub(super) const EMMV_FLAG: Field = Field::new(EMMV, 0x00, FieldKind::U32);
const CHUNK_FLAG: Field = Field::new(PART, 0x1e, FieldKind::U16);

/// An optional slot the engine reads only while a bit in another slot is set.
pub(super) struct Announced {
    pub(super) slot: usize,
    pub(super) flag: Field,
    pub(super) bit: u32,
}

pub(super) const ANNOUNCED: [Announced; 9] = [
    Announced {
        slot: SZSA,
        flag: MOVE_FLAG,
        bit: flags::HAS_SZSA,
    },
    Announced {
        slot: PSSA,
        flag: MOVE_FLAG,
        bit: flags::HAS_PSSA,
    },
    Announced {
        slot: RTSA,
        flag: MOVE_FLAG,
        bit: flags::HAS_RTSA,
    },
    Announced {
        slot: EMSA,
        flag: EMMV_FLAG,
        bit: flags::HAS_SZSA,
    },
    Announced {
        slot: EMPA,
        flag: EMMV_FLAG,
        bit: flags::HAS_PSSA,
    },
    Announced {
        slot: EMRA,
        flag: EMMV_FLAG,
        bit: flags::HAS_RTSA,
    },
    Announced {
        slot: TSC,
        flag: CHUNK_FLAG,
        bit: 0x1,
    },
    Announced {
        slot: TSM,
        flag: CHUNK_FLAG,
        bit: 0x2,
    },
    Announced {
        slot: TSN,
        flag: CHUNK_FLAG,
        bit: 0x4,
    },
];

fn announced(slot: usize) -> Option<&'static Announced> {
    ANNOUNCED.iter().find(|announced| announced.slot == slot)
}

/// Adding and removing the slots of a record, together with the bit that announces a slot to the
/// engine where there is one.
pub trait OptionalSlots {
    /// Adds `slot` at its start values, unless the record has it, and sets the bit that
    /// announces it.
    fn add_slot(&mut self, slot: usize) -> Result<(), EffectError>;

    /// Removes `slot` and clears the bit that announces it. The slots in [`REQUIRED`] stay.
    fn remove_slot(&mut self, slot: usize) -> Result<(), EffectError>;
}

impl OptionalSlots for Record {
    fn add_slot(&mut self, slot: usize) -> Result<(), EffectError> {
        let bytes = Record::blank_slot(slot).ok_or(EffectError::NoSuchSlot { slot })?;
        if let Some(announced) = announced(slot) {
            self.set_bits(announced.flag, announced.bit, true)?;
        }
        if !self.has(slot) {
            self.set_raw(slot, bytes);
        }
        Ok(())
    }

    fn remove_slot(&mut self, slot: usize) -> Result<(), EffectError> {
        if slot >= SLOTS.len() {
            return Err(EffectError::NoSuchSlot { slot });
        }
        if REQUIRED.contains(&slot) {
            return Err(EffectError::RequiredSlot { slot });
        }
        if let Some(announced) = announced(slot)
            && self.has(announced.flag.slot)
        {
            self.set_bits(announced.flag, announced.bit, false)?;
        }
        self.take(slot);
        Ok(())
    }
}
