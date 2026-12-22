use crate::bindings::BOOL;
use crate::bindings::GameGlobals;
use crate::bindings::Hw::SaveData::PlayerDataManager;
use crate::bindings::UI::MainMenuTabs::{
    UIDataMenuManager, UIDataMenuTab, UIPauseMenuItemDataDetailsWindow,
    UIPauseMenuItemDataModelViewTitle, UIPauseMenuItemWeaponStory,
};
use crate::bindings::UI::{
    UICoreMenuItemButtonHelpWithBase, UICoreMenuItemScrollItem, UICoreMenuItemScrollMenu,
};
use crate::bindings::app::QuestManager::QuestStats;
use crate::bindings::cModel::Behavior::BAB::EItemId;
use crate::bindings::funcgen::Funcs::{
    BuildTutorialTextAt, GetPictureBookCollectionRate, GetQuestStatistics,
    GetTutorialCollectionRate, GetTutorialTitleCRC, GetWeaponStoryCollectionRate,
    HasAnyPictureBook, MenuNovel_Close, PlayerDataManager_BuildEnemyCategoryRows,
    PlayerDataManager_BuildEnemyModelList, PlayerDataManager_BuildEnemyRowDetailText,
    PlayerDataManager_CollapseEnemyCategory, PlayerDataManager_DespawnEnemyViewerSphere,
    PlayerDataManager_ExpandEnemyCategory, PlayerDataManager_GetCurrentEnemyModelNameCRC,
    PlayerDataManager_GetDisplayedEnemyCounter, PlayerDataManager_GetEnemyCategoryRowText,
    PlayerDataManager_GetEnemyListUnlockRate, PlayerDataManager_MarkEnemyRowViewed,
    PlayerDataManager_RequestDisplayedEnemyAction, PlayerDataManager_RequestEnemyModelUnload,
    PlayerDataManager_RequestEnemyRowModel, PlayerDataManager_SelectNextEnemyModel,
    PlayerDataManager_SpawnEnemyViewerSphere, PlayerDataManager_UpdateEnemyRowNewFlag,
    RefreshUnlockedTutorialList, UIDataMenu_ConfirmNovel, UIDataMenu_ConfirmPictureBook,
    UIDataMenu_GetFishCollectionRate, UIDataMenuManager_BuildWeaponStoryRows,
    UIDataMenuManager_EnterEnemyModelView, UIDataMenuManager_FillWeaponStoryPanel,
    UIDataMenuManager_IsListDownArrowClicked, UIDataMenuManager_IsListUpArrowClicked,
    UIDataMenuManager_ScrollListDown, UIDataMenuManager_ScrollListUp,
    UIDataMenuManager_UpdateDetailTextScroll, UIDataMenuManager_WasCancelClicked,
    UIPauseMenuItemDataDetailsWindow_HidePicture, UIPauseMenuItemDataDetailsWindow_LayoutText,
    UIPauseMenuItemDataDetailsWindow_SetHasPicture,
    UIPauseMenuItemDataDetailsWindow_SetItemPicture,
    UIPauseMenuItemDataDetailsWindow_SetPictureModeText,
    UIPauseMenuItemDataDetailsWindow_SetSubtitleByCrc, UIPauseMenuItemDataDetailsWindow_SetText,
    UIPauseMenuItemDataDetailsWindow_SetTextByCrc, UIPauseMenuItemDataDetailsWindow_SetTitleByCrc,
    UIPauseMenuItemDataDetailsWindow_ShowCapturedPicture,
    UIPauseMenuItemDataModelViewTitle_SetTitle, UIPauseMenuItemWeaponStory_SetDisplayMode,
    UIPauseMenuItemWeaponStory_SetStoryTexture, WeaponInfoTable_GetWeaponCategory,
};
use crate::bindings::hap::{CoreLanguage, crc};
use crate::gameext::scenestate::{CrcFromText, hex_digits};
use crate::{OwnedWstr, game_globals, zeroed_unchecked};

const WEAPON_ID_BASE: u32 = 1000;
const WEAPON_ID_SPAN: u32 = 1000;
const WEAPON_DEFAULT_CATEGORY: usize = 3;
const WEAPON_CATEGORY_ICONS: [u32; 5] = [2, 1, 3, 4, 2];
const PICTURE_BOOK_ID_BASE: u32 = 7000;
const PICTURE_BOOK_BANK_ID_BASE: u32 = 7011;
const PICTURE_BOOK_BANK_ID_COUNT: u32 = 3;

impl UIDataMenuManager {
    /// Closes the Intel menu's novel reader: stops its player, ends its file read and resets its fade and reading state.
    pub fn close_novel() {
        unsafe { MenuNovel_Close() }
    }

    /// Fills the weapon story panel for `weapon_id` with its name and its four story texts, showing the stories up to the weapon's level and keeping the rest hidden; does nothing without the panel.
    pub fn fill_weapon_story_panel(&mut self, weapon_id: EItemId) {
        unsafe { UIDataMenuManager_FillWeaponStoryPanel(self, weapon_id) }
    }

    /// Rebuilds the weapon story list: a header row for each of the four weapon categories, followed, while that category is open, by the owned weapons of it, and counts each category's owned weapons.
    pub fn build_weapon_story_rows(&mut self) {
        unsafe { UIDataMenuManager_BuildWeaponStoryRows(self) }
    }

    /// The Intel menu's list, `None` when there is none.
    pub fn scroll_menu_mut(&mut self) -> Option<&mut UICoreMenuItemScrollMenu> {
        unsafe { self.scroll_menu.as_mut() }
    }

    /// The details window beside the list, with its title, text and picture; `None` when there is none.
    pub fn details_window_mut(&mut self) -> Option<&mut UIPauseMenuItemDataDetailsWindow> {
        unsafe { self.details_window.as_mut() }
    }

    /// The weapon story panel, `None` when there is none.
    pub fn weapon_story_mut(&mut self) -> Option<&mut UIPauseMenuItemWeaponStory> {
        unsafe { self.weapon_story.as_mut() }
    }

    /// The row widget that shows row `row` of the whole list, counted from the first row on screen; `None` when that falls outside the nine row widgets or there is no list.
    pub fn row_item(&mut self, row: i32) -> Option<&mut UICoreMenuItemScrollItem> {
        let slot = (row - self.scroll_top) as usize;
        unsafe { self.scroll_menu.as_mut() }?
            .scroll_items
            .get_mut(slot)
    }

    /// Sets the selection flag of visible row `slot` of the list and clears it on the other visible rows, without animation; does nothing without a list.
    pub fn set_highlighted_slot(&mut self, slot: i32) {
        if let Some(scroll_menu) = self.scroll_menu_mut() {
            scroll_menu.set_highlighted_slot(slot);
        }
    }

    /// Sets the selection flag on the row widget of the selected item and clears it on the other visible rows, without animation; does nothing without a list.
    pub fn highlight_selected_row(&mut self) {
        let slot = self.selected_item - self.scroll_top;
        self.set_highlighted_slot(slot);
    }

    /// Fills the extra row above the list from row `scroll_top` of `tab` (the open tab for `CURRENT_TAB`) and starts the list's scroll-up animation, selecting that row when `selected_item` equals `scroll_top`; does nothing without a list.
    pub fn scroll_list_up(
        &mut self,
        scroll_top: i32,
        selected_item: i32,
        anim_variant: bool,
        tab: UIDataMenuTab,
    ) {
        unsafe {
            UIDataMenuManager_ScrollListUp(
                self,
                scroll_top,
                selected_item,
                u32::from(anim_variant),
                tab,
            )
        }
    }

    /// Fills the extra row below the list from row `scroll_top + 8` of `tab` (the open tab for `CURRENT_TAB`) and starts the list's scroll-down animation, selecting that row when `selected_item` equals `scroll_top + 8`; does nothing without a list.
    pub fn scroll_list_down(
        &mut self,
        scroll_top: i32,
        selected_item: i32,
        anim_variant: bool,
        tab: UIDataMenuTab,
    ) {
        unsafe {
            UIDataMenuManager_ScrollListDown(
                self,
                scroll_top,
                selected_item,
                u32::from(anim_variant),
                tab,
            )
        }
    }

    /// Whether the cursor is over the list scrollbar's up arrow while the left mouse button went down this frame, or, unless `pressed_only`, repeats while held; false without a list.
    pub fn is_list_up_arrow_clicked(&mut self, pressed_only: bool) -> bool {
        unsafe { UIDataMenuManager_IsListUpArrowClicked(self, u32::from(pressed_only)).get() }
    }

    /// Whether the cursor is over the list scrollbar's down arrow while the left mouse button went down this frame, or, unless `pressed_only`, repeats while held; false without a list.
    pub fn is_list_down_arrow_clicked(&mut self, pressed_only: bool) -> bool {
        unsafe { UIDataMenuManager_IsListDownArrowClicked(self, u32::from(pressed_only)).get() }
    }

    /// Whether a right click just finished, the right mouse button let go within nine calls after it went down (four once the mouse moves), playing the cancel sound when it did; the timing holds only when it is called once every frame.
    pub fn was_cancel_clicked(&mut self) -> bool {
        unsafe { UIDataMenuManager_WasCancelClicked(self).get() }
    }

    /// Switches the enemy tab to the model viewer: hides the list, the description bar and the button bar, titles the view with the selected enemy and its current model, and shows the viewer's button help.
    pub fn enter_enemy_model_view(&mut self) {
        unsafe { UIDataMenuManager_EnterEnemyModelView(self) }
    }

    /// The enemy model viewer's title bar, `None` when there is none.
    pub fn model_view_title_mut(&mut self) -> Option<&mut UIPauseMenuItemDataModelViewTitle> {
        unsafe { self.model_view_title.as_mut() }
    }

    /// The enemy model viewer's button help, `None` when there is none.
    pub fn model_view_button_help_mut(&mut self) -> Option<&mut UICoreMenuItemButtonHelpWithBase> {
        unsafe { self.model_view_button_help.as_mut() }
    }

    /// Runs one frame of scrolling the details text of `tab` (the open tab for `CURRENT_TAB`) with up and down, the arrows and a thumb drag; cancel or a click on the list leaves the text, confirm on the enemy tab opens the model viewer, and nothing happens without the details window.
    pub fn update_detail_text_scroll(&mut self, tab: UIDataMenuTab) {
        unsafe { UIDataMenuManager_UpdateDetailTextScroll(self, tab) }
    }

    /// One step of confirming the selected novel: the first call opens a yes/no dialog naming it, later calls read the answer; yes opens the novel, marks it read and clears its NEW mark, no returns to the list.
    pub fn confirm_novel(&mut self) {
        unsafe { UIDataMenu_ConfirmNovel(self) }
    }

    /// One step of confirming the selected picture book: the first call opens a yes/no dialog naming it, later calls read the answer; yes opens the book and clears its NEW mark, no returns to the list.
    pub fn confirm_picture_book(&mut self) {
        unsafe { UIDataMenu_ConfirmPictureBook(self) }
    }
}

impl UIPauseMenuItemDataDetailsWindow {
    /// Shows text `title` of message table `msg_bank` as the window's title and switches to the title layout without a subtitle; the text stays as it was while the window or that table is not loaded.
    pub fn set_title(&mut self, title: crc, msg_bank: i32) {
        unsafe { UIPauseMenuItemDataDetailsWindow_SetTitleByCrc(self, title, msg_bank) }
    }

    /// Shows `text` as the body text of the window's text-only layout; does nothing while the window is not loaded.
    pub fn set_text(&mut self, text: &str) {
        let mut text = OwnedWstr::from(text);
        unsafe { UIPauseMenuItemDataDetailsWindow_SetText(self, text.as_mut_ptr()) }
    }

    /// Measures the body text of the current layout, sizes the text scrollbar to it and scrolls the text back to the top.
    pub fn layout_text(&mut self) {
        unsafe { UIPauseMenuItemDataDetailsWindow_LayoutText(self) }
    }

    /// Switches the window between its picture layout (`true`) and its text-only layout without setting a picture; an item picture of a non-book item set before is hidden either way.
    pub fn set_has_picture(&mut self, has_picture: bool) {
        unsafe { UIPauseMenuItemDataDetailsWindow_SetHasPicture(self, u32::from(has_picture)) }
    }

    /// Shows the text with key hash `text` from loaded text table `text_bank` as the body text of the current layout; does nothing when the text is missing or the window is not loaded.
    pub fn set_text_by_crc(&mut self, text: crc, text_bank: u32) {
        unsafe { UIPauseMenuItemDataDetailsWindow_SetTextByCrc(self, text, text_bank) }
    }

    /// Shows text `subtitle` of message table `msg_bank` as the window's subtitle in the title layout with a subtitle; a `subtitle` of 0 switches to the title layout without one instead.
    pub fn set_subtitle(&mut self, subtitle: crc, msg_bank: i32) {
        unsafe { UIPauseMenuItemDataDetailsWindow_SetSubtitleByCrc(self, subtitle, msg_bank) }
    }

    /// Shows `text` as the body text of the window's picture layout; does nothing while the window is not loaded.
    pub fn set_picture_mode_text(&mut self, text: &str) {
        let mut text = OwnedWstr::from(text);
        unsafe { UIPauseMenuItemDataDetailsWindow_SetPictureModeText(self, text.as_mut_ptr()) }
    }

    /// Switches to the picture layout and shows as the picture the screen capture taken when the scene is resolved to the back buffer, at the window's stored picture position and scale.
    pub fn show_captured_picture(&mut self) {
        unsafe { UIPauseMenuItemDataDetailsWindow_ShowCapturedPicture(self) }
    }

    /// Switches the window to its text-only layout and hides the picture.
    pub fn hide_picture(&mut self) {
        unsafe { UIPauseMenuItemDataDetailsWindow_HidePicture(self) }
    }

    /// Whether the body text is taller than the window shows, as measured by the last [`Self::layout_text`].
    pub fn is_text_scrollable(&self) -> bool {
        self.view_height < self.text_height
    }

    /// Puts the loaded thumbnail of `item_id` into the window's picture, picture books into their own picture part; false for `invalid` or when its thumbnail is not loaded.
    pub fn set_item_picture(&mut self, item_id: EItemId) -> bool {
        unsafe { UIPauseMenuItemDataDetailsWindow_SetItemPicture(self, item_id).get() }
    }
}

impl UIPauseMenuItemDataModelViewTitle {
    /// Shows localized strings `title` and `subtitle` in the model viewer's title bar and rescales the bar to the width of the text; a `subtitle` of 0 hides the subtitle.
    pub fn set_title(&mut self, title: crc, subtitle: crc) {
        unsafe { UIPauseMenuItemDataModelViewTitle_SetTitle(self, title, subtitle) }
    }
}

impl UIPauseMenuItemWeaponStory {
    /// Puts the loaded thumbnail of `texture_id` into the panel's story picture; false when that thumbnail is not loaded.
    pub fn set_story_texture(&mut self, texture_id: EItemId) -> bool {
        unsafe { UIPauseMenuItemWeaponStory_SetStoryTexture(self, u32::from(texture_id)).get() }
    }

    /// Switches the panel to display mode `mode` with that mode's animation, one for 0 and one for any other value; false when it is in that mode already or the last switch still animates.
    pub fn set_display_mode(&mut self, mode: i32) -> bool {
        unsafe { UIPauseMenuItemWeaponStory_SetDisplayMode(self, mode).get() }
    }
}

impl EItemId {
    /// Whether the id lies in the weapon range, 1000 to 1999.
    pub fn is_weapon_id(self) -> bool {
        u32::from(self).wrapping_sub(WEAPON_ID_BASE) < WEAPON_ID_SPAN
    }

    /// The text key of the item's display name.
    pub fn item_name_crc(self) -> crc {
        unsafe { crc::new_unchecked(self.name_hash()) }
    }

    /// The message table the texts of this weapon are read from: 18 for a fixed group of ids, 19 for id 984, 20 for id 985, `default_bank` for every other id.
    pub fn weapon_text_bank(self, default_bank: i32) -> i32 {
        match i32::from(self) {
            0x19a
            | 0x36b..=0x36e
            | 0x370..=0x382
            | 0x3a7..=0x3a8
            | 0x3c0..=0x3c1
            | 0x3d7
            | 0x3e2 => 0x12,
            0x3d8 => 0x13,
            0x3d9 => 0x14,
            _ => default_bank,
        }
    }

    /// The key of sprite `core_wp_icon_NN` that shows this weapon's category on list rows; a weapon id missing from the weapon table takes category 0's icon, a non-weapon id category 3's.
    pub fn weapon_category_icon_crc(self) -> crc {
        let category = if self.is_weapon_id() {
            let table = &game_globals().WEAPON_INFO_TABLE;
            table
                .Entries
                .iter()
                .take(table.Count.max(0) as usize)
                .find(|entry| entry.UniqueID == i32::from(self))
                .map_or(0, |entry| entry.Category as usize)
        } else {
            WEAPON_DEFAULT_CATEGORY
        };
        let icon = WEAPON_CATEGORY_ICONS.get(category).map_or(0, |&icon| icon);
        crc::from_numbered("core_wp_icon_", icon, 2)
    }

    /// The text key `CORE_BOOK_NN` naming this picture book, `NN` being the id minus 7000 in two digits.
    pub fn picture_book_name_crc(self) -> crc {
        crc::from_numbered(
            "CORE_BOOK_",
            u32::from(self).wrapping_sub(PICTURE_BOOK_ID_BASE),
            2,
        )
    }

    /// The message table holding that name: 18 for ids 7011 to 7013, 0 for every other id.
    pub fn picture_book_name_bank(self) -> i32 {
        if u32::from(self).wrapping_sub(PICTURE_BOOK_BANK_ID_BASE) < PICTURE_BOOK_BANK_ID_COUNT {
            0x12
        } else {
            0
        }
    }
}

impl PlayerDataManager {
    /// Rebuilds the Intel menu's enemy list as one closed header row per category that has an unlocked enemy; false when no category has one.
    pub fn build_enemy_category_rows(&mut self) -> bool {
        unsafe { PlayerDataManager_BuildEnemyCategoryRows(self).get() }
    }

    /// The share of enemy list entries unlocked in the save, as a whole percentage 0 to 100, at least 1 once any entry is unlocked.
    pub fn enemy_list_unlock_rate(&mut self) -> i32 {
        unsafe { PlayerDataManager_GetEnemyListUnlockRate(self) }
    }

    /// How many enemy list entries are unlocked in the save; 0 when no player data is attached.
    pub fn enemy_list_unlocked_count(&self) -> usize {
        let Some(data) = (unsafe { self.pd_0x0.as_ref() }) else {
            return 0;
        };
        game_globals()
            .g_EmListTable
            .entries
            .as_slice()
            .iter()
            .filter(|entry| {
                let save_id = entry.save_id;
                data.enemy_list_unlocked_flags
                    .get((save_id >> 5) as usize)
                    .is_some_and(|word| word & (0x8000_0000 >> (save_id & 0x1f)) != 0)
            })
            .count()
    }

    /// Whether row `row` of the enemy list is a category header; `None` outside the list.
    pub fn enemy_row_is_header(&self, row: i32) -> Option<bool> {
        self.enemy_rows
            .get(row as usize)
            .map(|entry| entry.em_index < 0)
    }

    /// Whether row `row` of the enemy list carries the NEW mark; `None` outside the list.
    pub fn enemy_row_is_new(&self, row: i32) -> Option<bool> {
        self.enemy_rows
            .get(row as usize)
            .map(|entry| entry.is_new.get())
    }

    /// Whether row `row` of the enemy list is marked open: a header whose enemies are listed below it, or an enemy row listed under one; `None` outside the list.
    pub fn enemy_row_is_expanded(&self, row: i32) -> Option<bool> {
        self.enemy_rows
            .get(row as usize)
            .map(|entry| entry.is_expanded.get())
    }

    /// The index of the header row above enemy row `row`; `None` for a header row and outside the list.
    pub fn enemy_header_row(&self, row: i32) -> Option<i32> {
        let offset = self.enemy_rows.get(row as usize)?.header_row_offset;
        (offset != 0).then_some(offset + row)
    }

    /// For a header row, whether its category id is 1 to 5, 7 or 8; `Some(false)` for an enemy row, `None` outside the list.
    pub fn has_enemy_category_description(&self, row: i32) -> Option<bool> {
        self.enemy_rows.get(row as usize).map(|entry| {
            entry.em_index < 0
                && entry.category_id > 0
                && (entry.category_id < 6 || (entry.category_id as u32).wrapping_sub(7) < 2)
        })
    }

    /// The text key of the name row `row` shows: the category's name on a header, the enemy's name on an enemy row (a separate `PAUSE_ENEMY_E_` text while its name is not revealed), with the `_US` variant for two enemies outside Japanese, Chinese and Korean; 0 outside the list or when the row has no name.
    pub fn enemy_row_name_crc(&self, row: i32) -> crc {
        let no_name = unsafe { crc::new_unchecked(0u32) };
        let Some(entry) = self.enemy_rows.get(row as usize) else {
            return no_name;
        };
        let table = &game_globals().g_EmListTable;

        if entry.em_index < 0 {
            return match table
                .category_ui_ids
                .as_slice()
                .iter()
                .find(|ui| ui.id == entry.category_id)
            {
                Some(ui) if ui.ui_id >= 0 => crc::from_bytes(
                    "PAUSE_ENEMY_CTGR_"
                        .bytes()
                        .chain(hex_digits(ui.ui_id as u32, 2)),
                ),
                _ => no_name,
            };
        }

        let em = match table.entries.get(entry.em_index as usize) {
            Some(em) => em,
            None => &table.invalid_entry,
        };
        let Some(ui) = table
            .type_ui_ids
            .as_slice()
            .iter()
            .find(|ui| ui.id == em.type_id)
        else {
            return no_name;
        };
        if ui.ui_id < 0 {
            return no_name;
        }
        let prefix = if entry.name_revealed.get() {
            "PAUSE_ENEMY_"
        } else {
            "PAUSE_ENEMY_E_"
        };
        let locale = *game_globals().LOCALE_INDEX;
        let japanese_text = [
            CoreLanguage::JAPANESE,
            CoreLanguage::CN,
            CoreLanguage::TW,
            CoreLanguage::KR,
        ]
        .contains(&locale);
        let suffix = if (ui.ui_id == 0x290 || ui.ui_id == 0x410) && !japanese_text {
            "_US"
        } else {
            ""
        };
        crc::from_bytes(
            prefix
                .bytes()
                .chain(hex_digits(ui.ui_id as u32, 4))
                .chain(suffix.bytes()),
        )
    }

    /// Marks the enemy of row `row` viewed, with every unlocked model of the viewer's model list when `use_model_list`, marks its unlocked intel read and returns the row's NEW mark as [`Self::update_enemy_row_new_flag`] leaves it; false for a header row or outside the list.
    pub fn mark_enemy_row_viewed(&mut self, row: i32, use_model_list: bool) -> bool {
        unsafe { PlayerDataManager_MarkEnemyRowViewed(self, row, u32::from(use_model_list)).get() }
    }

    /// The localized name of the category row `row` belongs to; `None` outside the list, for a category without a name or when the text is missing.
    pub fn enemy_category_row_text(&mut self, row: i32) -> Option<String> {
        unsafe { PlayerDataManager_GetEnemyCategoryRowText(self, row).as_ref() }
            .map(|text| text.to_string())
    }

    /// The description of row `row` with the text of each unlocked intel entry of that enemy appended after a blank line, at most 2047 characters; `None` outside the list or when the description text is missing.
    pub fn enemy_row_detail_text(&mut self, row: i32) -> Option<String> {
        unsafe { PlayerDataManager_BuildEnemyRowDetailText(self, row).as_ref() }
            .map(|text| text.to_string())
    }

    /// Flags the enemy viewer's model for unloading and drops any model requested before.
    pub fn request_enemy_model_unload(&mut self) {
        unsafe { PlayerDataManager_RequestEnemyModelUnload(self) }
    }

    /// Requests the enemy of row `row` as the viewer's model, its camera angles not kept; does nothing for a header row or outside the list.
    pub fn request_enemy_row_model(&mut self, row: i32) {
        unsafe { PlayerDataManager_RequestEnemyRowModel(self, row) }
    }

    /// Fills the viewer's model list with every unlocked enemy list entry of the same category and type as row `row` and selects the one that shares the row's sort id; does nothing for a header row or outside the list.
    pub fn build_enemy_model_list(&mut self, row: i32) {
        unsafe { PlayerDataManager_BuildEnemyModelList(self, row) }
    }

    /// The text key of the name of the model selected in the viewer's model list, the `_US` variant for two enemies outside Japanese, Chinese and Korean; 0 when none is selected, its name is hidden or it has none, and for two enemy types when it is the list's only model.
    pub fn current_enemy_model_name_crc(&mut self) -> crc {
        unsafe { PlayerDataManager_GetCurrentEnemyModelNameCRC(self) }
    }

    /// Opens header row `row`: marks it open and inserts one row per unlocked enemy type of its category below it; does nothing for an enemy row or outside the list.
    pub fn expand_enemy_category(&mut self, row: i32) {
        unsafe { PlayerDataManager_ExpandEnemyCategory(self, row) }
    }

    /// Closes the category row `row` belongs to: removes its enemy rows, carries their NEW marks onto the header and returns the header's index; -1 outside the list.
    pub fn collapse_enemy_category(&mut self, row: i32) -> i32 {
        unsafe { PlayerDataManager_CollapseEnemyCategory(self, row) }
    }

    /// Spawns the enemy viewer's sphere, object `um9000` named `EnemyList_Sphere`, and keeps its handle in place of the one held before, which is dropped without despawning its object.
    pub fn spawn_enemy_viewer_sphere(&mut self) {
        unsafe { PlayerDataManager_SpawnEnemyViewerSphere(self) }
    }

    /// Despawns the enemy viewer's sphere if it exists and clears its handle.
    pub fn despawn_enemy_viewer_sphere(&mut self) {
        unsafe { PlayerDataManager_DespawnEnemyViewerSphere(self) }
    }

    /// Recomputes the NEW mark of enemy row `row`, set while an unlocked entry of its type (or of the viewer's model list when `use_model_list`) is unviewed or its intel is unread, refreshes its header's mark from the header's rows and returns the row's mark; false for a header row or outside the list.
    pub fn update_enemy_row_new_flag(&mut self, row: i32, use_model_list: bool) -> bool {
        unsafe {
            PlayerDataManager_UpdateEnemyRowNewFlag(self, row, u32::from(use_model_list)).get()
        }
    }

    /// Steps the viewer to the next model of its model list, wrapping to the first, requests it with the camera angles kept and marks it viewed.
    pub fn select_next_enemy_model(&mut self) {
        unsafe { PlayerDataManager_SelectNextEnemyModel(self) }
    }

    pub fn request_displayed_enemy_action(&mut self) {
        unsafe { PlayerDataManager_RequestDisplayedEnemyAction(self) }
    }

    pub fn displayed_enemy_counter(&mut self) -> (i32, i32) {
        let mut current = -1;
        let mut total = -1;
        unsafe { PlayerDataManager_GetDisplayedEnemyCounter(self, &mut current, &mut total) };
        (current, total)
    }
}

impl GameGlobals {
    /// Rebuilds the Intel menu's tutorial list from the tutorials unlocked in the save; false when the list ends up empty.
    pub fn refresh_unlocked_tutorials(&mut self) -> bool {
        unsafe { RefreshUnlockedTutorialList().get() }
    }

    /// The share of the 50 counted tutorials whose dialog the save marks as seen, 0 to 1 in steps of 0.02.
    pub fn tutorial_collection_rate(&self) -> f32 {
        unsafe { GetTutorialCollectionRate() }
    }

    /// The share of weapon story levels reached, 0 to 1: the summed levels of the owned weapons over four levels for each weapon of the weapon table.
    pub fn weapon_story_collection_rate(&mut self) -> f32 {
        unsafe { GetWeaponStoryCollectionRate(self.P_PLAYER_INVENTORY.as_ptr()) }
    }

    /// Whether the player owns any picture book; the three DLC books count only while the DLC is installed.
    pub fn has_any_picture_book(&mut self) -> bool {
        unsafe { HasAnyPictureBook(self.g_PictureBookManager.as_ptr()).get() }
    }

    /// The owned picture books other than the three DLC books, over eight, 0 to 1 in whole-percent steps.
    pub fn picture_book_collection_rate(&mut self) -> f32 {
        unsafe { GetPictureBookCollectionRate(self.g_PictureBookManager.as_ptr()) }
    }

    /// The share of the 41 fish the Intel menu's fish list holds, 0 to 1 in whole-percent steps, as of the list's last rebuild.
    pub fn fish_collection_rate(&self) -> f32 {
        unsafe { UIDataMenu_GetFishCollectionRate() }
    }

    /// How many tutorials the Intel menu's tutorial list holds, as of its last rebuild.
    pub fn unlocked_tutorial_count(&self) -> i32 {
        self.g_UnlockedTutorialList.len() as i32
    }

    /// The id of the tutorial at position `index` of the Intel menu's tutorial list; `None` outside the list.
    pub fn unlocked_tutorial_at(&self, index: i32) -> Option<i32> {
        self.g_UnlockedTutorialList.get(index as usize).copied()
    }

    /// The text key of the title of tutorial `tutorial_id`; the id is not range-checked.
    pub fn tutorial_title_crc(&self, tutorial_id: i32) -> crc {
        unsafe { GetTutorialTitleCRC(tutorial_id) }
    }

    /// The text of the tutorial at position `index` of the Intel menu's tutorial list, at most 1023 characters, in the pad or keyboard wording for the device in use where a tutorial has both; `None` at or past the end of the list, and a negative `index` is not checked.
    pub fn tutorial_text_at(&self, index: i32) -> Option<String> {
        unsafe { BuildTutorialTextAt(index).as_ref() }.map(|text| text.to_string())
    }

    /// Whether tutorial `tutorial_id` is unread in the Intel menu and shows as new; false for an id outside 0 to 63.
    pub fn is_tutorial_new(&self, tutorial_id: i32) -> bool {
        let bit = 0x8000_0000u32 >> (tutorial_id & 0x1f);
        self.CURRENT_LOADED_SAVEDATA
            .unkwnsave1
            .tutorial_read_flags
            .get((tutorial_id as u32 >> 5) as usize)
            .is_some_and(|word| word & bit == 0)
    }

    /// Marks tutorial `tutorial_id` read, or unread so it shows as new again; does nothing for an id outside 0 to 63.
    pub fn set_tutorial_read(&mut self, tutorial_id: i32, is_read: bool) {
        let bit = 0x8000_0000u32 >> (tutorial_id & 0x1f);
        let flags = &mut self.CURRENT_LOADED_SAVEDATA.unkwnsave1.tutorial_read_flags;
        if let Some(word) = flags.get_mut((tutorial_id as u32 >> 5) as usize) {
            if is_read {
                *word |= bit;
            } else {
                *word &= !bit;
            }
        }
    }

    /// Whether the owned weapon `weapon_id` shows the NEW mark in the weapon story list; false when the player does not own it or no player data is loaded.
    pub fn is_weapon_new(&self, weapon_id: EItemId) -> bool {
        let Some(player_data) = (unsafe { self.P_PLAYER_INVENTORY.as_ref() }) else {
            return false;
        };
        player_data
            .unlocked_weapons
            .iter()
            .find(|weapon| u32::from(weapon.id) == u32::from(weapon_id))
            .is_some_and(|weapon| weapon.is_story_new.get())
    }

    /// Sets or clears the weapon story NEW mark of the owned weapon `weapon_id`; does nothing for `invalid`, a weapon the player does not own or without player data.
    pub fn set_weapon_new(&mut self, weapon_id: EItemId, is_new: bool) {
        if weapon_id == EItemId::invalid {
            return;
        }
        let Some(player_data) = (unsafe { self.P_PLAYER_INVENTORY.as_mut() }) else {
            return;
        };
        if let Some(weapon) = player_data
            .unlocked_weapons
            .iter_mut()
            .find(|weapon| u32::from(weapon.id) == u32::from(weapon_id))
        {
            weapon.is_story_new = BOOL::from(is_new);
        }
    }

    /// The category number of `weapon_id` in the weapon table, the number the weapon story list groups weapons by; 0 as well for an id the table lacks.
    pub fn weapon_category(&mut self, weapon_id: EItemId) -> i32 {
        unsafe { WeaponInfoTable_GetWeaponCategory(self.WEAPON_INFO_TABLE.as_ptr(), weapon_id) }
    }

    /// The picture book in slot `index`, 0 to 63, of the player's picture books; `invalid` for an empty slot, an index outside the slots or without player data.
    pub fn picture_book_item_at(&self, index: i32) -> EItemId {
        let Some(player_data) = (unsafe { self.g_PictureBookManager.as_ref() }) else {
            return EItemId::invalid;
        };
        player_data
            .picture_books
            .get(index as usize)
            .map_or(EItemId::invalid, |book| book.item_id)
    }

    /// Whether the picture book in slot `index` shows the NEW mark; false outside the slots or without player data.
    pub fn is_picture_book_new_at(&self, index: i32) -> bool {
        let Some(player_data) = (unsafe { self.g_PictureBookManager.as_ref() }) else {
            return false;
        };
        player_data
            .picture_books
            .get(index as usize)
            .is_some_and(|book| book.is_new.get())
    }

    /// Sets or clears the NEW mark of the picture book in slot `index`; does nothing outside the slots or without player data.
    pub fn set_picture_book_new(&mut self, index: i32, is_new: bool) {
        let Some(player_data) = (unsafe { self.g_PictureBookManager.as_mut() }) else {
            return;
        };
        if let Some(book) = player_data.picture_books.get_mut(index as usize) {
            book.is_new = BOOL::from(is_new);
        }
    }

    /// Whether fish number `fish` is unread in the Intel menu and shows as new; false for a number outside 0 to 63.
    pub fn is_fish_new(&self, fish: i32) -> bool {
        let bit = 0x8000_0000u32 >> (fish & 0x1f);
        self.CURRENT_LOADED_SAVEDATA
            .player_data
            .fish_read_flags
            .get((fish >> 5) as usize)
            .is_some_and(|word| word & bit == 0)
    }

    /// Marks the fish on row `row` of the Intel menu's fish list read so it no longer shows as new; false outside the list or for an empty entry.
    pub fn mark_caught_fish_read(&mut self, row: i32) -> bool {
        let Some(&fish) = self.g_CaughtFishList.get(row as usize) else {
            return false;
        };
        if fish < 0 {
            return false;
        }
        let flags = &mut self.CURRENT_LOADED_SAVEDATA.player_data.fish_read_flags;
        if let Some(word) = flags.get_mut((fish >> 5) as usize) {
            *word |= 0x8000_0000u32 >> (fish & 0x1f);
        }
        true
    }

    /// Counts the quests, added quests included, by the state each is in now (requested, done, ended, finished, completable, active, total), fresh on each call; DLC quests count only while the DLC is installed.
    pub fn quest_statistics(&mut self) -> QuestStats {
        let mut stats: QuestStats = unsafe { zeroed_unchecked() };
        unsafe { GetQuestStatistics(&mut stats) };
        stats
    }
}
