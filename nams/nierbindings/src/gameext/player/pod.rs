use std::ptr::null_mut;

use nams_sdk_derive::with_unchecked;

use crate::bindings::Hw::{SaveData::EPodProgram, cVec3};
use crate::bindings::cModel::Behavior::Funnel::{BehaviorPodLaser, FishingState, SubLaser};
use crate::bindings::cModel::Behavior::{BehaviorFunnel, Entity};
use crate::bindings::cModel::BehaviorEx::ExWeaponInfo;
use crate::bindings::cModel::DmgWkDamageType;
use crate::bindings::cModel::Entity::EntityHandle;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    BehaviorFunnel_EmitAppearEffectAndSnapToOwner, BehaviorFunnel_EmitDisappearEffect,
    BehaviorFunnel_FirePodLaser, BehaviorFunnel_GetBulletLaunchPosition,
    BehaviorFunnel_GetProgramChargeStepProgress, BehaviorFunnel_IsInPodGlideOrAirActionState,
    BehaviorFunnel_RequestMotionState, BehaviorFunnel_ResetChargeLv1,
    BehaviorFunnel_ResetChargeLv2, BehaviorFunnel_ResetFireCooldownOnPress,
    BehaviorFunnel_ResetFishingState, BehaviorFunnel_ResetProgram,
    BehaviorFunnel_ResetProgramCharge, BehaviorFunnel_ScheduleProgramEnd,
    BehaviorFunnel_SetActive, BehaviorFunnel_SetLockOnTarget, BehaviorFunnel_SetLookAtPoint,
    BehaviorFunnel_SetProgramCooldown, BehaviorFunnel_StartProgram,
    BehaviorFunnel_StopAllProgramLoopSounds, BehaviorFunnel_StopLaserChargeEffectAndSound,
    BehaviorPodLaser_SetDamageParam, BehaviorPodLaser_SetOriginEntityBone,
    BehaviorPodLaser_SetTargetEntityBone, BehaviorPodLaser_SetTargetWorldPos,
};
use crate::gameext::threads::Scene;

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
        self.flashLightIsActive.get()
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

    /// World-space target position tracked by the pod's look-at controller.
    pub fn look_at_target(&self) -> cVec3 {
        self.look_at_target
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

    /// Pod index (0 for Pod A, 1 for Pod B, 2 for Pod C).
    pub fn pod_index(&self) -> i32 {
        self.pod_index
    }

    /// Upgrade level index of this pod.
    pub fn level_index(&self) -> i32 {
        self.levelIndex
    }

    /// Handle of the entity this pod is locked onto.
    pub fn lockon_target(&self) -> EntityHandle {
        self.lockon_target
    }

    /// Whether a manual look-at point override is active.
    pub fn has_look_at_point(&self) -> bool {
        self.has_look_at_point.get()
    }

    /// Current world-space look-at point of the pod.
    pub fn look_at_point(&self) -> cVec3 {
        self.look_at_point
    }

    /// Current primary-fire charge level of the pod.
    pub fn fire_charge_level(&self) -> i32 {
        self.fire_charge_level
    }

    /// Shots remaining in the current fire burst.
    pub fn burst_shots_remaining(&self) -> i32 {
        self.burst_shots_remaining
    }

    /// Maximum shots in one fire burst.
    pub fn burst_shot_max(&self) -> i32 {
        self.burst_shot_max
    }

    /// Base damage of the currently executing pod program.
    pub fn program_damage(&self) -> i32 {
        self.program_damage
    }

    /// Damage scale multiplier of the currently executing pod program.
    pub fn program_damage_scale(&self) -> f32 {
        self.program_damage_scale
    }

    /// Remaining cooldown timer in seconds before the pod program can be reused.
    pub fn program_cooldown_timer(&self) -> f32 {
        self.program_cooldown_timer
    }

    /// Sets the remaining pod program cooldown timer in seconds, clamped at zero.
    pub fn set_program_cooldown_timer(&mut self, seconds: f32) {
        self.program_cooldown_timer = seconds.max(0.0);
    }

    /// Remaining active duration timer in seconds of the running pod program.
    pub fn program_duration_timer(&self) -> f32 {
        self.program_duration_timer
    }

    /// Target entity handle bound to the running pod program.
    pub fn program_target(&self) -> EntityHandle {
        self.program_target_entity
    }

    /// Handle of the active pod laser beam entity.
    pub fn pod_laser_handle(&self) -> EntityHandle {
        self.pod_laser_handle
    }

    /// Current length of the active pod laser beam in world units.
    pub fn laser_beam_length(&self) -> f32 {
        self.laser_beam_length
    }

    /// Handle of the pod's attached light entity.
    pub fn light_handle(&self) -> EntityHandle {
        self.handle_light
    }

    /// Whether the pod is busy performing a pod throw.
    pub fn is_pod_throw_busy(&self) -> bool {
        self.is_pod_throw_busy.get()
    }

    /// Whether this pod is currently fishing.
    pub fn is_fishing(&self) -> bool {
        self.is_fishing.get()
    }

    /// Current fishing state machine phase.
    pub fn fishing_state(&self) -> FishingState {
        self.fishing_state
    }

    /// Elapsed fishing phase timer in seconds.
    pub fn fishing_timer(&self) -> f32 {
        self.fishing_timer
    }

    /// Identifier of the active fishing area.
    pub fn fishing_area_id(&self) -> i32 {
        self.fishing_area_id
    }

    /// Rolled catch entry index for the current fishing cast.
    pub fn fishing_catch_index(&self) -> i32 {
        self.fishing_catch_index
    }

    /// Whether a fish or item is currently ready to reel in.
    pub fn is_fishing_catch_ready(&self) -> bool {
        self.fishing_catch_ready.get()
    }

    /// Handle of the spawned fishing catch entity.
    pub fn fishing_catch_entity(&self) -> EntityHandle {
        self.fishing_catch_entity
    }

    /// Target water position where the fishing line was cast.
    pub fn fishing_cast_target_pos(&self) -> cVec3 {
        self.fishing_cast_target_pos.into()
    }

    /// Whether a fishing bite event has been triggered for the current cast.
    pub fn fishing_bite_triggered(&self) -> bool {
        self.fishing_bite_triggered.get()
    }

    /// Remaining wait timer in seconds until the next fishing bite check.
    pub fn fishing_bite_wait_timer(&self) -> f32 {
        self.fishing_bite_wait_timer
    }

    /// Base world position of the fishing float before bobbing displacement.
    pub fn fishing_float_base_pos(&self) -> cVec3 {
        self.fishing_float_base_pos
    }

    /// Current fishing catch sub-state code.
    pub fn fishing_catch_state(&self) -> i32 {
        self.fishing_catch_state
    }

    /// Normalized bezier interpolation parameter along the fishing cast arc.
    pub fn fishing_bezier_t(&self) -> f32 {
        self.fishing_bezier_t
    }

    /// Whether the Scanner program has detected a nearby hidden target.
    pub fn scanner_has_target(&self) -> bool {
        self.scanner_has_target.get()
    }

    /// World position of the nearest Scanner target, or `None` when none is detected.
    pub fn scanner_nearest_target_pos(&self) -> Option<cVec3> {
        self.scanner_has_target()
            .then(|| self.scanner_nearest_target_pos.into())
    }

    /// Main weapon configuration extension of this pod.
    pub fn weapon_info_main(&self) -> &ExWeaponInfo {
        &self.ex_weapon_info_main
    }

    /// Sets or clears the pod's lock-on target; locks onto `target` for 30 seconds when neither laser nor hurricane timer is active and clears look-at overrides.
    #[allow(deprecated)]
    pub fn set_lock_on_target(&mut self, target: Option<&mut Entity>) {
        let target_ptr = target.map_or(null_mut(), |e| &raw mut *e);
        // SAFETY: `self` is a live `BehaviorFunnel` and `target_ptr` is null or a live `Entity`.
        unsafe { BehaviorFunnel_SetLockOnTarget(self, target_ptr) };
    }

    /// Enters laser fire state, initializes the beam and level-2 muzzle effects on the first tick, or advances `laser_fire_elapsed` while already fired.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn fire_pod_laser(&mut self, _scene: &mut Scene<'_>) {
        // SAFETY: `self` is a live `BehaviorFunnel` on the scene thread; the callee updates laser state and emits VFX/SFX.
        unsafe { BehaviorFunnel_FirePodLaser(self) };
    }

    /// Stops the pod laser charge loop effect and sound when active.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn stop_laser_charge(&mut self, _scene: &mut Scene<'_>) {
        // SAFETY: `self` is a live `BehaviorFunnel` on the scene thread; the callee fades out charge VFX and stops SFX.
        unsafe { BehaviorFunnel_StopLaserChargeEffectAndSound(self) };
    }

    /// Clears pod fire cooldown when a fire press occurs within the current weapon wait threshold.
    #[allow(deprecated)]
    pub fn reset_fire_cooldown_on_press(&mut self) {
        // SAFETY: `self` is a live `BehaviorFunnel`; the callee only reads weapon info and resets `fire_cooldown`.
        unsafe { BehaviorFunnel_ResetFireCooldownOnPress(self) };
    }

    /// Whether the pod is in a glide or mid-air pod action motion state.
    #[allow(deprecated)]
    pub fn is_in_glide_or_air_action(&self) -> bool {
        // SAFETY: `self` is a live `BehaviorFunnel` and the callee only reads motion state fields.
        unsafe { BehaviorFunnel_IsInPodGlideOrAirActionState((&raw const *self).cast_mut()) }.get()
    }

    /// Emits the pod appear effect, snaps the pod to its owner's follow offset, and updates skeleton and collision.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn emit_appear_effect(&mut self, _scene: &mut Scene<'_>) {
        // SAFETY: `self` is a live `BehaviorFunnel` on the scene thread; the callee snaps transform and emits VFX.
        unsafe { BehaviorFunnel_EmitAppearEffectAndSnapToOwner(self) };
    }

    /// Emits the pod disappear effect and arms the short disappear timer.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn emit_disappear_effect(&mut self, _scene: &mut Scene<'_>) {
        // SAFETY: `self` is a live `BehaviorFunnel` on the scene thread; the callee emits VFX and sets timer.
        unsafe { BehaviorFunnel_EmitDisappearEffect(self) };
    }

    /// Sets whether this pod is currently active.
    #[allow(deprecated)]
    pub fn set_active(&mut self, active: bool) {
        unsafe { BehaviorFunnel_SetActive(self, i32::from(active)) };
    }

    /// Sets the pod program cooldown from `base_cooldown` reduced by fraction `cooldown_reduction`, honouring instant-cooldown scene flags.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn set_program_cooldown(
        &mut self,
        _scene: &Scene<'_>,
        cooldown_reduction: f32,
        base_cooldown: f32,
    ) {
        if !cooldown_reduction.is_finite() || !base_cooldown.is_finite() {
            return;
        }
        // SAFETY: caller upholds the scene-thread invariant for reading global cooldown flags.
        unsafe { BehaviorFunnel_SetProgramCooldown(self, cooldown_reduction, base_cooldown) };
    }

    /// Requests pod motion state `state` with a 0.2-second hold timer when its priority meets or exceeds the current request.
    #[allow(deprecated)]
    pub fn request_motion_state(&mut self, state: i32) {
        unsafe { BehaviorFunnel_RequestMotionState(self, state) };
    }

    /// Stops all active pod program loop sounds on this pod and its owner and clears their tracking flags.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn stop_all_program_loop_sounds(&mut self, _scene: &mut Scene<'_>) {
        // SAFETY: caller upholds the scene-thread invariant for resolving the owner handle and stopping audio.
        unsafe { BehaviorFunnel_StopAllProgramLoopSounds(self) };
    }
}

impl SubLaser {
    /// Whether this sub-laser beam is currently active.
    pub fn is_active(&self) -> bool {
        self.active.get()
    }

    /// Configured active duration of this sub-laser beam.
    pub fn duration(&self) -> f32 {
        self.duration
    }

    /// Local offset from the emitter origin to the beam start point.
    pub fn emitter_local_offset(&self) -> cVec3 {
        self.emitter_local_offset
    }

    /// Entity handle of the primary beam bullet, or `None` when unset.
    pub fn beam_bullet_handle(&self) -> Option<EntityHandle> {
        self.beam_bullet_handle
            .is_some()
            .then_some(self.beam_bullet_handle)
    }

    /// Entity handle of the secondary laser bullet, or `None` when unset.
    pub fn laser_bullet_handle(&self) -> Option<EntityHandle> {
        self.laser_bullet_handle
            .is_some()
            .then_some(self.laser_bullet_handle)
    }

    /// Entity handle of the target tracked by this sub-laser, or `None` when unset.
    pub fn target_handle(&self) -> Option<EntityHandle> {
        self.target_handle.is_some().then_some(self.target_handle)
    }

    /// Damage dealt per hit by this sub-laser.
    pub fn damage(&self) -> i32 {
        self.damage
    }

    /// Current beam length in world units.
    pub fn beam_length(&self) -> f32 {
        self.beam_length
    }

    /// World-space direction vector of the active beam.
    pub fn beam_dir(&self) -> cVec3 {
        self.beam_dir
    }

    /// World-space origin of the active beam.
    pub fn beam_origin(&self) -> cVec3 {
        self.beam_origin
    }

    /// Whether a muzzle flash bullet is spawned on activation.
    pub fn spawns_muzzle_flash_bullet(&self) -> bool {
        self.spawn_muzzle_flash_bullet.get()
    }

    /// Whether the secondary laser bullet is active.
    pub fn is_laser_bullet_active(&self) -> bool {
        self.laser_bullet_active.get()
    }

    /// Current chain bounce count reached by this sub-laser.
    pub fn cur_chain_count(&self) -> i32 {
        self.cur_chain_count
    }

    /// Maximum chain bounce count allowed for this sub-laser.
    pub fn max_chain_count(&self) -> i32 {
        self.max_chain_count
    }
}

impl BehaviorPodLaser {
    /// Owner entity handle that fired this pod laser, or `None` when unset.
    pub fn owner_handle(&self) -> Option<EntityHandle> {
        self.owner_entity_handle
            .is_some()
            .then_some(self.owner_entity_handle)
    }

    /// Damage classification applied by hits from this pod laser.
    pub fn damage_type(&self) -> DmgWkDamageType {
        self.damage_type
    }

    /// Hit type bitmask configured on this pod laser.
    pub fn hit_types(&self) -> i32 {
        self.hit_types
    }

    /// Secondary hit flag bitmask applied to this laser's hit volume.
    pub fn hit_other2_flags(&self) -> u32 {
        self.hit_other2_flags
    }

    /// Base damage parameter configured on this pod laser.
    pub fn damage_param(&self) -> i32 {
        self.damage_param
    }

    /// Hit volume scale multiplier of this pod laser.
    pub fn hit_scale(&self) -> f32 {
        self.hit_scale
    }

    /// Radius of the active laser beam capsule in world units.
    pub fn beam_radius(&self) -> f32 {
        self.beam_radius
    }

    /// Remaining timer for the current beam phase.
    pub fn phase_timer(&self) -> f32 {
        self.phase_timer
    }

    /// Whether this pod laser's damage hitbox is currently active.
    pub fn is_hitbox_active(&self) -> bool {
        self.hitbox_active.get()
    }

    /// Entity handle anchoring the beam origin, or `None` when detached.
    pub fn origin_entity(&self) -> Option<EntityHandle> {
        self.origin_entity_handle
            .is_some()
            .then_some(self.origin_entity_handle)
    }

    /// Bone index anchoring the beam origin on `origin_entity`.
    pub fn origin_bone_id(&self) -> i32 {
        self.origin_bone_id
    }

    /// Local offset from the beam origin anchor bone.
    pub fn origin_local_offset(&self) -> cVec3 {
        self.origin_local_offset
    }

    /// Entity handle anchoring the beam target endpoint, or `None` when aiming at a world point.
    pub fn target_entity(&self) -> Option<EntityHandle> {
        self.target_entity_handle
            .is_some()
            .then_some(self.target_entity_handle)
    }

    /// Bone index anchoring the beam target endpoint on `target_entity`.
    pub fn target_bone_id(&self) -> i32 {
        self.target_bone_id
    }

    /// World target position or target bone local offset of the beam endpoint.
    pub fn target_pos_or_offset(&self) -> cVec3 {
        self.target_pos_or_offset
    }

    /// Smoothed world-space target endpoint currently tracked by the beam.
    pub fn smoothed_target_pos(&self) -> cVec3 {
        self.smoothed_target_pos
    }

    /// Sets the laser beam damage parameter.
    #[allow(deprecated)]
    pub fn set_damage_param(&mut self, damage_param: u32) {
        // SAFETY: `self` is a live `BehaviorPodLaser`, exclusively borrowed for the call.
        unsafe { BehaviorPodLaser_SetDamageParam(self, damage_param) };
    }

    /// Anchors the laser beam origin to `bone_id` on `entity` with local `offset`, ignoring non-finite offsets.
    #[allow(deprecated)]
    pub fn set_origin_entity_bone(
        &mut self,
        entity: &mut Entity,
        bone_id: i32,
        mut offset: cVec3,
    ) {
        if !offset.is_finite() {
            return;
        }
        // SAFETY: `self`, `entity`, and `offset` are valid locals for the anchor setter.
        unsafe { BehaviorPodLaser_SetOriginEntityBone(self, entity, bone_id, &mut offset) };
    }

    /// Anchors the laser beam target endpoint to `bone_id` on `entity` with local `offset`, ignoring non-finite offsets.
    #[allow(deprecated)]
    pub fn set_target_entity_bone(
        &mut self,
        entity: &mut Entity,
        bone_id: i32,
        mut offset: cVec3,
    ) {
        if !offset.is_finite() {
            return;
        }
        // SAFETY: `self`, `entity`, and `offset` are valid locals for the anchor setter.
        unsafe { BehaviorPodLaser_SetTargetEntityBone(self, entity, bone_id, &mut offset) };
    }

    /// Detaches any target entity and aims the laser endpoint at `world_pos`, ignoring non-finite positions.
    #[allow(deprecated)]
    pub fn set_target_world_pos(&mut self, mut world_pos: cVec3) {
        if !world_pos.is_finite() {
            return;
        }
        // SAFETY: `self` and `world_pos` are valid locals for the target position setter.
        unsafe { BehaviorPodLaser_SetTargetWorldPos(self, &mut world_pos) };
    }
}
