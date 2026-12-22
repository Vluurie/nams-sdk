//! Read and write views for player corpse and android body recovery state.

#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

use std::marker::PhantomData;
use std::ptr::NonNull;

use nams_sdk_derive::with_unchecked;

use crate::bindings::App::Death::CorpseRewardData;
use crate::bindings::Hw::SaveData::{BodyData, ChipId};
use crate::bindings::Hw::cVec3;
use crate::bindings::Math::cVec4;
use crate::bindings::cModel::Behavior::BAB::Player::BodyManager;
use crate::bindings::cModel::Behavior::EmBase::Em1080;
use crate::bindings::cModel::Entity::EntityHandle;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    BodyManager_CanRecordOwnBody, BodyManager_ClearActiveBody, BodyManager_ClearSavedOwnBody,
    BodyManager_GetOwnBodyPosition, BodyManager_IsBodyRecordingBlocked, BodyManager_SetActiveBody,
};
use crate::gameext::runtime::stringext::CWcharArrayExt;
use crate::gameext::threads::Scene;
use crate::{CCharArrayExt, game_globals};

/// Owned snapshot of a recorded android body entry.
#[derive(Clone, Debug, PartialEq)]
pub struct BodyDataSnapshot {
    /// Whether this body came from the online network cache.
    pub is_network_body: bool,
    /// Online user identifier associated with this body.
    pub uid: u64,
    /// Account display name string stored on the body.
    pub user_name: String,
    /// In-world player name string stored on the body.
    pub player_name: String,
    /// Whether the recorded body belongs to 9S rather than 2B or A2.
    pub is_9s: bool,
    /// Character level stored on the body.
    pub level: i32,
    /// Body grade rank.
    pub grade: i32,
    /// Unrecovered experience delta stored on the body.
    pub exp_delta: i32,
    /// Equipped weapon category recorded at death.
    pub weapon_category: i32,
    /// Up to three passive chip identifiers stored on the body.
    pub passive_skill_ids: [i16; 3],
    /// Upgrade ranks corresponding to `passive_skill_ids`.
    pub passive_skill_levels: [i16; 3],
    /// World position where the body rests.
    pub position: cVec3,
    /// World rotation vector stored on the body.
    pub rotation: cVec3,
    /// Local identifier assigned to this body record.
    pub local_id: i32,
    /// Classification kind of this body record.
    pub body_type: i32,
}

impl From<&BodyData> for BodyDataSnapshot {
    fn from(data: &BodyData) -> Self {
        Self {
            is_network_body: data.is_network_body.get(),
            uid: data.uid,
            user_name: data.user_name.to_str().unwrap_or("").to_owned(),
            player_name: data.player_name.to_string_lossy(),
            is_9s: data.is_9s.get(),
            level: data.level,
            grade: data.grade,
            exp_delta: data.exp_delta,
            weapon_category: data.weapon_category,
            passive_skill_ids: data.passive_skill_ids,
            passive_skill_levels: data.passive_skill_levels,
            position: data.position.into(),
            rotation: data.rotation.into(),
            local_id: data.local_id,
            body_type: data.body_type,
        }
    }
}

/// Read view of the android body and corpse manager, valid while the scene token is borrowed.
#[derive(Clone, Copy)]
pub struct BodyManagerRef<'t> {
    ptr: NonNull<BodyManager>,
    _token: PhantomData<&'t ()>,
}

impl<'t> BodyManagerRef<'t> {
    /// Borrows the body manager for reading on the scene thread.
    #[with_unchecked]
    pub fn of(_scene: &'t Scene<'_>) -> Self {
        Self {
            ptr: NonNull::from(&*game_globals().g_BodyManager),
            _token: PhantomData,
        }
    }

    fn mgr(self) -> &'t BodyManager {
        // SAFETY: `&Scene` excludes concurrent scene task updates to the body manager for `'t`.
        unsafe { self.ptr.as_ref() }
    }

    /// Whether the body manager has completed startup initialization.
    pub fn is_initialized(self) -> bool {
        self.mgr().initialized != 0
    }

    /// Whether the player's own body has been recorded during this session.
    pub fn has_own_body_recorded(self) -> bool {
        self.mgr().own_body_recorded != 0
    }

    /// Whether a valid unrecovered player body is currently stored.
    pub fn is_own_body_valid(self) -> bool {
        self.mgr().own_body_valid != 0
    }

    /// Identifier assigned to the player's own recorded body.
    pub fn own_body_id(self) -> i32 {
        self.mgr().own_body_id
    }

    /// Live entity handle of the player's own spawned body, or `None` when none is valid.
    pub fn own_body_entity(self) -> Option<EntityHandle> {
        let mgr = self.mgr();
        (mgr.own_body_valid != 0 && mgr.own_body.entity.is_some()).then_some(mgr.own_body.entity)
    }

    /// Owned snapshot of the player's own recorded body data, or `None` when none is valid.
    pub fn own_body_data(self) -> Option<BodyDataSnapshot> {
        let mgr = self.mgr();
        (mgr.own_body_valid != 0).then(|| BodyDataSnapshot::from(&mgr.own_body.data))
    }

    /// World position of the player's own unrecovered body, resolving its live entity first.
    #[allow(deprecated)]
    pub fn own_body_position(self) -> Option<cVec3> {
        let mut out = cVec4::zero();
        // SAFETY: `&Scene` keeps entity handles and body state unchanged; the call only reads and writes `out`.
        let ok = unsafe { BodyManager_GetOwnBodyPosition(self.ptr.as_ptr(), &mut out) }.get();
        ok.then(|| out.into())
    }

    /// Handle of the currently active android body companion or target, or `None` when unset.
    pub fn active_body_entity(self) -> Option<EntityHandle> {
        let mgr = self.mgr();
        (mgr.active_body_valid != 0 && mgr.active_body.is_some()).then_some(mgr.active_body)
    }

    /// Region index currently tracked by the body manager.
    pub fn current_region(self) -> i32 {
        self.mgr().current_region
    }

    /// Previous region index tracked before the last region change.
    pub fn previous_region(self) -> i32 {
        self.mgr().previous_region
    }

    /// Last valid ground sample position cached for corpse placement, or `None` when invalid.
    pub fn ground_position(self) -> Option<cVec3> {
        let mgr = self.mgr();
        (mgr.ground_pos_valid != 0).then(|| mgr.ground_pos.into())
    }

    /// Last valid ground surface normal cached for corpse placement, or `None` when invalid.
    pub fn ground_normal(self) -> Option<cVec3> {
        let mgr = self.mgr();
        (mgr.ground_pos_valid != 0).then(|| mgr.ground_normal.into())
    }
}

/// Write view of the android body and corpse manager, valid while the scene token is borrowed exclusively.
pub struct BodyManagerMut<'t> {
    ptr: NonNull<BodyManager>,
    _token: PhantomData<&'t mut ()>,
}

impl<'t> BodyManagerMut<'t> {
    /// Borrows the body manager for changes on the scene thread.
    #[with_unchecked]
    pub fn of(_scene: &'t mut Scene<'_>) -> Self {
        Self {
            ptr: NonNull::from(&mut *game_globals().g_BodyManager),
            _token: PhantomData,
        }
    }

    /// A read view that cannot outlive this write view.
    pub fn as_ref(&self) -> BodyManagerRef<'_> {
        BodyManagerRef {
            ptr: self.ptr,
            _token: PhantomData,
        }
    }

    /// Whether current phase or state flags block recording the player's own body on death.
    #[allow(deprecated)]
    pub fn is_recording_blocked(&mut self) -> bool {
        // SAFETY: `&mut Scene` guarantees exclusive access while checking and updating the internal recording guard.
        unsafe { BodyManager_IsBodyRecordingBlocked(self.ptr.as_ptr()) }.get()
    }

    /// Whether the body manager is initialized and allowed to record the player's own body.
    #[allow(deprecated)]
    pub fn can_record_own_body(&mut self) -> bool {
        // SAFETY: `&mut Scene` guarantees exclusive access while checking initialization and recording guards.
        unsafe { BodyManager_CanRecordOwnBody(self.ptr.as_ptr()) }.get()
    }

    /// Clears the saved player corpse record and releases any chips marked lost in it.
    #[allow(deprecated)]
    pub fn clear_saved_own_body(&mut self) {
        // SAFETY: `&mut Scene` guarantees exclusive access to saved body and player inventory data.
        unsafe { BodyManager_ClearSavedOwnBody(self.ptr.as_ptr()) };
    }

    /// Clears the currently tracked active body handle.
    #[allow(deprecated)]
    pub fn clear_active_body(&mut self) {
        // SAFETY: `&mut Scene` guarantees exclusive access to the body manager's active body handle.
        unsafe { BodyManager_ClearActiveBody(self.ptr.as_ptr()) };
    }

    /// Sets the tracked active body handle when `handle` resolves to a live entity.
    #[allow(deprecated)]
    pub fn set_active_body(&mut self, mut handle: EntityHandle) {
        // SAFETY: `&mut Scene` guarantees exclusive access and the call validates `handle` before storing it.
        unsafe { BodyManager_SetActiveBody(self.ptr.as_ptr(), &mut handle) };
    }
}

impl Em1080 {
    /// Whether this android corpse belongs to the local player's own previous death.
    pub fn is_player_own_corpse(&self) -> bool {
        self.is_player_own_corpse.get()
    }

    /// Whether this android corpse was repaired and is acting as an ally.
    pub fn is_repaired_as_ally(&self) -> bool {
        self.repaired_as_ally.get()
    }

    /// Whether this android corpse is currently ready for retrieval or repair interaction.
    pub fn is_retrieval_interact_ready(&self) -> bool {
        self.retrieval_interact_ready.get()
    }

    /// Visual decay progression stage of this android corpse.
    pub fn decay_stage(&self) -> i32 {
        self.decay_stage
    }

    /// Stored experience points held on the player's own unrecovered corpse.
    pub fn stored_player_exp(&self) -> i32 {
        self.stored_player_exp
    }

    /// Remaining lifetime timer in seconds when repaired as an ally android.
    pub fn ally_lifetime_timer(&self) -> f32 {
        self.ally_lifetime_timer
    }

    /// Online user identifier associated with this android corpse.
    pub fn online_body_uid(&self) -> u64 {
        u64::from(self.online_body_uid[0]) | (u64::from(self.online_body_uid[1]) << 32)
    }

    /// Decoded UTF-16 player name displayed for this android corpse.
    pub fn corpse_player_name(&self) -> String {
        self.corpse_player_name.to_string_lossy()
    }

    /// UTF-8 comment string attached to this android corpse, or empty when invalid UTF-8.
    pub fn corpse_comment(&self) -> &str {
        self.corpse_comment.to_str().unwrap_or("")
    }

    /// Snapshot of the attached `BodyData` record when linked, or `None` when absent.
    pub fn body_data_snapshot(&self) -> Option<BodyDataSnapshot> {
        // SAFETY: `self.body_data` is either null or points to the live `BodyData` bound to this corpse.
        unsafe { self.body_data.as_ref() }.map(BodyDataSnapshot::from)
    }
}

impl CorpseRewardData {
    /// Reward classification kind for this corpse recovery.
    pub fn reward_type(&self) -> i32 {
        self.reward_type
    }

    /// Whether this corpse reward grants plug-in chips.
    pub fn has_chips(&self) -> bool {
        self.has_chips.get()
    }

    /// Health amount restored by this corpse reward.
    pub fn hp_amount(&self) -> i32 {
        self.hp_amount
    }

    /// Currency amount granted by this corpse reward.
    pub fn money_amount(&self) -> i32 {
        self.money_amount
    }

    /// Experience points granted by this corpse reward.
    pub fn exp_amount(&self) -> i32 {
        self.exp_amount
    }

    /// Plug-in chip identifiers granted by this corpse reward.
    pub fn chip_ids(&self) -> [ChipId; 3] {
        self.chip_ids
    }

    /// Plug-in chip upgrade levels corresponding to `chip_ids`.
    pub fn chip_levels(&self) -> [i32; 3] {
        self.chip_levels
    }
}
