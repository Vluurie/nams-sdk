//! `Pl0000`: a playable character.
//!
//! 2B, 9S and A2 are one class, built on `BehaviorAppBase` and told apart by their object id.
//! Often two of them are in the world at once, the one under the player's control and the partner
//! the AI drives, and control can move from one to the other. What a character carries is not part
//! of it: weapons and pods are objects of their own, and the character holds them by handle.
//! Everything it does is a state of its state machine, and `custom_behavior::state` adds states
//! of our own.

use std::mem::transmute;
use std::{
    ffi::CString,
    mem::zeroed,
    ptr::{from_mut, from_ref, null_mut},
};

use nams_sdk_derive::with_unchecked;

#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    GetControlledPlayerPascal, Pl0000_getBuddyIfIs9S, Pl0000_get_partner, Pl0000_set_talk_range,
    get_buddy_if_he_has_flag,
};

use crate::bindings::{
    Effect::{EffectContainerId, EffectContainerKind, EspEmitFlags, EspManagerType, ParticleSocket},
    Hw::{
        SaveData::{EPod, EWeapon, SaveData},
        cVec3,
    },
    Math::Matrix4x4f,
    Math::cVec4,
    UI::{PollutionGaugeLevel, UIEtcHudManager},
    app::Enums::{AnimationState, LimitAction, eObj},
    cModel::{
        Behavior::{
            BAB::{BehaviorAppBase, Pl0000::Pl0000},
            Behavior, BehaviorFunnel, BehaviorWeapon, BehaviorWpParent,
            EmBase::EmBase,
            Entity, ParticleTargetInfo, SoundEventFlags, cObj,
        },
        BehaviorEx::ExLockOn,
        CharaterController::CCFlags,
        Entity::EntityHandle,
    },
    funcgen::Funcs::{
        self, AllocParticleEmitterMaybe, GetMicrosoftUnixRand,
        GetPlayedCharacter, ModelIndex_EmitParticle, ParticleTargetInfo_AssignTarget,
        ParticleTargetInfo_AssignTargetObj, ParticleTargetInfo_Emit,
        ParticleTargetInfo_EmitToTargets,
        ParticleTargetInfo_SetSocket, ParticleTargetInfo_SetTag,
        ParticleTargetInfo_ctor, Pl0000_ClearMusicDistortion,
        Pl0000_ConsumeLiquor, Pl0000_CurWeaponType, Pl0000_IsUninteractable, Pl0000_Kill,
        Pl0000_ResetPlayerAtPosRot, Pl0000_addRedGirl, Pl0000_changePlayer,
        Pl0000_clearForceEmpNoise, Pl0000_clearUIPollutionGauge,
        Pl0000_destroy_buddy, Pl0000_dispWeaponIn,
        Pl0000_dispWeaponInNoEff, Pl0000_dispWeaponOut, Pl0000_dispWeaponOutNoEff,
        Pl0000_endBehindFreeShooting, Pl0000_endPhaseEventFlightUnit, Pl0000_endTraining,
        Pl0000_endWeakMode, Pl0000_hasBuddy, Pl0000_initBehindFreeShooting,
        Pl0000_lostRedGirl, Pl0000_offTowerMode, Pl0000_onTowerMode, Pl0000_set2BBlackOut,
        Pl0000_setAnimationStateAuto,
        Pl0000_setForceEmpNoise, Pl0000_setStateMosaic, Pl0000_setTurnTarget,
        Pl0000_setUIPollutionGaugeLv1, Pl0000_setUIPollutionGaugeLv2,
        Pl0000_setUIPollutionGaugeLv3, Pl0000_setUIPollutionGaugeLv4,
        Pl0000_setUIPollutionGaugeLv5, Pl0000_setUIPollutionGaugeLv6,
        Pl0000_setUIPollutionGaugeLv7, Pl0000_setWalkTarget,
        Pl0000_startLaserKill, Pl0000_startPhaseEventFlightUnit,
        Pl0000_startTraining, Pl0000_startVirusLv1,
        Pl0000_startVirusLv2, Pl0000_startWeakMode, Pl0000_sync_to_hack_target,
        Pl0000_vMakeParticleTargetInfo,
        control_pl0000_entities_by_handle, setSceneEntity,
    },
};
use crate::{AsCString, CStrPtr, HasVTable, c_str};

use crate::bindings::BOOL;
use crate::bindings::Hw::SaveData::ChipId;
use crate::bindings::cModel::Behavior::BAB::BehaviorFlightUnit;
use crate::bindings::cModel::BehaviorEx::ExAtkCombo;
use crate::bindings::cModel::cDmgHitWk;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    ExDamage_GetDmgHitWkByIndex, GetControlledPlayer,
    ParticleTargetInfo_ClearTargets, ParticleTargetInfo_EmitWithMatrix,
    ParticleTargetInfo_SetDisplacement, ParticleTargetInfo_SetEmitFlags,
    ParticleTargetInfo_SetEspManagerType, ParticleTargetInfo_SetLocalSpacePartsNo,
    ParticleTargetInfo_SetPlayerControlled, ParticleTargetInfo_SetScale,
    Pl0000_AggregatePassiveSkillBonus, Pl0000_ApplyEDrug, Pl0000_CanInteractWithEntity,
    Pl0000_EquipAccessory,
    Pl0000_ClearItemBuffsAndVfx, Pl0000_ClearSelf_DestructWeakness, Pl0000_CureAllStatuses,
    Pl0000_CureAudioAbnormalities, Pl0000_CureControl, Pl0000_CureMosaicBlind,
    Pl0000_GetActiveMeleeAttackMultiplier, Pl0000_GetActiveRangedAttackMultiplier,
    Pl0000_GetAttackMultiplier, Pl0000_GetBaseAttack, Pl0000_GetChipLevel, Pl0000_GetFlightUnit,
    Pl0000_GetLockonProximityAnimSpeed, Pl0000_GetWeaponsExAtkCombo, Pl0000_IsAutoChipsBuffActive,
    Pl0000_IsCooldownReductionActive, Pl0000_IsGoldMultiplierActive,
    Pl0000_IsInNeutralOrGroundedMoveState, Pl0000_IsMeleeAttackMultiplierActive,
    Pl0000_IsMeleeDefenseMultiplierActive, Pl0000_IsMovementSpeedMultiplierActive,
    Pl0000_IsRangedAttackMultiplierActive, Pl0000_IsRangedDefenseMultiplierActive,
    Pl0000_IsRecoveredChipsActive, Pl0000_IsStaggerImmunityActive, Pl0000_IsType40BladeMaxLevel,
    Pl0000_IsWeakened, Pl0000_SetAutoChipsBuff, Pl0000_SetCooldownReduction,
    Pl0000_SetGoldMultiplier, Pl0000_SetInteractionTimeout, Pl0000_SetMeleeAttackMultiplier,
    Pl0000_SetMeleeDefenseMultiplier, Pl0000_SetMovementSpeedMultiplier,
    Pl0000_SetRangedAttackMultiplier, Pl0000_SetRangedDefenseMultiplier, Pl0000_SetStaggerImmunity,
    Pl0000_SetTutorialActionDone, Pl0000_StartMShield, Pl0000_StartPShield,
    Pl0000_SyncRidingTransformToMount, Pl0000_TryRegisterNearbyEnemyHandle, Pl0000_WeaponsOperation,
    Pl0000_changePlayerFinal, Pl0000_clearWalkTarget, Pl0000_endVirusMode, Pl0000_getBuddyIfIs2B,
    Pl0000_is_electricity_immune, Pl0000_offFlashLight, Pl0000_onFlashLight,
    Pl0000_setFlightUnitBlack, Pl0000_setFlightUnitWhite, Pl0000_setVirusMode,
    Pl0000_startPhaseEventFlightUnitNoWep, Pl0000_vSetHitStop, ShowMovementTutorialUI,
    cVec4_get_controlled_player_pos,
};
use crate::gameext::chactercontroller_ext::InputBuffer;
use crate::gameext::threads::{CanPlay, Scene};

/// Returns the [PlayerCharacterType] of the currently controlled player.
pub fn controlled_character_type() -> crate::bindings::Hw::SaveData::PlayerCharacterType {
    unsafe { Funcs::GetControlledCharacterType() }
}

impl eObj {
    /// True for BOTH A2 variants (pl0100, pl0101)
    #[inline]
    pub fn is_a2(self) -> bool {
        self == eObj::pl0100 || self == eObj::pl0101
    }

    /// True for BOTH 9s variants (pl0200, pl0203)
    pub const fn is_9s(self) -> bool {
        self.to_repr() == eObj::pl0200.to_repr() || self.to_repr() == eObj::pl0203.to_repr()
    }

    /// True only for `pl0000`, not for the other `pl000x` ids.
    pub const fn is_2b(self) -> bool {
        self.to_repr() == eObj::pl0000.to_repr()
    }

    /// Whether this object id is one of the playable character models (2B, A2, or 9S).
    #[inline]
    pub fn is_playable_character(self) -> bool {
        matches!(
            self,
            eObj::pl0000 | eObj::pl0100 | eObj::pl0101 | eObj::pl0200 | eObj::pl0203
        )
    }

    /// Spawns an entity with this eObj as the model index and the given constructor name.
    pub fn spawn_as(
        self,
        ctor_name: &str,
    ) -> Option<&'static mut crate::bindings::cModel::Behavior::Entity> {
        unsafe {
            let ctor_cstr = ctor_name.as_cstring();
            Funcs::SpawnManager_SpawnEntityEx(
                crate::game_globals().g_SceneEntitySystem.as_ptr(),
                ctor_cstr.as_cptr(),
                self,
                null_mut(),
            )
            .as_mut()
        }
    }

    /// True for `pl0100` and `pl0101`, the same two ids [`Self::is_a2`] accepts, and for no other id.
    #[deprecated(note = "this is is_a2(), no flight unit id matches")]
    #[inline]
    pub fn is_flight_suit(self) -> bool {
        self.is_a2()
    }
}

impl ParticleTargetInfo {
    /// Creates a zeroed and ctor-initialized ParticleTargetInfo.
    pub fn new() -> Self {
        unsafe {
            let mut pti: Self = std::mem::zeroed();
            ParticleTargetInfo_ctor(&mut pti);
            pti
        }
    }

    /// Populates this info from a player (body, weapons, wig, accessory).
    pub fn from_player(pl: &mut Pl0000) -> Self {
        unsafe {
            let mut pti = Self::new();
            Pl0000_vMakeParticleTargetInfo(pl, &mut pti, false);
            pti
        }
    }

    /// A fresh target info whose only target is `entity` and whose particle socket is `socket`.
    pub fn for_socket(entity: &mut Entity, socket: &mut ParticleSocket) -> Self {
        let mut pti = Self::new();
        pti.assign_target(entity, 0xff);
        pti.set_socket(socket);
        pti
    }

    pub fn with_active(mut self, active: bool) -> Self {
        self.set_active(active);
        self
    }

    /// Sets the particle socket.
    #[allow(deprecated)]
    pub fn set_socket(&mut self, socket: &mut ParticleSocket) {
        unsafe {
            ParticleTargetInfo_SetSocket(self, socket);
        }
    }

    /// Sets the tag integer assigned to effects emitted from this target info.
    #[allow(deprecated)]
    pub fn set_tag(&mut self, tag: i32) {
        // SAFETY: `self` is a live `ParticleTargetInfo`, exclusively borrowed for the write.
        unsafe { ParticleTargetInfo_SetTag(self, tag) };
    }

    /// Returns this target info with `tag` assigned for subsequent emits.
    pub fn with_tag(mut self, tag: i32) -> Self {
        self.set_tag(tag);
        self
    }

    /// Sets the position the emitted effects are moved by. They keep reading it from `pos` while they
    /// live, so `pos` has to outlive them: pass a field of the owner, not a local copy.
    #[allow(deprecated)]
    pub fn set_target_pos(&mut self, pos: &mut cVec4) {
        unsafe {
            ParticleTargetInfo_SetDisplacement(self, pos.into());
        }
    }

    /// Sets whether this particle info is active.
    #[allow(deprecated)]
    pub fn set_active(&mut self, enabled: bool) {
        unsafe {
            ParticleTargetInfo_SetPlayerControlled(self, enabled as u32);
        }
    }

    /// Assigns an entity as a target on this PTI.
    pub fn assign_target(
        &mut self,
        entity: *mut crate::bindings::cModel::Behavior::Entity,
        slot: u8,
    ) {
        unsafe {
            ParticleTargetInfo_AssignTarget(self, entity, slot);
        }
    }

    /// Assigns the entity owned by `obj` as a target on this particle target info.
    #[allow(deprecated)]
    pub fn assign_target_obj(&mut self, obj: &mut cObj, slot: u8) {
        // SAFETY: `self` and `obj` are live exclusive references for the call.
        unsafe { ParticleTargetInfo_AssignTargetObj(self, obj, slot) };
    }

    /// Emits via ModelIndex::EmitParticle (used by dodge, combat effects).
    pub fn emit(&mut self, model: eObj, particle_id: i32) {
        unsafe {
            ModelIndex_EmitParticle(model, particle_id, self);
        }
    }

    /// Emits via the EffectContainerId path (used by mirage, specials, etc.).
    /// This is distinct from `emit()` which uses ModelIndex::EmitParticle.
    pub fn emit_targeted(&mut self, particle_id: i32) {
        self.emit_for(
            EffectContainerId::new(EffectContainerKind::BUILTIN, 0),
            particle_id,
        )
    }

    /// Emits `particle_id` from the resource registered for `target`.
    pub fn emit_for(&mut self, mut target: EffectContainerId, particle_id: i32) {
        unsafe {
            ParticleTargetInfo_Emit(&mut target, particle_id, self);
        }
    }

    /// Emits `effect_no` from `container` at `emit_matrix` onto all targets registered in `self`.
    pub fn emit_to_targets(
        &mut self,
        container: &mut EffectContainerId,
        effect_no: i32,
        emit_matrix: &mut Matrix4x4f,
    ) -> i32 {
        unsafe { ParticleTargetInfo_EmitToTargets(container, effect_no, emit_matrix, self) }
    }

    /// [`Self::emit_for`] with the emitter moved by `offset` in the space it is attached to.
    pub fn emit_for_at(&mut self, mut target: EffectContainerId, particle_id: i32, offset: cVec3) {
        let scale = self.scale;
        if target.kind == EffectContainerKind::OBJECT && target.id == 0x7c0000 {
            target = EffectContainerId::new(EffectContainerKind::BUILTIN, 0);
        }
        let mut placement: Matrix4x4f = unsafe { zeroed() };
        placement.x = cVec4::new(scale, 0.0, 0.0, 0.0);
        placement.y = cVec4::new(0.0, scale, 0.0, 0.0);
        placement.z = cVec4::new(0.0, 0.0, scale, 0.0);
        placement.w = cVec4::new(offset.x, offset.y, offset.z, 1.0);
        unsafe {
            AllocParticleEmitterMaybe(&mut target, particle_id, &mut placement, self);
        }
    }

    /// Clears all target entities registered on this particle target info.
    #[allow(deprecated)]
    pub fn clear_targets(&mut self) {
        unsafe { ParticleTargetInfo_ClearTargets(self) };
    }

    /// Sets the local-space bone or part index used when emitting effects.
    #[allow(deprecated)]
    pub fn set_local_space_parts_no(&mut self, parts_no: i16) {
        unsafe { ParticleTargetInfo_SetLocalSpacePartsNo(self, parts_no) };
    }

    /// Selects which effect manager owns effects emitted from this target info.
    #[allow(deprecated)]
    pub fn set_esp_manager_type(&mut self, manager_type: EspManagerType) {
        unsafe { ParticleTargetInfo_SetEspManagerType(self, manager_type) };
    }

    /// Returns this target info with `manager_type` selected for subsequent emits.
    pub fn with_esp_manager_type(mut self, manager_type: EspManagerType) -> Self {
        self.set_esp_manager_type(manager_type);
        self
    }

    /// Sets the uniform scale multiplier applied to emitted effects.
    #[allow(deprecated)]
    pub fn set_scale(&mut self, scale: f32) {
        unsafe { ParticleTargetInfo_SetScale(self, scale) };
    }

    /// Sets the emission flags applied to effects emitted from this target info.
    #[allow(deprecated)]
    pub fn set_emit_flags(&mut self, mut flags: EspEmitFlags) {
        unsafe { ParticleTargetInfo_SetEmitFlags(self, &mut flags) };
    }

    /// Emits `effect_id` from `container` placed by `transform` using this target info.
    #[allow(deprecated)]
    pub fn emit_with_matrix(
        &mut self,
        mut container: EffectContainerId,
        effect_id: i32,
        transform: &Matrix4x4f,
    ) {
        // SAFETY: `transform` is live for the call and the callee only reads it.
        unsafe {
            ParticleTargetInfo_EmitWithMatrix(
                &mut container,
                effect_id,
                from_ref(transform).cast_mut(),
                self,
            );
        }
    }
}

impl Default for ParticleTargetInfo {
    fn default() -> Self {
        Self::new()
    }
}

/// Counts this frame towards the tutorials with the id `id` while tutorials run: the time their
/// action has been done grows by one frame. The id 0x18 runs its own update instead.
#[allow(deprecated)]
pub fn count_tutorial_frame(id: i32) {
    unsafe { ShowMovementTutorialUI(id) }
}

impl Pl0000 {
    /// Adds the bits of `actions` to the tutorial actions this character has done.
    #[allow(deprecated)]
    pub fn set_tutorial_actions_done(&mut self, actions: u32) {
        unsafe { Pl0000_SetTutorialActionDone(self, actions) }
    }

    /// The combo data of the weapon in slot `slot` (0..5), or the character's own combo data for that slot when the slot holds no weapon or the weapon carries none; `None` for slot 5 or more.
    pub fn weapon_attack_combo(&mut self, slot: usize) -> Option<&ExAtkCombo> {
        self.weapon_attack_combo_mut(slot).map(|combo| &*combo)
    }

    /// The combo data of the weapon in slot `slot` (0..5) for changes, or the character's own combo data for that slot when the slot holds no weapon or the weapon carries none; `None` for slot 5 or more.
    #[allow(deprecated)]
    pub fn weapon_attack_combo_mut(&mut self, slot: usize) -> Option<&mut ExAtkCombo> {
        if slot >= self.weapon_handle_arr_5.len() {
            return None;
        }
        let slot = i32::try_from(slot).ok()?;
        unsafe { Pl0000_GetWeaponsExAtkCombo(self, slot).as_mut() }
    }

    /// [`Self::weapon_attack_combo_mut`] for the current weapon slot; `None` while the current slot index is negative or 5 or more.
    pub fn current_weapon_attack_combo(&mut self) -> Option<&mut ExAtkCombo> {
        let slot = usize::try_from(self.cur_weapon_index).ok()?;
        self.weapon_attack_combo_mut(slot)
    }

    /// Factor from 0.1 to 1 that grows with the distance to the lock-on point of the character's attack target; 1 without an attack target or when the target carries no lock-on data.
    #[allow(deprecated)]
    pub fn lock_on_animation_speed(&mut self) -> f32 {
        unsafe { Pl0000_GetLockonProximityAnimSpeed(self) }
    }

    /// The attack stat of the character's level table row for its current level, the level clamped to the rows the table holds.
    #[allow(deprecated)]
    pub fn base_attack(&mut self) -> i32 {
        unsafe { Pl0000_GetBaseAttack(self) }
    }

    /// True while an A2 break state or the weak break flag is set, the weak phase has time left, or the character is exhausted.
    #[allow(deprecated)]
    pub fn is_weakened(&mut self) -> bool {
        unsafe { Pl0000_IsWeakened(self) }.get()
    }

    /// Multiplies the character's melee attack by `multiplier` for `duration` seconds of its time, replacing a running one, and plays its buff effect unless a buff or cure effect played in the last 10 frames; the time runs down only while the character is under player control.
    #[allow(deprecated)]
    pub fn set_melee_attack_multiplier(&mut self, multiplier: f32, duration: f32) {
        unsafe { Pl0000_SetMeleeAttackMultiplier(self, multiplier, duration) }
    }

    /// Multiplies the character's ranged attack by `multiplier` for `duration` seconds of its time, replacing a running one, and plays its buff effect unless a buff or cure effect played in the last 10 frames; the time runs down only while the character is under player control.
    #[allow(deprecated)]
    pub fn set_ranged_attack_multiplier(&mut self, multiplier: f32, duration: f32) {
        unsafe { Pl0000_SetRangedAttackMultiplier(self, multiplier, duration) }
    }

    /// Removes the fraction `multiplier` of the damage of melee hits taken (0.5 halves it) for `duration` seconds of the character's time, replacing a running one, and plays its buff effect unless a buff or cure effect played in the last 10 frames; the time runs down only while the character is under player control.
    #[allow(deprecated)]
    pub fn set_melee_defense_multiplier(&mut self, multiplier: f32, duration: f32) {
        unsafe { Pl0000_SetMeleeDefenseMultiplier(self, multiplier, duration) }
    }

    /// Removes the fraction `multiplier` of the damage of ranged hits taken (0.5 halves it) for `duration` seconds of the character's time, replacing a running one, and plays its buff effect unless a buff or cure effect played in the last 10 frames; the time runs down only while the character is under player control.
    #[allow(deprecated)]
    pub fn set_ranged_defense_multiplier(&mut self, multiplier: f32, duration: f32) {
        unsafe { Pl0000_SetRangedDefenseMultiplier(self, multiplier, duration) }
    }

    /// Makes `multiplier` the character's movement speed factor in place of its usual one for `duration` seconds of its time, replacing a running one, and plays its buff effect unless a buff or cure effect played in the last 10 frames; the time runs down only while the character is under player control.
    #[allow(deprecated)]
    pub fn set_movement_speed_multiplier(&mut self, multiplier: f32, duration: f32) {
        unsafe { Pl0000_SetMovementSpeedMultiplier(self, multiplier, duration) }
    }

    /// Multiplies the money from item drops and rewards by `multiplier`, rounded, for `duration` seconds of the character's time, replacing a running one, and plays its buff effect unless a buff or cure effect played in the last 10 frames; the time runs down only while the character is under player control.
    #[allow(deprecated)]
    pub fn set_gold_multiplier(&mut self, multiplier: f32, duration: f32) {
        unsafe { Pl0000_SetGoldMultiplier(self, multiplier, duration) }
    }

    #[allow(deprecated)]
    pub fn set_cooldown_reduction(&mut self, reduction: f32, duration: f32) {
        unsafe { Pl0000_SetCooldownReduction(self, reduction, duration) }
    }

    /// Runs the timed stagger immunity for `duration` seconds of the character's time, replacing a running one, and plays its buff effect unless a buff or cure effect played in the last 10 frames; the time runs down only while the character is under player control.
    #[allow(deprecated)]
    pub fn set_stagger_immunity(&mut self, duration: f32) {
        unsafe { Pl0000_SetStaggerImmunity(self, duration) }
    }

    /// Whether the timed melee attack multiplier still has time left.
    #[allow(deprecated)]
    pub fn is_melee_attack_buff_active(&mut self) -> bool {
        // SAFETY: `self` is a live `Pl0000`.
        unsafe { Pl0000_IsMeleeAttackMultiplierActive(self) }.get()
    }

    /// Whether the timed ranged attack multiplier still has time left.
    #[allow(deprecated)]
    pub fn is_ranged_attack_buff_active(&mut self) -> bool {
        // SAFETY: `self` is a live `Pl0000`.
        unsafe { Pl0000_IsRangedAttackMultiplierActive(self) }.get()
    }

    /// Whether the timed melee defense multiplier still has time left.
    #[allow(deprecated)]
    pub fn is_melee_defense_buff_active(&mut self) -> bool {
        // SAFETY: `self` is a live `Pl0000`.
        unsafe { Pl0000_IsMeleeDefenseMultiplierActive(self) }.get()
    }

    /// Whether the timed ranged defense multiplier still has time left.
    #[allow(deprecated)]
    pub fn is_ranged_defense_buff_active(&mut self) -> bool {
        // SAFETY: `self` is a live `Pl0000`.
        unsafe { Pl0000_IsRangedDefenseMultiplierActive(self) }.get()
    }

    /// Whether the timed cooldown reduction still has time left.
    #[allow(deprecated)]
    pub fn is_cooldown_reduction_active(&mut self) -> bool {
        // SAFETY: `self` is a live `Pl0000`.
        unsafe { Pl0000_IsCooldownReductionActive(self) }.get()
    }

    /// Whether the timed stagger immunity still has time left.
    #[allow(deprecated)]
    pub fn is_stagger_immune(&mut self) -> bool {
        // SAFETY: `self` is a live `Pl0000`.
        unsafe { Pl0000_IsStaggerImmunityActive(self) }.get()
    }

    /// Whether the timed movement speed multiplier still has time left.
    #[allow(deprecated)]
    pub fn is_movement_speed_buff_active(&mut self) -> bool {
        // SAFETY: `self` is a live `Pl0000`.
        unsafe { Pl0000_IsMovementSpeedMultiplierActive(self) }.get()
    }

    /// Whether the timed gold multiplier still has time left.
    #[allow(deprecated)]
    pub fn is_gold_buff_active(&mut self) -> bool {
        // SAFETY: `self` is a live `Pl0000`.
        unsafe { Pl0000_IsGoldMultiplierActive(self) }.get()
    }

    /// Melee attack factor the timed multiplier applies right now, 1.0 while it has no time left.
    #[allow(deprecated)]
    pub fn melee_attack_buff_multiplier(&mut self) -> f32 {
        // SAFETY: `self` is a live `Pl0000`.
        unsafe { Pl0000_GetActiveMeleeAttackMultiplier(self) }
    }

    /// Ranged attack factor the timed multiplier applies right now, 1.0 while it has no time left.
    #[allow(deprecated)]
    pub fn ranged_attack_buff_multiplier(&mut self) -> f32 {
        // SAFETY: `self` is a live `Pl0000`.
        unsafe { Pl0000_GetActiveRangedAttackMultiplier(self) }
    }

    /// Whether the auto-chips buff has time left; it makes every auto chip act as equipped.
    #[allow(deprecated)]
    pub fn is_auto_chips_buff_active(&mut self) -> bool {
        // SAFETY: `self` is a live `Pl0000`.
        unsafe { Pl0000_IsAutoChipsBuffActive(self) }.get()
    }

    /// Runs the auto-chips buff for `seconds`, clamped at zero; zero ends it.
    #[allow(deprecated)]
    pub fn set_auto_chips_buff(&mut self, seconds: f32) {
        // SAFETY: `self` is a live `Pl0000`.
        unsafe { Pl0000_SetAutoChipsBuff(self, seconds.max(0.0)) }
    }

    /// Length in seconds the auto-chips buff was last set to.
    pub fn auto_chips_buff_duration(&self) -> f32 {
        self.auto_chips_buff_duration
    }

    /// Remaining seconds of the auto-chips buff.
    pub fn auto_chips_buff_remaining(&self) -> f32 {
        self.auto_chips_buff_timer
    }

    /// Destroys all active item buff effects and clears all twelve item buff durations and timers.
    #[allow(deprecated)]
    pub fn clear_item_buffs(&mut self) {
        // SAFETY: `self` is a live `Pl0000`, exclusively borrowed for clearing its buff sockets and timers.
        unsafe { Pl0000_ClearItemBuffsAndVfx(self) };
    }

    /// Length in seconds the melee attack buff was last set to.
    pub fn melee_attack_buff_duration(&self) -> f32 {
        self.melee_attack_multiplier_duration
    }

    /// Remaining seconds of the melee attack buff.
    pub fn melee_attack_buff_remaining(&self) -> f32 {
        self.melee_attack_multiplier_timer
    }

    /// Length in seconds the ranged attack buff was last set to.
    pub fn ranged_attack_buff_duration(&self) -> f32 {
        self.ranged_attack_multiplier_duration
    }

    /// Remaining seconds of the ranged attack buff.
    pub fn ranged_attack_buff_remaining(&self) -> f32 {
        self.ranged_attack_multiplier_timer
    }

    /// Length in seconds the melee defense buff was last set to.
    pub fn melee_defense_buff_duration(&self) -> f32 {
        self.melee_damage_taken_reduction_duration
    }

    /// Remaining seconds of the melee defense buff.
    pub fn melee_defense_buff_remaining(&self) -> f32 {
        self.melee_damage_taken_reduction_timer
    }

    /// Length in seconds the ranged defense buff was last set to.
    pub fn ranged_defense_buff_duration(&self) -> f32 {
        self.ranged_damage_taken_reduction_duration
    }

    /// Remaining seconds of the ranged defense buff.
    pub fn ranged_defense_buff_remaining(&self) -> f32 {
        self.ranged_damage_taken_reduction_timer
    }

    /// Length in seconds the pod cooldown reduction buff was last set to.
    pub fn cooldown_reduction_duration(&self) -> f32 {
        self.cooldown_reduction_duration
    }

    /// Remaining seconds of the pod cooldown reduction buff.
    pub fn cooldown_reduction_remaining(&self) -> f32 {
        self.cooldown_reduction_timer
    }

    /// Length in seconds the stagger immunity buff was last set to.
    pub fn stagger_immunity_duration(&self) -> f32 {
        self.stagger_immunity_duration
    }

    /// Remaining seconds of the stagger immunity buff.
    pub fn stagger_immunity_remaining(&self) -> f32 {
        self.stagger_immunity_timer
    }

    /// Length in seconds the movement speed buff was last set to.
    pub fn movement_speed_buff_duration(&self) -> f32 {
        self.movement_speed_multiplier_duration
    }

    /// Remaining seconds of the movement speed buff.
    pub fn movement_speed_buff_remaining(&self) -> f32 {
        self.movement_speed_multiplier_timer
    }

    /// Length in seconds the gold multiplier buff was last set to.
    pub fn gold_buff_duration(&self) -> f32 {
        self.gold_multiplier_duration
    }

    /// Remaining seconds of the gold multiplier buff.
    pub fn gold_buff_remaining(&self) -> f32 {
        self.gold_multiplier_timer
    }

    /// Length in seconds the E-Drug buff was last set to.
    pub fn e_drug_duration(&self) -> f32 {
        self.e_drug_duration
    }

    /// Remaining seconds of the E-Drug buff.
    pub fn e_drug_remaining(&self) -> f32 {
        self.e_drug_timer
    }

    /// Applies the E-Drug buff for `duration` seconds and emits its particle effect when its VFX cooldown allows.
    #[allow(deprecated)]
    pub fn apply_e_drug(&mut self, duration: f32) {
        // SAFETY: `self` is a live `Pl0000`.
        unsafe { Pl0000_ApplyEDrug(self, duration) };
    }

    /// Length in seconds the electricity immunity buff was last set to.
    pub fn electric_immunity_duration(&self) -> f32 {
        self.electric_immunity_duration
    }

    /// Remaining seconds of the electricity immunity buff.
    pub fn electric_immunity_remaining(&self) -> f32 {
        self.electric_immunity_timer
    }

    /// Ends the visual (ids 1 to 5 and 20 to 26), control (13 to 19) and sound (10 to 12 and 31 to 33) status abnormalities and the music distortions, and plays the cure effect unless a buff or cure effect played in the last 10 frames.
    #[allow(deprecated)]
    pub fn cure_all_statuses(&mut self) {
        unsafe { Pl0000_CureAllStatuses(self) }
    }

    /// Ends the visual status abnormalities (ids 1 to 5 and 20 to 26), resetting the screen filter and their particle effects, and plays the cure effect unless a buff or cure effect played in the last 10 frames.
    #[allow(deprecated)]
    pub fn cure_mosaic_blindness(&mut self) {
        unsafe { Pl0000_CureMosaicBlind(self) }
    }

    /// Ends the control status abnormalities (ids 13 to 19) and plays the cure effect unless a buff or cure effect played in the last 10 frames.
    #[allow(deprecated)]
    pub fn cure_control(&mut self) {
        unsafe { Pl0000_CureControl(self) }
    }

    /// Ends the music distortions and the sound status abnormalities (ids 10 to 12 and 31 to 33), and plays the cure effect unless a buff or cure effect played in the last 10 frames.
    #[allow(deprecated)]
    pub fn cure_audio_abnormalities(&mut self) {
        unsafe { Pl0000_CureAudioAbnormalities(self) }
    }

    /// Whether one of this character's status abnormalities still has time left.
    pub fn has_running_state_abnormality(&self) -> bool {
        self.state_abnormalities
            .as_slice()
            .iter()
            .any(|entry| entry.duration > 0.0 && entry.timer / entry.duration > 0.0)
    }

    /// Level of the highest equipped `chip`, 0 for +0 up to 8 for +8, counting the chips copied from a recovered body while they run; `None` without one, and 8 for `HijackBoost` and `AlienCells` while one global flag is set.
    #[allow(deprecated)]
    pub fn chip_level(&mut self, chip: ChipId) -> Option<u32> {
        let level = unsafe { Pl0000_GetChipLevel(self, chip) };
        u32::try_from(level).ok()
    }

    /// Whether [`Self::chip_level`] finds a level for `chip`: it is equipped, among the running chips copied from a recovered body, or forced by the global flag.
    pub fn has_chip(&mut self, chip: ChipId) -> bool {
        self.chip_level(chip).is_some()
    }

    /// Effect value of every equipped `chip` and the matching chips copied from a recovered body while they run, summed from the chip skill table and limited to the value of one +8 chip; for `Resilience` the larger of the sum and that value.
    #[allow(deprecated)]
    pub fn chip_bonus(&mut self, chip: ChipId) -> f32 {
        unsafe { Pl0000_AggregatePassiveSkillBonus(self, chip, 0) }
    }

    /// Whether the three chips copied from a recovered body count as equipped right now.
    #[allow(deprecated)]
    pub fn is_recovered_chips_active(&mut self) -> bool {
        // SAFETY: `self` is a live `Pl0000`.
        unsafe { Pl0000_IsRecoveredChipsActive(self) }.get()
    }

    /// Length in seconds the chips copied from a recovered body were last granted for.
    pub fn recovered_chips_duration(&self) -> f32 {
        self.recovered_chips_duration
    }

    /// Remaining seconds the chips copied from a recovered body stay equipped.
    pub fn recovered_chips_remaining(&self) -> f32 {
        self.recovered_chips_timer
    }

    #[allow(deprecated)]
    pub fn attack_multiplier(&mut self) -> f32 {
        unsafe { Pl0000_GetAttackMultiplier(self) }
    }

    /// Whether one of the two weapons of the current weapon set is `wp0075` at weapon level 4; always false while the weapon set index is 2.
    #[allow(deprecated)]
    pub fn has_max_level_type40_blade(&mut self) -> bool {
        unsafe { Pl0000_IsType40BladeMaxLevel(self) }.get()
    }

    /// Whether the timed electricity immunity still has time left; false when none was set.
    #[allow(deprecated)]
    pub fn is_electricity_immune(&mut self) -> bool {
        unsafe { Pl0000_is_electricity_immune(self) }.get()
    }

    /// Raises the uninteractable timer to `duration` 60 fps frames when it is lower, and clears it when `duration` is 0 or less; the player is uninteractable while the timer is above 0.
    #[allow(deprecated)]
    pub fn set_interaction_timeout(&mut self, duration: f32) {
        unsafe { Pl0000_SetInteractionTimeout(self, duration) }
    }

    /// Whether the character's pod flashlight is on, as the character records it.
    pub fn flashlight_enabled(&self) -> bool {
        self.flashLightIsActive > 0
    }

    /// Turns the flashlight of the character's current pod on; nothing happens while it is on already or the character has no pod.
    #[allow(deprecated)]
    pub fn enable_flashlight(&mut self) {
        unsafe { Pl0000_onFlashLight(self) }
    }

    /// Turns the flashlight of the character's current pod off; nothing happens while it is off or the character has no pod.
    #[allow(deprecated)]
    pub fn disable_flashlight(&mut self) {
        unsafe { Pl0000_offFlashLight(self) }
    }

    /// The flight unit the character holds by handle, `None` when it holds none or the unit is gone.
    pub fn flight_unit(&self) -> Option<&BehaviorFlightUnit> {
        self.m_handleFlightSuit.get_behavior::<BehaviorFlightUnit>()
    }

    /// The flight unit the character holds by handle, for changes; `None` in the same cases as [`Self::flight_unit`].
    pub fn flight_unit_mut(&mut self) -> Option<&mut BehaviorFlightUnit> {
        self.m_handleFlightSuit
            .get_behavior_mut::<BehaviorFlightUnit>()
    }

    #[allow(deprecated)]
    pub fn reset_flight_unit_attachments(&mut self) -> Option<&mut BehaviorFlightUnit> {
        unsafe { Pl0000_GetFlightUnit(self).as_mut() }
    }

    /// Whether events and grabs must leave the player alone right now.
    #[allow(deprecated)]
    pub fn is_uninteractable(&mut self) -> bool {
        unsafe { Pl0000_IsUninteractable(self) != 0 }
    }

    /// Raises the uninteractable timer to `value` when it is lower; the player is uninteractable
    /// while the timer is above 0.
    pub fn extend_uninteractable(&mut self, value: f32) {
        if self.uninteractable_timer < value {
            self.uninteractable_timer = value;
        }
    }

    /// Remaining uninteractable timer in 60 fps frames.
    pub fn uninteractable_timer(&self) -> f32 {
        self.uninteractable_timer
    }

    /// Sets the uninteractable timer in 60 fps frames, clamped at zero.
    pub fn set_uninteractable_timer(&mut self, frames: f32) {
        self.uninteractable_timer = frames.max(0.0);
    }

    /// Whether the character is in the dash animation state.
    pub fn is_dodging(&self) -> bool {
        self.state == AnimationState::Dash
    }

    /// Whether the character is in the perfect evade animation state.
    pub fn is_perfect_evading(&self) -> bool {
        self.state == AnimationState::Perfect_Evade
    }

    /// Remaining dash cooldown in 60 fps frames before another dash can start.
    pub fn dash_cooldown(&self) -> f32 {
        self.dash_cooldown_timer
    }

    /// Sets the dash cooldown in 60 fps frames, clamped at zero.
    pub fn set_dash_cooldown(&mut self, frames: f32) {
        self.dash_cooldown_timer = frames.max(0.0);
    }

    /// Elapsed time in seconds spent in the current dash state.
    pub fn dash_elapsed_secs(&self) -> f32 {
        self.dash_elapsed_time
    }

    /// Whether an incoming attack currently qualifies for a perfect evade this frame.
    pub fn is_perfect_evade_ready(&self) -> bool {
        self.perfect_evade_ready.get()
    }

    /// Prevents a perfect evade from triggering on this frame.
    pub fn suppress_perfect_evade_this_frame(&mut self) {
        self.perfect_evade_ready = BOOL::FALSE;
    }

    /// Clears dash held, pressed, and buffered input for this frame.
    pub fn suppress_dodge_this_frame(&mut self) {
        self.controller
            .clear_action(CCFlags::Dash, Some(InputBuffer::Dash));
    }

    /// 60 fps frames left in which every hit after a taken one is ignored; only the AutoChainDamage chip sets it.
    pub fn post_hit_invincible_frames(&self) -> f32 {
        self.post_hit_invincible_timer
    }

    /// Sets the 60 fps frames in which every hit is ignored, clamped at zero; only the AutoChainDamage chip sets it otherwise.
    pub fn set_post_hit_invincible_frames(&mut self, frames: f32) {
        self.post_hit_invincible_timer = frames.max(0.0);
    }

    /// 60 fps frames left of the shot barrier, which blocks only hit types 0, 0x3c..0x42 and 0x5a.
    pub fn shot_barrier_frames(&self) -> f32 {
        self.shot_barrier_timer
    }

    /// Sets the shot barrier in 60 fps frames, clamped at zero; it blocks only hit types 0, 0x3c..0x42 and 0x5a.
    pub fn set_shot_barrier_frames(&mut self, frames: f32) {
        self.shot_barrier_timer = frames.max(0.0);
    }

    /// 60 fps frames left of the hit barrier, which blocks every hit type but 0, 0x3c..0x42, 0x43, 0x59, 0x5a and 0x5d.
    pub fn hit_barrier_frames(&self) -> f32 {
        self.hit_barrier_timer
    }

    /// Sets the hit barrier in 60 fps frames, clamped at zero; hit types 0, 0x3c..0x42, 0x43, 0x59, 0x5a and 0x5d pass it.
    pub fn set_hit_barrier_frames(&mut self, frames: f32) {
        self.hit_barrier_timer = frames.max(0.0);
    }

    /// Yaw in radians the current hit reaction turns the character to, towards where the hit came from.
    pub fn hit_reaction_yaw(&self) -> f32 {
        self.hit_reaction_yaw
    }

    /// The entity that dealt the last hit taken, a character, a weapon or a bullet; empty when it no longer existed.
    pub fn last_hit_dealer(&self) -> EntityHandle {
        self.last_hit_dealer
    }

    /// The record of the last hit taken, `None` until one is stored after the last continue.
    pub fn last_hit(&self) -> Option<&cDmgHitWk> {
        self.has_last_hit.get().then_some(&self.last_hit)
    }

    /// The entity whose attack last made a perfect evade available; it stays after the evade window closes.
    pub fn perfect_evade_dealer(&self) -> Option<EntityHandle> {
        let dealer = self.perfect_evade_dealer;
        dealer.is_some().then_some(dealer)
    }

    /// The first hit the evade volume caught, which decides perfect evades and auto dashes; no damage is applied from it.
    #[allow(deprecated)]
    pub fn evade_sensor_hit(&mut self) -> Option<&cDmgHitWk> {
        // SAFETY: `ex_dmg_evade` belongs to this live `Pl0000`, and a missing hit comes back null.
        unsafe { ExDamage_GetDmgHitWkByIndex(&mut self.ex_dmg_evade, 0).as_ref() }
    }

    /// Hit stop on the character and its weapons for `frames` at time scale `scale` after `delay` updates, both clamped at zero; delay 0 also cancels a queued one.
    #[allow(deprecated)]
    pub fn start_hit_stop(&mut self, frames: i32, scale: f32, delay: i32) {
        // SAFETY: `self` is a live `Pl0000`.
        unsafe { Pl0000_vSetHitStop(self, frames.max(0), scale, delay.max(0)) }
    }

    /// The queued hit stop as (frames, time scale, updates left), `None` for an immediate one or none; the wait runs only while the character has an entity.
    pub fn pending_hit_stop(&self) -> Option<(i32, f32, i32)> {
        (self.delayed_hit_stop_delay > 0).then_some((
            self.delayed_hit_stop_frames,
            self.delayed_hit_stop_scale,
            self.delayed_hit_stop_delay,
        ))
    }

    /// Drops the queued hit stop before it starts; the wait runs only while the character has an entity.
    pub fn cancel_pending_hit_stop(&mut self) {
        self.delayed_hit_stop_delay = 0;
    }

    /// Raises the M shield without the pod program at charge level `level` (clamped to 0..=2) for `seconds` (clamped at zero).
    #[allow(deprecated)]
    pub fn start_m_shield(&mut self, level: i32, seconds: f32) {
        // SAFETY: `self` is a live `Pl0000`.
        unsafe { Pl0000_StartMShield(self, level.clamp(0, 2), seconds.max(0.0)) }
    }

    /// Raises the P shield without the pod program at charge level `level` (clamped to 0..=2) for `seconds` (clamped at zero).
    #[allow(deprecated)]
    pub fn start_p_shield(&mut self, level: i32, seconds: f32) {
        // SAFETY: `self` is a live `Pl0000`.
        unsafe { Pl0000_StartPShield(self, level.clamp(0, 2), seconds.max(0.0)) }
    }

    /// Pod charge level 0..=2 of the M shield, `None` while it is down.
    pub fn m_shield_level(&self) -> Option<i32> {
        (self.mshield_level >= 0).then_some(self.mshield_level)
    }

    /// Seconds left of the M shield.
    pub fn m_shield_remaining_secs(&self) -> f32 {
        self.mshield_timer
    }

    /// Pod charge level 0..=2 of the P shield, `None` while it is down.
    pub fn p_shield_level(&self) -> Option<i32> {
        (self.pshield_level >= 0).then_some(self.pshield_level)
    }

    /// Seconds left of the P shield.
    pub fn p_shield_remaining_secs(&self) -> f32 {
        self.pshield_timer
    }

    /// Whether berserk mode is on, which only A2 enters; the flag alone does not stop the berserk loop sound.
    pub fn is_berserk_active(&self) -> bool {
        self.berserk_active.get()
    }

    /// 60 fps frames until the next berserk health drain; a berserk start keeps the value left before, 60 after a continue.
    pub fn berserk_drain_timer(&self) -> f32 {
        self.berserk_drain_timer
    }

    /// Sets the 60 fps frames until the next berserk health drain, clamped at zero; a berserk start does not reset it.
    pub fn set_berserk_drain_timer(&mut self, frames: f32) {
        self.berserk_drain_timer = frames.max(0.0);
    }

    /// Self-destruct charge as a fraction 0..=1, shared by the own self-destruct, the A2 berserk start and a hijacked machine's.
    pub fn self_destruct_progress(&self) -> f32 {
        (self.self_destruct_charge / 120.0).clamp(0.0, 1.0)
    }

    /// 60 fps frames left of the self-destruct lock after a hijacked machine's; it counts down only while the input is released.
    pub fn self_destruct_cooldown(&self) -> f32 {
        self.self_destruct_cooldown
    }

    /// Sets the self-destruct lock in 60 fps frames, clamped at zero; it counts down only while the input is released.
    pub fn set_self_destruct_cooldown(&mut self, frames: f32) {
        self.self_destruct_cooldown = frames.max(0.0);
    }

    /// Whether the self-destruct charge running now is a hijacked machine's.
    pub fn is_charging_hijack_self_destruct(&self) -> bool {
        self.hijack_self_destruct_charging.get()
    }

    /// Self-destruct starts since the last ground contact; from 2 on, air attacks are blocked, and one A2 berserk start counts 2.
    pub fn air_self_destruct_count(&self) -> i32 {
        self.air_self_destruct_count
    }

    /// Whether the character is exhausted after a self-destruct explosion or a berserk burn-out.
    pub fn is_exhausted(&self) -> bool {
        self.exhausted.get()
    }

    /// Seconds left of the exhaustion; it counts down only in the stagger-walk states.
    pub fn exhausted_remaining_secs(&self) -> f32 {
        self.exhausted_timer
    }

    /// Exhausts the character for `exhausted_secs`, then weakens it for `weak_secs`, both clamped at zero and counted only in the stagger-walk states; the weak length is not cleared after use.
    pub fn exhaust(&mut self, exhausted_secs: f32, weak_secs: f32) {
        self.exhausted = BOOL::TRUE;
        self.exhausted_timer = exhausted_secs.max(0.0);
        self.exhausted_weak_duration = weak_secs.max(0.0);
    }

    /// Seconds left of the weak phase shared by failed hacking, virus or weak mode and exhaustion; it counts down only in the stagger-walk states.
    pub fn weak_remaining_secs(&self) -> f32 {
        self.weak_timer
    }

    /// Sets the weak phase shared by failed hacking, virus or weak mode and exhaustion in seconds, clamped at zero; it counts down only in the stagger-walk states.
    pub fn set_weak_secs(&mut self, seconds: f32) {
        self.weak_timer = seconds.max(0.0);
    }

    /// Clears the self-destruct charge, the exhaustion and the weak phase, also one from hacking or a virus, but not the A2 break states.
    #[allow(deprecated)]
    pub fn clear_self_destruct_weakness(&mut self) {
        // SAFETY: `self` is a live `Pl0000`.
        unsafe { Pl0000_ClearSelf_DestructWeakness(self) }
    }

    /// Whether the taunt state ran this frame; the taunt state sets it each frame and every update clears it.
    pub fn is_taunting(&self) -> bool {
        self.is_taunting.get()
    }

    /// Seconds the light attack input has been held, the trigger of the A2 taunt; it follows the swapped attack buttons setting.
    pub fn light_attack_hold_secs(&self) -> f32 {
        self.light_attack_hold_time
    }

    /// Whether pod fire input is active and not blocked by the shoot block timer.
    pub fn is_pod_firing(&self) -> bool {
        self.controller.is_shooting() && self.shoot_block_timer <= 0.0
    }

    /// Remaining shoot block timer in 60 fps frames.
    pub fn shoot_block_timer(&self) -> f32 {
        self.shoot_block_timer
    }

    /// Sets the shoot block timer in 60 fps frames, clamped at zero.
    pub fn set_shoot_block_timer(&mut self, frames: f32) {
        self.shoot_block_timer = frames.max(0.0);
    }

    /// Clears pod fire held, pressed, and buffered input for this frame without affecting pod programs.
    pub fn suppress_pod_fire_this_frame(&mut self) {
        self.controller
            .clear_action(CCFlags::Shoot, Some(InputBuffer::PodFire));
    }

    /// Writes what the vanilla scripted player states write every frame they run: the hit flags
    /// are kept, only act events below 9 run, and shooting stays blocked. The player's update
    /// clears the first two every frame.
    pub fn hold_scripted_state(&mut self) {
        self.keep_hit_flags = 1;
        self.suppress_act_events = 1;
        self.shoot_block_timer = 4.0;
    }

    /// Whether the playing clip marks this frame as the hit the vanilla grab states apply their
    /// damage on.
    pub fn grab_hit_frame(&self) -> bool {
        self.seq_flags_1 & 1 != 0
    }

    /// Makes the health the last damage left the current one, as the vanilla grab states do
    /// right after applying a hit.
    pub fn commit_health(&mut self) {
        self.health = self.m_iHealth2;
    }

    /// The mesh info of the character's model, which holds its meshes.
    pub fn mesh_info(&mut self) -> &mut crate::bindings::cModel::cModelWork::cMesh2Info {
        &mut self.BehaviorAppBase.Behavior.cObj.cModel.cMesh2Info
    }

    /// The object id the character was created as, such as `pl0000`, `pl0100` or `pl0200`.
    pub fn obj_id(&self) -> eObj {
        self.BehaviorAppBase.Behavior.cObj.objID
    }

    /// Current weapon type index.
    #[inline]
    pub fn weapon_type(&mut self) -> usize {
        unsafe { Pl0000_CurWeaponType(self) as usize }
    }

    /// The weapon in slot `slot` (0..5), `None` for slot 5 or more, an empty slot, or a weapon that is gone or not a weapon.
    #[inline]
    pub fn weapon(&mut self, slot: usize) -> Option<&mut BehaviorWeapon> {
        self.weapon_handle_arr_5
            .get(slot)
            .and_then(|h| h.get_behavior_mut::<BehaviorWeapon>())
    }

    /// Read-only weapon in slot `slot` (0..5), or `None` when out of range or absent.
    #[inline]
    pub fn weapon_ref(&self, slot: usize) -> Option<&BehaviorWeapon> {
        self.weapon_handle_arr_5
            .get(slot)
            .and_then(|h| h.get_behavior::<BehaviorWeapon>())
    }

    /// The player's `BehaviorWpParent` for `slot` — `wp_parent_handle_arr_5` is the
    /// weapon-parent analogue of [`Self::weapon`]'s `weapon_handle_arr_5` (same 5-slot
    /// layout). RTTI-checked and null-/stale-handle-safe.
    #[inline]
    pub fn wp_parent(&mut self, slot: usize) -> Option<&mut BehaviorWpParent> {
        if slot >= 5 {
            return None;
        }
        self.wp_parent_handle_arr_5[slot].get_behavior_mut::<BehaviorWpParent>()
    }

    /// [`Self::weapon`] for the current weapon slot; `None` also while the current slot index is negative.
    #[inline(always)]
    pub fn cur_weapon(&mut self) -> Option<&mut BehaviorWeapon> {
        self.weapon(self.cur_weapon_index as usize)
    }

    /// The weapon id of the weapon in each of the five slots, `None` where [`Self::weapon`] finds none.
    #[inline(always)]
    pub fn equipped_weapon_ids(&mut self) -> [Option<i32>; 5] {
        let mut out = [None; 5];
        for (slot, item) in out.iter_mut().enumerate() {
            *item = self.weapon(slot).map(|w| w.weaponId);
        }
        out
    }

    /// Whether one of the five weapon slots holds a weapon with the weapon id `weapon_id`.
    #[inline]
    pub fn has_weapon_equipped(&mut self, weapon_id: i32) -> bool {
        self.equipped_weapon_ids().contains(&Some(weapon_id))
    }

    /// Whether one of the five weapon slots holds `weapon`.
    pub fn has_equipped_weapon(&mut self, weapon: EWeapon) -> bool {
        self.has_weapon_equipped(i32::from(weapon))
    }

    /// Whether side snap is on for the input device the controller reads: the keyboard's flag
    /// while the keyboard is enabled, else the gamepad's while the gamepad is enabled. While it is
    /// on, movement turns the facing to the camera yaw plus or minus 90 degrees. A path camera
    /// that does not adjust the camera switches it on, and every physics and input update clears it.
    #[inline]
    pub fn side_snap_enabled(&self) -> bool {
        if !self.controller.keyboard_input_enabled {
            if self.controller.controller_input_enabled.get() {
                self.controller.gamepad_handler.side_snap_enabled != 0
            } else {
                false
            }
        } else {
            self.controller.keyboard_handler.side_snap_enabled != 0
        }
    }

    /// Shorthand for `&mut self.BehaviorAppBase`.
    #[inline]
    pub fn bab_mut(&mut self) -> &mut BehaviorAppBase {
        &mut self.BehaviorAppBase
    }

    /// Current sub-state step of the movement state machine.
    #[inline]
    pub fn sub_state(&self) -> u32 {
        self.sub_state
    }

    /// Sets the sub-state step of the movement state machine.
    #[inline]
    pub fn set_sub_state(&mut self, sub_state: u32) {
        self.sub_state = sub_state;
    }

    /// Advances sub_state by 1.
    #[inline]
    pub fn advance_sub_state(&mut self) {
        self.sub_state += 1;
    }

    /// Secondary sub-state parameter of the movement state machine.
    #[inline]
    pub fn sub_sub_state(&self) -> i32 {
        self.sub_sub_state
    }

    /// Sets the secondary sub-state parameter of the movement state machine.
    #[inline]
    pub fn set_sub_sub_state(&mut self, value: i32) {
        self.sub_sub_state = value;
    }

    /// Active primary sequence flag bitmask combined across playing clips.
    #[inline]
    pub fn seq_flags_0(&self) -> u32 {
        self.seq_flags_0
    }

    /// Active secondary sequence flag bitmask combined across playing clips.
    #[inline]
    pub fn seq_flags_1(&self) -> u32 {
        self.seq_flags_1
    }

    /// Controls whether returning to neutral preserves the active weapon stance.
    #[inline]
    pub fn set_keep_weapon_stance_on_neutral(&mut self, keep: bool) {
        self.keep_weapon_stance_on_neutral = u32::from(keep);
    }

    /// Current state variant parameter.
    #[inline]
    pub fn state_variant(&self) -> u32 {
        self.state_variant
    }

    #[inline]
    pub fn set_state_variant(&mut self, variant: u32) {
        self.state_variant = variant;
    }

    /// Returns whether this player has an active lock-on target.
    pub fn has_lockon(&mut self) -> bool {
        !self.resolve_lockon_ptr().is_null()
    }

    /// The lock-on extension of the manual lock-on target, null when the handle points to no
    /// entity or the entity carries none. A pointer, so the caller holds no borrow on `self`.
    pub fn resolve_lockon_ptr(&mut self) -> *mut ExLockOn {
        self.manual_lockon_entity
            .get_behavior_mut::<Behavior>()
            .and_then(|behavior| behavior.behav_ext_info.get_mut::<ExLockOn>())
            .map_or(null_mut(), from_mut)
    }

    ///Teleports cleanly without voids etc. Uses Pl0000::ResetPlayerAtPosRot.
    ///Resets the camera to the player and applies no freeze frames.
    pub fn teleport(&mut self, new_location: &cVec3, new_rotation: &cVec3) {
        self.teleport_with(new_location, new_rotation, true, 0.0);
    }

    ///Full-control variant of [`teleport`]. `reset_camera = true` re-targets
    ///the camera at the player; `freeze_duration` (seconds) holds input/
    ///animation briefly to mask the position jump.
    pub fn teleport_with(
        &mut self,
        new_location: &cVec3,
        new_rotation: &cVec3,
        reset_camera: bool,
        freeze_duration: f32,
    ) {
        self.dismount();
        self.reset_at_pos_rot(*new_location, *new_rotation, reset_camera, freeze_duration);
    }

    /// Repositions the player to `pos` and `rot` without dismounting first.
    pub fn reset_at_pos_rot(
        &mut self,
        mut pos: cVec3,
        mut rot: cVec3,
        reset_camera: bool,
        freeze_duration: f32,
    ) {
        // SAFETY: `self` is exclusively borrowed and `pos`/`rot` are valid local vectors.
        unsafe {
            Pl0000_ResetPlayerAtPosRot(
                self,
                &mut pos,
                &mut rot,
                u32::from(reset_camera),
                freeze_duration,
            );
        }
    }

    ///Makes the player drop dead
    pub fn kill(&mut self) {
        unsafe {
            Pl0000_Kill(self);
        }
    }
    /// The character's own health record in hit points, the one damage lowers and [`Self::commit_health`] copies to the behavior's health.
    pub const fn get_health_player(&self) -> i32 {
        self.m_iHealth2
    }
    /// Sets the character's own health record in hit points, the one damage lowers and [`Self::commit_health`] copies to the behavior's health; nothing is clamped.
    pub const fn set_health_player(&mut self, new_health: i32) {
        self.m_iHealth2 = new_health;
    }
    ///Covers screen slightly and shows warning ui
    pub fn set_state_mosaic(&mut self) {
        unsafe {
            Pl0000_setStateMosaic(self);
        }
    }

    ///Makes the player get a popola booze effect
    pub fn drink_liquor(&mut self) {
        unsafe {
            Pl0000_ConsumeLiquor(self);
        }
    }

    /// Ends the music distortions (the booze LFO and the 8-bit filter); the screen effects stay.
    #[allow(deprecated)]
    pub fn clear_music_distortion(&mut self) {
        unsafe { Pl0000_ClearMusicDistortion(self, BOOL::TRUE) }
    }

    ///Covers screen slightly and shows warning ui
    pub fn set_walk_target(&mut self, location: &cVec3) {
        unsafe {
            Pl0000_setWalkTarget(self, from_ref(location).cast::<cVec4>().cast_mut());
        }
    }

    /// Ends a walk or run toward a target point, which otherwise drives the character's movement until it is within 1 world unit of the point on the ground plane.
    #[allow(deprecated)]
    pub fn clear_walk_target(&mut self) {
        unsafe {
            Pl0000_clearWalkTarget(self);
        }
    }

    /// Stores `location` as the turn target and puts the character into `AnimationState::TurnToTargetState`.
    pub fn set_turn_target(&mut self, location: &cVec3) {
        let mut target = *location;
        unsafe {
            Pl0000_setTurnTarget(self, &mut target);
        }
    }

    /// Keeps the EMP noise screen filter on while the character is under player control, whatever its status abnormalities; it stays until [`Self::clear_force_emp_noise`] or a continue.
    pub fn set_force_emp_noise(&mut self) {
        unsafe {
            Pl0000_setForceEmpNoise(self);
        }
    }

    /// Ends [`Self::set_force_emp_noise`], so the EMP noise screen filter again follows the character's status abnormalities.
    pub fn clear_force_emp_noise(&mut self) {
        unsafe {
            Pl0000_clearForceEmpNoise(self);
        }
    }

    /// Sets the HUD pollution gauge to `level` for this character, `INACTIVE` turning it off; nothing happens while the character has no entity or for a value outside the listed levels.
    pub fn set_ui_pollution_gauge(&mut self, level: PollutionGaugeLevel) {
        unsafe {
            match level {
                PollutionGaugeLevel::INACTIVE => Pl0000_clearUIPollutionGauge(self),
                PollutionGaugeLevel::LV1 => Pl0000_setUIPollutionGaugeLv1(self, 1.0),
                PollutionGaugeLevel::LV2 => Pl0000_setUIPollutionGaugeLv2(self, 1.0),
                PollutionGaugeLevel::LV3 => Pl0000_setUIPollutionGaugeLv3(self, 1.0),
                PollutionGaugeLevel::LV4 => Pl0000_setUIPollutionGaugeLv4(self, 1.0),
                PollutionGaugeLevel::LV5 => Pl0000_setUIPollutionGaugeLv5(self, 1.0),
                PollutionGaugeLevel::LV6 => Pl0000_setUIPollutionGaugeLv6(self, 1.0),
                PollutionGaugeLevel::LV7 => Pl0000_setUIPollutionGaugeLv7(self, 1.0),
                _ => {}
            }
        }
    }

    pub fn add_red_girl(&mut self) {
        unsafe {
            Pl0000_addRedGirl(self);
        }
    }

    pub fn lost_red_girl(&mut self) {
        unsafe {
            Pl0000_lostRedGirl(self);
        }
    }

    /// Sets the pod-move-mode flag and puts the character into `AnimationState::PodMoveMode`.
    pub fn start_pod_move_mode(&mut self) {
        self.is_in_podmove_mode = BOOL::TRUE;
        self.set_animation_state(AnimationState::PodMoveMode, 0, 0, 0);
    }

    /// Clears the pod-move-mode flag and puts the character into `AnimationState::Neutral`.
    pub fn end_pod_move_mode(&mut self) {
        self.is_in_podmove_mode = BOOL::FALSE;
        self.set_animation_state(AnimationState::Neutral, 0, 0, 0);
    }

    #[allow(deprecated)]
    pub fn set_virus_mode(&mut self) {
        unsafe {
            Pl0000_setVirusMode(self);
        }
    }

    #[allow(deprecated)]
    pub fn end_virus_mode(&mut self) {
        unsafe {
            Pl0000_endVirusMode(self);
        }
    }

    /// Starts level-1 virus: while the character has health, the next update and then each wait put it into its virus reaction state with a spark effect and the spark sound, the first wait 1800 frames at 60 fps and each next one 60 frames shorter, down to 600.
    pub fn start_virus_lvl_1(&mut self) {
        unsafe {
            Pl0000_startVirusLv1(self);
        }
    }

    /// Starts level-2 virus: while the character has health, the next update and then every 1800 frames at 60 fps put it into its virus reaction state with a spark effect and the spark sound and weaken it, for 5 seconds the first time and 5 more each time up to 20.
    pub fn start_virus_lvl_2(&mut self) {
        unsafe {
            Pl0000_startVirusLv2(self);
        }
    }

    /// Puts the character into `AnimationState::LaserKillState` unless it is in that state already.
    pub fn start_laser_kill(&mut self) {
        unsafe {
            Pl0000_startLaserKill(self);
        }
    }

    /// Turns weak mode on: while the character has health, the next update and then every 600 to 900 frames at 60 fps weaken it for a random 5 to 10 seconds with a spark effect and the spark sound, each roll stepping the main RNG outside an active session rule.
    pub fn start_weak_mode(&mut self) {
        unsafe {
            Pl0000_startWeakMode(self);
        }
    }

    /// Turns weak mode off; a weak phase already running keeps its time.
    pub fn end_weak_mode(&mut self) {
        unsafe {
            Pl0000_endWeakMode(self);
        }
    }

    /// Turns training mode on: damage from hits leaves the character at 1 health at least.
    pub fn start_training(&mut self) {
        unsafe {
            Pl0000_startTraining(self);
        }
    }

    /// Turns training mode off, so damage from hits can bring the character's health to 0 again.
    pub fn end_training(&mut self) {
        unsafe {
            Pl0000_endTraining(self);
        }
    }

    pub fn on_tower_mode(&mut self) {
        unsafe {
            Pl0000_onTowerMode(self);
        }
    }

    pub fn off_tower_mode(&mut self) {
        unsafe {
            Pl0000_offTowerMode(self);
        }
    }

    pub fn set_black_out(&mut self) {
        unsafe {
            Pl0000_set2BBlackOut(self);
        }
    }

    ///Deals damage to a player and kills them if they are dead
    pub fn apply_damage(&mut self, dmg: u32) {
        if self.m_iHealth2 == 0 {
            return;
        }
        if self.m_iHealth2 <= 1 {
            self.kill();
        } else {
            self.m_iHealth2 -= dmg as i32;
        }
    }

    ///Makes the players weapons appear, taking `show_particles` into account
    pub fn show_weapons(&mut self, show_particles: bool) {
        if show_particles {
            unsafe {
                Pl0000_dispWeaponIn(self);
            }
        } else {
            unsafe {
                Pl0000_dispWeaponInNoEff(self);
            }
        }
    }

    ///Makes the players weapons disappear, taking `show_particles` into account
    pub fn hide_weapons(&mut self, show_particles: bool) {
        if show_particles {
            unsafe {
                Pl0000_dispWeaponOut(self);
            }
        } else {
            unsafe {
                Pl0000_dispWeaponOutNoEff(self);
            }
        }
    }

    ///Makes the player the controlled player
    pub fn control(&mut self) {
        unsafe {
            control_pl0000_entities_by_handle(&mut self.get_handle());
        }
    }

    /// Resolves the player's "neutral" animation state from current context
    /// (hijack active, podmove, flight unit, weakened, falling, etc.)
    pub fn set_animation_state_auto(&mut self) {
        unsafe { Pl0000_setAnimationStateAuto(self) };
    }

    /// While a hijack is active and the player is in partner-auto-play mode,
    /// snaps this player's transform (position, rotation, world matrix,
    /// identity matrix) onto the currently hijacked machine. No-op outside
    /// of hijack or when the hacking minigame is running.
    pub fn sync_to_hack_target(&mut self) {
        unsafe { Pl0000_sync_to_hack_target(self) };
    }

    /// Re-rolls `remote_control_noise_interval` from `random_min` / `random_max`
    pub fn reroll_random_parameter(&mut self) {
        let rand = unsafe { GetMicrosoftUnixRand() } as i32;
        self.remote_control_noise_interval =
            (self.random_max - self.random_min) * (rand % 0x65) as f32 * 0.01 + self.random_min;
    }

    /// Snaps this player's full transform (position, rotation, world matrix,
    /// identity matrix) onto whatever entity `handleEmHackLoop` currently
    /// points at. Returns `false` if the handle is empty / stale.
    pub fn snap_transform_to_hijacked(&mut self) -> bool {
        let handle = self.handleEmHackLoop;
        self.snap_transform_to_handle(handle)
    }

    /// Like [`snap_transform_to_hijacked`] but reads the target from an
    /// explicit handle snapshot instead of the live `handleEmHackLoop`.
    pub fn snap_transform_to_handle(&mut self, handle: EntityHandle) -> bool {
        let Some(em) = handle.get_behavior_mut::<EmBase>() else {
            return false;
        };
        let em_pos = em.get_pos();
        let em_rot_y = em.get_rot();
        let em_m_col = &mut em.m_matCol as *mut crate::bindings::Math::Matrix4x4f;
        let em_m_id = &mut em.m_identity as *mut crate::bindings::Math::Matrix4x4f;
        self.set_pos(em_pos);
        self.set_rot_full(crate::bindings::Hw::cVec3::new(0.0, em_rot_y, 0.0));
        unsafe {
            self.m_matCol = *em_m_col;
            self.m_identity = *em_m_id;
        }
        true
    }

    /// Releases hijack-control of the currently controlled enemy and
    /// returns the player to their original `hack_position`. The hacked
    /// machine is killed via `EmBase::KillAfterHackOver` regardless of
    /// `play_end_effect`. Pass `true` to also emit the end-particle.
    pub fn end_control_hack(&mut self, play_end_effect: bool) {
        unsafe {
            Funcs::Pl0000_endControlHack(self, if play_end_effect { 1 } else { 0 });
        }
    }

    /// Sets the accessory id the character wears to `accessory_id` and stores it for 2B, 9S or A2 by object id, or sets none when that id is worn already; ids 4 and 11 become none without their DLC, and 20 or more does nothing.
    #[allow(deprecated)]
    pub fn equip_accessory(&mut self, accessory_id: u32) {
        unsafe { Pl0000_EquipAccessory(self, accessory_id) }
    }

    /// Enables or disables the character's pod; a disabled pod starts no pod program, and the character's awake sets the flag again, disabled for A2 unless one scene state is set.
    pub const fn set_pod_enabled(&mut self, enabled: bool) {
        self.pod_disabled = if enabled { BOOL::FALSE } else { BOOL::TRUE };
    }

    /// Sets which of the character's four pod slots is the current pod, the one [`Self::get_pod`] returns; only the index changes.
    pub const fn set_pod(&mut self, pod: EPod) {
        self.pod_index = pod;
    }

    pub const fn is_manually_locked_on(&self) -> bool {
        self.is_manually_locked_on.get()
    }

    pub const fn set_attack_lockon_old_follow(&mut self, handle: EntityHandle) {
        self.attack_lockon_target = handle;
    }

    pub const fn set_anim_propulsion_scale(&mut self, value: f32) {
        self.anim_propulsion_scale = value;
    }

    ///sets a string flag on this Entity. Possible values include "player", "PLAYER", "", "buddy_A2" etc.
    pub fn set_ai_routine(&mut self, new_routine: &str) {
        unsafe {
            let Ok(cstr) = CString::new(new_routine) else {
                return;
            };
            setSceneEntity(cstr.as_cptr(), from_mut(&mut self.entity_info).cast());
        }
    }

    ///removes the body permanently or self destrics if self is the buddy
    pub fn destroy_buddy(&mut self) {
        unsafe {
            Pl0000_destroy_buddy(self);
        }
    }

    ///checks if the player has a buddy
    pub fn has_buddy(&mut self) -> bool {
        unsafe { Pl0000_hasBuddy(self) }.get()
    }

    ///Gets a mutable reference to the pod the player owns
    pub fn get_pod_mut<'a>(&self) -> Option<&'a mut BehaviorFunnel> {
        self.pod_handle_arr_4
            .get(usize::from(self.pod_index))
            .and_then(|h| h.get_behavior_mut::<BehaviorFunnel>())
    }
    ///Gets a reference to the pod the player owns
    pub fn get_pod<'a>(&self) -> Option<&'a BehaviorFunnel> {
        self.pod_handle_arr_4
            .get(usize::from(self.pod_index))
            .and_then(|h| h.get_behavior::<BehaviorFunnel>())
    }

    /// Pod in slot `slot` (0..4), or `None` when out of range or absent.
    #[inline]
    pub fn pod(&self, slot: usize) -> Option<&BehaviorFunnel> {
        self.pod_handle_arr_4
            .get(slot)
            .and_then(|h| h.get_behavior::<BehaviorFunnel>())
    }

    /// Mutable pod in slot `slot` (0..4), or `None` when out of range or absent.
    #[inline]
    pub fn pod_mut(&mut self, slot: usize) -> Option<&mut BehaviorFunnel> {
        self.pod_handle_arr_4
            .get(slot)
            .and_then(|h| h.get_behavior_mut::<BehaviorFunnel>())
    }

    /// Whether the pod's flashlight is on and `pos` lies in its cone: at most `range` ahead
    /// (0 = unlimited), no further sideways than `angle_deg` opens plus `near_radius`.
    pub fn flashlight_lights(
        &self,
        pos: cVec3,
        angle_deg: f32,
        range: f32,
        near_radius: f32,
    ) -> bool {
        let Some(pod) = self.get_pod() else {
            return false;
        };
        pod.flashlight_fx_socket.is_active()
            && pod.in_forward_cone(pos, angle_deg, range, near_radius)
    }

    ///Gets a mutable reference to the pod the player owns
    pub fn get_pods_mut(&self) -> [Option<&mut BehaviorFunnel>; 4] {
        self.pod_handle_arr_4
            .map(|pod_h| pod_h.get_behavior_mut::<BehaviorFunnel>())
    }

    /// Shows the boss HP gauge for this player. It hides once no request came for a while, so
    /// call it every frame it should stay.
    pub fn show_hp_gauge_boss(&mut self) {
        let handle = self.get_handle();
        UIEtcHudManager::with(|manager| manager.add_hp_gauge_request(handle, true));
    }

    /// Shows the normal HP gauge above this player. It hides once no request came for a while,
    /// so call it every frame it should stay.
    pub fn show_hp_gauge_normal(&mut self) {
        self.get_handle().request_hp_gauge(false);
    }

    /// Sets player in a flight unit
    #[allow(deprecated)]
    pub fn start_flight_unit(&mut self, with_weapons: bool) {
        unsafe {
            if with_weapons {
                Pl0000_startPhaseEventFlightUnit(self);

                return;
            }

            Pl0000_startPhaseEventFlightUnitNoWep(self);
        }
    }

    /// Sets player in a flight unit
    pub fn start_behind_flight_unit(&mut self) {
        unsafe {
            Pl0000_initBehindFreeShooting(self);
        }
    }

    /// Sets player out of a flight unit
    pub fn end_flight_unit(&mut self) {
        unsafe {
            Pl0000_endPhaseEventFlightUnit(self);
        }
    }

    /// Sets player out of a flight unit
    pub fn end_behind_flight_unit(&mut self) {
        unsafe {
            Pl0000_endBehindFreeShooting(self);
        }
    }

    /// Sets flight unit to white
    #[allow(deprecated)]
    pub fn set_flight_unit_white(&mut self) {
        unsafe {
            Pl0000_setFlightUnitWhite(self);
        }
    }

    /// Sets flight unit to black
    #[allow(deprecated)]
    pub fn set_flight_unit_black(&mut self) {
        unsafe {
            Pl0000_setFlightUnitBlack(self);
        }
    }

    /// Toggles the flashlight on the player pod
    pub fn toggle_flash_light(&mut self) {
        if self.flashLightIsActive != 0 {
            self.disable_flashlight();
        } else {
            self.enable_flashlight();
        }
    }

    /// Changes the player to the next player
    pub fn change_to_player(&mut self, player: &mut Pl0000) {
        unsafe {
            Pl0000_changePlayer(player);
        }
    }

    /// Changes the player to the next player
    #[allow(deprecated)]
    pub fn change_to_player_final(&mut self, player: &mut Pl0000) {
        unsafe {
            Pl0000_changePlayerFinal(player);
        }
    }

    /// Clears `IS_ACTIVE` on the player, the five weapons and the wig and hides their meshes.
    pub fn deactivate(&mut self) {
        let f = self.vt().vDeactivate;
        unsafe { f(self) }
    }

    /// Sets `IS_ACTIVE` and the mesh visibility of the player and the weapons from the
    /// transparency state.
    pub fn update_transparency(&mut self) {
        let f = self.vt().vUpdateTransparency;
        unsafe { f(self) }
    }

    /// The level- and equipment-derived maximum health.
    pub fn get_max_health(&mut self) -> i32 {
        let f = self.vt().vGetMaxHealth;
        let behavior: &mut Behavior = self;
        unsafe { f(behavior) }
    }

    /// The player's level.
    pub fn get_level(&mut self) -> i32 {
        let f = self.vt().vGetLevel;
        let bab: &mut BehaviorAppBase = self;
        unsafe { f(bab) }
    }

    /// Applies one hit of `damage`, scaled by `damage_scale`, honouring invincibility, chips and
    /// death.
    /// `level_diff` is passed as 0.
    pub fn apply_damage_player(
        &mut self,
        damage: i32,
        param_3: i32,
        damage_scale: f32,
        param_5: i32,
    ) {
        self.apply_damage_full(damage, BOOL(param_3), damage_scale, BOOL(param_5), 0);
    }

    /// Applies one hit of `damage` with every argument the game's own callers pass: whether the
    /// hit leaves at least 1 HP, its scale, whether it is a melee hit (picks the melee or ranged
    /// defence chip and damage reduction) and the attacker's level minus this player's.
    pub fn apply_damage_full(
        &mut self,
        damage: i32,
        non_lethal: BOOL,
        damage_scale: f32,
        is_melee: BOOL,
        level_diff: i32,
    ) {
        type ApplyDamage = unsafe extern "C" fn(*mut Pl0000, i32, BOOL, f32, BOOL, i32);
        // SAFETY: the vtable slot takes six arguments including `level_diff`.
        let f: ApplyDamage = unsafe { transmute(self.vt().vApplyDamage) };
        // SAFETY: `self` is a live Pl0000 and the arguments are the slot's own types.
        unsafe { f(self, damage, non_lethal, damage_scale, is_melee, level_diff) }
    }

    /// Plays the hit particle on `socket` and the hit sound for `dmg`.
    ///
    /// # Safety
    /// `socket`, `dmg`, `hit_pos`, and `hit_dir` must be valid pointers for the duration of the call (or null where permitted).
    pub unsafe fn play_hit_effect_and_sound(
        &mut self,
        socket: *mut ParticleSocket,
        dmg: *mut cDmgHitWk,
        hit_pos: *mut cVec4,
        hit_dir: *mut cVec4,
        mute_sound: i32,
        flags: u32,
    ) {
        let f = self.vt().vPlayHitEffectAndSound;
        let behavior: &mut Behavior = self;
        // SAFETY: caller guarantees all four pointers are valid for the vtable call.
        unsafe { f(behavior, socket, dmg, hit_pos, hit_dir, mute_sound, flags) }
    }

    /// Emits the sound `name` on this player and returns its handle.
    pub fn play_sound_related(&mut self, name: *const u8, flags: u32) -> u32 {
        let f = self.vt().vEmitSoundGlobal;
        let behavior: &mut Behavior = self;
        unsafe {
            f(
                behavior,
                name.cast::<c_str>().cast_mut(),
                SoundEventFlags::new_unchecked(flags as i32),
            )
        }
    }

    /// Bit 9 of the object flags.
    pub fn vfunc_0x4d8(&mut self) -> u32 {
        let f = self.vt().vIsNoAttack;
        u32::from(unsafe { f(self) }.get())
    }
}

const _: () = assert!(std::mem::offset_of!(SaveData, settings_ext) == 0x39740);

impl Pl0000 {
    /// The world matrix of the entity that carries a shooting section outside an air path, `None`
    /// outside such a section or while that entity is gone.
    #[allow(deprecated)]
    pub fn shooting_anchor_matrix(&mut self) -> Option<crate::bindings::Math::Matrix4x4f> {
        let mut out: crate::bindings::Math::Matrix4x4f = unsafe { crate::zeroed_unchecked() };
        unsafe { Funcs::Pl0000_GetTransform(self, &mut out) }
            .get()
            .then_some(out)
    }

    /// Blocks all limited player actions for 0.2 seconds.
    pub fn block_limited_actions_briefly(&mut self) {
        // SAFETY: `LimitAction` is a `u32` bitmask enum; setting all bits blocks every action flag.
        self.limited_action = unsafe { LimitAction::new_unchecked(u32::MAX) };
        self.timer_of_limit_action = 0.2;
    }

    /// Whether this player's current animation state and sub-state equal `state` and `substate`.
    pub fn is_in_state_and_substate(&self, state: AnimationState, substate: u32) -> bool {
        self.state == state && self.sub_state == substate
    }

    /// Whether this player is grounded and in a neutral or standard locomotion state suitable for interactions.
    #[allow(deprecated)]
    pub fn is_in_neutral_or_grounded_move_state(&self) -> bool {
        // SAFETY: `self` is a live `Pl0000` and the callee only reads its flags and state fields.
        unsafe { Pl0000_IsInNeutralOrGroundedMoveState(from_ref(self).cast_mut()) }.get()
    }

    /// Synchronizes this riding player's transform, skeleton, and camera target to its active mount, dismounting if gone.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn sync_riding_transform_to_mount(&mut self, _scene: &mut Scene<'_>) {
        // SAFETY: `self` is a live `Pl0000` and caller upholds the thread invariant.
        unsafe { Pl0000_SyncRidingTransformToMount(self) };
    }

    /// Registers `enemy`'s handle in this player's nearby-enemy handle list when space remains and `enemy` is alive.
    #[allow(deprecated)]
    pub fn try_register_nearby_enemy(&mut self, enemy: &mut EmBase) {
        // SAFETY: `self` and `enemy` are live references valid for the call.
        unsafe { Pl0000_TryRegisterNearbyEnemyHandle(self, enemy) };
    }

    /// Whether this player has a level-4 Engine Blade (`wp0076`) equipped in any of the 4 weapon slots.
    #[allow(deprecated)]
    pub fn has_max_level_engine_blade(&self) -> bool {
        // SAFETY: `self` is a live `Pl0000` and the callee only inspects equipped weapon slots and inventory levels.
        unsafe { Pl0000_WeaponsOperation(from_ref(self).cast_mut()) }.get()
    }

    /// Whether this character is in range and orientation to interact with `target`.
    #[allow(deprecated)]
    pub fn can_interact_with_entity(
        &self,
        target: &Entity,
        check_facing_angle: bool,
        check_target_front: bool,
        extra_range: f32,
    ) -> bool {
        // SAFETY: `self` and `target` are live references and the callee only reads them.
        unsafe {
            Pl0000_CanInteractWithEntity(
                from_ref(self).cast_mut(),
                from_ref(target).cast_mut(),
                i32::from(check_facing_angle),
                i32::from(check_target_front),
                extra_range,
            )
        }
        .get()
    }
}

/// Entity of the currently controlled player, or `None` when none is controlled.
#[with_unchecked]
#[allow(deprecated)]
pub fn controlled_player_entity(_scene: &Scene<'_>) -> Option<&'static mut Entity> {
    // SAFETY: caller upholds the scene-thread invariant and the returned pointer is checked for null.
    unsafe { GetControlledPlayer().as_mut() }
}

/// The active AI buddy of the controlled player when that buddy is 2B (`pl0000`), or `None`.
#[with_unchecked]
#[allow(deprecated)]
pub fn buddy_if_2b(_scene: &Scene<'_>) -> Option<&'static mut Pl0000> {
    // SAFETY: caller upholds the thread invariant and return pointer is checked for null.
    unsafe { Pl0000_getBuddyIfIs2B().as_mut() }
}

/// The active AI partner of the controlled player, or `None`.
#[with_unchecked]
#[allow(deprecated)]
pub fn partner_player<'t>(_scene: &'t mut Scene<'_>) -> Option<&'t mut Pl0000> {
    // SAFETY: caller holds exclusive scene access and return pointer is checked for null.
    unsafe { Pl0000_get_partner().as_mut() }
}

/// The active AI buddy of the controlled player when that buddy is 9S, or `None`.
#[with_unchecked]
#[allow(deprecated)]
pub fn buddy_if_9s<'t>(_scene: &'t mut Scene<'_>) -> Option<&'t mut Pl0000> {
    // SAFETY: caller holds exclusive scene access and return pointer is checked for null.
    unsafe { Pl0000_getBuddyIfIs9S().as_mut() }
}

/// The active AI buddy of the controlled player when that buddy is A2, or `None`.
#[with_unchecked]
#[allow(deprecated)]
pub fn buddy_if_a2<'t>(_scene: &'t mut Scene<'_>) -> Option<&'t mut Pl0000> {
    // SAFETY: caller holds exclusive scene access and return pointer is checked for null.
    unsafe { get_buddy_if_he_has_flag().as_mut() }
}

/// The active AI Pascal buddy when present, or `None`.
#[with_unchecked]
#[allow(deprecated)]
pub fn buddy_pascal<'t>(_scene: &'t mut Scene<'_>) -> Option<&'t mut Behavior> {
    // SAFETY: caller holds exclusive scene access and return pointer is checked for null.
    unsafe { GetControlledPlayerPascal().as_mut() }
}

/// World position of the currently controlled player (or zero when none is controlled).
#[with_unchecked]
#[allow(deprecated)]
pub fn controlled_player_pos(_token: &impl CanPlay) -> cVec3 {
    let mut out = cVec4::zero();
    // SAFETY: `out` is a valid local vector and caller upholds the thread invariant.
    unsafe { cVec4_get_controlled_player_pos(&mut out) };
    out.into()
}

/// The character the player controls right now, `None` when there is none.
#[allow(deprecated)]
pub fn played_character() -> Option<&'static mut Pl0000> {
    unsafe { GetPlayedCharacter().as_mut() }
}

impl Pl0000 {
    /// Updates the active talk interaction range relative to `origin`.
    #[allow(deprecated)]
    pub fn set_talk_range(&mut self, origin: &cVec3, talk_range: f32) {
        // SAFETY: `self` and `origin` are valid for the duration of the call.
        unsafe { Pl0000_set_talk_range(self, from_ref(origin).cast_mut(), talk_range) };
    }
}
