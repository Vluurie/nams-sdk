use std::ops::{BitOr, BitOrAssign};

use nierbindings::abi::Abi;
use nierbindings::bindings::cModel::CharaterController::CharacterController;
use nierbindings::bindings::cModel::Entity::EntityHandle;

/// What kind of character a character-input callback is about.
#[repr(u32)]
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Abi)]
pub enum CharacterKind {
    /// A player character.
    Player,
    /// An NPC.
    Npc,
    /// Any other character, or none.
    Other,
}

impl CharacterKind {
    #[doc(hidden)]
    pub fn from_raw(raw: u32) -> Self {
        match raw {
            0 => Self::Player,
            1 => Self::Npc,
            _ => Self::Other,
        }
    }
}

/// A character whose input is about to be processed this frame.
#[non_exhaustive]
pub struct CharacterInput<'a> {
    /// The character.
    pub handle: EntityHandle,
    /// What kind of character it is.
    pub kind: CharacterKind,
    /// Its input state.
    pub input: &'a mut CharacterController,
}

/// Which input of a character is skipped this frame, returned by the character-input callback.
/// Combine with `|`.
#[repr(transparent)]
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq, Abi)]
pub struct CharacterInputResult(u32);

impl CharacterInputResult {
    /// Processes all input.
    pub const NORMAL: Self = Self(0);
    /// Skips the mouse input.
    pub const SKIP_MOUSE_INPUT: Self = Self(1);
    /// Skips the keyboard input.
    pub const SKIP_KEYBOARD_INPUT: Self = Self(2);
    /// Skips the gamepad input.
    pub const SKIP_GAMEPAD_INPUT: Self = Self(4);

    /// Whether every flag of `other` is set.
    pub const fn contains(self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }

    #[doc(hidden)]
    pub const fn from_raw(raw: u32) -> Self {
        Self(raw)
    }

    #[doc(hidden)]
    pub const fn raw(self) -> u32 {
        self.0
    }
}

impl BitOr for CharacterInputResult {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self {
        Self(self.0 | rhs.0)
    }
}

impl BitOrAssign for CharacterInputResult {
    fn bitor_assign(&mut self, rhs: Self) {
        self.0 |= rhs.0;
    }
}
