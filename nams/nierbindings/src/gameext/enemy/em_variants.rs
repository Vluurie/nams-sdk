//! Safe accessors for specialized enemy and encounter actor subtypes.

#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

use crate::bindings::Hw::cVec3;
use crate::bindings::cModel::Behavior::BAB::EndRollEnemy;
use crate::bindings::cModel::Behavior::EmBase::{
    Em0010, Em0040, Em0120, Em1000, Em1010, Em1050, Em1090, Em7000,
};
use crate::bindings::cModel::Entity::EntityHandle;

impl Em0040 {
    /// Maximum hit points configured for each destructible shield part.
    pub fn shield_hp_max(&self) -> i32 {
        self.shield_hp_max
    }

    /// Remaining hit points of the three destructible shield parts.
    pub fn shield_part_hp(&self) -> [i32; 3] {
        self.shield_part_hp
    }

    /// Whether upper-body yaw tracking is currently moving.
    pub fn is_moving_upper_body(&self) -> bool {
        self.is_moving_upper_body.get()
    }

    /// Current upper-body yaw offset in radians.
    pub fn upper_body_yaw_rad(&self) -> f32 {
        self.upper_body_yaw_rad
    }

    /// Current head retraction state index.
    pub fn head_retract_state(&self) -> i32 {
        self.head_retract_state
    }

    /// Whether head extension has been requested.
    pub fn is_head_extend_requested(&self) -> bool {
        self.head_extend_requested.get()
    }

    /// Non-zero entity handles of sub-entities tracked by this enemy.
    pub fn sub_handles(&self) -> impl Iterator<Item = EntityHandle> + '_ {
        self.sub_handles
            .iter()
            .copied()
            .filter(|handle| handle.is_some())
    }
}

impl Em0120 {
    /// Remaining hit points of the thirty destructible armor and weapon parts.
    pub fn part_hp(&self) -> &[i32; 30] {
        &self.part_hp
    }

    /// Whether destructible part `index` (`0..30`) is broken, or `None` when out of range.
    pub fn is_part_broken(&self, index: usize) -> Option<bool> {
        self.part_broken.get(index).map(|flag| flag.get())
    }

    /// Number of destructible parts currently marked broken.
    pub fn broken_part_count(&self) -> usize {
        self.part_broken.iter().filter(|flag| flag.get()).count()
    }

    /// Current spawn hatch state index.
    pub fn spawn_hatch_state(&self) -> i32 {
        self.spawn_hatch_state
    }

    /// Whether the turret hatch is open.
    pub fn is_turret_hatch_opened(&self) -> bool {
        self.turret_hatch_opened.get()
    }

    /// Whether the part damage alert state is active.
    pub fn is_part_damage_alert_active(&self) -> bool {
        self.part_damage_alert_active.get()
    }

    /// Whether gun attack aiming is active.
    pub fn is_gun_attack_aim_active(&self) -> bool {
        self.gun_attack_aim_active.get()
    }

    /// Whether outer laser aiming is active.
    pub fn is_laser_outer_aim_active(&self) -> bool {
        self.laser_outer_aim_active.get()
    }

    /// Whether inner laser aiming is active.
    pub fn is_laser_inner_aim_active(&self) -> bool {
        self.laser_inner_aim_active.get()
    }

    /// Remaining cooldown timer before the next turret shot.
    pub fn turret_shot_cooldown(&self) -> f32 {
        self.turret_shot_cooldown
    }

    /// Remaining cooldown timer before the next laser attack.
    pub fn laser_attack_cooldown(&self) -> f32 {
        self.laser_attack_cooldown
    }

    /// Number of turret shots fired in the current cycle.
    pub fn turret_shot_counter(&self) -> i32 {
        self.turret_shot_counter
    }
}

impl Em1000 {
    /// First track endpoint world position.
    pub fn track_point_a(&self) -> cVec3 {
        self.track_point_a
    }

    /// Second track endpoint world position.
    pub fn track_point_b(&self) -> cVec3 {
        self.track_point_b
    }

    /// Active track side index.
    pub fn track_side(&self) -> i32 {
        self.track_side
    }

    /// Active cooperative combat state index.
    pub fn coop_combat_state(&self) -> i32 {
        self.coop_combat_state
    }

    /// Elapsed saw spin attack timer.
    pub fn saw_spin_timer(&self) -> f32 {
        self.saw_spin_timer
    }

    /// Configured duration of the saw spin attack.
    pub fn saw_spin_duration(&self) -> f32 {
        self.saw_spin_duration
    }

    /// Whether the partner encounter phase has been triggered.
    pub fn is_partner_phase_triggered(&self) -> bool {
        self.partner_phase_triggered.get()
    }

    /// Whether the self-destruct sequence has been triggered.
    pub fn is_self_destruct_triggered(&self) -> bool {
        self.self_destruct_triggered.get()
    }

    /// Elapsed timer of the self-destruct sequence.
    pub fn self_destruct_timer(&self) -> f32 {
        self.self_destruct_timer
    }

    /// Configured duration of the self-destruct sequence.
    pub fn self_destruct_duration(&self) -> f32 {
        self.self_destruct_duration
    }
}

impl Em1010 {
    /// Linked sub-entity handle, or `None` when unset.
    pub fn sub_handle(&self) -> Option<EntityHandle> {
        self.sub_handle.is_some().then_some(self.sub_handle)
    }

    /// Accumulated hit stagger counter.
    pub fn hit_stagger_accumulator(&self) -> i32 {
        self.hit_stagger_accumulator
    }

    /// Remaining timer on the finisher attack phase.
    pub fn finisher_attack_timer(&self) -> f32 {
        self.finisher_attack_timer
    }

    /// Whether the aura visual effect is currently active.
    pub fn is_aura_fx_active(&self) -> bool {
        self.aura_fx_active.get()
    }

    /// Whether battle music has started for this encounter.
    pub fn is_battle_bgm_started(&self) -> bool {
        self.battle_bgm_started.get()
    }

    /// Whether battle music has ended for this encounter.
    pub fn is_battle_bgm_ended(&self) -> bool {
        self.battle_bgm_ended.get()
    }
}

impl EndRollEnemy {
    /// Target formation world position tracked by this actor.
    pub fn formation_target_pos(&self) -> cVec3 {
        self.formation_target_pos
    }

    /// Home anchor world position of this actor.
    pub fn anchor_home_pos(&self) -> cVec3 {
        self.anchor_home_pos
    }

    /// Difficulty tier index assigned to this actor.
    pub fn difficulty_tier(&self) -> i32 {
        self.difficulty_tier
    }

    /// Whether battle behavior has started on this actor.
    pub fn is_battle_started(&self) -> bool {
        self.battle_started.get()
    }

    /// Remaining timer in the current behavior state.
    pub fn state_timer(&self) -> f32 {
        self.state_timer
    }

    /// Number of shots fired in the current burst.
    pub fn burst_shot_count(&self) -> i32 {
        self.burst_shot_count
    }

    /// Remaining active firing timer.
    pub fn fire_active_timer(&self) -> f32 {
        self.fire_active_timer
    }

    /// Remaining pause timer between firing bursts.
    pub fn fire_pause_timer(&self) -> f32 {
        self.fire_pause_timer
    }
}

impl Em0010 {
    /// Linked companion entity handle, or `None` when unset.
    pub fn companion_handle(&self) -> Option<EntityHandle> {
        self.companion_handle
            .is_some()
            .then_some(self.companion_handle)
    }

    /// Equipped weapon entity handle, or `None` when unset.
    pub fn weapon_handle(&self) -> Option<EntityHandle> {
        self.weapon_handle.is_some().then_some(self.weapon_handle)
    }

    /// Configured duration of the scripted update timer.
    pub fn update_timer_duration(&self) -> f32 {
        self.update_timer_duration
    }

    /// Remaining time on the scripted update timer.
    pub fn update_timer_remaining(&self) -> f32 {
        self.update_timer_remaining
    }

    /// World position used when restarting the player for this encounter.
    pub fn restart_player_pos(&self) -> cVec3 {
        self.restart_player_pos
    }

    /// Player yaw angle in degrees used when restarting this encounter.
    pub fn restart_player_angle_deg(&self) -> f32 {
        self.restart_player_angle_deg
    }

    /// Bitmask of buddy availability flags tracked by this encounter.
    pub fn buddy_availability_flags(&self) -> u32 {
        self.buddyAvailabilityFlags
    }
}

impl Em1050 {
    /// Bitmask of currently active weapon slots.
    pub fn active_weapon_bitmask(&self) -> u32 {
        self.active_weapon_bitmask
    }

    /// Active primary weapon slot index.
    pub fn active_weapon_slot_index(&self) -> i32 {
        self.active_weapon_slot_index
    }

    /// Active secondary weapon slot index.
    pub fn sub_weapon_slot_index(&self) -> i32 {
        self.sub_weapon_slot_index
    }

    /// Attached pod entity handle, or `None` when unset.
    pub fn pod_handle(&self) -> Option<EntityHandle> {
        self.pod_handle.is_some().then_some(self.pod_handle)
    }

    /// Mount target entity handle, or `None` when unset.
    pub fn mount_target_handle(&self) -> Option<EntityHandle> {
        self.mount_target_handle
            .is_some()
            .then_some(self.mount_target_handle)
    }

    /// Attached head hair part entity handle, or `None` when unset.
    pub fn head_hair_part_handle(&self) -> Option<EntityHandle> {
        self.head_hair_part_handle
            .is_some()
            .then_some(self.head_hair_part_handle)
    }

    /// Non-zero entity handles of the four equipped weapons.
    pub fn weapon_handles(&self) -> impl Iterator<Item = EntityHandle> + '_ {
        self.weapon_handles
            .iter()
            .copied()
            .filter(|handle| handle.is_some())
    }

    /// Current pod fire state index.
    pub fn pod_fire_state(&self) -> i32 {
        self.pod_fire_state
    }

    /// Remaining timer before the next attack attempt.
    pub fn try_attack_timer(&self) -> f32 {
        self.try_attack_timer
    }

    /// Whether continuous super-armor is active on this android enemy.
    pub fn is_keep_super_armor_active(&self) -> bool {
        self.keep_super_armor_active.get()
    }

    /// Whether lethal death immunity is active on this android enemy.
    pub fn is_death_immune(&self) -> bool {
        self.is_em1074_death_immune.get()
    }
}

impl Em1090 {
    /// Linked `Em1050` partner handle, or `None` when unset.
    pub fn partner_handle(&self) -> Option<EntityHandle> {
        self.em1050_partner_handle
            .is_some()
            .then_some(self.em1050_partner_handle)
    }

    /// Whether direct attack behavior is enabled.
    pub fn is_direct_attack_enabled(&self) -> bool {
        self.direct_attack_enabled.get()
    }

    /// Whether combat actions are suppressed by an active event.
    pub fn is_event_suppressed(&self) -> bool {
        self.is_event_suppressed.get()
    }

    /// Target world position for wandering movement.
    pub fn wander_target_pos(&self) -> cVec3 {
        self.wander_target_pos
    }

    /// Remaining timer before picking a new wander target.
    pub fn wander_retarget_timer(&self) -> f32 {
        self.wander_retarget_timer
    }

    /// Non-zero handles of active bullets tracked by this unit.
    pub fn bullet_handles(&self) -> impl Iterator<Item = EntityHandle> + '_ {
        self.bullet_handles
            .iter()
            .copied()
            .filter(|handle| handle.is_some())
    }
}

impl Em7000 {
    /// Remaining cooldown timer before another warp maneuver.
    pub fn warp_cooldown_timer(&self) -> f32 {
        self.warp_cooldown_timer
    }

    /// Strafe target entity handle, or `None` when unset.
    pub fn strafe_target_handle(&self) -> Option<EntityHandle> {
        self.strafe_target_handle
            .is_some()
            .then_some(self.strafe_target_handle)
    }

    /// Whether warp visual effects are currently active.
    pub fn is_warp_fx_active(&self) -> bool {
        self.is_warp_fx_active.get()
    }

    /// Whether secondary warp mode B is active.
    pub fn is_warp_mode_b(&self) -> bool {
        self.is_warp_mode_b.get()
    }
}
