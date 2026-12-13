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
use crate::bindings::{
    Math::cVec4,
    cModel::Behavior::BehaviorHacking::{BehaviorHacking, Bg6001},
    funcgen::Funcs::{BehaviorHacking_endLock, BehaviorHacking_startLock},
};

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
