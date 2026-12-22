//! Attack combo chains and the air attack limits of playable characters.

#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

use std::ptr::from_ref;

use nams_sdk_derive::with_unchecked;

use crate::CCharArrayExt;
use crate::bindings::BOOL;
use crate::bindings::Hw::cVec3;
use crate::bindings::Math::cVec4;
use crate::bindings::app::Enums::LimitAction;
use crate::bindings::cModel::Behavior::BAB::Pl0000::Pl0000;
use crate::bindings::cModel::Behavior::BAB::Player::BehaviorMode;
use crate::bindings::cModel::Behavior::BehaviorFishingArea;
use crate::bindings::cModel::BehaviorEx::{
    ExAtkCombo, ExAtkComboFlags0, ExAtkComboFlags1, ExAtkComboFlags2, ExAtkComboInnerStruct,
};
use crate::bindings::cModel::DmgWkDamageType;
use crate::bindings::cModel::Entity::EntityHandle;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    BehaviorFishingArea_GetCastDirection, ExAtkCombo_Advance, ExAtkCombo_BranchAnyInput,
    ExAtkCombo_BranchBatting, ExAtkCombo_BranchHit, ExAtkCombo_BranchLand, ExAtkCombo_BranchNear,
    ExAtkCombo_BranchOff, ExAtkCombo_BranchOn, ExAtkCombo_BranchRapid, ExAtkCombo_BranchRapidOnce,
    ExAtkCombo_BranchScrHit, ExAtkCombo_BranchTrig, ExAtkCombo_IsLooping, ExAtkCombo_NextPart,
    ExAtkCombo_PreviewAdvance, ExAtkCombo_Reset, ExAtkCombo_SetComboState, ExAtkCombo_SetTrigFlag,
    ExAtkCombo_TickResetTimer, ExAtkCombo_TickTimeLimit, ExAtkCombo_UpdateRapidInput,
    Pl0000_AssembleMeshes, Pl0000_CalcAttackMultiplier, Pl0000_CalcRangedAttackMultiplier,
    Pl0000_ClearInputBuffersAndSetInteractionCooldown, Pl0000_DestroyEquippedWeaponEntities,
    Pl0000_GetFishingAreaCastDirection, Pl0000_GetPodFireRay, Pl0000_HandleAccessorySpawning,
    Pl0000_HasActiveAttackHit, Pl0000_HasDoneTutorialAction, Pl0000_HasLimitAction,
    Pl0000_HideShowEyemaskAdamGlassesEquipped, Pl0000_IsEquippedCombatBracer,
    Pl0000_IsEquippedSmallSword, Pl0000_IsEquippedSpear, Pl0000_IsInHitOrKnockdownStateRange,
    Pl0000_IsPodShootLockedUntilRelease, Pl0000_RespawnPods, Pl0000_SetDressModuleState,
    Pl0000_ShouldShowGunCursor, Pl0000_SpawnAllWeapons, Pl0000_SpawnFlightUnitOnPlayer,
    Pl0000_clearControlHacked, Pl0000_endA2Break, Pl0000_endControlHackNoBomb,
    Pl0000_isRoboOilFull, Pl0000_offCameraShakeEff, Pl0000_set2BBreak,
    Pl0000_set_combat_combat_active,
};
use crate::gameext::threads::Scene;

/// Input that starts or continues an attack chain.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ComboInput {
    /// Light attack.
    Light,
    /// Light attack, alternate variant.
    LightAlt,
    /// Heavy attack.
    Heavy,
    /// Heavy attack, alternate variant.
    HeavyAlt,
    /// Shoot, sent by enemies.
    Shoot,
}

impl ComboInput {
    fn from_raw(raw: i32) -> Option<Self> {
        match raw {
            0 => Some(Self::Light),
            1 => Some(Self::LightAlt),
            2 => Some(Self::Heavy),
            3 => Some(Self::HeavyAlt),
            4 => Some(Self::Shoot),
            _ => None,
        }
    }

    fn raw(self) -> i32 {
        match self {
            Self::Light => 0,
            Self::LightAlt => 1,
            Self::Heavy => 2,
            Self::HeavyAlt => 3,
            Self::Shoot => 4,
        }
    }
}

impl ExAtkCombo {
    /// Key the moveset table is searched with: a marker bit and a 2-bit input per step in the low 24 bits, context bits in the top byte, of which only bit 31 (air chain) and bit 28 (two-weapon chain) are read.
    pub fn combo_key(&self) -> u32 {
        self.combo_key
    }

    /// Whether the running chain is an air chain, which locks light air attacks when it ends or reaches its limit off the ground.
    pub fn is_aerial(&self) -> bool {
        (self.combo_key & 0x8000_0000) != 0
    }

    /// Number of attacks in the running chain; the chain restarts once it reaches the weapon's light or heavy combo limit.
    pub fn combo_length(&self) -> i32 {
        self.combo_length
    }

    /// Index from 0 of the attack playing in the chain; after `set_state` it equals the seeded length until the next `advance`, and copying a chain to the other weapon of a set leaves it out.
    pub fn combo_step(&self) -> i32 {
        self.combo_step
    }

    /// Input the last successful `advance` matched with, which can be the plain form of an alternate input; kept across `reset`, `None` for an unknown value.
    pub fn attack_input(&self) -> Option<ComboInput> {
        ComboInput::from_raw(self.attack_input)
    }

    /// Index of the playing part of the step's attack, 0..=15 after a successful step; a failed step can leave 16 or a negative value.
    pub fn part_index(&self) -> i32 {
        self.part_index
    }

    /// Whether the playing attack is in its first part, so a fresh press and not a follow-up part.
    pub fn is_first_part(&self) -> bool {
        self.part_index == 0
    }

    /// Frames left before the chain resets, counted down by 1 per owner update and not time-scaled; light attack states set it to 20 just before that tick, and the first tick that finds it at 0 or below resets the chain.
    pub fn frames_until_reset(&self) -> f32 {
        self.reset_timer
    }

    /// Sets the frames left before the chain resets, at least 0; while the owner attacks, its attack states overwrite the value every update.
    pub fn set_frames_until_reset(&mut self, frames: f32) {
        self.reset_timer = frames.max(0.0);
    }

    /// Ends the running chain so the next press starts a fresh one; the input of the last step is kept.
    #[allow(deprecated)]
    pub fn reset(&mut self) {
        // SAFETY: `self` is a live `ExAtkCombo`.
        unsafe { ExAtkCombo_Reset(self) }
    }

    /// Seeds the chain as `combo_length` attacks, at least 0, with `combo_key` and `context_flags` at its first part; the reset timer goes to 0, so the chain ends at the owner's next update unless an attack keeps it alive.
    #[allow(deprecated)]
    pub fn set_state(&mut self, combo_key: u32, combo_length: i32, context_flags: u32) {
        // SAFETY: `self` is a live `ExAtkCombo`.
        unsafe { ExAtkCombo_SetComboState(self, combo_key, combo_length.max(0), context_flags) }
    }

    /// Feeds `input` with the top-byte `context_flags` into the chain and loads the next attack from the moveset table; false leaves the chain reset, with length, key and timer at 0.
    #[allow(deprecated)]
    pub fn advance(&mut self, input: ComboInput, context_flags: u32) -> bool {
        // SAFETY: `self` is a live `ExAtkCombo`.
        unsafe { ExAtkCombo_Advance(self, input.raw(), context_flags) }.get()
    }

    /// Moves the playing attack to its next part and loads it; false when there is none, which can leave `part_index` at 16 or negative.
    #[allow(deprecated)]
    pub fn next_part(&mut self) -> bool {
        // SAFETY: `self` is a live `ExAtkCombo`.
        unsafe { ExAtkCombo_NextPart(self) }.get()
    }

    /// Whether the current move has its looping flag set.
    #[allow(deprecated)]
    pub fn is_looping(&self) -> bool {
        // SAFETY: `self` is a live `ExAtkCombo` and `IsLooping` only reads `current_move.flags_0`.
        unsafe { ExAtkCombo_IsLooping(from_ref(self).cast_mut()) }.get()
    }

    /// Loads the candidate move for `input` and `context_flags` into `current_move` without mutating chain length or key.
    #[allow(deprecated)]
    pub fn preview_advance(&mut self, input: ComboInput, context_flags: u32) -> bool {
        // SAFETY: `self` is a valid mutable `ExAtkCombo`.
        unsafe { ExAtkCombo_PreviewAdvance(self, input.raw() as u32, context_flags) }.get()
    }

    /// Sets the trigger flag on the current combo move entry.
    #[allow(deprecated)]
    pub fn set_trig_flag(&mut self, value: u32) {
        // SAFETY: `self` is a valid mutable `ExAtkCombo`.
        unsafe { ExAtkCombo_SetTrigFlag(self, value) };
    }

    /// Decrements the reset timer by one frame and resets the chain when it reaches zero, returning whether the chain reset.
    #[allow(deprecated)]
    pub fn tick_reset_timer(&mut self) -> bool {
        // SAFETY: `self` is a valid mutable `ExAtkCombo`.
        unsafe { ExAtkCombo_TickResetTimer(self) }.get()
    }

    /// Advances the current move's time limit and rapid hold timers by `dt`, returning whether the time limit expired.
    #[allow(deprecated)]
    pub fn tick_time_limit(&mut self, dt: f32) -> bool {
        // SAFETY: `self` is a valid mutable `ExAtkCombo`.
        unsafe { ExAtkCombo_TickTimeLimit(self, dt) }.get()
    }

    /// Updates rapid-input speed, gap counter, and latch state for this frame's button press state.
    #[allow(deprecated)]
    pub fn update_rapid_input(&mut self, pressed: bool) {
        // SAFETY: `self` is a valid mutable `ExAtkCombo`.
        unsafe { ExAtkCombo_UpdateRapidInput(self, BOOL::from(pressed)) };
    }

    /// Branches to the current move's any-input follow-up part and loads it.
    #[allow(deprecated)]
    pub fn branch_any_input(&mut self) -> bool {
        // SAFETY: `self` is a valid mutable `ExAtkCombo`.
        unsafe { ExAtkCombo_BranchAnyInput(self) }.get()
    }

    /// Branches to the current move's batting follow-up part when enabled on `flags_2`.
    #[allow(deprecated)]
    pub fn branch_batting(&mut self) -> bool {
        // SAFETY: `self` is a valid mutable `ExAtkCombo`.
        unsafe { ExAtkCombo_BranchBatting(self) }.get()
    }

    /// Branches to the current move's hit follow-up part and loads it.
    #[allow(deprecated)]
    pub fn branch_hit(&mut self) -> bool {
        // SAFETY: `self` is a valid mutable `ExAtkCombo`.
        unsafe { ExAtkCombo_BranchHit(self) }.get()
    }

    /// Branches to the current move's terrain-hit follow-up part and loads it.
    #[allow(deprecated)]
    pub fn branch_scr_hit(&mut self) -> bool {
        // SAFETY: `self` is a valid mutable `ExAtkCombo`.
        unsafe { ExAtkCombo_BranchScrHit(self) }.get()
    }

    /// Branches to the current move's landing follow-up part and loads it.
    #[allow(deprecated)]
    pub fn branch_land(&mut self) -> bool {
        // SAFETY: `self` is a valid mutable `ExAtkCombo`.
        unsafe { ExAtkCombo_BranchLand(self) }.get()
    }

    /// Branches to the current move's near-target follow-up part and loads it.
    #[allow(deprecated)]
    pub fn branch_near(&mut self) -> bool {
        // SAFETY: `self` is a valid mutable `ExAtkCombo`.
        unsafe { ExAtkCombo_BranchNear(self) }.get()
    }

    /// Branches to the current move's release (`off`) follow-up part and loads it.
    #[allow(deprecated)]
    pub fn branch_off(&mut self) -> bool {
        // SAFETY: `self` is a valid mutable `ExAtkCombo`.
        unsafe { ExAtkCombo_BranchOff(self) }.get()
    }

    /// Branches to the current move's press (`on`) follow-up part and loads it.
    #[allow(deprecated)]
    pub fn branch_on(&mut self) -> bool {
        // SAFETY: `self` is a valid mutable `ExAtkCombo`.
        unsafe { ExAtkCombo_BranchOn(self) }.get()
    }

    /// Branches to the current move's rapid follow-up part when `RAPID_M` is active and `rapid_timer <= 0`.
    #[allow(deprecated)]
    pub fn branch_rapid(&mut self) -> bool {
        // SAFETY: `self` is a valid mutable `ExAtkCombo`.
        unsafe { ExAtkCombo_BranchRapid(self) }.get()
    }

    /// Branches to the current move's one-shot rapid follow-up part when `RAPID_ONCE_M` and its latch are active.
    #[allow(deprecated)]
    pub fn branch_rapid_once(&mut self) -> bool {
        // SAFETY: `self` is a valid mutable `ExAtkCombo`.
        unsafe { ExAtkCombo_BranchRapidOnce(self) }.get()
    }

    /// Branches to the current move's trigger follow-up part when `TRIG_M` is active and `trig_flag` is non-zero.
    #[allow(deprecated)]
    pub fn branch_trig(&mut self) -> bool {
        // SAFETY: `self` is a valid mutable `ExAtkCombo`.
        unsafe { ExAtkCombo_BranchTrig(self) }.get()
    }

    /// Read view of the currently loaded move entry.
    pub fn current_move(&self) -> ComboMoveRef<'_> {
        ComboMoveRef {
            inner: &self.current_move,
        }
    }
}

/// Read view of the active move entry inside an attack combo.
#[derive(Clone, Copy)]
pub struct ComboMoveRef<'t> {
    inner: &'t ExAtkComboInnerStruct,
}

impl<'t> ComboMoveRef<'t> {
    pub(crate) fn new(inner: &'t ExAtkComboInnerStruct) -> Self {
        Self { inner }
    }
    /// Primary animation clip name of this move, or `None` when not valid UTF-8.
    pub fn anim_name(self) -> Option<&'t str> {
        self.inner.true_anim_name.to_str().ok()
    }

    /// Secondary animation clip name of this move, or `None` when not valid UTF-8.
    pub fn sub_anim_name(self) -> Option<&'t str> {
        self.inner.sub_anim_name.to_str().ok()
    }

    /// Command animation clip name of this move, or `None` when not valid UTF-8.
    pub fn cmd_anim_name(self) -> Option<&'t str> {
        self.inner.cmd_anim.to_str().ok()
    }

    /// Sequence identifier associated with this move.
    pub fn seq_no(self) -> i32 {
        self.inner.seq_no
    }

    /// Combo table entry number of this move.
    pub fn combo_no(self) -> i32 {
        self.inner.combo_no
    }

    /// Attack power values for the move's three hit slots.
    pub fn atk_power(self) -> [i32; 3] {
        self.inner.atk_power
    }

    /// Stun power values for the move's three hit slots.
    pub fn stun_power(self) -> [i32; 3] {
        self.inner.stun_power
    }

    /// Damage reaction categories for the move's three hit slots.
    pub fn damage_types(self) -> [DmgWkDamageType; 3] {
        self.inner.damage_type
    }

    /// Hitstop durations in frames for the move's three hit slots.
    pub fn hitstop_frames(self) -> [i32; 3] {
        self.inner.hitstop_frames
    }

    /// First combo move behavior flag set.
    pub fn flags_0(self) -> ExAtkComboFlags0 {
        self.inner.flags_0
    }

    /// Second combo move behavior flag set.
    pub fn flags_1(self) -> ExAtkComboFlags1 {
        self.inner.flags_1
    }

    /// Third combo move behavior flag set.
    pub fn flags_2(self) -> ExAtkComboFlags2 {
        self.inner.flags_2
    }

    /// Animation blend duration in seconds.
    pub fn blend_secs(self) -> f32 {
        self.inner.blend_secs
    }

    /// Maximum active duration of the move before auto-ending.
    pub fn time_limit(self) -> f32 {
        self.inner.time_limit
    }

    /// Horizontal movement speed parameter of the move.
    pub fn move_speed(self) -> f32 {
        self.inner.move_speed
    }

    /// Upward float impulse parameter of the move.
    pub fn float_up(self) -> f32 {
        self.inner.float_up
    }

    /// Downward fall speed parameter of the move.
    pub fn fall_speed(self) -> f32 {
        self.inner.fall_speed
    }

    /// Target chase duration in frames.
    pub fn chase_frames(self) -> f32 {
        self.inner.chase_frames
    }

    /// Starting animation frame of the move.
    pub fn start_frame(self) -> i32 {
        self.inner.start_frame
    }

    /// Required tap count for rapid-input follow-ups.
    pub fn rapid_count(self) -> i32 {
        self.inner.rapid_count
    }
}

impl Pl0000 {
    /// Weapon slot 0..=4 of the last attack start, the slot the chain carries over from; attacks started through the weapon set 2 path do not update it.
    pub fn last_attack_weapon_index(&self) -> i32 {
        self.last_attack_weapon_index
    }

    /// Whether light attacks are refused in the air; cleared every update on the ground, and heavy attacks and the weapon set 2 attack path ignore it.
    pub fn air_light_attack_locked(&self) -> bool {
        self.air_light_attack_locked.get()
    }

    /// Allows or forbids further light air attacks; every update on the ground clears the lock, and heavy attacks and the weapon set 2 attack path ignore it.
    pub fn set_air_light_attack_locked(&mut self, locked: bool) {
        self.air_light_attack_locked = BOOL::from(locked);
    }

    /// Weapon set switches since an air attack first started, -1 when none started since the character last touched the ground; the second switch locks light air attacks.
    pub fn air_weapon_switch_count(&self) -> i32 {
        self.air_weapon_switch_count
    }

    /// Active weapon set index (0 for set 1, 1 for set 2).
    pub fn current_weapon_set(&self) -> i32 {
        self.cur_weaponset
    }

    /// Previously equipped weapon set index.
    pub fn last_weapon_set(&self) -> i32 {
        self.last_weaponset
    }

    /// Active weapon slot index inside the five-slot weapon array.
    pub fn current_weapon_slot(&self) -> i32 {
        self.cur_weapon_index
    }

    /// Whether weapons are currently flagged to render on the character.
    pub fn is_weapon_shown(&self) -> bool {
        self.show_weapon.get()
    }

    /// Whether a weapon is held drawn in combat stance.
    pub fn is_weapon_held_in_combat(&self) -> bool {
        self.weapon_held_in_combat.get()
    }

    /// Whether combat mode is currently active on the character.
    pub fn is_combat_active(&self) -> bool {
        self.combat_active.get()
    }

    /// Remaining stick-flick window in seconds for a counter parry.
    pub fn counter_parry_stick_timer(&self) -> f32 {
        self.counter_parry_stick_timer
    }

    /// Remaining grace window in seconds for a counter parry.
    pub fn counter_parry_grace_timer(&self) -> f32 {
        self.counter_parry_grace_timer
    }

    /// Whether an attack hit parameter override is active this frame.
    pub fn is_attack_hit_override_active(&self) -> bool {
        self.attack_hit_override_active.get()
    }

    /// Attack power configured for the active hit parameter override.
    pub fn attack_hit_override_power(&self) -> i32 {
        self.attack_hit_override_power
    }

    /// Damage scale configured for the active hit parameter override.
    pub fn attack_hit_override_scale(&self) -> f32 {
        self.attack_hit_override_scale
    }

    /// Current animation playback speed override multiplier.
    pub fn anim_speed_override(&self) -> f32 {
        self.anim_speed_override
    }

    /// Remaining seconds for the animation speed override.
    pub fn anim_speed_override_timer(&self) -> f32 {
        self.anim_speed_override_timer
    }

    /// Applies an animation playback speed multiplier for `seconds`, clamped at zero.
    pub fn set_anim_speed_override(&mut self, speed: f32, seconds: f32) {
        self.anim_speed_override = speed;
        self.anim_speed_override_timer = seconds.max(0.0);
    }

    /// Current root-motion movement scale override multiplier.
    pub fn move_scale_override(&self) -> f32 {
        self.move_scale_override
    }

    /// Handle of the last entity struck by this character.
    pub fn last_hit_target(&self) -> EntityHandle {
        self.last_hit_target_handle
    }

    /// Handle of the current melee attack lock-on target.
    pub fn attack_lockon_target(&self) -> EntityHandle {
        self.attack_lockon_target
    }

    /// Handle of the current automatic lock-on target.
    pub fn auto_lockon_target(&self) -> EntityHandle {
        self.auto_lockon_target
    }

    /// Handle of the target selected for a ground execution finisher.
    pub fn execution_finisher_target(&self) -> EntityHandle {
        self.execution_finisher_target
    }

    /// World position the pod is currently aiming at.
    pub fn pod_aim_world_pos(&self) -> cVec3 {
        self.pod_aim_world_pos
    }

    /// Handle of the entity currently targeted by pod aim.
    pub fn pod_aim_target(&self) -> EntityHandle {
        self.pod_aim_target_entity
    }

    /// Locked-on target handles queued for pod missile fire.
    pub fn pod_missile_lock_targets(&self) -> &[EntityHandle] {
        let count = usize::try_from(self.pod_missile_lock_count)
            .unwrap_or(0)
            .min(self.pod_missile_lock_targets.len());
        &self.pod_missile_lock_targets[..count]
    }

    /// Target handle array recorded for the Mirage pod program.
    pub fn mirage_slash_targets(&self) -> &[EntityHandle; 10] {
        &self.mirage_slash_targets
    }

    /// Whether the Wire pod program tether is active.
    pub fn is_wire_active(&self) -> bool {
        self.wire_active.get()
    }

    /// Handle of the entity tethered by the Wire pod program.
    pub fn wire_target(&self) -> EntityHandle {
        self.wire_target_handle
    }

    /// High-level behavior mode of the character.
    pub fn behavior_mode(&self) -> BehaviorMode {
        self.behavior_mode
    }

    /// Active action restriction bitmask on the character.
    pub fn limited_action(&self) -> LimitAction {
        self.limited_action
    }

    /// Whether the character is in flight-unit combat mode.
    pub fn is_in_flight_unit_mode(&self) -> bool {
        self.m_bFlightUnitMode.get()
    }

    /// Whether the character is remotely controlling a hacked enemy.
    pub fn is_controlling_hacked_enemy(&self) -> bool {
        self.is_controlling_hacked_enemy.get()
    }

    /// Whether the character is currently electrocuted.
    pub fn is_electrocuted(&self) -> bool {
        self.is_electrocuted.get()
    }

    /// Current virus corruption severity level.
    pub fn virus_level(&self) -> i32 {
        self.virus_level
    }

    /// Current virus mode identifier.
    pub fn virus_mode(&self) -> i32 {
        self.virus_mode
    }

    /// Whether weakened movement mode is active.
    pub fn is_weak_mode(&self) -> bool {
        self.weak_mode.get()
    }

    /// Whether AI partner combat is disabled.
    pub fn is_partner_combat_disabled(&self) -> bool {
        self.partner_combat_disabled.get()
    }

    /// Progress of the active hacking charge gauge.
    pub fn hacking_gauge_progress(&self) -> f32 {
        self.hacking_gauge_progress
    }

    /// Handle of the entity currently being hacked.
    pub fn active_hacking_target(&self) -> EntityHandle {
        self.active_hacking_target_handle
    }

    /// Current health of the player's hacking ship.
    pub fn hacking_ship_hp(&self) -> i32 {
        self.hacking_ship_hp
    }

    /// Maximum health of the player's hacking ship.
    pub fn hacking_ship_max_hp(&self) -> u32 {
        self.hacking_ship_max_hp
    }

    /// Whether the character's visor or eyemask mesh is rendered.
    pub fn is_eyemask_rendered(&self) -> bool {
        self.m_bRenderEyemask.get()
    }

    /// Shows or hides the character's visor or eyemask mesh.
    pub fn set_eyemask_rendered(&mut self, rendered: bool) {
        self.m_bRenderEyemask = BOOL::from(rendered);
    }

    /// Equipped outfit identifier.
    pub fn outfit_id(&self) -> u32 {
        self.outfit_id
    }

    /// Equipped accessory identifier.
    pub fn accessory_id(&self) -> u32 {
        self.accessory_id
    }

    /// Whether this actor is currently flagged as the playable character.
    pub fn is_playable_character(&self) -> bool {
        self.is_playable_character.get()
    }

    /// Whether the character's own body is disabled while remotely controlling another entity.
    pub fn is_remote_body_disabled(&self) -> bool {
        self.is_remote_body_disabled.get()
    }

    /// Handle of the entity currently under remote control.
    pub fn remote_controlled_entity(&self) -> EntityHandle {
        self.remote_controlled_entity_handle
    }

    /// Whether the player body and equipment are force-hidden from rendering.
    pub fn is_force_hidden(&self) -> bool {
        self.force_hide_player_and_equipment.get()
    }

    /// Active spread scale multiplier applied to pod fire.
    pub fn pod_fire_spread_scale(&self) -> f32 {
        self.pod_fire_spread_scale
    }

    /// Remaining seconds for active pod aim state.
    pub fn pod_aim_active_timer(&self) -> f32 {
        self.pod_aim_active_timer
    }

    /// Whether the pod is actively firing at a tracked target.
    pub fn is_pod_firing_at_target(&self) -> bool {
        self.pod_firing_at_target.get()
    }

    /// Whether pod search-mode aiming is active.
    pub fn is_pod_search_mode_active(&self) -> bool {
        self.pod_search_mode_active.get()
    }

    /// Whether the pod aim raycast is currently active.
    pub fn is_pod_fire_ray_active(&self) -> bool {
        self.pod_fire_ray_active.get()
    }

    /// World-space muzzle origin used by pod fire.
    pub fn pod_muzzle_pos(&self) -> cVec3 {
        self.pod_muzzle_pos
    }

    /// World-space aim direction vector used by pod fire.
    pub fn pod_muzzle_aim_dir(&self) -> cVec3 {
        self.pod_muzzle_aim_dir
    }

    /// Whether flight-unit boss orbit lock mode is active.
    pub fn is_flight_orbit_boss_active(&self) -> bool {
        self.flight_orbit_boss_active.get()
    }

    /// Handle of the boss entity targeted by flight-unit orbit mode.
    pub fn flight_orbit_boss(&self) -> EntityHandle {
        self.flight_orbit_boss_handle
    }

    /// Minimum and maximum flight-unit orbit radii around the boss.
    pub fn flight_orbit_radius_range(&self) -> (f32, f32) {
        (self.flight_orbit_min_radius, self.flight_orbit_max_radius)
    }

    /// Whether the character is in the stagger-weak reaction state.
    pub fn is_stagger_weak(&self) -> bool {
        self.stagger_weak_state.get()
    }

    /// Whether top-down camera movement framing is active on the character.
    pub fn is_top_down_camera_active(&self) -> bool {
        self.top_down_camera_active.get()
    }

    /// World position of the active defence target tracked by the character.
    pub fn defence_target_pos(&self) -> cVec3 {
        self.defence_target_pos
    }

    /// Remaining secondary cooldown timer for 9S hacking attempts.
    pub fn hacking_secondary_cooldown(&self) -> f32 {
        self.hacking_secondary_cooldown
    }

    /// Remaining timer during which act events are suppressed on this character.
    pub fn suppress_act_events_timer(&self) -> f32 {
        self.suppress_act_events_timer
    }

    /// Remaining timer aligning the camera after pod fire.
    pub fn pod_fire_camera_align_timer(&self) -> f32 {
        self.pod_fire_camera_align_timer
    }

    /// Whether status effects currently force the character's weapons drawn.
    pub fn weapons_forced_out_by_status(&self) -> bool {
        self.weapons_forced_out_by_status != 0
    }

    /// World position targeted by the pod kick follow-up attack.
    pub fn pod_kick_target_pos(&self) -> cVec3 {
        self.pod_kick_target_pos.into()
    }

    /// Remaining seconds during which the pod kick target position remains valid.
    pub fn pod_kick_target_timer(&self) -> f32 {
        self.pod_kick_target_timer
    }

    /// Entity handle of the linked CIWS artillery unit, or `None` when unset.
    pub fn ciws_artillery_handle(&self) -> Option<EntityHandle> {
        self.ciws_artillery_handle
            .is_some()
            .then_some(self.ciws_artillery_handle)
    }

    /// Knockback speed applied after a failed or interrupted hacking attempt.
    pub fn hacking_knockback_speed(&self) -> f32 {
        self.hacking_knockback_speed
    }

    /// Entity handle of the active pod program dummy projectile, or `None` when unset.
    pub fn pod_program_dummy_handle(&self) -> Option<EntityHandle> {
        self.pod_program_dummy_handle
            .is_some()
            .then_some(self.pod_program_dummy_handle)
    }

    /// Remaining seconds during which partner AI updates are paused.
    pub fn partner_ai_pause_timer(&self) -> f32 {
        self.partner_ai_pause_timer
    }

    /// Maximum aim raycast distance configured for pod fire.
    pub fn pod_aim_max_dist(&self) -> f32 {
        self.pod_aim_max_dist
    }

    /// Remaining shot cooldown timer in frames for pod fire.
    pub fn pod_shoot_cooldown_timer(&self) -> f32 {
        self.pod_shoot_cooldown_timer
    }

    /// Background override lock-on target handle, or `None` when unset.
    pub fn bg_override_lockon_target(&self) -> Option<EntityHandle> {
        self.bg_override_lockon_target
            .is_some()
            .then_some(self.bg_override_lockon_target)
    }

    /// Destroys any remote-controlled hacked enemy and clears remote-hack tracking state.
    #[allow(deprecated)]
    pub fn clear_control_hacked(&mut self, _scene: &mut Scene<'_>) {
        // SAFETY: `self` is a live `Pl0000` and `&mut Scene` permits destroying the remote-controlled entity.
        unsafe { Pl0000_clearControlHacked(self) };
    }

    /// Ends active remote-control hacking without triggering self-destruct detonation.
    #[allow(deprecated)]
    pub fn end_control_hack_no_bomb(&mut self, _scene: &mut Scene<'_>) {
        // SAFETY: `self` is a live `Pl0000` and `&mut Scene` permits destroying the remote-controlled entity.
        unsafe { Pl0000_endControlHackNoBomb(self) };
    }

    /// Ends A2 berserk mode, fades out its aura effect, and restores weapon visibility.
    #[allow(deprecated)]
    pub fn end_a2_berserk(&mut self) {
        // SAFETY: `self` is a live `Pl0000`, exclusively borrowed for the call.
        unsafe { Pl0000_endA2Break(self) };
    }

    /// Whether the currently remote-controlled machine unit has a full oil bucket.
    #[allow(deprecated)]
    pub fn is_robo_oil_full(&self) -> bool {
        // SAFETY: `self` is a live `Pl0000` and the callee only reads its remote-hacked enemy handle and flag.
        unsafe { Pl0000_isRoboOilFull((&raw const *self).cast_mut()) }
    }

    /// Fades out the tagged camera-shake screen effect on this character when active.
    #[allow(deprecated)]
    pub fn stop_camera_shake_effect(&mut self) {
        // SAFETY: `self` is a live `Pl0000`, exclusively borrowed for the call.
        unsafe { Pl0000_offCameraShakeEff(self) };
    }

    /// Clears buffered character controller inputs and raises the interaction cooldown to at least `duration`; false when `duration` is not finite.
    #[allow(deprecated)]
    pub fn clear_input_buffers_with_cooldown(&mut self, duration: f32) -> bool {
        if !duration.is_finite() {
            return false;
        }
        // SAFETY: `self` is a live `Pl0000`, exclusively borrowed for the call.
        unsafe { Pl0000_ClearInputBuffersAndSetInteractionCooldown(self, duration) };
        true
    }

    /// Cast direction vector of the fishing area currently bound to this character, or zero when unset.
    #[allow(deprecated)]
    pub fn fishing_area_cast_direction(&self) -> cVec3 {
        let mut out = cVec4::zero();
        // SAFETY: `self` is a live `Pl0000` and the callee only resolves its fishing area handle and writes `out`.
        unsafe { Pl0000_GetFishingAreaCastDirection((&raw const *self).cast_mut(), &mut out) };
        out.into()
    }

    /// Active pod fire ray `(fire_mode, origin, direction)`, or `None` when no pod fire ray is active.
    #[allow(deprecated)]
    pub fn pod_fire_ray(&self) -> Option<(i32, cVec3, cVec3)> {
        let mut pos = cVec3::ZERO;
        let mut dir = cVec3::ZERO;
        // SAFETY: `self`, `pos`, and `dir` are valid locals; the callee only reads ray fields and writes `pos`/`dir`.
        let mode = unsafe { Pl0000_GetPodFireRay((&raw const *self).cast_mut(), &mut pos, &mut dir) };
        (mode >= 0).then_some((mode, pos, dir))
    }

    /// Whether every tutorial action bit in `action_bits` has been recorded on this character.
    #[allow(deprecated)]
    pub fn has_done_tutorial_action(&self, action_bits: u32) -> bool {
        // SAFETY: `self` is a live `Pl0000` and the callee only tests its tutorial action bitmask.
        unsafe { Pl0000_HasDoneTutorialAction((&raw const *self).cast_mut(), action_bits) }.get()
    }

    /// Whether this character is currently in a hit-reaction or knockdown animation state.
    #[allow(deprecated)]
    pub fn is_in_hit_or_knockdown_state_range(&self) -> bool {
        // SAFETY: `self` is a live `Pl0000` and the callee only reads its current animation state.
        unsafe { Pl0000_IsInHitOrKnockdownStateRange((&raw const *self).cast_mut()) }.get()
    }

    /// Whether pod shooting is locked until the fire button is released.
    #[allow(deprecated)]
    pub fn is_pod_shoot_locked_until_release(&self) -> bool {
        // SAFETY: `self` is a live `Pl0000` and the callee only reads its pod shooting state.
        unsafe { Pl0000_IsPodShootLockedUntilRelease((&raw const *self).cast_mut()) }.get()
    }

    /// Whether the ranged gun aiming cursor should be displayed for this character.
    #[allow(deprecated)]
    pub fn should_show_gun_cursor(&self) -> bool {
        // SAFETY: `self` is a live `Pl0000` and the callee only reads camera and combat state flags.
        unsafe { Pl0000_ShouldShowGunCursor((&raw const *self).cast_mut()) }.get()
    }

    /// Combined melee attack multiplier from Weapon Attack Up chips, Last Stand, optional charge-combo bonus, aerial weapon traits, active buffs, and berserk; returns `1.0` when not player-controlled.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn calc_attack_multiplier(&mut self, _scene: &Scene<'_>, include_combo_bonus: bool) -> f32 {
        // SAFETY: `self` is a live `Pl0000` on the scene thread; the callee reads chip/weapon tables and buffs.
        unsafe { Pl0000_CalcAttackMultiplier(self, i32::from(include_combo_bonus)) }
    }

    /// Combined ranged attack multiplier from Ranged Attack Up chips, Last Stand, ranged attack buffs, and berserk; returns `1.0` when not player-controlled.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn calc_ranged_attack_multiplier(&mut self, _scene: &Scene<'_>) -> f32 {
        // SAFETY: `self` is a live `Pl0000` on the scene thread; the callee reads chip tables and ranged buffs.
        unsafe { Pl0000_CalcRangedAttackMultiplier(self) }
    }

    /// Whether either the character's own attack box or its active weapon currently has a connected hit.
    #[allow(deprecated)]
    pub fn has_active_attack_hit(&mut self) -> bool {
        // SAFETY: `self` is a live `Pl0000`; the callee only inspects its attack box and equipped weapon.
        unsafe { Pl0000_HasActiveAttackHit(self) }.get()
    }

    /// Sets the combat stance flag and switches normal versus serious facial and eyelash meshes on supported player models.
    #[allow(deprecated)]
    pub fn set_combat_active(&mut self, active: bool) {
        // SAFETY: `self` is a live `Pl0000`; the callee toggles its own combat flag and mesh visibility.
        unsafe { Pl0000_set_combat_combat_active(self, BOOL::from(active)) }
    }

    /// Forces break-free, enters the broken-outfit state, hides the feather mesh, and updates 2B's skirt/broken meshes according to dress module state.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn trigger_armor_break(&mut self, _scene: &mut Scene<'_>) {
        // SAFETY: `self` is a live `Pl0000` on the scene thread; the callee updates state and mesh visibility.
        unsafe { Pl0000_set2BBreak(self) }
    }

    /// Sets the dress module state (and corresponding save-data slot unless locked at state `2`) and optionally reassembles character meshes.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn set_dress_module_state(
        &mut self,
        _scene: &mut Scene<'_>,
        state: u32,
        reassemble_meshes: bool,
    ) {
        // SAFETY: `self` is a live `Pl0000` on the scene thread; the callee updates dress module state and meshes.
        unsafe { Pl0000_SetDressModuleState(self, state, i32::from(!reassemble_meshes)) }
    }

    /// Destroys existing equipped weapon and weapon-parent entities and spawns fresh ones matching current equipment and character type.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn respawn_weapons(&mut self, _scene: &mut Scene<'_>) {
        // SAFETY: `self` is a live `Pl0000` on the scene thread; the callee destroys and spawns weapon entities.
        unsafe { Pl0000_SpawnAllWeapons(self) }
    }

    /// Destroys all currently equipped weapon and weapon-parent entities owned by this character.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn destroy_equipped_weapons(&mut self, _scene: &mut Scene<'_>) {
        // SAFETY: `self` is a live `Pl0000` on the scene thread; the callee destroys owned weapon entities.
        unsafe { Pl0000_DestroyEquippedWeaponEntities(self) }
    }

    /// Destroys existing pod entities and respawns pods at their previous positions according to current save data.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn respawn_pods(&mut self, _scene: &mut Scene<'_>) {
        // SAFETY: `self` is a live `Pl0000` on the scene thread; the callee destroys and spawns pod entities.
        unsafe { Pl0000_RespawnPods(self) }
    }

    /// Spawns (or reuses a pending) flight unit on this character, binds rider/weapons/hitboxes, and sends the unit-get-on signal.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn spawn_flight_unit(&mut self, _scene: &mut Scene<'_>) {
        // SAFETY: `self` is a live `Pl0000` on the scene thread; the callee spawns and mounts the flight unit.
        unsafe { Pl0000_SpawnFlightUnitOnPlayer(self) }
    }

    /// Recomputes mesh visibility across body, outfit, skirt, wig, and accessory parts from current outfit and break state.
    #[allow(deprecated)]
    pub fn reassemble_meshes(&mut self) {
        // SAFETY: `self` is a live `Pl0000`; the callee only updates mesh visibility flags on this character and attached parts.
        unsafe { Pl0000_AssembleMeshes(self) }
    }

    /// Destroys any current face-mask accessory entity and spawns the accessory matching `accessory_id`.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn sync_accessory_spawn(&mut self, _scene: &mut Scene<'_>) {
        // SAFETY: `self` is a live `Pl0000` on the scene thread; the callee destroys and spawns the accessory entity.
        unsafe { Pl0000_HandleAccessorySpawning(self) }
    }

    /// Synchronizes `Eyemask` and `Eyelash` mesh visibility on 2B and 9S from `m_bRenderEyemask` and equipped accessory state.
    #[allow(deprecated)]
    pub fn sync_eyemask_visibility(&mut self) {
        // SAFETY: `self` is a live `Pl0000`; the callee updates eyemask and eyelash visibility flags on this model.
        unsafe { Pl0000_HideShowEyemaskAdamGlassesEquipped(self) }
    }

    /// Whether the currently selected weapon slot holds a combat bracer.
    #[allow(deprecated)]
    pub fn is_equipped_combat_bracer(&self) -> bool {
        if !(0..5).contains(&self.cur_weapon_index) {
            return false;
        }
        // SAFETY: `cur_weapon_index` is in `0..5` and the callee only reads the weapon handle and object id.
        unsafe { Pl0000_IsEquippedCombatBracer(from_ref(self).cast_mut()) }.get()
    }

    /// Whether the currently selected weapon slot holds a small sword.
    #[allow(deprecated)]
    pub fn is_equipped_small_sword(&self) -> bool {
        if !(0..5).contains(&self.cur_weapon_index) {
            return false;
        }
        // SAFETY: `cur_weapon_index` is in `0..5` and the callee only reads the weapon handle and object id.
        unsafe { Pl0000_IsEquippedSmallSword(from_ref(self).cast_mut()) }.get()
    }

    /// Whether the currently selected weapon slot holds a spear.
    #[allow(deprecated)]
    pub fn is_equipped_spear(&self) -> bool {
        if !(0..5).contains(&self.cur_weapon_index) {
            return false;
        }
        // SAFETY: `cur_weapon_index` is in `0..5` and the callee only reads the weapon handle and object id.
        unsafe { Pl0000_IsEquippedSpear(from_ref(self).cast_mut()) }.get()
    }

    /// Whether any action restriction bit in `mask` is currently active on this character.
    #[allow(deprecated)]
    pub fn has_limit_action(&self, mask: LimitAction) -> bool {
        // SAFETY: `self` is a live `Pl0000` and the callee only reads its `limited_action` bitmask.
        unsafe { Pl0000_HasLimitAction(from_ref(self).cast_mut(), mask) }.any()
    }
}

impl BehaviorFishingArea {
    /// World-space direction vector used when casting into this fishing area.
    #[allow(deprecated)]
    pub fn cast_direction(&self) -> cVec3 {
        let mut out = cVec4::zero();
        // SAFETY: `self` is a live `BehaviorFishingArea` and the callee only reads its shape/transform and writes `out`.
        unsafe { BehaviorFishingArea_GetCastDirection((&raw const *self).cast_mut(), &mut out) };
        out.into()
    }
}
