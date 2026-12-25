//! Read views for the pause menu skill, item, and quest tab managers.

#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

use std::marker::PhantomData;
use std::ptr::NonNull;

use crate::bindings::Hw::SaveData::EPodProgram;
use crate::bindings::UI::MainMenuTabs::{
    MainMenuTab, QuestMenuState, UIItemMenuManager, UIQuestMenuManager, UISkillMenuManager,
};
use crate::bindings::app::QuestManager::{QuestCategory, QuestID, QuestStats};
use crate::bindings::cModel::Behavior::BAB::EItemId;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::RequestMenuTab;
use crate::game_globals;
use crate::gameext::runtime::stringext::CWcharArrayExt;
use crate::gameext::threads::CanTouchUi;

/// Read view of the skills and plug-in chips menu tab, valid while a UI token is borrowed.
#[derive(Clone, Copy)]
pub struct SkillMenuRef<'t> {
    ptr: NonNull<UISkillMenuManager>,
    _token: PhantomData<&'t ()>,
}

impl<'t> SkillMenuRef<'t> {
    /// Borrows the skills menu manager for reading on a UI-capable thread.
    pub fn of(_ui: &'t impl CanTouchUi) -> Self {
        Self {
            ptr: NonNull::from(&*game_globals().UISkillMenuManager),
            _token: PhantomData,
        }
    }

    fn mgr(self) -> &'t UISkillMenuManager {
        // SAFETY: `CanTouchUi` prevents concurrent UI task mutation for `'t`.
        unsafe { self.ptr.as_ref() }
    }

    /// Current top-level state phase of the skills menu.
    pub fn menu_phase(self) -> i32 {
        self.mgr().menu_phase
    }

    /// Selected top-level section index within the skills menu.
    pub fn selected_root_tab(self) -> i32 {
        self.mgr().selected_root_tab
    }

    /// Currently active plug-in chip set index (0..3).
    pub fn active_chip_set(self) -> i32 {
        self.mgr().active_chip_set
    }

    /// Plug-in chip set index currently being inspected or edited.
    pub fn edited_chip_set(self) -> i32 {
        self.mgr().chip_set
    }

    /// Selected list row index within the active skill or chip list.
    pub fn selected_index(self) -> i32 {
        self.mgr().selected_index
    }

    /// Selected pod slot index in the pod programs list.
    pub fn selected_pod_slot(self) -> i32 {
        self.mgr().selected_pod_slot
    }

    /// Selected row index within the currently equipped chips column.
    pub fn selected_equipped_chip_row(self) -> i32 {
        self.mgr().selected_equipped_chip_row
    }

    /// Owned pod programs currently listed by the skills menu.
    pub fn owned_pod_programs(self) -> &'t [EPodProgram] {
        let mgr = self.mgr();
        let count = usize::try_from(mgr.pod_program_count)
            .unwrap_or(0)
            .min(mgr.owned_pod_programs.len());
        &mgr.owned_pod_programs[..count]
    }

    /// Inventory indices of plug-in chips matching the active category filter.
    pub fn filtered_chip_indices(self) -> &'t [i32] {
        let mgr = self.mgr();
        let count = usize::try_from(mgr.chip_list_count)
            .unwrap_or(0)
            .min(mgr.filtered_chip_indices.len());
        &mgr.filtered_chip_indices[..count]
    }

    /// Inventory indices of plug-in chips equipped in the inspected chip set.
    pub fn equipped_chip_indices(self) -> &'t [i32] {
        let mgr = self.mgr();
        let count = usize::try_from(mgr.equipped_chip_count)
            .unwrap_or(0)
            .min(mgr.equipped_chip_indices.len());
        &mgr.equipped_chip_indices[..count]
    }

    /// Maximum plug-in chip storage capacity shown by the menu.
    pub fn max_chip_capacity(self) -> i32 {
        self.mgr().max_chip_capacity
    }

    /// Cumulative storage cost up to the chip bar cursor position.
    pub fn chip_bar_cursor_cost(self) -> i32 {
        self.mgr().chip_bar_cursor_cost
    }

    /// Storage cost previewed for the highlighted chip.
    pub fn preview_chip_cost(self) -> i32 {
        self.mgr().preview_chip_cost
    }

    /// Whether the player owns at least one plug-in chip.
    pub fn has_any_plugin_chip(self) -> bool {
        self.mgr().has_any_plugin_chip.get()
    }

    /// Active sort mode index for the plug-in chip list.
    pub fn chip_sort_mode(self) -> i32 {
        self.mgr().chip_sort_mode
    }

    /// Active pod program item identifier tracked by the menu.
    pub fn skill_item_id(self) -> EItemId {
        self.mgr().skill_item_id
    }

    /// Highlighted plug-in chip item identifier tracked by the menu.
    pub fn item_chip_id(self) -> EItemId {
        self.mgr().item_chip_id
    }
}

/// Read view of the inventory items menu tab, valid while a UI token is borrowed.
#[derive(Clone, Copy)]
pub struct ItemMenuRef<'t> {
    ptr: NonNull<UIItemMenuManager>,
    _token: PhantomData<&'t ()>,
}

impl<'t> ItemMenuRef<'t> {
    /// Borrows the items menu manager for reading on a UI-capable thread.
    pub fn of(_ui: &'t impl CanTouchUi) -> Self {
        Self {
            ptr: NonNull::from(&*game_globals().UIItemMenuManager),
            _token: PhantomData,
        }
    }

    fn mgr(self) -> &'t UIItemMenuManager {
        // SAFETY: `CanTouchUi` prevents concurrent UI task mutation for `'t`.
        unsafe { self.ptr.as_ref() }
    }

    /// Current top-level state phase of the items menu.
    pub fn menu_phase(self) -> i32 {
        self.mgr().menu_phase
    }

    /// Current sub-state within the active items menu phase.
    pub fn sub_state(self) -> i32 {
        self.mgr().sub_state
    }

    /// Selected category tab index within the items menu.
    pub fn selected_category_index(self) -> i32 {
        self.mgr().selected_category_index
    }

    /// Number of item category tabs available in the items menu.
    pub fn category_count(self) -> i32 {
        self.mgr().category_count
    }

    /// Top visible scroll offset in the item list.
    pub fn list_scroll_offset(self) -> i32 {
        self.mgr().list_scroll_offset
    }

    /// Selected quantity in the discard confirmation selector.
    pub fn discard_quantity(self) -> i32 {
        self.mgr().discard_quantity
    }

    /// Slice of item identifiers listed in the currently filtered item view.
    pub fn items(self) -> &'t [EItemId] {
        let mgr = self.mgr();
        let count = usize::try_from(mgr.num_items_maybe)
            .unwrap_or(0)
            .min(mgr.item_ids.len());
        &mgr.item_ids[..count]
    }

    /// Zero-based index of the currently highlighted item row, or `None` when out of bounds.
    pub fn selected_index(self) -> Option<usize> {
        let idx = usize::try_from(self.mgr().selected_item_index).ok()?;
        (idx < self.items().len()).then_some(idx)
    }

    /// Item identifier at the currently highlighted row, or `None` when none is selected.
    pub fn selected_item(self) -> Option<EItemId> {
        self.items().get(self.selected_index()?).copied()
    }

    /// Whether the user is currently dragging the item list scrollbar.
    pub fn is_scrollbar_dragging(self) -> bool {
        self.mgr().is_scrollbar_dragging.get()
    }

    /// Handle of the active confirmation dialog opened by the items menu, or negative when none.
    pub fn active_dialog_id(self) -> i32 {
        self.mgr().active_dialog_id
    }
}

/// Owned snapshot of quest completion counts cached by the quest menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct QuestStatsSnapshot {
    /// Quests currently in the requested state.
    pub requested: i32,
    /// Quests currently not completable.
    pub not_completable: i32,
    /// Quests currently marked done.
    pub done: i32,
    /// Quests currently ended.
    pub ended: i32,
    /// Quests permanently finished.
    pub finished: i32,
    /// Quests currently completable.
    pub completable: i32,
    /// Quests currently broken or failed.
    pub broken: i32,
    /// Active quests currently displayed.
    pub active: i32,
    /// Total quest entries processed in the count pass.
    pub total_processed: i32,
}

impl From<&QuestStats> for QuestStatsSnapshot {
    fn from(stats: &QuestStats) -> Self {
        Self {
            requested: stats.req_count,
            not_completable: stats.not_completable_count,
            done: stats.done_count,
            ended: stats.end_count,
            finished: stats.fin_count,
            completable: stats.completable_count,
            broken: stats.break_count,
            active: stats.active_quest_count,
            total_processed: stats.total_process_count,
        }
    }
}

/// Read view of the pause menu quests tab, valid while a UI token is borrowed.
#[derive(Clone, Copy)]
pub struct QuestMenuRef<'t> {
    ptr: NonNull<UIQuestMenuManager>,
    _token: PhantomData<&'t ()>,
}

impl<'t> QuestMenuRef<'t> {
    /// Borrows the quest menu manager for reading on a UI-capable thread.
    pub fn of(_ui: &'t impl CanTouchUi) -> Self {
        Self {
            ptr: NonNull::from(&*game_globals().UI_QUEST_MANAGER),
            _token: PhantomData,
        }
    }

    fn mgr(self) -> &'t UIQuestMenuManager {
        // SAFETY: `CanTouchUi` prevents concurrent UI task mutation for `'t`.
        unsafe { self.ptr.as_ref() }
    }

    /// Current interaction state of the quests menu.
    pub fn state(self) -> QuestMenuState {
        self.mgr().quest_state
    }

    /// Currently selected quest category tab.
    pub fn selected_category(self) -> QuestCategory {
        self.mgr().selectedTabIndex
    }

    /// Currently highlighted quest index in the filtered list.
    pub fn selected_quest_index(self) -> i32 {
        self.mgr().selected_quest_index
    }

    /// Top visible scroll offset in the quest list.
    pub fn list_scroll_offset(self) -> i32 {
        self.mgr().list_scroll_offset
    }

    /// Quest identifier currently displayed in the details pane.
    pub fn active_quest_id(self) -> QuestID {
        self.mgr().questId
    }

    /// Snapshot of quest completion counters cached by the quest menu.
    pub fn stats(self) -> QuestStatsSnapshot {
        QuestStatsSnapshot::from(&self.mgr().quest_stats)
    }

    /// Formatted objective text currently buffered for the selected quest.
    pub fn detail_objective(self) -> String {
        self.mgr().detail_objective_buf.to_string_lossy()
    }

    /// Formatted description text currently buffered for the selected quest.
    pub fn detail_description(self) -> String {
        self.mgr().detail_description_buf.to_string_lossy()
    }
}

/// Requests that the pause menu switch to `tab`.
#[allow(deprecated)]
pub fn request_menu_tab(tab: MainMenuTab) {
    // SAFETY: writes only the global pending menu tab request.
    unsafe { RequestMenuTab(tab) };
}
