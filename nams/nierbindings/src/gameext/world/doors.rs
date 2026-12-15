//! Doors that open, close and lock.

#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

use crate::bindings::BOOL;
use crate::bindings::app::Enums::AnimationState;
use crate::bindings::cModel::Behavior::BehaviorBa::BehaviorParentedBa::BehaviorDoor;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    BehaviorAutoDoor_SetHeldOpen, BehaviorAutoDoor_SetLocked,
    BehaviorAutoDoor_vSetKeylockMeshVisible, BehaviorDoor_Close,
    BehaviorDoor_IsPlayedCharOutsideArea, BehaviorDoor_Open, BehaviorDoor_SetClosed,
    BehaviorDoor_SetOpened, BehaviorDoor_isOpen,
};
use crate::bindings::hap::BehaviorAutoDoor;

const STATE_CLOSED: u32 = 0xe241_994d;
const STATE_OPENING: u32 = 0x9ab7_6993;
const STATE_OPEN: u32 = 0x4bd0_f3f2;
const STATE_CLOSING: u32 = 0xc1c0_56e4;
const STATE_LOCKED: u32 = 0x0c54_1c38;

/// Phase of a door's open and close cycle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DoorState {
    /// Shut and at rest.
    Closed,
    /// Playing its opening animation.
    Opening,
    /// Open and at rest.
    Open,
    /// Playing its closing animation.
    Closing,
    /// Shut and locked, including the lock and unlock steps; only automatic doors use it.
    Locked,
}

impl DoorState {
    fn from_state(state: AnimationState) -> Option<Self> {
        match u32::from(state) {
            STATE_CLOSED => Some(Self::Closed),
            STATE_OPENING => Some(Self::Opening),
            STATE_OPEN => Some(Self::Open),
            STATE_CLOSING => Some(Self::Closing),
            STATE_LOCKED => Some(Self::Locked),
            _ => None,
        }
    }
}

impl BehaviorDoor {
    /// Phase of the door's open and close cycle; `None` before the door spawned.
    pub fn door_state(&self) -> Option<DoorState> {
        DoorState::from_state(self.state)
    }

    /// Whether the door is opening or open.
    #[allow(deprecated)]
    pub fn is_open(&self) -> bool {
        // SAFETY: `self` is a live door and the call only reads its state.
        unsafe { BehaviorDoor_isOpen((&raw const *self).cast_mut()) }
    }

    /// Opens the door, skipping the opening animation when `instant`; nothing happens while it is opening or open, and a layout that keeps state respawns it open.
    #[allow(deprecated)]
    pub fn open(&mut self, instant: bool) {
        // SAFETY: `self` is a live door, exclusively borrowed for the call.
        unsafe {
            if instant {
                BehaviorDoor_SetOpened(self);
            } else {
                BehaviorDoor_Open(self);
            }
        }
    }

    /// Closes the door, skipping the closing animation when `instant`; nothing happens unless it is opening or open.
    #[allow(deprecated)]
    pub fn close(&mut self, instant: bool) {
        // SAFETY: `self` is a live door, exclusively borrowed for the call.
        unsafe {
            if instant {
                BehaviorDoor_SetClosed(self);
            } else {
                BehaviorDoor_Close(self);
            }
        }
    }

    /// Whether the door is locked: using it then sends its locked signal instead of opening it.
    pub fn is_locked(&self) -> bool {
        self.locked.get()
    }

    /// Locks or unlocks the door against being used; `open` still works, and a respawn starts it unlocked.
    pub fn set_locked(&mut self, locked: bool) {
        self.locked = BOOL::from(locked);
    }

    /// Whether no character is played or the played character is outside this door's activation area.
    #[allow(deprecated)]
    pub fn is_played_character_outside_area(&self) -> bool {
        // SAFETY: `self` is a live door and the callee only reads door area bounds and the played character position.
        unsafe { BehaviorDoor_IsPlayedCharOutsideArea((&raw const *self).cast_mut()) }.get()
    }
}

impl BehaviorAutoDoor {
    /// Phase of the door's open and close cycle; `None` before the door spawned.
    pub fn door_state(&self) -> Option<DoorState> {
        DoorState::from_state(self.state)
    }

    /// Whether the door is opening or open.
    pub fn is_open(&self) -> bool {
        matches!(
            self.door_state(),
            Some(DoorState::Opening | DoorState::Open)
        )
    }

    /// Whether the door is locked; a locked door closes and stays shut whoever comes near.
    pub fn is_locked(&self) -> bool {
        self.locked.get()
    }

    /// Locks or unlocks the door, skipping the lock or unlock sound when `silent`; a layout that keeps state respawns it the same way.
    #[allow(deprecated)]
    pub fn set_locked(&mut self, locked: bool, silent: bool) {
        // SAFETY: `self` is a live automatic door, exclusively borrowed for the call.
        unsafe { BehaviorAutoDoor_SetLocked(self, locked, silent) };
    }

    /// Whether the door is held open whoever comes near.
    pub fn is_held_open(&self) -> bool {
        self.held_open.get()
    }

    /// Holds the door open while a character is played and it is unlocked, or releases it; a manual door still waits for a character facing it, and a respawn releases it.
    #[allow(deprecated)]
    pub fn set_held_open(&mut self, held_open: bool) {
        // SAFETY: `self` is a live automatic door, exclusively borrowed for the call.
        unsafe { BehaviorAutoDoor_SetHeldOpen(self, held_open) };
    }

    /// Shows or hides the keylock indicator mesh on supported automatic doors.
    #[allow(deprecated)]
    pub fn set_keylock_mesh_visible(&mut self, visible: bool) {
        // SAFETY: `self` is a live automatic door and the callee validates model id and mesh bounds before writing.
        unsafe { BehaviorAutoDoor_vSetKeylockMeshVisible(self, i32::from(visible)) };
    }
}
