//! The keyboard: `KeyBank`, a bit set over `KeyCode`, and `KeyboardMousePhysical`, four of them.

use crate::bindings::BOOL;
use crate::bindings::Hw::{KeyBank, KeyCode};
use crate::bindings::cModel::CharaterController::KeyboardMousePhysical;
use crate::game_globals;
use crate::gameext::threads::{CanReadInput, CanWriteInput};

const BANK_KEYS: u32 = 6 * 32;

/// The index into [`KeyBank::words`] that holds `key`.
pub fn key_word(key: KeyCode) -> usize {
    (u32::from(key) >> 5) as usize
}

/// `key`'s bit inside its word.
pub fn key_mask(key: KeyCode) -> u32 {
    0x8000_0000 >> (u32::from(key) & 31)
}

fn has_bit(key: KeyCode) -> bool {
    u32::from(key) < BANK_KEYS
}

impl KeyBank {
    /// The six bit words.
    pub fn words(&self) -> [u32; 6] {
        *bytemuck::cast_ref::<KeyBank, [u32; 6]>(self)
    }

    fn words_mut(&mut self) -> &mut [u32; 6] {
        bytemuck::cast_mut::<KeyBank, [u32; 6]>(self)
    }

    /// Whether `key` is set.
    pub fn contains(&self, key: KeyCode) -> bool {
        has_bit(key) && self.words()[key_word(key)] & key_mask(key) != 0
    }

    /// Sets `key`.
    pub fn insert(&mut self, key: KeyCode) {
        if has_bit(key) {
            self.words_mut()[key_word(key)] |= key_mask(key);
        }
    }

    /// Clears `key`.
    pub fn remove(&mut self, key: KeyCode) {
        if has_bit(key) {
            self.words_mut()[key_word(key)] &= !key_mask(key);
        }
    }

    /// Whether no key is set.
    pub fn is_empty(&self) -> bool {
        self.words() == [0; 6]
    }

    /// The set keys, lowest code first.
    pub fn keys(&self) -> impl Iterator<Item = KeyCode> + '_ {
        (0..BANK_KEYS)
            .map(|code| unsafe { KeyCode::new_unchecked(code) })
            .filter(|key| self.contains(*key))
    }
}

impl KeyboardMousePhysical {
    /// Whether `key` is held.
    pub fn is_held(&self, key: KeyCode) -> bool {
        self.held.contains(key)
    }

    /// Whether `key` was pressed this frame.
    pub fn was_pressed(&self, key: KeyCode) -> bool {
        self.pressed.contains(key)
    }

    /// Whether `key` was released this frame.
    pub fn was_released(&self, key: KeyCode) -> bool {
        self.released.contains(key)
    }

    /// Whether `key` repeats this frame.
    pub fn is_repeating(&self, key: KeyCode) -> bool {
        self.repeat.contains(key)
    }

    /// Presses `key` for this frame.
    pub fn press(&mut self, key: KeyCode) {
        self.held.insert(key);
        self.pressed.insert(key);
        self.repeat.insert(key);
    }

    /// Makes `key` read as untouched this frame.
    pub fn clear(&mut self, key: KeyCode) {
        self.held.remove(key);
        self.released.remove(key);
        self.pressed.remove(key);
        self.repeat.remove(key);
    }

    /// Adds `from`'s state to `to`.
    pub fn copy_key(&mut self, from: KeyCode, to: KeyCode) {
        for bank in [
            &mut self.held,
            &mut self.released,
            &mut self.pressed,
            &mut self.repeat,
        ] {
            if bank.contains(from) {
                bank.insert(to);
            }
        }
    }
}

/// The keyboard, on every token that can read input.
pub trait KeyboardInput: CanReadInput {
    /// The frame's keyboard state. Mouse buttons are the `KEY_MOUSE_*` codes.
    fn keyboard(&self) -> &KeyboardMousePhysical {
        &game_globals().g_KeyboardMousePhysical
    }

    /// The frame's keyboard state, mutable. Changes made in `on_input` are overwritten; use
    /// [`keyboard_device_mut`](KeyboardInput::keyboard_device_mut) there.
    fn keyboard_mut(&mut self) -> &mut KeyboardMousePhysical
    where
        Self: CanWriteInput,
    {
        &mut game_globals().g_KeyboardMousePhysical
    }

    /// The device read, without mouse buttons.
    fn keyboard_device(&self) -> &KeyboardMousePhysical {
        &game_globals().g_KeyboardHardwareState
    }

    /// The device read, mutable. Changes made in `on_input` apply to the whole frame.
    fn keyboard_device_mut(&mut self) -> &mut KeyboardMousePhysical
    where
        Self: CanWriteInput,
    {
        &mut game_globals().g_KeyboardHardwareState
    }

    /// Whether the keyboard and mouse are the device in use.
    fn keyboard_mouse_in_use(&self) -> bool {
        game_globals().g_keyboardMouseInUse.get()
    }

    /// Sets whether the keyboard and mouse are the device in use.
    fn set_keyboard_mouse_in_use(&mut self, in_use: bool)
    where
        Self: CanWriteInput,
    {
        *game_globals().g_keyboardMouseInUse = BOOL::from(in_use);
    }
}

impl<T: CanReadInput> KeyboardInput for T {}
