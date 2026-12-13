use crate::bindings::UI::cItemShortcut;
use crate::bindings::funcgen::Funcs::{
    ShortcutPlayableUI_cItemShortcut_useSelectedItem, ShortcutPlayableUI_cItemShortcutItem_EndAnim,
};
use crate::game_globals;

/// The live shortcut UI, or `None` before the HUD is built.
pub fn item_shortcut() -> Option<&'static mut cItemShortcut> {
    unsafe {
        game_globals()
            .UI_PL_HUD_MANAGER
            .pUiShortcutMenuPlayable
            .as_ref()?
            .item_shortcut
            .as_mut()
    }
}

impl cItemShortcut {
    /// Whether the menu is currently open.
    pub fn is_open(&self) -> bool {
        self.nIs_closed == 0
    }

    /// Descriptor index backing the currently selected visible slot.
    pub fn selected_descriptor(&self) -> Option<usize> {
        if self.nActive_slot_count <= 0 {
            return None;
        }
        Some(self.pSlot_map_arr[self.nSelected_slot as usize] as usize)
    }

    /// Persists the selection so it survives a menu close, into the fields
    /// `refreshSelectedSlotDisplay` writes.
    fn store_selection(&self, descriptor: usize) {
        game_globals()
            .CURRENT_LOADED_SAVEDATA
            .unkwnsave1
            .selected_shortcut_item_index =
            game_globals().g_ShortcutItemPartsDefs[descriptor].nItem_index;
    }

    /// Moves the selection by `delta`, clamped to the active slots. Works with
    /// the menu closed; the highlight animation only runs while it is open.
    pub fn step_selection(&mut self, delta: i32) {
        if self.nActive_slot_count <= 0 {
            return;
        }
        let old = self.nSelected_slot;
        let new = (old + delta).clamp(0, self.nActive_slot_count - 1);
        if new == old {
            return;
        }
        self.dwPrev_slot = old as u32;
        self.nSelected_slot = new;

        let descriptor = self.pSlot_map_arr[new as usize] as usize;
        self.store_selection(descriptor);

        if self.is_open() {
            unsafe {
                ShortcutPlayableUI_cItemShortcutItem_EndAnim(
                    self.pItem_arr[self.pSlot_map_arr[old as usize] as usize],
                    0,
                    0,
                );
                ShortcutPlayableUI_cItemShortcutItem_EndAnim(self.pItem_arr[descriptor], 1, 0);
            }
        }
    }

    /// Consumes the selected item: sound, `ItemManager::UseItem`, count refresh,
    /// player effect and slot rebuild.
    pub fn use_selected_item(&mut self) {
        if self.nActive_slot_count <= 0 {
            return;
        }
        unsafe { ShortcutPlayableUI_cItemShortcut_useSelectedItem(self) };
    }
}
