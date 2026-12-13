//! Pod program presses, casts and cooldowns of playable characters.

#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

use crate::bindings::BOOL;
use crate::bindings::Hw::SaveData::{EPod, EPodProgram};
use crate::bindings::app::Enums::AnimationState;
use crate::bindings::cModel::Behavior::{BAB::Pl0000::Pl0000, BehaviorFunnel};
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    Pl0000_CancelPodProgram, Pl0000_CancelPodProgramUntilRelease, Pl0000_IsPodProgramUnavailable,
    Pl0000_ReleasePodProgram, Pl0000_ShortenPodCooldowns, Pl0000_StartPodProgramCooldown,
    Pl0000_StopPodProgramChargeEffect, Pl0000_TryCastPodProgram,
};

/// Program cooldown of one pod; the pod is ready while the length is 0 or the time left is 0.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PodProgramCooldown {
    /// Length in seconds the cooldown was started with; it does not change while it runs.
    pub duration_secs: f32,
    /// Seconds left, counted down to 0.
    pub remaining_secs: f32,
}

impl Pl0000 {
    /// Program cooldown of `pod`, `None` for a pod outside the three; the time left counts down in seconds scaled by the character's time scale, twice as fast while the cooldown reduction runs, and only while the character is under player control, and the flight unit missile attack starts it as well as pod programs.
    pub fn pod_cooldown(&self, pod: EPod) -> Option<PodProgramCooldown> {
        self.pods_cooldown.get(usize::from(pod)).map(|cooldown| PodProgramCooldown {
            duration_secs: cooldown.duration,
            remaining_secs: cooldown.timer,
        })
    }

    /// Sets the seconds left, at least 0, on the program cooldown of `pod`; no-op for a pod outside the three, and a pod whose cooldown length is 0 stays ready whatever is left.
    pub fn set_pod_cooldown_remaining(&mut self, pod: EPod, seconds: f32) {
        if let Some(cooldown) = self.pods_cooldown.get_mut(usize::from(pod)) {
            cooldown.timer = seconds.max(0.0);
        }
    }

    /// Ends the program cooldown of all three pods, setting its length and the time left to 0.
    pub fn clear_pod_cooldowns(&mut self) {
        for cooldown in &mut self.pods_cooldown {
            cooldown.duration = 0.0;
            cooldown.timer = 0.0;
        }
    }

    /// Takes 0.25 seconds, down to 0, off the time left on every pod's program cooldown and on an unused fourth one; does nothing while the character's resource lock is not initialized.
    #[allow(deprecated)]
    pub fn shorten_pod_cooldowns(&mut self) {
        // SAFETY: `self` is a live `Pl0000`.
        unsafe { Pl0000_ShortenPodCooldowns(self) }
    }

    /// Starts the cooldown of `program` at `charge_level`, clamped to 0..=2, on the active pod, from level 1 also on the next pod and at level 2 on all three; it lasts the program's skill effect duration, half again as long at level 1 and twice as long at level 2, less the capped Fast Cooldown chip share, and the call also requests movement tutorial 12 and, unless `program` is the Scanner, counts one pod program use.
    #[allow(deprecated)]
    pub fn start_pod_program_cooldown(&mut self, program: EPodProgram, charge_level: i32) {
        // SAFETY: `self` is a live `Pl0000`.
        unsafe { Pl0000_StartPodProgramCooldown(self, program, charge_level.clamp(0, 2)) }
    }

    /// Whether a pod program was cast since the character last touched the ground, which makes pod programs unavailable; the cast states of all programs except Wave and the Scanner set it when the cast starts, also on the ground, and every update on the ground clears it, so it only lasts across updates in the air.
    pub fn pod_program_used_in_air(&self) -> bool {
        self.pod_program_used_in_air.get()
    }

    /// Sets or clears the one pod program per airtime lock; every update on the ground clears it again.
    pub fn set_pod_program_used_in_air(&mut self, used: bool) {
        self.pod_program_used_in_air = BOOL::from(used);
    }

    /// Whether a pod program press is latched; it stays set while the button is held, survives one update after the release and is then cleared, unless a cast, a cancel or a reset clears it first, and entering the generic cast state clears it.
    pub fn pod_program_requested(&self) -> bool {
        self.pod_program_requested.get()
    }

    /// Whether the latched pod program is charging and may be cast; a copy of the latched press taken each charge update, still set on the update the button is released, which is when the cast happens, covering the hold-to-scan phase for the Scanner, not refreshed on updates where the charge update exits early, and false while a released program still runs on the pod.
    pub fn is_charging_pod_program(&self) -> bool {
        self.pod_program_charging.get()
    }

    /// Program of the last pod program press, `None` before a press or once it is cleared; it is kept when the equipped program changes and after the cast, until the next press, a cancel, the hop to an empty pod after a cast, a release of the button before the cast, or a reset.
    pub fn requested_pod_program(&self) -> Option<EPodProgram> {
        let program = self.requested_pod_program;
        (i32::from(program) > 0).then_some(program)
    }

    /// Program the generic pod program cast state casts, copied from the requested program when that state is entered.
    pub fn cast_pod_program(&self) -> EPodProgram {
        self.cast_pod_program
    }

    /// Whether the pod program button is ignored until it is released, set when shooting starts while a program is held or when it is held while unavailable; cleared once the button is no longer held, for the Scanner also while it is held without shooting, and whenever pod program input is blocked by the pause, pod or player mode flags.
    pub fn pod_program_locked_until_release(&self) -> bool {
        self.pod_program_locked_until_release.get()
    }

    /// Whether the pod program charge effect is playing.
    pub fn pod_program_charge_effect_active(&self) -> bool {
        self.pod_program_charge_effect.is_active()
    }

    /// Whether pod programs cannot be cast now because one was cast in the air or the active pod's cooldown runs; it does not check whether a program is equipped, whether the pod is disabled, or the release lock.
    #[allow(deprecated)]
    pub fn is_pod_program_unavailable(&mut self) -> bool {
        // SAFETY: `self` is a live `Pl0000`.
        unsafe { Pl0000_IsPodProgramUnavailable(self) }.get()
    }

    /// Casts the charging pod program and returns true, or returns false with no change while the program is not charging, the button is held, the release lock is set, pod programs are unavailable, the program is no longer the one equipped on the active pod, or the character's state forbids it.
    #[allow(deprecated)]
    pub fn try_cast_pod_program(&mut self) -> bool {
        // SAFETY: `self` is a live `Pl0000`.
        unsafe { Pl0000_TryCastPodProgram(self) }.get()
    }

    /// Fires the program `pod` charges: clears the press, starts the cooldown at `pod`'s charge level, ends the program on `pod` and on the other pods running one, and enters `release_state`, which `None` leaves unchanged; does nothing, leaving the press set and starting no cooldown, when the active pod slot holds no pod.
    #[allow(deprecated)]
    pub fn release_pod_program(
        &mut self,
        pod: &mut BehaviorFunnel,
        release_state: Option<AnimationState>,
    ) {
        let release_state = release_state.unwrap_or(!AnimationState::Neutral);
        // SAFETY: `self` is a live `Pl0000` and `pod` a live `BehaviorFunnel`.
        unsafe { Pl0000_ReleasePodProgram(self, pod, release_state) }
    }

    /// Cancels the pod program press and ignores the button until it is released: stops the charge effect and clears the press when one is latched, then ends the running program, unless it is already ending, and resets the charge on all three pods.
    #[allow(deprecated)]
    pub fn cancel_pod_program_until_release(&mut self) {
        // SAFETY: `self` is a live `Pl0000`.
        unsafe { Pl0000_CancelPodProgramUntilRelease(self) }
    }

    /// Cancels the pod program press without blocking the button: stops the charge effect and clears the press when one is latched, then ends the running program, unless it is already ending, and resets the charge on all three pods.
    #[allow(deprecated)]
    pub fn cancel_pod_program(&mut self) {
        // SAFETY: `self` is a live `Pl0000`.
        unsafe { Pl0000_CancelPodProgram(self) }
    }

    /// Fades out the pod program charge effect and plays its end effect; no effect when the charge effect is no longer playing, and then its emitted mark stays set and blocks the next charge effect until a reset.
    #[allow(deprecated)]
    pub fn stop_pod_program_charge_effect(&mut self) {
        // SAFETY: `self` is a live `Pl0000`.
        unsafe { Pl0000_StopPodProgramChargeEffect(self) }
    }
}
