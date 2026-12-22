use std::ffi::CStr;
use std::mem::zeroed;

use crate::CStrPtr;
use crate::bindings::BOOL;
use crate::bindings::app::QuestId;
use crate::bindings::app::QuestManager::{QuestCategory, QuestID, QuestStateValue, QuestStats};
use crate::bindings::cModel::Behavior::BAB::EItemId;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    GetQuestStatistics, IsQuestComplete, IsQuestCompletedByString, QuestManager_clearQuestItem,
    QuestManager_getQuestClearRatePrecice, QuestManager_getQuestClearRateRounded,
    QuestTranslateSaveState, areQuestStageConditionsMet, getQuestIndexFromProgressInfo,
    isItemRequiredByActiveQuest, isQuestCompletable, isSubQuestActive,
};
use crate::gameext::quest::state_request::request_quest_state;

/// Whether a quest counts as complete. `check_savedata` also consults saved `_DONE`/`_FIN` markers.
pub fn is_complete(quest_id: u32, check_savedata: bool) -> bool {
    // SAFETY: `IsQuestComplete` reads global quest progress and scene state.
    unsafe { IsQuestComplete(quest_id, BOOL::from(check_savedata)).get() }
}

/// Whether a quest with the given suffix string is completed.
pub fn is_completed_by_string(quest_id_suffix: &CStr) -> bool {
    // SAFETY: `IsQuestCompletedByString` checks global scene state for the suffix key.
    unsafe { IsQuestCompletedByString(quest_id_suffix.as_cptr()) }
}

/// Whether a quest can transition into `quest_state`.
pub fn is_completable(quest_id: QuestID, quest_state: QuestStateValue) -> bool {
    // SAFETY: `isQuestCompletable` reads quest message info and scene state.
    unsafe { isQuestCompletable(quest_id, quest_state).get() }
}

/// Display state a quest's saved state maps to.
pub fn translate_save_state(quest_id: QuestID) -> QuestStateValue {
    // SAFETY: `QuestTranslateSaveState` reads quest progress info and saved data.
    unsafe { QuestTranslateSaveState(quest_id) }
}

/// Index of a quest in the progress table, or `-1` if absent.
pub fn index_in_progress_info(quest_id: QuestID) -> i32 {
    // SAFETY: `getQuestIndexFromProgressInfo` scans the static quest progress table.
    unsafe { getQuestIndexFromProgressInfo(quest_id) }
}

/// Whether every item condition for a quest stage is currently satisfied.
pub fn stage_conditions_met(quest_id: u32, stage: i32) -> bool {
    // SAFETY: `areQuestStageConditionsMet` reads quest stage conditions and player inventory.
    unsafe { areQuestStageConditionsMet(quest_id, stage).get() }
}

/// Whether any active quest still needs the given item.
pub fn item_required_by_active_quest(item_id: u32) -> bool {
    // SAFETY: `isItemRequiredByActiveQuest` reads active quests and stage conditions.
    unsafe { isItemRequiredByActiveQuest(EItemId::new_unchecked(item_id)).get() }
}

/// Clear rate for a category, rounded to a whole percent.
pub fn clear_rate_rounded(category: QuestCategory) -> i64 {
    // SAFETY: `QuestManager_getQuestClearRateRounded` computes completion rate from quest progress.
    unsafe { QuestManager_getQuestClearRateRounded(category) }
}

/// Clear rate for a category as a 0.0–1.0 fraction.
pub fn clear_rate_precise(category: QuestCategory) -> f32 {
    // SAFETY: `QuestManager_getQuestClearRatePrecice` computes completion rate from quest progress.
    unsafe { QuestManager_getQuestClearRatePrecice(category) }
}

/// Aggregate quest counters (req / done / fin / completable / ...).
pub fn statistics() -> QuestStats {
    // SAFETY: `QuestStats` is plain-old-data and filled by `GetQuestStatistics`.
    let mut stats: QuestStats = unsafe { zeroed() };
    // SAFETY: `stats` is a valid mutable `QuestStats` output buffer.
    unsafe { GetQuestStatistics(&mut stats) };
    stats
}

/// Request a quest to advance to its next state; returns `true` if accepted.
pub fn request_state(quest_id: QuestID) -> bool {
    // SAFETY: `QuestID` and `QuestId` share the same `u32` representation.
    let mut qid = unsafe { QuestId::from_repr(quest_id.to_repr()) };
    request_quest_state(Some(&mut qid))
}

/// Remove a quest stage's required items from the player inventory.
pub fn clear_stage_items(quest_id: u32, stage: i32) {
    // SAFETY: `QuestManager_clearQuestItem` removes the stage's required items from inventory.
    unsafe {
        QuestManager_clearQuestItem(quest_id, stage);
    }
}

/// Whether sub-quest `quest_id` is currently active.
#[allow(deprecated)]
pub fn is_sub_quest_active(quest_id: QuestID) -> bool {
    // SAFETY: `isSubQuestActive` reads global quest progress state.
    unsafe { isSubQuestActive(quest_id) }.get()
}

/// Build a [`QuestID`] from its raw numeric id.
pub fn quest_id(raw: i32) -> QuestID {
    // SAFETY: `QuestID` is a transparent `i32` newtype accepting any raw quest id.
    unsafe { QuestID::new_unchecked(raw) }
}
