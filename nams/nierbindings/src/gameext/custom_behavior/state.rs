//! Player states, mostly for an enemy that grabs the player.
//!
//! A grab is a state of the player, not of the enemy. The enemy asks for it, and while the player
//! is in it the player's movement state machine (`Pl0000::HandleMovementState`) runs that state
//! every frame instead of a built-in case; entering it sets `sub_state` to 0, which marks the
//! state's first frame. States are published per DLL into one shared registry.
//!
//! A held state, shortened:
//!
//! ```ignore
//! pub const HELD_BY_PUPPET: PlayerState =
//!     PlayerState::new("held_state_for_pl0000_by_puppet", enter, update);
//!
//! inventory::submit! { HELD_BY_PUPPET }
//!
//! fn enter(pl: &mut Pl0000) {
//!     pl.play_animation_once(c"em/em1076.dat/pl0000_0120", Some(AnimSlot::PRIMARY), 0.0, MotionNodeFlags::None, 1.0, -1.0, 1.0);
//! }
//!
//! fn update(pl: &mut Pl0000) -> StateOutcome {
//!     pl.tick_anim_with_root_motion(1.0, 1.0, 1.0, 1.0);
//!     if pl.check_anim_done(AnimSlot::PRIMARY) {
//!         return StateOutcome::Neutral;
//!     }
//!     StateOutcome::Continue
//! }
//!
//! player.set_custom_state(&HELD_BY_PUPPET);
//! ```

use std::mem::size_of;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::ptr::read_unaligned;
use std::slice::from_raw_parts;
use std::str::from_utf8;

use crate::abi::Abi;
use crate::bindings::app::Enums::AnimationState;
use crate::bindings::cModel::Behavior::BAB::Pl0000::Pl0000;
use crate::bindings::cModel::Behavior::Behavior;
use crate::shared_state::registry;

pub const CUSTOM_STATE_BASE: u32 = 0x4E41_0000;

/// What a player state's `update` asks for at the end of the frame.
pub enum StateOutcome {
    /// Stay in the state.
    Continue,
    /// Leave it for the player's neutral state.
    Neutral,
    /// Leave it for another player state, whose first frame is the next one.
    Switch(&'static PlayerState),
}

/// A player state of a plugin's own, entered with [`Pl0000::set_custom_state`].
#[repr(C)]
#[derive(Abi)]
pub struct PlayerState {
    pub size: u32,
    name: *const u8,
    name_len: usize,
    enter: fn(&mut Pl0000),
    update: fn(&mut Pl0000) -> StateOutcome,
    run: extern "C" fn(*const PlayerState, *mut Behavior),
}

unsafe impl Sync for PlayerState {}

inventory::collect!(PlayerState);

impl PlayerState {
    /// `enter` runs on the state's first frame, `update` on every frame, the first one after
    /// `enter`.
    pub const fn new(
        name: &'static str,
        enter: fn(&mut Pl0000),
        update: fn(&mut Pl0000) -> StateOutcome,
    ) -> Self {
        Self {
            size: size_of::<Self>() as u32,
            name: name.as_ptr(),
            name_len: name.len(),
            enter,
            update,
            run: run_state,
        }
    }

    /// The state's name, which the shared registry keys it by; empty when the stored name is missing or not UTF-8.
    pub fn name(&self) -> &str {
        if self.name.is_null() || self.name_len > isize::MAX as usize {
            return "";
        }
        from_utf8(unsafe { from_raw_parts(self.name, self.name_len) }).unwrap_or("")
    }

    /// Runs one frame of this state on `behavior`.
    pub fn run(&'static self, behavior: &mut Behavior) {
        (self.run)(self, behavior);
    }

    /// Publishes every state submitted in this image to the shared registry and returns the names it refused, those another state already holds.
    pub fn publish_all() -> Vec<&'static str> {
        inventory::iter::<PlayerState>()
            .filter(|state| !registry().behaviors.register_state(state))
            .map(|state| state.name())
            .collect()
    }
}

extern "C" fn run_state(state: *const PlayerState, behavior: *mut Behavior) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        if state.is_null() || !state.is_aligned() {
            return;
        }
        // SAFETY: `state` is non-null and aligned; checking its leading `size` field verifies
        // at least `size_of::<PlayerState>()` bytes before forming a reference.
        if (unsafe { read_unaligned(state.cast::<u32>()) } as usize) < size_of::<PlayerState>() {
            return;
        }
        let Some(state) = (unsafe { state.as_ref() }) else {
            return;
        };
        let Some(pl) = unsafe { behavior.as_mut() }.and_then(|b| b.downcast_mut::<Pl0000>()) else {
            return;
        };
        let own = pl.state;
        if pl.sub_state == 0 {
            (state.enter)(pl);
            if pl.state != own {
                return;
            }
            pl.sub_state = 1;
        }
        let outcome = (state.update)(pl);
        if pl.state != own {
            return;
        }
        match outcome {
            StateOutcome::Continue => {}
            StateOutcome::Neutral => pl.go_to_neutral_state(),
            StateOutcome::Switch(next) => {
                if !pl.set_custom_state(next) {
                    pl.go_to_neutral_state();
                }
            }
        }
    }));
}

impl PlayerState {
    fn is(&self, other: &PlayerState) -> bool {
        self.name() == other.name()
            && self.enter as usize == other.enter as usize
            && self.update as usize == other.update as usize
    }
}

impl Pl0000 {
    /// Enters `state`; `false` when no image published it, or another image published a state of
    /// the same name.
    pub fn set_custom_state(&mut self, state: &PlayerState) -> bool {
        let behaviors = &registry().behaviors;
        let Some(index) = behaviors.state_index(state.name()) else {
            return false;
        };
        if !behaviors.state(index).is_some_and(|published| published.is(state)) {
            return false;
        }
        let state = unsafe { AnimationState::new_unchecked(CUSTOM_STATE_BASE + index) };
        self.set_animation_state(state, 0, 0, 0);
        true
    }
}

impl Behavior {
    /// Runs one frame of the published custom state the behavior's state number names and returns true; false when the state is no custom one or no state is published at its index, and for a behavior that is no `Pl0000` nothing runs.
    pub fn run_custom_state(&mut self) -> bool {
        let Some(state) = u32::from(self.state)
            .checked_sub(CUSTOM_STATE_BASE)
            .and_then(|index| registry().behaviors.state(index))
        else {
            return false;
        };
        state.run(self);
        true
    }
}
