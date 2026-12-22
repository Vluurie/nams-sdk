//! Extensions: what a behavior can take part in.
//!
//! An ability such as being a lock-on target is not inherited. It is an extension: an object of
//! its own that knows its owner, kept in a small map on the behavior and found by type, and the
//! behavior has the ability only while the extension is attached. `BehaviorAppBase` and `EmBase`
//! already carry a set of them; a custom behavior adds what it still needs. Every extension class
//! answers one type id, handed out once per class and compared by the map lookup and by the
//! extension's own type check, so an entry found under a type id is an instance of that class.
//!
//! # Example
//!
//! The player's lock-on target is the entity behind the lock-on handle, and the point aimed at is
//! what that entity's lock-on extension reports:
//!
//! ```ignore
//! pl.manual_lockon_entity.get_ex_lockon().map(|lockon| lockon.get_lockon_location())
//! ```
//!
//! Any extension class goes through the same lookup:
//!
//! ```ignore
//! if let Some(catch) = em.behav_ext_info.get_mut::<ExCatch>() { .. }
//! ```

pub mod ex_attack;
pub mod ex_catch;
pub mod ex_damage;
pub mod ex_send_command;
pub mod lock_on;

use std::ffi::CStr;
use std::ptr::{from_ref, null_mut};

use crate::HasVTable;
use crate::bindings::Animation::AnimationManager;
use crate::bindings::BOOL;
use crate::bindings::Hw::cVec3;
use crate::bindings::Math::{Matrix4x4f, cVec4};
use crate::bindings::app::Enums::eObj;
use crate::bindings::cModel::Behavior::EmBase::Em_Info;
use crate::bindings::cModel::Behavior::{
    Behavior, BehaviorExtensionInfo, BehaviorWeapon, Entity,
};
use crate::bindings::cModel::BehaviorEx::Damage::ExDamage;
use crate::bindings::cModel::BehaviorEx::ExPartsRegions::ExPartsRegionTable;
use crate::bindings::cModel::BehaviorEx::{
    BehaviorExtension, ExActionState, ExAnimationTable, ExAtkCombo, ExAttack, ExBaseInfo,
    ExBezierPath, ExCatch, ExCollision, ExEmInfo, ExEnemyAreas, ExExpInfo, ExHackingEnemyInfo,
    ExHackingEt0022Info, ExHackingEt0023Info, ExHackingEt0024Info, ExHackingInfo, ExIK,
    ExLayoutParent, ExLockOn, ExNpc, ExSendCommand, ExUVAnim, ExWaypoint, ExWeaponInfo,
    IsBehaviorExtensionChildClass,
};
use crate::bindings::cModel::Entity::EntityHandle;
use crate::bindings::cModel::{cDmgHitWk, cPartsIK};
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    BehaviorExtension_Attach, BehaviorExtension_Detach, BehaviorExtensionInfo_GetByTypeId,
    ExAnimationTable_HasAnimType,
    ExAnimationTable_ResetActiveAnim, ExAnimationTable_SelectAnim, ExBezierPath_Clear,
    ExBezierPath_LoadEnemyWayBxm, ExBezierPath_vAdvancePath, ExBezierPath_vAdvancePathGuided,
    ExBezierPath_vAdvancePathWithRotation, ExEmInfo_BranchHit, ExEmInfo_BranchLand,
    ExEmInfo_BranchNear, ExEmInfo_BranchScrHit, ExEmInfo_CalcAttackTurnScale,
    ExEmInfo_GetCurrentEmInfo, ExEmInfo_HasCurrentMoveFlag21,
    ExEmInfo_IsActiveInfoTurnScaleEnabled, ExEmInfo_NextPart, ExEmInfo_PlayCurrentMoveAnim,
    ExEmInfo_SelectDirectAttack, ExEmInfo_TickCooldownTimer, ExEmInfo_TickCurrentMoveTimer,
    ExIK_ApplyPelvisOffsetY, ExIK_Init, ExIK_ResetState, ExIK_RestorePelvisOffsetY,
    ExIK_SetPartParams, ExIK_SetPelvisBone, ExIK_UpdateFootIK, ExLayoutParent_UpdateTransform,
    ExLayoutParent_update_orientation_matrix, ExLayoutParent_update_pos_from_world_pos,
    ExNpc_ClearAndSaveFlags, ExNpc_EnableAndSaveFlags, ExPartsRegionTable_ApplyDamageToPart,
    ExWaypoint_CreateRouteMove, ExWaypoint_PreUpdate, ExWaypoint_ResetPathState,
    GetTypeId_ExActionState, GetTypeId_ExAnimationTable, GetTypeId_ExAtkCombo, GetTypeId_ExAttack,
    GetTypeId_ExBaseInfo, GetTypeId_ExBezierPath, GetTypeId_ExCatch, GetTypeId_ExCollision,
    GetTypeId_ExDamage, GetTypeId_ExEmInfo, GetTypeId_ExEnemyAreas, GetTypeId_ExExpInfo,
    GetTypeId_ExHackingEnemyInfo, GetTypeId_ExHackingEt0022Info, GetTypeId_ExHackingEt0023Info,
    GetTypeId_ExHackingEt0024Info, GetTypeId_ExHackingInfo, GetTypeId_ExIK,
    GetTypeId_ExLayoutParent, GetTypeId_ExLockOn, GetTypeId_ExNpc, GetTypeId_ExPartsRegionTable,
    GetTypeId_ExSendCommand, GetTypeId_ExUVAnim, GetTypeId_ExWaypoint, GetTypeId_ExWeaponInfo,
};
use crate::bindings::hap::{EnemyAreasFlags, State as HapState};
use crate::bindings::lib::TypeId;
use crate::gameext::player::player_combat::ComboMoveRef;
use crate::{c_str, game_globals};

/// An extension class: the type id its instances answer to, the key the extension map stores
/// them under.
pub trait ExtensionClass: IsBehaviorExtensionChildClass {
    fn type_id() -> TypeId;
}

macro_rules! extension_classes {
    ($($class:ident => $getter:ident),* $(,)?) => {
        $(
            #[allow(deprecated)]
            impl ExtensionClass for $class {
                fn type_id() -> TypeId {
                    unsafe { $getter() }
                }
            }
        )*
    };
}

extension_classes! {
    ExActionState => GetTypeId_ExActionState,
    ExAnimationTable => GetTypeId_ExAnimationTable,
    ExAtkCombo => GetTypeId_ExAtkCombo,
    ExAttack => GetTypeId_ExAttack,
    ExBaseInfo => GetTypeId_ExBaseInfo,
    ExBezierPath => GetTypeId_ExBezierPath,
    ExCatch => GetTypeId_ExCatch,
    ExCollision => GetTypeId_ExCollision,
    ExDamage => GetTypeId_ExDamage,
    ExEmInfo => GetTypeId_ExEmInfo,
    ExEnemyAreas => GetTypeId_ExEnemyAreas,
    ExExpInfo => GetTypeId_ExExpInfo,
    ExHackingEnemyInfo => GetTypeId_ExHackingEnemyInfo,
    ExHackingEt0022Info => GetTypeId_ExHackingEt0022Info,
    ExHackingEt0023Info => GetTypeId_ExHackingEt0023Info,
    ExHackingEt0024Info => GetTypeId_ExHackingEt0024Info,
    ExHackingInfo => GetTypeId_ExHackingInfo,
    ExIK => GetTypeId_ExIK,
    ExLayoutParent => GetTypeId_ExLayoutParent,
    ExLockOn => GetTypeId_ExLockOn,
    ExNpc => GetTypeId_ExNpc,
    ExPartsRegionTable => GetTypeId_ExPartsRegionTable,
    ExSendCommand => GetTypeId_ExSendCommand,
    ExUVAnim => GetTypeId_ExUVAnim,
    ExWaypoint => GetTypeId_ExWaypoint,
    ExWeaponInfo => GetTypeId_ExWeaponInfo,
}

impl BehaviorExtension {
    /// Binds this extension to `owner`: a previous owner is unbound first, then the extension is
    /// entered into `owner`'s extension map under the type ids it reports and its own attach hook
    /// runs. `false` when that hook declines; the entry is removed again in that case.
    #[allow(deprecated)]
    pub fn attach(&mut self, owner: &mut Behavior) -> bool {
        unsafe { BehaviorExtension_Attach(self, owner) }
    }

    /// Unbinds this extension from its owner by running its detach hook, removing it from the owner's extension map, and clearing its owner reference.
    #[allow(deprecated)]
    pub fn detach(&mut self) {
        unsafe { BehaviorExtension_Detach(self) };
    }

    /// Whether this extension is attached to a behavior's extension table (non-null owner slot pointer).
    pub fn is_attached(&self) -> bool {
        !self.owner.is_null()
    }

    /// The behavior this extension is attached to, `None` before it is attached or when the extension map it points to names no owner.
    pub fn owner(&self) -> Option<&Behavior> {
        // SAFETY: `self.owner` is null or points to the owner slot holding a live `Behavior` pointer.
        unsafe { self.owner.as_ref().and_then(|slot| slot.as_ref()) }
    }

    /// Mutable access to the behavior this extension is attached to, `None` before it is attached or when the extension map it points to names no owner.
    pub fn owner_mut(&mut self) -> Option<&mut Behavior> {
        // SAFETY: `self.owner` is null or points to the owner slot holding a live `Behavior` pointer.
        unsafe { self.owner.as_ref().and_then(|slot| slot.as_mut()) }
    }

    /// This extension as `E` when its own type check answers `E`'s type id, `None` otherwise.
    pub fn downcast_mut<E: ExtensionClass>(&mut self) -> Option<&mut E> {
        let is_type = self.vt().vIsTypeId;
        if unsafe { is_type(self, E::type_id()) } {
            Some(unsafe { &mut *(self as *mut Self).cast::<E>() })
        } else {
            None
        }
    }
}

impl BehaviorExtensionInfo {
    /// The extension of class `E` attached to this behavior, `None` when it carries none.
    #[allow(deprecated)]
    pub fn get_mut<E: ExtensionClass>(&mut self) -> Option<&mut E> {
        unsafe { BehaviorExtensionInfo_GetByTypeId(self, E::type_id()).as_mut() }?.downcast_mut()
    }

    /// The extension that holds a placed entity's HAP state (`CREATED`, `DISABLE`, …), the one a
    /// `ConditionBlock` entity-state condition reads; `None` for an entity no layout placed.
    pub fn get_ex_action_state_mut(&mut self) -> Option<&mut ExActionState> {
        self.get_mut()
    }

    /// The extension that takes the command labels a `SendCommand` addresses to this entity;
    /// `None` for a behavior without one, which answers every such command with no.
    pub fn get_ex_send_command_mut(&mut self) -> Option<&mut ExSendCommand> {
        self.get_mut()
    }
}

impl ExActionState {
    /// Current HAP action state carried by this extension.
    pub fn state(&self) -> &HapState {
        &self.state
    }

    /// Mutable access to the HAP action state carried by this extension.
    pub fn state_mut(&mut self) -> &mut HapState {
        &mut self.state
    }

    /// Updates the stored action state to `state_crc` with `value`, signaling the owning behavior when the CRC changes.
    pub fn set_state_and_signal(&mut self, state_crc: u32, value: i32) {
        let local = HapState::from_crc(state_crc);
        let changed = self.state.crc != local.crc;
        self.state.copy_from(&local);
        self.state.state_value = value;
        if changed && let Some(owner) = self.owner_mut() {
            owner.signal_by_crc(state_crc);
        }
        drop(local);
    }
}

impl ExLayoutParent {
    /// Whether this entity currently follows a parent layout transform.
    pub fn has_layout_parent(&self) -> bool {
        self.has_layout_parent.get()
    }

    /// Cached position read from the entity's layout record.
    pub fn layout_position(&self) -> cVec3 {
        self.layout_pos
    }

    /// Cached euler rotation read from the entity's layout record.
    pub fn layout_rotation(&self) -> cVec3 {
        self.layout_rot
    }

    /// Cached transform matrix built from the entity's layout record.
    pub fn layout_matrix(&self) -> &Matrix4x4f {
        &self.layout_matrix
    }

    /// Computed world position after applying parent layout and relative offset.
    pub fn world_position(&self) -> cVec4 {
        self.position
    }

    /// Local offset relative to the parent layout transform.
    pub fn relative_position(&self) -> cVec4 {
        self.relative_pos
    }

    /// Additional orientation matrix composed onto the parent layout rotation.
    pub fn orientation_matrix(&self) -> &Matrix4x4f {
        &self.orientation_matrix
    }

    /// Recomputes and applies the owning behavior's world rotation and position from its layout parent.
    #[allow(deprecated)]
    pub fn update_transform(&mut self) {
        if self.owner().is_none() {
            return;
        }
        // SAFETY: `owner()` verified a live owning behavior before dereferencing it.
        unsafe { ExLayoutParent_UpdateTransform(self) };
    }

    /// Updates `relative_pos` so the layout-parented transform lands at `target_world_pos`.
    #[allow(deprecated)]
    pub fn update_pos_from_world_pos(&mut self, mut target_world_pos: cVec4) {
        if self.owner().is_none() {
            return;
        }
        // SAFETY: `owner()` verified a live owning behavior and `target_world_pos` is a local read during the call.
        unsafe { ExLayoutParent_update_pos_from_world_pos(self, &mut target_world_pos) };
    }

    /// Updates `orientation_matrix` to rotate the layout parent's forward axis toward `target_direction`.
    #[allow(deprecated)]
    pub fn update_orientation_matrix(&mut self, mut target_direction: cVec4) {
        if self.owner().is_none() {
            return;
        }
        // SAFETY: `owner()` verified a live owning behavior and `target_direction` is a local read during the call.
        unsafe { ExLayoutParent_update_orientation_matrix(self, &mut target_direction) };
    }
}

impl ExIK {
    /// Allocates `part_count` two-bone IK limb solvers on the scene work heap and binds `entity` as the owner.
    #[allow(deprecated)]
    pub fn init(&mut self, part_count: u32, entity: &mut Entity) -> bool {
        // SAFETY: `self` and `entity` are valid mutable references and `g_SceneWorkHeap` is the scene heap.
        unsafe {
            ExIK_Init(
                self,
                part_count,
                game_globals().g_SceneWorkHeap.as_ptr(),
                entity,
            )
        }
        .get()
    }

    /// Configures limb solver `part_index` with pole axis, three bone IDs, vertical clamp, raycast half-length, and alignment flags.
    #[allow(deprecated)]
    #[allow(clippy::too_many_arguments)]
    pub fn set_part_params(
        &mut self,
        part_index: u32,
        mut pole_axis: cVec4,
        upper_bone_id: u32,
        middle_bone_id: u32,
        end_bone_id: u32,
        min_offset_y: f32,
        raycast_half_length: f32,
        align_foot_to_normal: bool,
        use_ref_bone: bool,
    ) {
        if self.owner().is_none() {
            return;
        }
        // SAFETY: `owner()` verified a live owning behavior and `SetPartParams` bounds-checks `part_index`.
        unsafe {
            ExIK_SetPartParams(
                self,
                part_index,
                &mut pole_axis,
                upper_bone_id.cast_signed(),
                middle_bone_id.cast_signed(),
                end_bone_id.cast_signed(),
                min_offset_y,
                raycast_half_length,
                BOOL::from(align_foot_to_normal),
                BOOL::from(use_ref_bone),
            );
        }
    }

    /// Sets the bone receiving pelvis vertical offset (`None` for the model root transform) and clears the applied flag.
    #[allow(deprecated)]
    pub fn set_pelvis_bone(&mut self, bone_id: Option<u16>) {
        // SAFETY: `self` is a valid mutable `ExIK`.
        unsafe { ExIK_SetPelvisBone(self, bone_id.map_or(-1, i32::from)) };
    }

    /// Disables pelvis vertical offset by setting the pelvis bone id to `-2`.
    #[allow(deprecated)]
    pub fn disable_pelvis_offset(&mut self) {
        // SAFETY: `self` is a valid mutable `ExIK`.
        unsafe { ExIK_SetPelvisBone(self, -2) };
    }

    /// Configured pelvis bone id, or `None` when targeting the model root or disabled.
    pub fn pelvis_bone_id(&self) -> Option<u16> {
        (self.pelvis_bone_id >= 0).then_some(self.pelvis_bone_id as u16)
    }

    /// Whether pelvis offset adjustment is enabled (bone id greater than `-2`).
    pub fn is_pelvis_offset_enabled(&self) -> bool {
        self.pelvis_bone_id > -2
    }

    /// Current smoothed vertical offset applied to the pelvis bone.
    pub fn pelvis_offset_y(&self) -> f32 {
        self.pelvis_offset_y
    }

    /// Whether the pelvis vertical offset is currently applied to the skeleton.
    pub fn is_pelvis_offset_applied(&self) -> bool {
        self.pelvis_offset_applied.get()
    }

    /// Runs two-bone foot IK on all configured limbs; pass `true` to raycast ground or `false` to decay toward zero.
    #[allow(deprecated)]
    pub fn update_foot_ik(&mut self, raycast_enabled: bool) {
        // SAFETY: `self` is a valid mutable `ExIK`.
        unsafe { ExIK_UpdateFootIK(self, BOOL::from(raycast_enabled)) };
    }

    /// Saves the pelvis bone's local Y translation and adds `pelvis_offset_y` to it.
    #[allow(deprecated)]
    pub fn apply_pelvis_offset_y(&mut self) {
        // SAFETY: `self` is a valid mutable `ExIK`.
        unsafe { ExIK_ApplyPelvisOffsetY(self) };
    }

    /// Restores the pelvis bone's local Y translation saved by [`Self::apply_pelvis_offset_y`].
    #[allow(deprecated)]
    pub fn restore_pelvis_offset_y(&mut self) {
        // SAFETY: `self` is a valid mutable `ExIK`.
        unsafe { ExIK_RestorePelvisOffsetY(self) };
    }

    /// Clears pelvis and per-limb offsets and resets every limb's smoothed ground normal to up.
    #[allow(deprecated)]
    pub fn reset_state(&mut self) {
        // SAFETY: `self` is a valid mutable `ExIK`.
        unsafe { ExIK_ResetState(self) };
    }

    /// Configured two-bone IK limb entries.
    pub fn parts(&self) -> &[cPartsIK] {
        self.cPartsIK_arr.as_slice()
    }

    /// Mutable access to configured two-bone IK limb entries.
    pub fn parts_mut(&mut self) -> &mut [cPartsIK] {
        self.cPartsIK_arr.as_mut_slice()
    }
}

impl ExEmInfo {
    /// Number of enemy attack info entries loaded into this extension.
    pub fn info_count(&self) -> usize {
        usize::try_from(self.info_count)
            .unwrap_or(0)
            .min(self.em_info.len())
    }

    /// Index of the currently active attack info entry.
    pub fn active_info_index(&self) -> usize {
        self.active_info_index as usize
    }

    /// Current part index within the active enemy attack move.
    pub fn part_index(&self) -> i32 {
        self.part_index
    }

    /// Whether the active enemy attack move is on its first part.
    pub fn is_first_part(&self) -> bool {
        self.part_index == 0
    }

    /// Remaining cooldown timer in 60 Hz frames.
    pub fn cooldown_timer(&self) -> f32 {
        self.cooldown_timer
    }

    /// Index of the attack info currently on cooldown, or `None` when none is on cooldown.
    pub fn cooldown_info_index(&self) -> Option<usize> {
        usize::try_from(self.cooldown_info_index).ok()
    }

    /// Currently active `Em_Info` entry, or `None` when `active_info_index` is out of range.
    #[allow(deprecated)]
    pub fn current_em_info(&self) -> Option<&Em_Info> {
        if (self.active_info_index as usize) >= self.em_info.len() {
            return None;
        }
        // SAFETY: `active_info_index` is within `self.em_info` and `GetCurrentEmInfo` returns `&self.em_info[idx]`.
        unsafe { ExEmInfo_GetCurrentEmInfo(from_ref(self).cast_mut()).as_ref() }
    }

    /// Read view of the currently loaded enemy attack move entry.
    pub fn current_move(&self) -> ComboMoveRef<'_> {
        ComboMoveRef::new(&self.current_move)
    }

    /// Whether the active move has bit 21 (`flags_0 >> 21`) set.
    #[allow(deprecated)]
    pub fn has_current_move_flag21(&self) -> bool {
        // SAFETY: `self` is a live `ExEmInfo` and the callee only reads `current_move.flags_0`.
        unsafe { ExEmInfo_HasCurrentMoveFlag21(from_ref(self).cast_mut()) }.get()
    }

    /// Whether the active attack info enables target-angle turn scaling.
    #[allow(deprecated)]
    pub fn is_active_info_turn_scale_enabled(&self) -> bool {
        if (self.active_info_index as usize) >= self.em_info.len() {
            return false;
        }
        // SAFETY: `active_info_index` was bounds-checked above.
        unsafe { ExEmInfo_IsActiveInfoTurnScaleEnabled(from_ref(self).cast_mut()) }.get()
    }

    /// Computes the turn-speed multiplier toward `target` for the active attack, returning `1.0` when disabled or unowned.
    #[allow(deprecated)]
    pub fn calc_attack_turn_scale(&self, target: &mut Entity) -> f32 {
        if self.owner().is_none() || (self.active_info_index as usize) >= self.em_info.len() {
            return 1.0;
        }
        // SAFETY: `owner()` and `active_info_index` were verified above.
        unsafe { ExEmInfo_CalcAttackTurnScale(from_ref(self).cast_mut(), target) }
    }

    /// Searches the table for a direct attack matching `direct_attack_no` and parses its first part into `current_move`.
    #[allow(deprecated)]
    pub fn select_direct_attack(&mut self, direct_attack_no: i32) -> bool {
        // SAFETY: `self` is a valid mutable `ExEmInfo` and the second parameter is unused.
        unsafe { ExEmInfo_SelectDirectAttack(self, null_mut(), direct_attack_no) }.get()
    }

    /// Plays the active move's animation and sequence on `anim_mgr`, optional `weapon`, and any mounted partner.
    #[allow(deprecated)]
    pub fn play_current_move_anim(
        &mut self,
        anim_mgr: &mut AnimationManager,
        weapon: Option<&mut BehaviorWeapon>,
    ) {
        if self.owner().is_none() {
            return;
        }
        let weapon_ptr = weapon.map_or(null_mut(), |w| w as *mut BehaviorWeapon);
        // SAFETY: `owner()` verified a live owning behavior and `anim_mgr` is a valid mutable reference.
        unsafe { ExEmInfo_PlayCurrentMoveAnim(self, anim_mgr, weapon_ptr) };
    }

    /// Decrements `cooldown_timer` using the owner's scaled frametime and clears `cooldown_info_index` at zero.
    #[allow(deprecated)]
    pub fn tick_cooldown_timer(&mut self) {
        if self.owner().is_none() {
            return;
        }
        // SAFETY: `owner()` verified a live owning behavior before querying its scaled frametime.
        unsafe { ExEmInfo_TickCooldownTimer(self) };
    }

    /// Subtracts `dt` from the current move's `time_limit` when timed, returning whether it expired.
    #[allow(deprecated)]
    pub fn tick_current_move_timer(&mut self, dt: f32) -> bool {
        // SAFETY: `self` is a valid mutable `ExEmInfo`.
        unsafe { ExEmInfo_TickCurrentMoveTimer(self, dt) }.get()
    }

    /// Advances the active enemy attack to its next part and parses it into `current_move`.
    #[allow(deprecated)]
    pub fn next_part(&mut self) -> bool {
        // SAFETY: `self` is a valid mutable `ExEmInfo`.
        unsafe { ExEmInfo_NextPart(self) }.get()
    }

    /// Branches the active enemy attack to its hit follow-up part.
    #[allow(deprecated)]
    pub fn branch_hit(&mut self) -> bool {
        // SAFETY: `self` is a valid mutable `ExEmInfo`.
        unsafe { ExEmInfo_BranchHit(self) }.get()
    }

    /// Branches the active enemy attack to its terrain-hit follow-up part.
    #[allow(deprecated)]
    pub fn branch_scr_hit(&mut self) -> bool {
        // SAFETY: `self` is a valid mutable `ExEmInfo`.
        unsafe { ExEmInfo_BranchScrHit(self) }.get()
    }

    /// Branches the active enemy attack to its landing follow-up part.
    #[allow(deprecated)]
    pub fn branch_land(&mut self) -> bool {
        // SAFETY: `self` is a valid mutable `ExEmInfo`.
        unsafe { ExEmInfo_BranchLand(self) }.get()
    }

    /// Branches to the near-target follow-up part when `target`'s lock-on point is within horizontal distance `max_dist`.
    #[allow(deprecated)]
    pub fn branch_near(&mut self, target: &mut Entity, max_dist: f32) -> bool {
        if self.owner().is_none() {
            return false;
        }
        // SAFETY: `owner()` verified a live owning behavior and `target` is a valid mutable `Entity`.
        unsafe { ExEmInfo_BranchNear(self, target, max_dist) }.get()
    }
}

impl ExBezierPath {
    /// Clears the loaded bezier path and releases its parsed XML data.
    #[allow(deprecated)]
    pub fn clear(&mut self) {
        // SAFETY: `self` is a valid mutable `ExBezierPath`.
        unsafe { ExBezierPath_Clear(self) };
    }

    /// Loads `rXXX_EnemyWayYY.bxm` for the current room and `way_index`, optionally snapping to the owner's nearest curve point.
    #[allow(deprecated)]
    pub fn load_enemy_way(&mut self, way_index: u32, snap_to_nearest: bool) {
        if snap_to_nearest && self.owner().is_none() {
            return;
        }
        // SAFETY: `owner()` is checked whenever `snap_to_nearest` dereferences it.
        unsafe { ExBezierPath_LoadEnemyWayBxm(self, way_index, BOOL::from(snap_to_nearest)) };
    }

    /// Advances along the bezier path by `dt`, returning `true` when the path is finished or inactive.
    #[allow(deprecated)]
    pub fn advance_path(&mut self, dt: f32) -> bool {
        if self.owner().is_none() {
            return true;
        }
        // SAFETY: `owner()` verified a live owning behavior.
        unsafe { ExBezierPath_vAdvancePath(self, dt) }.get()
    }

    /// Advances along the bezier path with `speed` and `turn_rate`, returning `true` when finished or inactive.
    #[allow(deprecated)]
    pub fn advance_path_guided(&mut self, speed: f32, turn_rate: f32) -> bool {
        if self.owner().is_none() {
            return true;
        }
        // SAFETY: `owner()` verified a live owning behavior.
        unsafe { ExBezierPath_vAdvancePathGuided(self, speed, turn_rate) }.get()
    }

    /// Advances along the bezier path in reverse-guided mode with `speed` and `turn_rate`, returning `true` when finished or inactive.
    #[allow(deprecated)]
    pub fn advance_path_with_rotation(&mut self, speed: f32, turn_rate: f32) -> bool {
        if self.owner().is_none() {
            return true;
        }
        // SAFETY: `owner()` verified a live owning behavior.
        unsafe { ExBezierPath_vAdvancePathWithRotation(self, speed, turn_rate) }.get()
    }
}

impl ExWaypoint {
    /// Whether waypoint navigation is currently enabled on this extension.
    pub fn is_enabled(&self) -> bool {
        self.nEnabled != 0
    }

    /// Enables or disables waypoint navigation on this extension.
    pub fn set_enabled(&mut self, enabled: bool) {
        self.nEnabled = i32::from(enabled);
    }

    /// Navigation graph index bound to this extension (negative selects the default graph).
    pub fn graph_index(&self) -> i32 {
        self.nGraphIndex
    }

    /// Handle of the entity currently tracked as the waypoint destination.
    pub fn target_handle(&self) -> EntityHandle {
        self.target_handle
    }

    /// Sets the target entity handle tracked as the waypoint destination.
    pub fn set_target_handle(&mut self, handle: EntityHandle) {
        self.target_handle = handle;
    }

    /// Whether a navigation path is currently bound and active.
    pub fn is_path_bound(&self) -> bool {
        self.nPathBound != 0
    }

    /// Whether the cursor advanced to a new waypoint node during the last update.
    pub fn has_advanced_node(&self) -> bool {
        self.nAdvancedNode != 0
    }

    /// Whether the owner reached the goal node during the last update.
    pub fn has_reached_goal(&self) -> bool {
        self.nReachedGoal != 0
    }

    /// World position of the active intermediate waypoint node (or target when direct).
    pub fn current_node_pos(&self) -> cVec4 {
        self.vCurrentNodePos
    }

    /// World position of the path's goal node (or target when direct).
    pub fn goal_node_pos(&self) -> cVec4 {
        self.vGoalNodePos
    }

    /// Current step index along the bound navigation path.
    pub fn step_index(&self) -> i32 {
        self.nStepIndex
    }

    /// Total number of nodes along the bound navigation path.
    pub fn step_count(&self) -> u32 {
        self.nStepCount
    }

    /// Accumulated seconds spent without an active waypoint node.
    pub fn blocked_time(&self) -> f32 {
        self.flBlockedTime
    }

    /// Seconds allowed without an active node before requesting a fresh path.
    pub fn blocked_max(&self) -> f32 {
        self.flBlockedMax
    }

    /// Sets the maximum blocked duration in seconds before triggering path re-binding.
    pub fn set_blocked_max(&mut self, secs: f32) {
        self.flBlockedMax = secs.max(0.0);
    }

    /// Allocates and attaches a route cursor on navigation graph `graph_index` (negative selects the default graph).
    #[allow(deprecated)]
    pub fn create_route(&mut self, graph_index: i32) {
        // SAFETY: `self` is a valid mutable `ExWaypoint`.
        unsafe { ExWaypoint_CreateRouteMove(self, graph_index) };
    }

    /// Clears the target handle, active nodes, edges, and blocked timer on this extension.
    #[allow(deprecated)]
    pub fn reset_path_state(&mut self) {
        // SAFETY: `self` is a valid mutable `ExWaypoint`.
        unsafe { ExWaypoint_ResetPathState(self) };
    }

    /// Runs one waypoint pathfinding and node-advance step toward the bound target entity.
    #[allow(deprecated)]
    pub fn pre_update(&mut self) {
        if self.owner().is_none() {
            return;
        }
        // SAFETY: `owner()` verified a live owning behavior pointer before `PreUpdate` dereferences it.
        unsafe { ExWaypoint_PreUpdate(self) };
    }
}

impl ExAnimationTable {
    /// Whether this animation table contains at least one entry for `anim_type`.
    #[allow(deprecated)]
    pub fn has_anim_type(&self, anim_type: i32) -> bool {
        // SAFETY: `self` is a live `ExAnimationTable` and `HasAnimType` only reads its table array.
        unsafe { ExAnimationTable_HasAnimType(from_ref(self).cast_mut(), anim_type) }.get()
    }

    /// Selects an animation for `anim_type`, `part_index`, and optional `variant_index` (`None` chooses randomly on part 0), returning its clip name.
    #[allow(deprecated)]
    pub fn select_anim(
        &mut self,
        anim_type: i32,
        part_index: i32,
        variant_index: Option<i32>,
    ) -> Option<String> {
        let mut buf = [0u8; 5];
        // SAFETY: `self` is a valid mutable `ExAnimationTable` and `buf` has 5 bytes matching `strcpy_s(..., 5, ...)`.
        let ok = unsafe {
            ExAnimationTable_SelectAnim(
                self,
                anim_type,
                part_index,
                buf.as_mut_ptr().cast::<c_str>(),
                variant_index.unwrap_or(-1),
            )
        }
        .get();
        if !ok {
            return None;
        }
        CStr::from_bytes_until_nul(&buf)
            .ok()
            .and_then(|s| s.to_str().ok())
            .map(str::to_owned)
    }

    /// Clears the currently selected animation entry back to `"0000"`.
    #[allow(deprecated)]
    pub fn reset_active_anim(&mut self) {
        // SAFETY: `self` is a valid mutable `ExAnimationTable`.
        unsafe { ExAnimationTable_ResetActiveAnim(self) };
    }
}

impl ExPartsRegionTable {
    /// Applies `hit` damage to the matching intact breakable part region, returning `true` when a part breaks.
    #[allow(deprecated)]
    pub fn apply_damage_to_part(&mut self, hit: &mut cDmgHitWk) -> bool {
        if self.owner().is_none() {
            return false;
        }
        // SAFETY: `owner()` verified a live owning behavior and `hit` is a valid mutable `cDmgHitWk`.
        unsafe { ExPartsRegionTable_ApplyDamageToPart(self, hit) }.get()
    }
}

impl ExBaseInfo {
    /// Enemy size class identifier parsed from base info.
    pub fn size_class(&self) -> i32 {
        self.size_class
    }

    /// Base hit points before level scaling.
    pub fn base_hp(&self) -> i32 {
        self.base_hp
    }

    /// Stun gauge threshold required to trigger stun.
    pub fn stun_limit(&self) -> i32 {
        self.stun_limit
    }

    /// Stun duration timer in frames.
    pub fn stun_timer(&self) -> i32 {
        self.stun_timer
    }

    /// Whether flee/escape AI behavior is enabled.
    pub fn escape_enabled(&self) -> bool {
        self.escape_enabled.get()
    }

    /// Whether projectile reflection is enabled.
    pub fn reflect_enabled(&self) -> bool {
        self.reflect_enabled.get()
    }

    /// Base experience points rewarded on defeat.
    pub fn base_exp(&self) -> i32 {
        self.base_exp
    }

    /// Object id of the equipped primary weapon, when enabled.
    pub fn equip_weapon_obj(&self) -> Option<eObj> {
        (self.equip_weapon_enabled != 0).then_some(self.equip_weapon_obj)
    }

    /// Object id of the equipped secondary weapon, when enabled.
    pub fn equip_sub_weapon_obj(&self) -> Option<eObj> {
        (self.equip_sub_weapon_enabled != 0).then_some(self.equip_sub_weapon_obj)
    }

    /// Default combat engagement distance in metres.
    pub fn def_dist(&self) -> f32 {
        self.def_dist
    }

    /// Base turning speed rate.
    pub fn turn_rate(&self) -> f32 {
        self.turn_rate
    }

    /// Maximum turning angle limit.
    pub fn turn_limit(&self) -> f32 {
        self.turn_limit
    }

    /// Whether brand/mark effects are allowed on this enemy.
    pub fn brand_enabled(&self) -> bool {
        self.brand_enabled.get()
    }

    /// Whether remote-control hacking is allowed on this enemy.
    pub fn control_hack_enabled(&self) -> bool {
        self.control_hack_enabled.get()
    }

    /// Interaction talk distance in metres.
    pub fn talk_dist(&self) -> f32 {
        self.talk_dist
    }

    /// Pod jump window duration in seconds.
    pub fn pod_jump_time(&self) -> f32 {
        self.pod_jump_time
    }
}

impl ExEnemyAreas {
    /// Current frame's enemy-area status flags.
    pub fn current_flags(&self) -> EnemyAreasFlags {
        self.m_current_status_flags
    }

    /// Previous frame's enemy-area status flags.
    pub fn previous_flags(&self) -> EnemyAreasFlags {
        self.m_previous_status_flags
    }
}

impl ExNpc {
    /// Saves the current NPC extension flags into the previous-frame slots and clears the active flags.
    #[allow(deprecated)]
    pub fn clear_and_save_flags(&mut self) {
        // SAFETY: `self` is a valid mutable `ExNpc`.
        unsafe { ExNpc_ClearAndSaveFlags(self) };
    }

    /// Saves the current NPC extension flags into the previous-frame slots and enables the active flags.
    #[allow(deprecated)]
    pub fn enable_and_save_flags(&mut self) {
        // SAFETY: `self` is a valid mutable `ExNpc`.
        unsafe { ExNpc_EnableAndSaveFlags(self) };
    }
}
