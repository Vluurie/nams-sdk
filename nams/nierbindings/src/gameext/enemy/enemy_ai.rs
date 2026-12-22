//! Enemy awareness and hate.

#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

use nams_sdk_derive::with_unchecked;

use crate::HasVTable;
use crate::bindings::BOOL;
use crate::bindings::Hw::cVec3;
use crate::bindings::cModel::Behavior::EmBase::EmBase;
use crate::bindings::cModel::Behavior::StateMachine::StateMachineContextEnemy;
use crate::bindings::cModel::Behavior::cObj;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    AutoLockonStruct_NoticeEnemiesInRadius, EmBase_SetHateTarget, EmBase_TryNotice,
    EmBase_vSearchOn,
};
use crate::game_globals;
use crate::gameext::threads::Scene;

impl EmBase {
    /// Targets the played character and makes this enemy aggressive at once; returns false and changes nothing for a hacked enemy, a player buddy or a controlled enemy.
    #[allow(deprecated)]
    pub fn search_on(&mut self) -> bool {
        // SAFETY: `self` is a live enemy, exclusively borrowed for the call.
        unsafe { EmBase_vSearchOn(self, true) }
    }

    /// Puts an idle enemy on alert towards its current target if that target is near its home; it picks no target.
    #[allow(deprecated)]
    pub fn try_notice(&mut self) {
        // SAFETY: `self` is a live enemy, exclusively borrowed for the call.
        unsafe { EmBase_TryNotice(self) };
    }

    /// Makes `source` the hate target and rerolls the hate timer; ignored when `source` has no entity.
    #[allow(deprecated)]
    pub fn set_hate_target(&mut self, source: &mut cObj) {
        // SAFETY: both objects are live and borrowed for the call.
        unsafe { EmBase_SetHateTarget(self, source) };
    }

    /// Range in seconds, as (min, max), that the hate timer is rolled from.
    pub fn hate_duration(&self) -> (f32, f32) {
        (self.hate_duration_min, self.hate_duration_max)
    }

    /// Sets the range in seconds the hate timer is rolled from; both at least 0, max at least min.
    pub fn set_hate_duration(&mut self, min: f32, max: f32) {
        let min = min.max(0.0);
        self.hate_duration_min = min;
        self.hate_duration_max = max.max(min);
    }

    /// Seconds until the hate target is dropped and the timer rolled again.
    pub fn hate_time_left(&self) -> f32 {
        self.hate_timer
    }

    /// Sets the seconds until the hate target is dropped, at least 0.
    pub fn set_hate_time_left(&mut self, seconds: f32) {
        self.hate_timer = seconds.max(0.0);
    }

    /// Frames at 60 fps during which the enemy does not turn back home; a hit on the way home sets 180.
    pub fn return_home_block_frames(&self) -> f32 {
        self.return_home_block_timer
    }

    /// Sets the frames at 60 fps during which the enemy does not turn back home, at least 0.
    pub fn set_return_home_block_frames(&mut self, frames: f32) {
        self.return_home_block_timer = frames.max(0.0);
    }

    /// Whether this enemy never counts as in battle; decided once at spawn.
    pub fn never_in_battle(&self) -> bool {
        self.never_in_battle.get()
    }

    /// Sets whether this enemy is left out of the in-battle state and the battle music check.
    pub fn set_never_in_battle(&mut self, never: bool) {
        self.never_in_battle = BOOL::from(never);
    }

    /// Whether the enemy is on its way back to its home position.
    pub fn is_returning_home(&self) -> bool {
        self.returning_home.get()
    }

    /// Whether the enemy is in its aggressive state and neither a buddy, player-controlled nor hacked.
    pub fn is_aggressive(&mut self) -> bool {
        let f = self.vt().vIsAggressive;
        // SAFETY: `self` is a live `EmBase` and `f` is the slot of its own vtable.
        unsafe { f(self) }.get()
    }

    /// Whether the enemy counts as in battle: aggressive and not marked as never in battle.
    pub fn is_in_battle(&mut self) -> bool {
        let f = self.vt().vIsInBattle;
        // SAFETY: `self` is a live `EmBase` and `f` is the slot of its own vtable.
        unsafe { f(self) }.get()
    }
}

/// Makes every enemy within `radius` meters of `pos` try to notice its current target.
#[with_unchecked]
#[allow(deprecated)]
pub fn notice_enemies_in_radius(_scene: &mut Scene<'_>, mut pos: cVec3, radius: f32) {
    // SAFETY: `&mut Scene` keeps the enemies out of parallel updates; the callee locks the enemy list.
    unsafe {
        AutoLockonStruct_NoticeEnemiesInRadius(
            game_globals().g_AUTOLOCKON_LIST.as_ptr(),
            &mut pos,
            radius.max(0.0),
        )
    };
}

impl StateMachineContextEnemy {
    /// Current AI animation playback state code.
    pub fn anim_play_state(&self) -> i32 {
        self.anim_play_state
    }

    /// Current AI animation sequence step index.
    pub fn anim_step_index(&self) -> i32 {
        self.anim_step_index
    }

    /// Active AI animation category type code.
    pub fn anim_type(&self) -> i32 {
        self.anim_type
    }

    /// Whether an AI state-machine animation is currently playing.
    pub fn is_anim_playing(&self) -> bool {
        self.anim_playing.get()
    }

    /// Whether the current AI animation started on this update.
    pub fn is_anim_just_started(&self) -> bool {
        self.anim_just_started.get()
    }

    /// Maximum hover fuel capacity for flying enemies.
    pub fn hover_fuel_max(&self) -> f32 {
        self.hover_fuel_max
    }

    /// Remaining hover fuel for flying enemies.
    pub fn hover_fuel(&self) -> f32 {
        self.hover_fuel
    }

    /// Elapsed time of the current AI state-machine animation.
    pub fn anim_elapsed_time(&self) -> f32 {
        self.anim_elapsed_time
    }
}
