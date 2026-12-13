//! Contains methods for clearing, viewing and equipping [PluginChip]s

use std::mem::{transmute, transmute_copy};

use crate::{
    bindings::Hw::SaveData::{ChipId, ChipSet, PlayerData, PluginChip},
    bindings::funcgen::Funcs::{SkillTable_ComputeChipSlotCost, SkillTable_GetChipCategory},
    game_globals,
};

/// Every chip instance the player owns, as (save slot index, chip).
pub fn owned_chips() -> Vec<(usize, &'static PluginChip)> {
    game_globals()
        .CURRENT_LOADED_SAVEDATA
        .player_data
        .plugin_chips
        .iter()
        .enumerate()
        .filter(|(_, c)| c.id != -1 && c.pending_delete == 0)
        .collect()
}

/// (min, max) storage cost the game itself rolls for this chip item id. A chip
/// at min cost is what the game marks with the diamond.
#[allow(deprecated)]
pub fn chip_weight_range(item_id: i32) -> (i32, i32) {
    let table = &mut *game_globals().g_PSkillInfoTable;
    unsafe {
        (
            SkillTable_ComputeChipSlotCost(table, item_id, 0, 0),
            SkillTable_ComputeChipSlotCost(table, item_id, 7, 7),
        )
    }
}

/// The category, 0 to 4, that chip type `chip_index` belongs to in a fixed table; -1 for a type outside 1 to 63.
#[allow(deprecated)]
pub fn chip_category(chip_index: ChipId) -> i32 {
    unsafe { SkillTable_GetChipCategory(game_globals().g_PSkillInfoTable.as_ptr(), chip_index) }
}

/// Sets the slot cost of the chip in chip slot `slot` of the current save; false when `slot` is 300 or more, the slot is empty, or its chip is flagged as pending deletion.
pub fn set_chip_weight(slot: usize, weight: u32) -> bool {
    let chips = &mut game_globals()
        .CURRENT_LOADED_SAVEDATA
        .player_data
        .plugin_chips;
    let Some(chip) = chips.get_mut(slot) else {
        return false;
    };
    if chip.id == -1 || chip.pending_delete != 0 {
        return false;
    }
    chip.slotCost = weight;
    true
}

/// Empties chip slot `slot` of the current save (every field -1, which also clears its set positions); false when `slot` is 300 or more or the slot is already empty.
pub fn remove_chip_at(slot: usize) -> bool {
    let chips = &mut game_globals()
        .CURRENT_LOADED_SAVEDATA
        .player_data
        .plugin_chips;
    let Some(chip) = chips.get_mut(slot) else {
        return false;
    };
    if chip.id == -1 {
        return false;
    }
    *chip = PluginChip::EMPTY;
    true
}

impl PluginChip {
    ///An empty plugin chip slot
    pub(crate) const EMPTY: PluginChip =
        unsafe { transmute_copy(&[-1i8; size_of::<PluginChip>()]) };

    ///Makes a new [PluginChip]
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        basecode: u32,
        id: u32,
        chip_index: ChipId,
        chip_level: u32,
        slot_cost: u32,
        slot_a_pos: u32,
        slot_b_pos: u32,
        slot_c_pos: u32,
    ) -> Self {
        let mut ne: PluginChip = unsafe { transmute([0u8; size_of::<PluginChip>()]) };
        ne.base_code = basecode;
        ne.id = id as i32;
        ne.chipIndex = chip_index;
        ne.chipLevel = chip_level;
        ne.slotCost = slot_cost;
        ne.setAPos = slot_a_pos as i32;
        ne.setBPos = slot_b_pos as i32;
        ne.setCPos = slot_c_pos as i32;
        ne
    }

    ///Whether or not the chip is currently equipped, takes the currently active [ChipSet] into account
    pub fn is_equipped(&self, player_data: &PlayerData) -> bool {
        match player_data.get_cur_pluginchip_set() {
            ChipSet::A => self.setAPos != -1,
            ChipSet::B => self.setBPos != -1,
            ChipSet::C => self.setCPos != -1,
            _ => false,
        }
    }

    ///equips a plugin chip in the active [ChipSet] into account
    pub fn equip(&mut self, chipset: ChipSet) {
        match chipset {
            ChipSet::A => self.setAPos = 1,
            ChipSet::B => self.setBPos = 1,
            ChipSet::C => self.setCPos = 1,
            _ => {}
        }
    }
}
