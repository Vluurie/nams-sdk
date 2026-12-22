//! Hacking targets that are not enemies.
//!
//! `BehaviorHacking` is the class behind the objects 9S can hack that are no `EmBase`: the
//! sub-tower shields `Bg6000`/`Bg6001`, the terminal `Ba2017` and the opening doors and chests of
//! `BehaviorHackingAnim` (`Ba2018`). It is built on `Behavior`, and those types are built on it.
//! One is constructed from the object table entry when a layout or a spawn creates the object,
//! ticked in the lane that entry assigns, and freed when the object is terminated. It carries its
//! own action state, which scripts move between WAIT and LOCK, and the player's hacking routine
//! reaches the committed target through the hacking handle and asks it over these virtuals
//! whether the charge may run and how the hack ends.

use crate::HasVTable;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    BehaviorHacking_ApplyHackingClearedState, BehaviorHacking_SetExActionState,
    BehaviorHacking_endLock, BehaviorHacking_startLock,
};
use crate::bindings::{
    BOOL,
    Math::cVec4,
    cModel::Behavior::BehaviorHacking::{
        BehaviorHacking,
        BehaviorHackingAnim::{Ba2018, BehaviorHackingAnim},
        Bg6001,
    },
    hap::hap_action_state,
};

const STATE_HACKING_ANIM_OPENED: u32 = 0x4bd0_f3f2;
const STATE_HACKING_ANIM_OPENING: u32 = 0x9ab7_6993;
const STATE_HACKING_ANIM_CLOSING: u32 = 0xc1c0_56e4;
const STATE_HACKING_ANIM_CLOSED: u32 = 0xe241_994d;

/// Open/close animation state of a `BehaviorHackingAnim` prop such as a hackable chest or door.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HackingAnimState {
    /// Fully opened state.
    Opened,
    /// Transitioning from closed to opened.
    Opening,
    /// Transitioning from opened to closed.
    Closing,
    /// Fully closed state.
    Closed,
}

impl BehaviorHacking {
    /// Whether the action state is WAIT with value 0 (for `BehaviorHackingAnim`: R_CLOSED).
    pub fn is_idle(&mut self) -> bool {
        unsafe { (self.vt().vIsIdle)(self).get() }
    }

    /// World position of bone 0.
    pub fn bone0_position(&mut self) -> cVec4 {
        let mut out = cVec4::new(0.0, 0.0, 0.0, 0.0);
        unsafe { (self.vt().vGetBone0Position)(self, &mut out) };
        out
    }

    /// Whether a finished hack ends in `vOnHackingClear` + `ON_HACKING_CLEAR` instead of the
    /// success path.
    pub fn is_hacking_clear_target(&mut self) -> bool {
        unsafe { (self.vt().vIsHackingClearTarget)(self).get() }
    }

    /// Whether the hacking charge may accumulate on this target this frame.
    pub fn accepts_hacking_charge(&mut self) -> bool {
        unsafe { (self.vt().vAcceptsHackingCharge)(self).get() }
    }

    /// Called once when the hacking charge starts.
    pub fn on_hacking_start(&mut self) {
        unsafe { (self.vt().vOnHackingStart)(self) }
    }

    /// Moves the action state from WAIT to LOCK and clears `can_hack`.
    pub fn start_lock(&mut self) {
        unsafe { BehaviorHacking_startLock(self) }
    }

    /// Moves the action state from LOCK to WAIT and sets `can_hack`.
    pub fn end_lock(&mut self) {
        unsafe { BehaviorHacking_endLock(self) }
    }

    /// Marks this hacking target as cleared and updates its cleared action state.
    #[allow(deprecated)]
    pub fn apply_hacking_cleared_state(&mut self) {
        unsafe { BehaviorHacking_ApplyHackingClearedState(self) }
    }

    /// Sets this hacking target's extended action state to `state` with `value`.
    #[allow(deprecated)]
    pub fn set_ex_action_state(&mut self, state: hap_action_state, value: i32) {
        unsafe { BehaviorHacking_SetExActionState(self, state, value) }
    }

    /// Whether this hacking target is currently locked against interaction.
    pub fn is_locked(&self) -> bool {
        self.hacking_cleared.get()
            || (self.ex_action_state.state.crc == hap_action_state::LOCK
                && self.ex_action_state.state.state_value == 0)
    }
}

impl BehaviorHackingAnim {
    /// Current open/close animation state of this hackable gimmick, or `None` for another state.
    pub fn anim_state(&self) -> Option<HackingAnimState> {
        match u32::from(self.state) {
            STATE_HACKING_ANIM_OPENED => Some(HackingAnimState::Opened),
            STATE_HACKING_ANIM_OPENING => Some(HackingAnimState::Opening),
            STATE_HACKING_ANIM_CLOSING => Some(HackingAnimState::Closing),
            STATE_HACKING_ANIM_CLOSED => Some(HackingAnimState::Closed),
            _ => None,
        }
    }

    /// Whether this hackable gimmick is in its opened state.
    pub fn is_opened(&self) -> bool {
        self.anim_state() == Some(HackingAnimState::Opened)
    }

    /// Whether this hackable gimmick is in its closed state.
    pub fn is_closed(&self) -> bool {
        self.anim_state() == Some(HackingAnimState::Closed)
    }

    /// Whether state updates are enabled on this hackable gimmick.
    pub fn is_update_enabled(&self) -> bool {
        self.update_enabled != 0
    }
}

impl Ba2018 {
    /// Elapsed frame timer since this hackable chest or door began opening.
    pub fn open_timer(&self) -> i32 {
        self.open_timer
    }

    /// Current model fade alpha applied during the post-open fade-out.
    pub fn fade_alpha(&self) -> f32 {
        self.alpha
    }

    /// Whether collision is currently enabled on this hackable chest or door.
    pub fn is_collision_on(&self) -> bool {
        self.collision_on.get()
    }

    /// Whether the padlock mesh and collision part are currently shown.
    pub fn is_padlock_shown(&self) -> bool {
        self.padlock_shown.get()
    }

    /// Sets whether the padlock mesh and collision part should be shown.
    pub fn set_padlock_shown(&mut self, shown: bool) {
        self.padlock_shown = BOOL::from(shown);
    }

    /// Whether a HUD target icon is currently shown for this gimmick.
    pub fn is_target_icon_shown(&self) -> bool {
        self.target_icon_shown.get()
    }

    /// Whether this gimmick requests a HUD target icon while eligible.
    pub fn wants_target_icon(&self) -> bool {
        self.wants_target_icon != 0
    }

    /// Sets whether this gimmick requests a HUD target icon while eligible.
    pub fn set_wants_target_icon(&mut self, wants: bool) {
        self.wants_target_icon = i32::from(wants);
    }
}

impl Bg6001 {
    /// Whether the shield is in R_CANT_HACKING or the access-check state, which makes a running
    /// hack fail.
    pub fn is_hacking_blocked(&mut self) -> bool {
        unsafe { (self.vt().vIsHackingBlocked)(self).get() }
    }

    /// Whether the player holds any of the three access keys.
    pub fn has_any_access_key(&mut self) -> bool {
        unsafe { (self.vt().vHasAnyAccessKey)(self).get() }
    }
}
