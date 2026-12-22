//! The player's death and the death sequence after it.

#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

use std::marker::PhantomData;

use nams_sdk_derive::with_unchecked;

use crate::bindings::App::Death::PlayerDeathStep;
use crate::bindings::app::Enums::AnimationState;
use crate::bindings::cModel::Behavior::BAB::Pl0000::Pl0000;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::DeathManager_Start;
use crate::game_globals;
use crate::gameext::threads::Scene;

impl Pl0000 {
    /// Whether this character is in one of its death states, on foot or in a flight unit.
    pub fn is_dying(&self) -> bool {
        self.state == AnimationState::Death_Init
            || self.state == AnimationState::Death_End
            || self.state == AnimationState::Death_Other_1
    }

    /// Kills this character as an instant-death hit does: health 0 and the death animation, after which the controlled character starts the death sequence unless a scene flag holds it back; false and nothing changes while it is already dying.
    pub fn start_death(&mut self) -> bool {
        if self.is_dying() {
            return false;
        }
        self.kill();
        true
    }

    /// Whether a corpse repair interaction has been triggered on this character.
    pub fn corpse_repair_triggered(&self) -> bool {
        self.corpse_repair_triggered.get()
    }
}

/// Read view of the death sequence, valid while the scene token is borrowed.
#[derive(Clone, Copy)]
pub struct PlayerDeathRef<'t> {
    _token: PhantomData<&'t ()>,
}

impl<'t> PlayerDeathRef<'t> {
    /// Borrows the death sequence for reading on the scene thread.
    #[with_unchecked]
    pub fn of(_scene: &'t Scene<'_>) -> Self {
        Self {
            _token: PhantomData,
        }
    }

    /// Step the death sequence is at, `PlayerDeathStep::None` while none runs.
    pub fn step(self) -> PlayerDeathStep {
        *game_globals().PLAYER_DEATH_PROCESS_STEP
    }

    /// Whether a death sequence runs, from its start until its last step has finished.
    pub fn is_running(self) -> bool {
        self.step() != PlayerDeathStep::None
    }

    /// Whether the death screen with the death messages is up; it shows only on the continue route after a death that recorded a body.
    pub fn is_death_screen_up(self) -> bool {
        self.step() == PlayerDeathStep::ContinueWithDeathScreen
            && *game_globals().PLAYER_DEATH_SUB_STEP == 1
    }

    /// Whether the game-over screen runs, the route some scenes take instead of the continue.
    pub fn is_game_over_screen_up(self) -> bool {
        self.step() == PlayerDeathStep::GameOverMenu
            && matches!(*game_globals().PLAYER_DEATH_SUB_STEP, 3 | 4)
    }
}

/// Write view of the death sequence, valid while the scene token is borrowed exclusively.
pub struct PlayerDeathMut<'t> {
    _token: PhantomData<&'t mut ()>,
}

impl<'t> PlayerDeathMut<'t> {
    /// Borrows the death sequence for changes on the scene thread.
    #[with_unchecked]
    pub fn of(_scene: &'t mut Scene<'_>) -> Self {
        Self {
            _token: PhantomData,
        }
    }

    /// A read view that cannot outlive this write view.
    pub fn as_ref(&self) -> PlayerDeathRef<'_> {
        PlayerDeathRef {
            _token: PhantomData,
        }
    }

    /// Starts the death sequence without killing anyone: the world stops, then by scene the last continue point reloads and a death is counted, the game-over screen opens, a bad ending plays or the title returns; false and nothing changes while one runs.
    #[allow(deprecated)]
    pub fn start(&mut self) -> bool {
        if self.as_ref().is_running() {
            return false;
        }
        // SAFETY: `&mut Scene` keeps the parallel phases out, so no update starts it alongside.
        unsafe { DeathManager_Start() };
        true
    }
}

/// Starts the death sequence unconditionally on the scene thread.
#[with_unchecked]
#[allow(deprecated)]
pub fn start_death_sequence(_scene: &mut Scene<'_>) {
    // SAFETY: `&mut Scene` keeps parallel phases out while starting the death sequence.
    unsafe { DeathManager_Start() };
}
