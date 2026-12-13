use crate::bindings::Hw::{SaveData::EPodProgram, cVec3};
use crate::bindings::cModel::Behavior::BehaviorFunnel;
use crate::bindings::cModel::Entity::EntityHandle;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    BehaviorFunnel_GetBulletLaunchPosition, BehaviorFunnel_GetProgramChargeStepProgress,
    BehaviorFunnel_ResetChargeLv1, BehaviorFunnel_ResetChargeLv2, BehaviorFunnel_ResetFishingState,
    BehaviorFunnel_ResetProgram, BehaviorFunnel_ResetProgramCharge,
    BehaviorFunnel_ScheduleProgramEnd, BehaviorFunnel_SetLookAtPoint, BehaviorFunnel_StartProgram,
};

impl BehaviorFunnel {
    /// Handle of the character the pod belongs to.
    pub fn owner_handle(&self) -> EntityHandle {
        self.owner
    }

    /// The pod program this pod runs, set when a program starts; after a reset it holds the raw value -1, which is no listed program.
    pub fn program(&self) -> EPodProgram {
        self.pod_program
    }

    /// Whether this pod's flashlight is on; the owner character switches it together with its own record.
    pub fn flashlight_enabled(&self) -> bool {
        self.flashLightIsActive > 0
    }

    /// World position the pod's shots start from: the bone its current weapon info entry names, the origin of its model matrix when the entry names no bone, or the pod's position when there is no entry or the bone is missing.
    #[allow(deprecated)]
    pub fn bullet_launch_position(&mut self) -> cVec3 {
        let mut position = cVec3::new(0.0, 0.0, 0.0);
        unsafe { BehaviorFunnel_GetBulletLaunchPosition(self, &mut position) };
        position
    }

    /// Moves the pod to `pos` and refreshes its skeleton and collision; call from `on_after_behavior_post_update` so pod follow in `vPostUpdate` does not overwrite it, while keeping aiming and firing active (unlike `stop_at`).
    pub fn move_to(&mut self, pos: cVec3) {
        self.set_pos(pos);
        self.update_physics();
    }

    #[allow(deprecated)]
    pub fn set_look_at_point(&mut self, mut point: cVec3) {
        unsafe { BehaviorFunnel_SetLookAtPoint(self, &mut point) }
    }

    /// Ends the pod's fishing: clears its fishing flag and fishing state and fades out one of its particle effects.
    #[allow(deprecated)]
    pub fn reset_fishing(&mut self) {
        unsafe { BehaviorFunnel_ResetFishingState(self) }
    }

    /// Accumulated level-1 charge time in seconds.
    pub fn charge_lv1_timer(&self) -> f32 {
        self.charge_lv1_timer
    }

    /// Accumulated level-2 charge time in seconds.
    pub fn charge_lv2_timer(&self) -> f32 {
        self.charge_lv2_timer
    }

    /// Resets both pod fire charge timers and stops active charge loop sounds.
    #[allow(deprecated)]
    pub fn clear_charge(&mut self) {
        // SAFETY: `self` is a live `BehaviorFunnel` borrowed mutably for both calls.
        unsafe {
            BehaviorFunnel_ResetChargeLv1(self);
            BehaviorFunnel_ResetChargeLv2(self);
        }
    }

    /// Index of this pod in the running program: 0 for the charging pod, 1 or 2 for extra pods.
    pub fn program_slot(&self) -> i32 {
        self.program_slot
    }

    /// Whether the running program has entered its end sequence.
    pub fn program_ending(&self) -> bool {
        self.program_ending.get()
    }

    /// Time in seconds until the running program enters its end sequence, 0 when none is pending.
    pub fn program_end_delay(&self) -> f32 {
        self.program_end_delay
    }

    /// Program charge level reached so far, from 0 to 2.
    pub fn program_charge_level(&self) -> i32 {
        self.program_charge_level
    }

    /// Program charge level at which the charge progress reads 1.
    pub fn program_charge_max_level(&self) -> i32 {
        self.program_charge_max_level
    }

    /// Time in seconds charged toward the next program charge level.
    pub fn program_charge_timer(&self) -> f32 {
        self.program_charge_timer
    }

    /// Charge time in seconds needed per program charge level.
    pub fn program_charge_step_time(&self) -> f32 {
        self.program_charge_step_time
    }

    /// Charge progress toward the next program charge level as a fraction, 1 at the maximum level.
    #[allow(deprecated)]
    pub fn program_charge_progress(&mut self) -> f32 {
        // SAFETY: `self` is a live `BehaviorFunnel`.
        unsafe { BehaviorFunnel_GetProgramChargeStepProgress(self) }
    }

    /// Resets the program charge: level and timer return to 0 and the step time to 2 seconds.
    #[allow(deprecated)]
    pub fn reset_program_charge(&mut self) {
        // SAFETY: `self` is a live `BehaviorFunnel`.
        unsafe { BehaviorFunnel_ResetProgramCharge(self) }
    }

    /// Ends any running program, then starts `program` at pod index `slot`, clamped to 0..=2.
    #[allow(deprecated)]
    pub fn start_program(&mut self, program: EPodProgram, slot: i32) {
        // SAFETY: `self` is a live `BehaviorFunnel`.
        unsafe { BehaviorFunnel_StartProgram(self, program, slot.clamp(0, 2)) }
    }

    /// Ends the running program at once and removes the effects and entities it spawned.
    #[allow(deprecated)]
    pub fn reset_program(&mut self) {
        // SAFETY: `self` is a live `BehaviorFunnel`.
        unsafe { BehaviorFunnel_ResetProgram(self) }
    }

    /// Requests the end of the running program: at once, or after a delay of up to 0.67 seconds.
    #[allow(deprecated)]
    pub fn schedule_program_end(&mut self) {
        // SAFETY: `self` is a live `BehaviorFunnel`.
        unsafe { BehaviorFunnel_ScheduleProgramEnd(self) }
    }
}
