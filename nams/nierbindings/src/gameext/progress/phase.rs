//! Phases: the chapter the story is in, and the point inside it.
//!
//! A phase is `p` plus three hex digits, `p100` for route A. `PhaseInfo.bxm` in the core files
//! lists every phase with its subphases, the named points inside the chapter, and that list is read
//! once at startup. The current phase is a global: the phase group and the subphase's name. A second
//! global holds the previous one, a third the one a jump is heading for.
//!
//! ```text
//!   PhaseInfo.bxm ──── p100: 50_AB_Desert_temple, ...         every chapter and its points
//!                      p200: ...
//!
//!   ph1/p100.dat ───── p100_sub.bxm                            the chapter's own archive:
//!                       └─ 50_AB_Desert_temple                  which rooms a point loads,
//!                            RoomNo, PlayerPos, Comment          where the player stands
//!
//!   cP100 ──────────── start · status · update                 the chapter's code, built on
//!                                                              `cPhaseAbstract`
//! ```
//!
//! A jump to a phase goes through the scene manager with a fade and a loading screen. The phase's
//! archive is loaded into one of 32 phase-data slots, and its subphase file says for each subphase
//! which rooms to load and where the player stands. Every phase group has a class built on
//! `cPhaseAbstract`; the current one is started with the global phase, updated every frame while it
//! runs, and freed when the phase ends. HAP groups watch the phase and the subphase as tokens, so
//! quests bind to a phase. The save file keeps the phase and subphase the player was in.
//!
//! # NAMS
//!
//! A mod adds subphases to a phase, or a phase of its own, through `[[phase]]`. `[[map]]` gives a
//! subphase its grids, and a `phase_data/p100/` folder in a mod is mounted only while that phase
//! runs.
//!
//! ```toml
//! [[phase]]
//! name = "pe02"
//! subphases = ["my_mod_intro", "my_mod_finale"]
//! ```

use std::ffi::CStr;
use std::marker::PhantomData;
use std::mem::{MaybeUninit, transmute_copy};
use std::ptr::{NonNull, from_ref};

use crate::bindings::BOOL;
use crate::bindings::UI::cPF::cPhaseAbstract;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    GetPhaseIndex, GlobalPhase_Copy, GlobalPhase_Group, GlobalPhase_IsInPhaseGroup,
    GlobalPhase_MatchesPhaseAndSubPhase, hasReachedSubPhase, isCurrentSubPhase, isSubPhaseInRange,
};
use crate::bindings::sys::GlobalPhase;
use crate::gameext::threads::Scene;
use crate::{AsCString, CCharArrayExt, CStrPtr, game_globals};

impl cPhaseAbstract {
    pub fn start(&mut self) {
        let global_phase = &mut game_globals().currentGlobalePhase;

        unsafe {
            let vtable = transmute_copy::<_, *const usize>(&self.vt);
            let final_start = *vtable
                .add(2)
                .cast::<extern "C" fn(&mut cPhaseAbstract, &mut GlobalPhase)>();

            final_start(self, global_phase);
        }
    }
}

impl GlobalPhase {
    /// Snapshot of the currently active phase.
    #[allow(deprecated)]
    pub fn current() -> Self {
        let mut result = MaybeUninit::<Self>::uninit();
        // SAFETY: `GlobalPhase_Copy` initializes every field of `result`.
        unsafe {
            GlobalPhase_Copy(
                result.as_mut_ptr(),
                game_globals().currentGlobalePhase.as_ptr(),
            );
            result.assume_init()
        }
    }

    /// Phase group (`0x100` = route A, `0x200` = route B, `0x300` = routes C/D).
    #[allow(deprecated)]
    pub fn group(&mut self) -> i32 {
        // SAFETY: `self` is a valid `GlobalPhase`.
        unsafe { GlobalPhase_Group(self) }
    }

    /// Whether this phase belongs to `phase_group`.
    #[allow(deprecated)]
    pub fn is_in_phase_group(&mut self, phase_group: i32) -> bool {
        // SAFETY: `self` is a valid `GlobalPhase`.
        unsafe { GlobalPhase_IsInPhaseGroup(self, phase_group) != 0 }
    }

    /// Whether the active subphase equals `subphase`.
    #[allow(deprecated)]
    pub fn is_current_subphase(&mut self, subphase: &CStr) -> bool {
        // SAFETY: `self` is valid and `subphase` is NUL-terminated.
        unsafe { isCurrentSubPhase(self, subphase.as_cptr()) }.get()
    }

    /// Whether this phase belongs to `phase` and its active subphase equals `subphase`.
    #[allow(deprecated)]
    pub fn matches_phase_and_subphase(&self, phase: i32, subphase: &CStr) -> bool {
        // SAFETY: `self` is valid, read by the callee, and `subphase` is NUL-terminated.
        unsafe {
            GlobalPhase_MatchesPhaseAndSubPhase(
                from_ref(self).cast_mut(),
                phase,
                subphase.as_cptr(),
            )
        }
        .get()
    }

    /// Whether the active subphase lies in `[start, end]`.
    #[allow(deprecated)]
    pub fn subphase_in_range(&mut self, start: &CStr, end: &CStr) -> bool {
        // SAFETY: `self` is valid and both strings are NUL-terminated.
        unsafe { isSubPhaseInRange(self, start.as_cptr(), end.as_cptr()) }.get()
    }

    /// Whether progression has reached `subphase`.
    #[allow(deprecated)]
    pub fn has_reached_subphase(&mut self, subphase: &CStr) -> bool {
        // SAFETY: `self` is valid and `subphase` is NUL-terminated.
        unsafe { hasReachedSubPhase(self, subphase.as_cptr(), BOOL::TRUE) }.get()
    }

    /// Returns whether the current phase has strictly passed `subphase` (exclusive).
    #[allow(deprecated)]
    pub fn has_passed_subphase(&mut self, subphase: &CStr) -> bool {
        // SAFETY: `self` is valid and `subphase` is NUL-terminated.
        unsafe { hasReachedSubPhase(self, subphase.as_cptr(), BOOL::FALSE) }.get()
    }

    /// Index of this phase's subphase within its phase group.
    pub fn subphase_index(&mut self) -> u32 {
        let group = self.group();
        let subphase = self.subPhase.to_str().unwrap_or_default().as_cstring();
        // SAFETY: `subphase` is NUL-terminated.
        unsafe { GetPhaseIndex(group, subphase.as_cptr()) }
    }
}

/// Read view of the active global phase, valid while the scene token is borrowed.
#[derive(Clone, Copy)]
pub struct PhaseRef<'t> {
    ptr: NonNull<GlobalPhase>,
    _token: PhantomData<&'t ()>,
}

impl<'t> PhaseRef<'t> {
    /// Borrows the currently active phase on the scene thread.
    pub fn current(_scene: &'t Scene<'_>) -> Self {
        Self {
            ptr: NonNull::from(&*game_globals().currentGlobalePhase),
            _token: PhantomData,
        }
    }

    fn phase(self) -> &'t GlobalPhase {
        // SAFETY: `&Scene` prevents concurrent mutation of `currentGlobalePhase` for `'t`.
        unsafe { self.ptr.as_ref() }
    }

    /// Phase group id (`0x100` = route A, `0x200` = route B, `0x300` = routes C/D).
    #[allow(deprecated)]
    pub fn group(self) -> i32 {
        // SAFETY: `GlobalPhase_Group` only reads `phaseGroup`.
        unsafe { GlobalPhase_Group(self.ptr.as_ptr()) }
    }

    /// Subphase label string.
    pub fn subphase_name(self) -> &'t str {
        self.phase().subPhase.to_str().unwrap_or_default()
    }

    /// Whether the active phase belongs to `phase_group`.
    #[allow(deprecated)]
    pub fn is_in_phase_group(self, phase_group: i32) -> bool {
        // SAFETY: `GlobalPhase_IsInPhaseGroup` only reads `phaseGroup`.
        unsafe { GlobalPhase_IsInPhaseGroup(self.ptr.as_ptr(), phase_group) != 0 }
    }

    /// Whether the active subphase equals `subphase`.
    #[allow(deprecated)]
    pub fn is_current_subphase(self, subphase: &CStr) -> bool {
        // SAFETY: `isCurrentSubPhase` only reads `crc` and `subphase` is NUL-terminated.
        unsafe { isCurrentSubPhase(self.ptr.as_ptr(), subphase.as_cptr()) }.get()
    }

    /// Whether the active subphase lies in `[start, end]`.
    #[allow(deprecated)]
    pub fn subphase_in_range(self, start: &CStr, end: &CStr) -> bool {
        // SAFETY: `isSubPhaseInRange` only reads `phaseGroup` and `subPhase`.
        unsafe { isSubPhaseInRange(self.ptr.as_ptr(), start.as_cptr(), end.as_cptr()) }.get()
    }

    /// Whether progression has reached `subphase`.
    #[allow(deprecated)]
    pub fn has_reached_subphase(self, subphase: &CStr) -> bool {
        // SAFETY: `hasReachedSubPhase` only reads `phaseGroup` and `subPhase`.
        unsafe { hasReachedSubPhase(self.ptr.as_ptr(), subphase.as_cptr(), BOOL::TRUE) }.get()
    }

    /// Index of the active subphase within its phase group.
    pub fn subphase_index(self) -> u32 {
        let group = self.group();
        let subphase = self.subphase_name().as_cstring();
        // SAFETY: `subphase` is NUL-terminated.
        unsafe { GetPhaseIndex(group, subphase.as_cptr()) }
    }

    /// Owned copy of the active global phase.
    #[allow(deprecated)]
    pub fn snapshot(self) -> GlobalPhase {
        let mut result = MaybeUninit::<GlobalPhase>::uninit();
        // SAFETY: `GlobalPhase_Copy` initializes every field of `result`.
        unsafe {
            GlobalPhase_Copy(result.as_mut_ptr(), self.ptr.as_ptr());
            result.assume_init()
        }
    }
}
