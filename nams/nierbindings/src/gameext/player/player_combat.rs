//! Attack combo chains and the air attack limits of playable characters.

#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

use crate::bindings::BOOL;
use crate::bindings::cModel::Behavior::BAB::Pl0000::Pl0000;
use crate::bindings::cModel::BehaviorEx::ExAtkCombo;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    ExAtkCombo_Advance, ExAtkCombo_NextPart, ExAtkCombo_Reset, ExAtkCombo_SetComboState,
};

/// Input that starts or continues an attack chain.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ComboInput {
    /// Light attack.
    Light,
    /// Light attack, alternate variant.
    LightAlt,
    /// Heavy attack.
    Heavy,
    /// Heavy attack, alternate variant.
    HeavyAlt,
    /// Shoot, sent by enemies.
    Shoot,
}

impl ComboInput {
    fn from_raw(raw: i32) -> Option<Self> {
        match raw {
            0 => Some(Self::Light),
            1 => Some(Self::LightAlt),
            2 => Some(Self::Heavy),
            3 => Some(Self::HeavyAlt),
            4 => Some(Self::Shoot),
            _ => None,
        }
    }

    fn raw(self) -> i32 {
        match self {
            Self::Light => 0,
            Self::LightAlt => 1,
            Self::Heavy => 2,
            Self::HeavyAlt => 3,
            Self::Shoot => 4,
        }
    }
}

impl ExAtkCombo {
    /// Key the moveset table is searched with: a marker bit and a 2-bit input per step in the low 24 bits, context bits in the top byte, of which only bit 31 (air chain) and bit 28 (two-weapon chain) are read.
    pub fn combo_key(&self) -> u32 {
        self.combo_key
    }

    /// Whether the running chain is an air chain, which locks light air attacks when it ends or reaches its limit off the ground.
    pub fn is_aerial(&self) -> bool {
        (self.combo_key & 0x8000_0000) != 0
    }

    /// Number of attacks in the running chain; the chain restarts once it reaches the weapon's light or heavy combo limit.
    pub fn combo_length(&self) -> i32 {
        self.combo_length
    }

    /// Index from 0 of the attack playing in the chain; after `set_state` it equals the seeded length until the next `advance`, and copying a chain to the other weapon of a set leaves it out.
    pub fn combo_step(&self) -> i32 {
        self.combo_step
    }

    /// Input the last successful `advance` matched with, which can be the plain form of an alternate input; kept across `reset`, `None` for an unknown value.
    pub fn attack_input(&self) -> Option<ComboInput> {
        ComboInput::from_raw(self.attack_input)
    }

    /// Index of the playing part of the step's attack, 0..=15 after a successful step; a failed step can leave 16 or a negative value.
    pub fn part_index(&self) -> i32 {
        self.part_index
    }

    /// Whether the playing attack is in its first part, so a fresh press and not a follow-up part.
    pub fn is_first_part(&self) -> bool {
        self.part_index == 0
    }

    /// Frames left before the chain resets, counted down by 1 per owner update and not time-scaled; light attack states set it to 20 just before that tick, and the first tick that finds it at 0 or below resets the chain.
    pub fn frames_until_reset(&self) -> f32 {
        self.reset_timer
    }

    /// Sets the frames left before the chain resets, at least 0; while the owner attacks, its attack states overwrite the value every update.
    pub fn set_frames_until_reset(&mut self, frames: f32) {
        self.reset_timer = frames.max(0.0);
    }

    /// Ends the running chain so the next press starts a fresh one; the input of the last step is kept.
    #[allow(deprecated)]
    pub fn reset(&mut self) {
        // SAFETY: `self` is a live `ExAtkCombo`.
        unsafe { ExAtkCombo_Reset(self) }
    }

    /// Seeds the chain as `combo_length` attacks, at least 0, with `combo_key` and `context_flags` at its first part; the reset timer goes to 0, so the chain ends at the owner's next update unless an attack keeps it alive.
    #[allow(deprecated)]
    pub fn set_state(&mut self, combo_key: u32, combo_length: i32, context_flags: u32) {
        // SAFETY: `self` is a live `ExAtkCombo`.
        unsafe { ExAtkCombo_SetComboState(self, combo_key, combo_length.max(0), context_flags) }
    }

    /// Feeds `input` with the top-byte `context_flags` into the chain and loads the next attack from the moveset table; false leaves the chain reset, with length, key and timer at 0.
    #[allow(deprecated)]
    pub fn advance(&mut self, input: ComboInput, context_flags: u32) -> bool {
        // SAFETY: `self` is a live `ExAtkCombo`.
        unsafe { ExAtkCombo_Advance(self, input.raw(), context_flags) }.get()
    }

    /// Moves the playing attack to its next part and loads it; false when there is none, which can leave `part_index` at 16 or negative.
    #[allow(deprecated)]
    pub fn next_part(&mut self) -> bool {
        // SAFETY: `self` is a live `ExAtkCombo`.
        unsafe { ExAtkCombo_NextPart(self) }.get()
    }
}

impl Pl0000 {
    /// Weapon slot 0..=4 of the last attack start, the slot the chain carries over from; attacks started through the weapon set 2 path do not update it.
    pub fn last_attack_weapon_index(&self) -> i32 {
        self.last_attack_weapon_index
    }

    /// Whether light attacks are refused in the air; cleared every update on the ground, and heavy attacks and the weapon set 2 attack path ignore it.
    pub fn air_light_attack_locked(&self) -> bool {
        self.air_light_attack_locked.get()
    }

    /// Allows or forbids further light air attacks; every update on the ground clears the lock, and heavy attacks and the weapon set 2 attack path ignore it.
    pub fn set_air_light_attack_locked(&mut self, locked: bool) {
        self.air_light_attack_locked = BOOL::from(locked);
    }

    /// Weapon set switches since an air attack first started, -1 when none started since the character last touched the ground; the second switch locks light air attacks.
    pub fn air_weapon_switch_count(&self) -> i32 {
        self.air_weapon_switch_count
    }
}
