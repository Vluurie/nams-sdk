use std::ffi::CStr;
use std::mem::{transmute, transmute_copy};
use std::ptr::{from_ref, null_mut};

use bindings_enums::enums::Hw::SaveData::ChipSet;

use crate::bindings::BOOL;
use crate::bindings::Hw::SaveData::{PlayerData, PlayerInventoryWithCounters};
use crate::bindings::Hw::{ItemManager, PlayerItemManager, cVec3};
use crate::bindings::Math::cVec4;
use crate::bindings::cModel::Behavior::BAB::ItemInfo;
use crate::bindings::cModel::Behavior::BAB::Pl0000::Pl0000;
use crate::bindings::cModel::Behavior::BAB::Player::{ActiveSkillIdSlots, ItemUseInfo};
use crate::bindings::cModel::BehaviorEx::{ExExpInfo, Level_t};
use crate::bindings::cModel::Entity::EntityHandle;
use crate::bindings::funcgen::Funcs::PlayerInventoryWithCounters_AddChip;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::SetWeaponLevel;
use crate::bindings::funcgen::Funcs::addPlayerExp;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    Achievement_has, Achievement_set, CanUseRecoveryItem, ExExpInfo_CalculateLevel,
    ExExpInfo_GetExExpInfoByLevel, ExExpInfo_InitDefaultLevelTable, GetItemPrice,
    GetItemSlot, GetPodProgramSlotIndex, IsAccessoryEquipped, ItemCompositionTable_GetUpgradePrice,
    ItemManager_GetIdByName, ItemManager_GetItemIdType, ItemManager_GetItemInfo,
    ItemManager_GetItemSellPrice, ItemManager_IsItemUsable, ItemManager_UseItem,
    ItemManager_UseItemByName, ItemManager_getReword, Pl0000_GetExp, Pl0000_GetNextLevelExp,
    PlayerInventory_CountOwnedWeapons, PlayerInventory_HasWeapon,
    PlayerInventory_HasWeaponAtLevel, PlayerInventory_UnlockChipStorageExpansion,
    PlayerItemManager_AddItem, PlayerItemManager_AddItemByName, PlayerItemManager_AddMoney,
    PlayerItemManager_FindItemSlot, PlayerItemManager_FindNearestFeedItem,
    PlayerItemManager_GetItemCount, PlayerItemManager_GetItemCountByName,
    PlayerItemManager_HasActiveSetItem, PlayerItemManager_IncrementItemGetCount,
    SkillTable_GetChipFusionCost, acquireItem, get_weapon_rate,
};
use crate::gameext::threads::Scene;
use crate::generics::Array;
use crate::{
    bindings::{
        Hw::SaveData::{EPodProgram, EWeapon, PluginChip},
        UI::Achievement_ALL,
        cModel::Behavior::BAB::{EItemId, Player::InventoryItem},
        cModel::Behavior::EItemIdType,
        funcgen::Funcs::{
            GetChipDefaultCapacity, GetItemHelpHash, GetItemNameHash, IsPodProgramObtained,
        },
    },
    c_str, game_globals,
};

// SAFETY: `u32::MAX` (`-1`) is the empty-slot sentinel in `unlocked_weapons`.
const EMPTY_WEAPON: EWeapon = unsafe { EWeapon::from_repr(u32::MAX) };

/// The global item manager, which holds the definition of every item: consumables, weapons, pod programs, chips, archives, chip storage upgrades, picture-book entries and achievements.
pub fn item_manager() -> &'static mut ItemManager {
    &mut game_globals().ItemManager
}

/// The player's item manager, which points at the current save's player data.
pub fn player_item_manager() -> &'static mut PlayerItemManager {
    &mut game_globals().g_PlayerItemManager
}

impl ItemManager {
    /// True when using `item` has an effect on the controlled character: always for items other than `item_rec_S`/`M`/`L`/`All`, `item_recAll` and `item_recSt_Drk`/`Hrg`/`Ctrl`/`All`; for the first five while health is not at maximum or no character is controlled; for the status ones while the character has an abnormality of their group (1–5 `Drk`, 6–8 `Hrg`, 13–19 `Ctrl`, any of them `item_recSt_All` and `item_recAll`); always false in phase group 0x400 and while state flag 0x40000 is set.
    #[allow(deprecated)]
    pub fn can_use_recovery_item(&mut self, item: EItemId) -> bool {
        unsafe { CanUseRecoveryItem(self, item) }.get()
    }

    /// Adds `quantity` of `item` to the current save; a negative `quantity` removes only consumables, clearing the slot below 1 with the `ON_GET_ITEM` signal and `true`, an unheld consumable gives `false`, going over the max count clamps the slot and gives `false` with no signal, weapons, pod programs, archives and picture books ignore `quantity` and are only added, and chips with `quantity` 0 or less add nothing but still signal and give `true`.
    #[allow(deprecated)]
    pub fn add_item(&mut self, item: EItemId, quantity: i32) -> bool {
        // SAFETY: the player item manager is a static object; adding reads and writes only the current save.
        unsafe {
            PlayerItemManager_AddItem(game_globals().g_PlayerItemManager.as_ptr(), item, quantity)
        }
        .get()
    }

    /// Adds `quantity` of the item with the data name `name` to the current save; a negative `quantity` removes only consumables.
    #[allow(deprecated)]
    pub fn add_item_by_name(&mut self, name: &CStr, quantity: i32) -> bool {
        // SAFETY: the player item manager is a static object and `name` is NUL-terminated for the call.
        unsafe {
            PlayerItemManager_AddItemByName(
                game_globals().g_PlayerItemManager.as_ptr(),
                name.as_ptr().cast::<c_str>().cast_mut(),
                quantity,
            )
        }
        .get()
    }

    /// The id of the item whose data name is `name` (such as `item_rec_S`), looked up by the name's CRC among every item kind; `None` when no item has that name.
    #[allow(deprecated)]
    pub fn item_id(&mut self, name: &CStr) -> Option<EItemId> {
        // SAFETY: `self` is a valid `ItemManager` and `name` is NUL-terminated for the call.
        let item =
            unsafe { ItemManager_GetIdByName(self, name.as_ptr().cast::<c_str>().cast_mut()) };
        (item != EItemId::invalid).then_some(item)
    }

    /// Use data of `item`, whose heal share is 0.25, 0.5, 0.75 or 1 of maximum health for `item_rec_S`/`M`/`L`/`All` and 0 for every other item; `None` for an item that cannot be used, such as a material, a quest item, a weapon or a chip.
    #[allow(deprecated)]
    pub fn usable_item_info(&mut self, item: EItemId) -> Option<ItemUseInfo> {
        let mut info: ItemUseInfo = unsafe { std::mem::zeroed() };
        unsafe { ItemManager_IsItemUsable(self, item, &mut info) }
            .get()
            .then_some(info)
    }

    /// True when `usable_item_info` gives `Some`; false for materials, quest items, weapons and chips.
    pub fn is_item_usable(&mut self, item: EItemId) -> bool {
        self.usable_item_info(item).is_some()
    }

    /// How many of `item` the current save holds: the quantity of a consumable, the number of chips with that id not marked for deletion, and 1 or 0 for a weapon, pod program, archive or picture book, where archive 0x10a202 counts as `file_h_robo_5`.
    #[allow(deprecated)]
    pub fn item_count(&mut self, item: EItemId) -> i32 {
        // SAFETY: the player item manager is a static object; counting only reads the current save.
        unsafe { PlayerItemManager_GetItemCount(game_globals().g_PlayerItemManager.as_ptr(), item) }
    }

    /// True when the current save holds at least one `item`: a consumable in a slot, a chip not flagged as pending deletion, or an owned weapon, pod program, archive or picture-book entry.
    pub fn has_item(&mut self, item: EItemId) -> bool {
        self.item_count(item) > 0
    }

    /// Uses one `item` on the controlled character as the item menu does, at full heal strength; see `use_item_with_healing_multiplier`.
    pub fn use_item(&mut self, item: EItemId) -> bool {
        self.use_item_with_healing_multiplier(item, 1.0)
    }

    /// Uses one `item` on the controlled character as the item menu does, the heal of `item_rec_S`/`M`/`L`/`All` scaled by `multiplier` (share of maximum health × `multiplier`): recovery and buff items take effect, count as used and lose one, wearable items are put on or taken off; false when the item cannot be used, no character is controlled, or an active session rule blocks item use.
    #[allow(deprecated)]
    pub fn use_item_with_healing_multiplier(&mut self, item: EItemId, multiplier: f32) -> bool {
        unsafe { ItemManager_UseItem(self, item, multiplier) }.get()
    }

    /// Base buy price of `item` in G before any shop rate multiplier.
    #[allow(deprecated)]
    pub fn buy_price(&mut self, item: EItemId) -> i32 {
        // SAFETY: `self` is a valid `ItemManager`; passing `-1` reads the item's base price.
        unsafe { GetItemPrice(self, item, -1) }
    }

    /// Sell price of `item` in G.
    #[allow(deprecated)]
    pub fn sell_price(&mut self, item: EItemId) -> i32 {
        // SAFETY: `self` is a valid `ItemManager`; passing `-1` reads the item's sell price.
        unsafe { ItemManager_GetItemSellPrice(self, item, -1) }
    }

    /// Sets the buy price of `item` in G across all shop price tiers; returns `false` when `item` has no info entry.
    pub fn set_buy_price(&mut self, item: EItemId, price: i32) -> bool {
        let Some(info) = self.item_info_mut(item) else {
            return false;
        };
        for state in &mut info.States {
            state.Buy = price;
        }
        true
    }

    /// Sets the sell price of `item` in G across all shop price tiers; returns `false` when `item` has no info entry.
    pub fn set_sell_price(&mut self, item: EItemId, price: i32) -> bool {
        let Some(info) = self.item_info_mut(item) else {
            return false;
        };
        for state in &mut info.States {
            state.Sell = price;
        }
        true
    }

    #[allow(deprecated)]
    fn item_info_mut(&mut self, item: EItemId) -> Option<&mut ItemInfo> {
        let id_type = self.item_id_type(item);
        let sentinel = (&raw mut *self).cast::<ItemInfo>();
        let arr: *mut Array<ItemInfo> = match id_type {
            EItemIdType::ITEM_TYPE_CONSUMABLE => &raw mut self.items_consumable,
            EItemIdType::ITEM_TYPE_WEAPON => &raw mut self.items_weapon,
            EItemIdType::ITEM_TYPE_POD_PROGRAM => &raw mut self.items_pod_program,
            EItemIdType::ITEM_TYPE_PLUGIN_CHIP => &raw mut self.items_plugin_chip,
            EItemIdType::ITEM_TYPE_ARCHIVE => &raw mut self.items_archive,
            EItemIdType::ITEM_TYPE_ACHIEVEMENT => &raw mut self.items_archievement,
            EItemIdType::ITEM_TYPE_STORAGE_UPGRADE => &raw mut self.items_storage_upgrade,
            EItemIdType::ITEM_TYPE_GALLERY => &raw mut self.items_gallery,
            _ => return None,
        };
        // SAFETY: `self` and `arr` are valid live pointers; sentinel `(ItemInfo *)self` is checked below.
        let ptr = unsafe { ItemManager_GetItemInfo(self, arr, item) };
        if ptr.is_null() || ptr == sentinel {
            return None;
        }
        // SAFETY: `ptr` points into `self`'s item info array and is not the sentinel `self`.
        let info = unsafe { &mut *ptr };
        (info.UniqueID == i32::from(item)).then_some(info)
    }

    /// Category enum of `item` as classified by the item manager.
    #[allow(deprecated)]
    pub fn item_id_type(&mut self, item: EItemId) -> EItemIdType {
        // SAFETY: `self` is a valid `ItemManager` and the lookup only reads item tables.
        unsafe { ItemManager_GetItemIdType(self, item) }
    }

    /// Grants the item and currency bundle identified by `reward_id`.
    #[allow(deprecated)]
    pub fn grant_reward(reward_id: u32) {
        // SAFETY: reads global reward table and writes to active player inventory.
        unsafe { ItemManager_getReword(reward_id) };
    }
}

/// Whether accessory `item_id` is currently equipped on the player.
#[allow(deprecated)]
pub fn is_accessory_equipped(item_id: EItemId) -> bool {
    // SAFETY: first parameter is unused and only equipped accessory state is read.
    unsafe { IsAccessoryEquipped(null_mut(), item_id) }.get()
}

impl ActiveSkillIdSlots {
    /// Returns the pod program slot corresponding to `item_id`.
    #[allow(deprecated)]
    pub fn pod_program_slot(&mut self, item_id: EItemId) -> EPodProgram {
        // SAFETY: `self` is a valid exclusively borrowed skill slot table.
        unsafe { GetPodProgramSlotIndex(self, item_id) }
    }
}

/// Total weapon count denominator used for completion rates.
#[allow(deprecated)]
pub fn total_weapon_count() -> u32 {
    // SAFETY: reads static weapon table metadata.
    unsafe { get_weapon_rate() }
}

/// Number of owned weapons in the active player inventory.
#[allow(deprecated)]
pub fn owned_weapon_count() -> i32 {
    // SAFETY: reads the global player inventory pointer slot.
    unsafe { PlayerInventory_CountOwnedWeapons(game_globals().P_PLAYER_INVENTORY.as_ptr()) }
}

/// Whether the player holds a level-4 weapon and does not own Cruel Lament.
#[allow(deprecated)]
pub fn has_max_level_weapons_without_cruel_lament() -> bool {
    let inv = game_globals().P_PLAYER_INVENTORY.as_ptr();
    // SAFETY: queries level-4 weapon state and Cruel Lament ownership on the global player inventory.
    let has_lvl4 = unsafe { PlayerInventory_HasWeaponAtLevel(inv, 4) }.get();
    if !has_lvl4 {
        return false;
    }
    // SAFETY: queries Cruel Lament ownership on the global player inventory.
    !unsafe { PlayerInventory_HasWeapon(inv, EWeapon::Cruel_Lament) }.get()
}

impl PlayerItemManager {
    /// Adds `amount` G to the current save's money, negative to spend; the total is clamped to 0..=9999999, so the change can be smaller than `amount`, and every call that leaves 100000 G or more unlocks the `Desire_Without_Emotion` achievement.
    #[allow(deprecated)]
    pub fn add_money(&mut self, amount: i32) {
        // SAFETY: `self` is the player item manager, whose player data pointer is static and never null.
        unsafe { PlayerItemManager_AddMoney(self, amount) }
    }

    /// Adds one to the current save's count of collected items, capped at 99999999; a pickup counts this way only for `It0000` objects.
    #[allow(deprecated)]
    pub fn count_item_pickup(&mut self) {
        // SAFETY: `self` is the player item manager, whose player data pointer is static and never null.
        unsafe { PlayerItemManager_IncrementItemGetCount(self) }
    }

    /// Consumable slot `slot` of the current save: 0..=255 are the main slots and 256..=455 the extra ones, the prologue corpse slots between them are not reachable, and any other index is `None`.
    #[allow(deprecated)]
    pub fn item_slot(&self, slot: usize) -> Option<&InventoryItem> {
        let slot = i32::try_from(slot).ok()?;
        // SAFETY: `GetItemSlot` bounds-checks the index and returns null or a slot of the current save.
        unsafe { GetItemSlot(slot).as_ref() }
    }

    /// Index of the consumable slot that holds `item`, for [`PlayerItemManager::item_slot`]; only the 456 consumable slots are searched, so weapons, chips, pod programs, archives and picture-book entries are never found.
    #[allow(deprecated)]
    pub fn find_item_slot(&mut self, item: EItemId) -> Option<usize> {
        // SAFETY: `self` is the player item manager; the search only reads the current save's slots.
        usize::try_from(unsafe { PlayerItemManager_FindItemSlot(self, item) }).ok()
    }

    /// How many of the item with the data name `name` the current save holds: the quantity of a consumable, the number of chips with that id not marked for deletion, and 1 or 0 for the other kinds.
    #[allow(deprecated)]
    pub fn item_count_by_name(&mut self, name: &CStr) -> i32 {
        // SAFETY: `self` is the player item manager and `name` is NUL-terminated for the call.
        unsafe {
            PlayerItemManager_GetItemCountByName(self, name.as_ptr().cast::<c_str>().cast_mut())
        }
    }

    /// Uses the item identified by `name` through this player item manager.
    #[allow(deprecated)]
    pub fn use_item_by_name(&mut self, name: &CStr) -> bool {
        // SAFETY: `self` is a valid player item manager and `name` is NUL-terminated.
        unsafe { ItemManager_UseItemByName(self, name.as_ptr().cast::<c_str>().cast_mut()) }.get()
    }

    /// Whether `item_handle` matches an active tracked set item in this manager's list.
    #[allow(deprecated)]
    pub fn has_active_set_item(&self, mut item_handle: EntityHandle) -> bool {
        // SAFETY: `self` is the player item manager and the callee acquires its internal list lock.
        unsafe {
            PlayerItemManager_HasActiveSetItem((&raw const *self).cast_mut(), &mut item_handle)
        }
        .get()
    }

    /// Nearest placed feed item within range of `animal_pos` not already claimed by `animal_handle`, or `None` when none qualifies or `animal_pos` is not finite.
    #[allow(deprecated)]
    pub fn find_nearest_feed_item(
        &self,
        _scene: &Scene<'_>,
        mut animal_handle: EntityHandle,
        mut animal_pos: cVec3,
    ) -> Option<NearestFeedItem> {
        if !animal_pos.is_finite() {
            return None;
        }
        let mut out_handle = EntityHandle::default();
        let mut out_pos = cVec4::zero();
        let mut out_item_id = EItemId::invalid;
        // SAFETY: `self` is live, `&Scene` prevents concurrent item list teardown, and the callee locks its own mutex.
        let found = unsafe {
            PlayerItemManager_FindNearestFeedItem(
                (&raw const *self).cast_mut(),
                &mut animal_handle,
                &mut animal_pos,
                &mut out_handle,
                &mut out_pos,
                &mut out_item_id,
            )
        }
        .get();
        found.then(|| NearestFeedItem {
            handle: out_handle,
            position: out_pos.into(),
            item_id: out_item_id,
        })
    }
}

/// Result returned when searching for the nearest available animal feed item.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NearestFeedItem {
    /// Entity handle of the matched feed item.
    pub handle: EntityHandle,
    /// World position of the matched feed item.
    pub position: cVec3,
    /// Item id of the matched feed item.
    pub item_id: EItemId,
}

#[derive(Debug, PartialEq, Eq)]
pub enum ItemType {
    #[doc = "item_"]
    Item,
    #[doc = "weapon_"]
    Weapon,
    #[doc = "skill_act_"]
    PodProgram,
    #[doc = "skill_psv"]
    Chip,
    #[doc = "capacity_"]
    Capacity,
    #[doc = "archievement_"]
    Archievement,
    #[doc = "composition_"]
    CompositionPod,
    #[doc = "picEvent_"]
    PictureBookEvent,
    #[doc = "fish_"]
    Fish,
    #[doc = "file_"]
    File,
}

impl EItemId {
    /// Localization hash of this item's display name.
    pub fn name_hash(self) -> u32 {
        unsafe { GetItemNameHash(self) }
    }

    /// Localization hash of this item's help/description text.
    pub fn help_hash(self) -> u32 {
        unsafe { GetItemHelpHash(self) }
    }

    /// The item kind by id range (see `ItemType::id_ranges`), `None` outside every range; 4001–4008 are the chip storage `capacity_*` items but come back as `Archievement`, and `Capacity` is never returned.
    pub fn get_item_type(&self) -> Option<ItemType> {
        match unsafe { transmute_copy::<EItemId, u32>(self) } {
            0..=0x3e7 => Some(ItemType::Item),
            0x3eb..=0x755 => Some(ItemType::Weapon),
            0x7d1..=0x7e8 => Some(ItemType::PodProgram),
            0xbb9..=0xd1e => Some(ItemType::Chip),
            0xfa1..=0xfa8 => Some(ItemType::Archievement),
            0x139c..=0x13b7 => Some(ItemType::Archievement),
            0x1771..=0x1773 => Some(ItemType::CompositionPod),
            0x1b59..=0x1b65 => Some(ItemType::PictureBookEvent),
            0x1f41..=0x1f69 => Some(ItemType::Fish),
            0xf906a..=0x12016a => Some(ItemType::File),
            _ => None,
        }
    }
}

impl ItemType {
    /// Inclusive numeric id ranges this type occupies. Mirrors
    /// [`EItemId::get_item_type`]. Some types (Achievement) span two ranges.
    /// Use this to enumerate items by id — `EItemId::iter()` only yields the
    /// named enum variants, which do NOT cover the chip range, so iterating the
    /// enum silently drops chips.
    pub fn id_ranges(&self) -> &'static [(u32, u32)] {
        match self {
            ItemType::Item => &[(0x0, 0x3e7)],
            ItemType::Weapon => &[(0x3eb, 0x755)],
            ItemType::PodProgram => &[(0x7d1, 0x7e8)],
            ItemType::Chip => &[(0xbb9, 0xd1e)],
            ItemType::Archievement => &[(0xfa1, 0xfa8), (0x139c, 0x13b7)],
            ItemType::CompositionPod => &[(0x1771, 0x1773)],
            ItemType::PictureBookEvent => &[(0x1b59, 0x1b65)],
            ItemType::Fish => &[(0x1f41, 0x1f69)],
            ItemType::File => &[(0xf906a, 0x12016a)],
            ItemType::Capacity => &[],
        }
    }
}

impl InventoryItem {
    /// The kind of this slot's item by id range, as `EItemId::get_item_type`.
    pub fn get_item_type(&self) -> Option<ItemType> {
        self.id.get_item_type()
    }
}

/// Gives the current save the weapon `weapon_id` (its item id) at `level`: an owned weapon is raised to `level` when that is higher, otherwise the first slot whose id is 0 or -1 takes it, and either way its new flag is set; false when it is not owned and all 80 weapon slots are taken.
pub fn add_weapon(weapon_id: i32, level: u32) -> bool {
    let weapon_enum: EWeapon = unsafe { transmute_copy(&weapon_id) };
    let weapons = &mut game_globals()
        .CURRENT_LOADED_SAVEDATA
        .player_data
        .unlocked_weapons;

    for slot in weapons.iter_mut() {
        if slot.id == weapon_enum {
            slot.level = level.max(slot.level);
            slot.is_new = BOOL::TRUE;
            return true;
        }
    }

    for slot in weapons.iter_mut() {
        let slot_id: i32 = unsafe { transmute_copy(&slot.id) };
        if slot_id == 0 || slot_id == -1 {
            slot.id = weapon_enum;
            slot.level = level;
            slot.is_new = BOOL::TRUE;
            return true;
        }
    }
    false
}

/// Removes the weapon `weapon_id` from the current save, clearing its slot to empty (`-1`), level 0 and no new flag; false when it is not owned.
pub fn remove_weapon(weapon_id: i32) -> bool {
    game_globals()
        .CURRENT_LOADED_SAVEDATA
        .player_data
        .remove_weapon(weapon_id)
}

/// Level of the weapon `weapon_id` in the current save, -1 when it is not owned.
pub fn get_weapon_level(weapon_id: i32) -> i32 {
    let weapon_enum: EWeapon = unsafe { transmute_copy(&weapon_id) };
    let weapons = &game_globals()
        .CURRENT_LOADED_SAVEDATA
        .player_data
        .unlocked_weapons;

    for slot in weapons.iter() {
        if slot.id == weapon_enum {
            return slot.level as i32;
        }
    }
    -1
}

/// Sets the upgrade level of an unlocked weapon in the current save.
#[allow(deprecated)]
pub fn set_weapon_level(weapon_id: i32, level: i32) {
    unsafe { SetWeaponLevel(game_globals().P_PLAYER_INVENTORY.as_ptr(), weapon_id, level) }
}

/// Number of chips with item id `item_id` in the current save, not counting chips flagged as pending deletion.
pub fn get_chip_count(item_id: i32) -> i32 {
    let chips = &game_globals()
        .CURRENT_LOADED_SAVEDATA
        .player_data
        .plugin_chips;

    chips
        .iter()
        .filter(|c| c.id != -1 && c.pending_delete == 0 && c.id == item_id)
        .count() as i32
}

/// Deletes the first chip with item id `item_id` from the current save, equipped or not, by emptying its slot (every field -1); chips flagged as pending deletion are skipped, and false means none was found.
pub fn remove_chip(item_id: i32) -> bool {
    let chips = &mut game_globals()
        .CURRENT_LOADED_SAVEDATA
        .player_data
        .plugin_chips;

    for chip in chips.iter_mut() {
        if chip.id != -1 && chip.pending_delete == 0 && chip.id == item_id {
            *chip = PluginChip::EMPTY;
            return true;
        }
    }
    false
}

/// The achievement an item id stands for: 4001–4008 (the chip storage `capacity_*` items) give achievements 0–7 and 5020–5047 give 8–35; `None` for every other id.
pub fn eitemid_to_achievement(item_id: i32) -> Option<Achievement_ALL> {
    let first_range_base = 0xfa1i32;
    let second_range_base = 0x139ci32;

    if item_id >= first_range_base && item_id <= 0xfa8 {
        let idx = item_id - first_range_base;
        return Some(unsafe { transmute_copy(&idx) });
    }
    if item_id >= second_range_base && item_id <= 0x13b7 {
        let idx = (item_id - second_range_base) + 8;
        return Some(unsafe { transmute_copy(&idx) });
    }
    None
}

/// Unlocks the achievement `eitemid_to_achievement` maps `item_id` to and returns true; false, with nothing unlocked, for an id it does not map.
#[allow(deprecated)]
pub fn unlock_achievement(item_id: i32) -> bool {
    if let Some(ach) = eitemid_to_achievement(item_id) {
        unsafe { Achievement_set(ach) };
        true
    } else {
        false
    }
}

/// Whether the achievement `eitemid_to_achievement` maps `item_id` to is unlocked; false for an id it does not map.
#[allow(deprecated)]
pub fn has_achievement(item_id: i32) -> bool {
    if let Some(ach) = eitemid_to_achievement(item_id) {
        unsafe { Achievement_has(ach) != 0 }
    } else {
        false
    }
}

/// True when the current save has obtained the pod program `item_id`; false for an id that is not a pod program.
pub fn has_pod_program(item_id: i32) -> bool {
    unsafe {
        IsPodProgramObtained(
            game_globals().ANOTHER_PLAER_DATA_PTR.as_ptr(),
            EItemId::new_unchecked(item_id),
        )
    }
    .get()
}

/// Removes the pod program `item_id` from the current save and unequips it from any pod slot; false when it is not obtained or not a pod program.
pub fn remove_pod_program(item_id: EItemId) -> bool {
    game_globals()
        .CURRENT_LOADED_SAVEDATA
        .player_data
        .remove_pod_program(item_id)
}

/// Removes one `id` from the current save: a weapon, chip, or pod program through its dedicated remover, any other kind by taking 1 from its slot across all 456 item slots and emptying the slot at 0; false for an id outside every item range or when no slot holds it.
#[doc = "returns whether remove was successfull"]
pub fn remove_item(id: EItemId) -> bool {
    game_globals()
        .CURRENT_LOADED_SAVEDATA
        .player_data
        .remove_item(id)
}

/// Adds `quantity` of `id` to the current save: a weapon at level 1 (an owned one keeps its level), a chip through `add_chip` with its default weight, ids 4001–4008 and 5020–5047 unlock their achievement instead, and every other id goes through `ItemManager::add_item`.
#[allow(deprecated)]
pub fn add_item(id: EItemId, quantity: u32) {
    let item_id: i32 = unsafe { transmute_copy(&id) };
    match id.get_item_type() {
        Some(ItemType::Item) => unsafe {
            PlayerItemManager_AddItem(
                game_globals().g_PlayerItemManager.as_ptr(),
                id,
                quantity as i32,
            );
        },
        Some(ItemType::Weapon) => {
            add_weapon(item_id, 1);
        }
        Some(ItemType::Chip) => {
            add_chip(id, quantity, None);
        }
        Some(ItemType::Archievement) => {
            unlock_achievement(item_id);
        }
        Some(ItemType::PodProgram) => unsafe {
            PlayerItemManager_AddItem(
                game_globals().g_PlayerItemManager.as_ptr(),
                id,
                quantity as i32,
            );
        },
        Some(ItemType::Capacity) => {}
        None => unsafe {
            PlayerItemManager_AddItem(
                game_globals().g_PlayerItemManager.as_ptr(),
                id,
                quantity as i32,
            );
        },
        _ => unsafe {
            PlayerItemManager_AddItem(
                game_globals().g_PlayerItemManager.as_ptr(),
                id,
                quantity as i32,
            );
        },
    }
}

/// Adds a chip to the player's inventory.
/// If `weight` is `None`, the chip's default max capacity is used.
pub fn add_chip(id: EItemId, quantity: u32, weight: Option<u32>) {
    unsafe {
        let size = match weight {
            Some(w) => w as i32,
            None => GetChipDefaultCapacity(
                game_globals().g_PSkillInfoTable.as_ptr(),
                transmute_copy::<_, i32>(&id),
            ),
        };
        PlayerInventoryWithCounters_AddChip(
            game_globals().PLAYER_INVENTORY.as_ptr(),
            id,
            quantity as i32,
            size,
        );
    }
}

/// Returns how many of the given item the player currently holds.
/// 0 = not owned, 1 = owned (binary categories), N = actual count (consumables/materials).
#[allow(deprecated)]
pub fn get_player_item_count(item_id: u32) -> i32 {
    let eid: EItemId = unsafe { transmute_copy(&item_id) };
    unsafe { PlayerItemManager_GetItemCount(game_globals().g_PlayerItemManager.as_ptr(), eid) }
}

/// Money in G in the current save; never `None`, the save pointer it reads is set statically.
pub fn gold() -> Option<i32> {
    // SAFETY: `player_data` is set statically to the current save's player data, never written and never null.
    unsafe {
        game_globals()
            .g_PlayerItemManager
            .player_data
            .as_ref()
            .map(|data| data.money)
    }
}

/// Upgrade cost in G for upgrading `item` (weapon or pod) to `target_level`.
#[allow(deprecated)]
pub fn upgrade_price(item: EItemId, target_level: i32) -> i32 {
    // SAFETY: the composition table global is static and read-only during price lookups.
    unsafe {
        ItemCompositionTable_GetUpgradePrice(
            game_globals().g_ItemCompositionTable.as_ptr(),
            item,
            target_level,
        )
    }
}

/// Fusion cost in G for fusing plug-in chip `item`.
#[allow(deprecated)]
pub fn chip_fusion_cost(item: EItemId) -> i32 {
    // SAFETY: the skill info table global is static and read-only during cost lookups.
    unsafe { SkillTable_GetChipFusionCost(game_globals().g_PSkillInfoTable.as_ptr(), item) }
}

/// Unlocks the plug-in chip storage expansion represented by `item` on the current save.
#[allow(deprecated)]
pub fn unlock_chip_storage_expansion(item: EItemId) -> bool {
    // SAFETY: the player data holder pointer is static and points at the active save's player data.
    unsafe {
        PlayerInventory_UnlockChipStorageExpansion(game_globals().P_PLAYER_DATA_ALT.as_ptr(), item)
    }
    .get()
}

/// Acquires one `item` into the current save with optional HUD notice, pickup sound, and ground-drop fallback on full inventory.
#[allow(deprecated)]
pub fn acquire_item(
    item: EItemId,
    show_notification: bool,
    play_sound: bool,
    allow_ground_drop: bool,
    force_ground_drop: bool,
) -> bool {
    // SAFETY: `acquireItem` validates `item` and updates inventory, HUD notice queue, and drop queue.
    unsafe {
        acquireItem(
            item,
            BOOL::from(show_notification),
            BOOL::from(play_sound),
            BOOL::from(allow_ground_drop),
            u32::from(force_ground_drop),
        )
    }
    .get()
}

/// Sets the current save's money in G, clamped to 0..=9999999.
pub fn set_gold(amount: i32) {
    // SAFETY: `player_data` is either null or points to the current save's player data.
    if let Some(data) = unsafe { game_globals().g_PlayerItemManager.player_data.as_mut() } {
        data.money = amount.clamp(0, 9_999_999);
    }
}

/// Adds `amount` G to the current save's money, negative to spend, clamped to 0..=9999999.
pub fn add_gold(amount: i32) {
    // SAFETY: `player_data` is either null or points to the current save's player data.
    if let Some(data) = unsafe { game_globals().g_PlayerItemManager.player_data.as_mut() } {
        data.money = data.money.saturating_add(amount).clamp(0, 9_999_999);
    }
}

/// Adds `amount` experience points to the current save the way a defeated enemy does, capped at 9,999,999, and shows the number over the controlled character; nothing is added for `amount <= 0`, with no controlled character, or while experience is blocked (accessory 19 worn or a NAMS effect rule).
pub fn add_exp(amount: i32) {
    unsafe {
        addPlayerExp(&mut game_globals().g_AUTOLOCKON_LIST.mutex, amount, 1);
    }
}

impl Pl0000 {
    /// Experience points this character's level is computed from: its own value for pl0300, pl0400, pl0500 and pl0600, the current save's for every other character; setting a level or adding experience writes only the save's value.
    #[allow(deprecated)]
    pub fn exp(&mut self) -> i32 {
        // SAFETY: `self` is a live `Pl0000`; `GetExp` only reads it and the current save.
        unsafe { Pl0000_GetExp(self) }
    }

    /// Minimum experience points of the level after this character's current one; at level 99, or past the last row of its experience table, the last row's own threshold.
    #[allow(deprecated)]
    pub fn next_level_exp(&mut self) -> i32 {
        // SAFETY: `self` is a live `Pl0000`; `GetNextLevelExp` only reads its level and experience table.
        unsafe { Pl0000_GetNextLevelExp(self) }
    }
}

impl ExExpInfo {
    /// Level row for `exp` experience points: scanning up from row 0, the last row whose minimum experience is at or below `exp`, and row 0 below the first threshold or for an empty table; enemy experience gain also looks up its own table with a level instead of experience.
    #[allow(deprecated)]
    pub fn row_for_exp(&mut self, exp: i32) -> &Level_t {
        // SAFETY: `CalculateLevel` returns a row of this table's inline array, never null.
        unsafe { &*ExExpInfo_CalculateLevel(self, exp) }
    }

    /// Level row for 1-based `level`, clamped to the table's populated level range and inline array bounds.
    #[allow(deprecated)]
    pub fn row_for_level(&self, level: i32) -> &Level_t {
        let clamped = level.min(self.targetLvLStats.len() as i32);
        // SAFETY: `GetExExpInfoByLevel` clamps into `0..m_nLevels` and `clamped <= 99` keeps the index within `targetLvLStats`.
        unsafe { &*ExExpInfo_GetExExpInfoByLevel(from_ref(self).cast_mut(), clamped) }
    }

    /// Number of populated level entries in this table.
    pub fn level_count(&self) -> usize {
        usize::try_from(self.m_nLevels)
            .unwrap_or(0)
            .min(self.targetLvLStats.len())
    }

    /// Populates the table with the built-in default progression stats across all 99 levels.
    #[allow(deprecated)]
    pub fn init_default_level_table(&mut self) {
        // SAFETY: `self` is a valid mutable `ExExpInfo`.
        unsafe { ExExpInfo_InitDefaultLevelTable(self) };
    }
}

/// Copies of the filled slots (quantity not 0) across all 456 item slots of the current save.
pub fn iter_items() -> Vec<InventoryItem> {
    game_globals()
        .CURRENT_LOADED_SAVEDATA
        .player_data
        .iter_items()
}

/// The filled slots (quantity not 0) across all 456 item slots of the current save, mutable.
pub fn iter_items_mut<'a>() -> Vec<&'a mut InventoryItem> {
    game_globals()
        .CURRENT_LOADED_SAVEDATA
        .player_data
        .iter_items_mut()
}

/// Empties all 456 item slots of the current save (id `invalid`, quantity 0).
pub fn clear_items() {
    game_globals()
        .CURRENT_LOADED_SAVEDATA
        .player_data
        .clear_items();
}

pub trait ItemExt {
    fn new(id: EItemId, quantity: u32) -> Self;
    fn one(id: EItemId) -> Self;
}

impl ItemExt for InventoryItem {
    fn new(id: EItemId, quantity: u32) -> Self {
        unsafe {
            let mut res: InventoryItem = transmute([0u8; size_of::<InventoryItem>()]);
            res.id = id;
            res.quantity = quantity as i32;
            res
        }
    }
    fn one(id: EItemId) -> Self {
        unsafe {
            let mut res: InventoryItem = transmute([0u8; size_of::<InventoryItem>()]);
            res.id = id;
            res.quantity = 1;
            res
        }
    }
}

impl PlayerData {
    /// Deletes the first chip with item id `item_id` from this player data, equipped or not, by emptying its slot (every field -1); chips flagged as pending deletion are skipped, and false means none was found.
    pub fn remove_chip(&mut self, item_id: i32) -> bool {
        for chip in self.plugin_chips.iter_mut() {
            if chip.id != -1 && chip.pending_delete == 0 && chip.id == item_id {
                *chip = PluginChip::EMPTY;
                return true;
            }
        }
        false
    }

    /// Gives this player data the weapon `weapon_id` (its item id) at `level`: an owned weapon is raised to `level` when that is higher, otherwise the first slot whose id is 0 or -1 takes it, and either way its new flag is set; false when it is not owned and all 80 weapon slots are taken.
    pub fn add_weapon(&mut self, weapon_id: i32, level: u32) -> bool {
        let weapon_enum: EWeapon = unsafe { transmute_copy(&weapon_id) };
        let weapons = &mut self.unlocked_weapons;

        for slot in weapons.iter_mut() {
            if slot.id == weapon_enum {
                slot.level = level.max(slot.level);
                slot.is_new = BOOL::TRUE;
                return true;
            }
        }

        for slot in weapons.iter_mut() {
            let slot_id: i32 = unsafe { transmute_copy(&slot.id) };
            if slot_id == 0 || slot_id == -1 {
                slot.id = weapon_enum;
                slot.level = level;
                slot.is_new = BOOL::TRUE;
                return true;
            }
        }
        false
    }

    /// Removes the weapon `weapon_id` from this player data, clearing its slot to empty (`-1`), level 0 and no new flag; false when it is not owned.
    pub fn remove_weapon(&mut self, weapon_id: i32) -> bool {
        let weapon_enum: EWeapon = unsafe { transmute_copy(&weapon_id) };
        let weapons = &mut self.unlocked_weapons;

        for slot in weapons.iter_mut() {
            if slot.id == weapon_enum {
                slot.id = EMPTY_WEAPON;
                slot.level = 0;
                slot.is_new = BOOL::FALSE;
                return true;
            }
        }
        false
    }

    /// Removes the pod program `item_id` from this player data and unequips it from any pod slot; false when it is not obtained or not a pod program.
    pub fn remove_pod_program(&mut self, item_id: EItemId) -> bool {
        if item_id == EItemId::invalid {
            return false;
        }
        let slots = &game_globals().g_ActivePodSkillIds;
        let count = usize::try_from(slots.count)
            .unwrap_or(0)
            .min(slots.skill_ids.len());
        let Some(idx) = slots.skill_ids[..count].iter().position(|&id| id == item_id) else {
            return false;
        };
        let Some(slot) = self.active_skills.get_mut(idx) else {
            return false;
        };
        if slot.itemId == EItemId::invalid {
            return false;
        }
        slot.itemId = EItemId::invalid;
        slot.is_new_unused = BOOL::FALSE;
        if let Some(&equip_raw) = game_globals().g_PodProgramSlotToEquipIds.get(idx)
            && equip_raw != 0
        {
            // SAFETY: `g_PodProgramSlotToEquipIds` stores valid `EPodProgram` enum discriminants.
            let equip_id = unsafe { EPodProgram::new_unchecked(equip_raw) };
            for equipped in &mut self.equipped_pod_programs {
                if *equipped == equip_id {
                    *equipped = EPodProgram::None;
                }
            }
        }
        true
    }

    /// Level of the weapon `weapon_id` in this player data, -1 when it is not owned.
    pub fn get_weapon_level(&self, weapon_id: i32) -> i32 {
        let weapon_enum: EWeapon = unsafe { transmute_copy(&weapon_id) };
        let weapons = &self.unlocked_weapons;

        for slot in weapons.iter() {
            if slot.id == weapon_enum {
                return slot.level as i32;
            }
        }
        -1
    }

    /// Removes one `id` from this player data: a weapon, chip, or pod program through its dedicated remover, any other kind by taking 1 from its slot across all 456 item slots and emptying the slot at 0; false for an id outside every item range or when no slot holds it.
    #[doc = "returns whether remove was successfull"]
    pub fn remove_item(&mut self, id: EItemId) -> bool {
        let item_id: i32 = unsafe { transmute_copy(&id) };
        match id.get_item_type() {
            Some(ItemType::Weapon) => self.remove_weapon(item_id),
            Some(ItemType::Chip) => self.remove_chip(item_id),
            Some(ItemType::PodProgram) => self.remove_pod_program(id),
            None => false,
            _ => {
                if let Some(p_item) = self
                    .save_items
                    .iter_mut()
                    .chain(self.save_items_ext.iter_mut())
                    .find(|i| i.id == id)
                {
                    if p_item.quantity > 1 {
                        p_item.quantity -= 1;
                    } else {
                        p_item.quantity = 0;
                        p_item.id = EItemId::invalid;
                    }
                    true
                } else {
                    false
                }
            }
        }
    }

    /// Copies of the filled slots (quantity not 0) across all 456 item slots of this player data.
    pub fn iter_items(&self) -> Vec<InventoryItem> {
        self.save_items
            .iter()
            .chain(self.save_items_ext.iter())
            .filter(|i| i.quantity != 0)
            .map(|a| unsafe { transmute_copy(a) })
            .collect()
    }

    /// The filled slots (quantity not 0) across all 456 item slots of this player data, mutable.
    pub fn iter_items_mut(&mut self) -> Vec<&mut InventoryItem> {
        self.save_items
            .iter_mut()
            .chain(self.save_items_ext.iter_mut())
            .filter(|i| i.quantity != 0)
            .collect()
    }

    /// Empties all 456 item slots of this player data (id `invalid`, quantity 0).
    #[inline(never)]
    pub fn clear_items(&mut self) {
        for item in self
            .save_items
            .iter_mut()
            .chain(self.save_items_ext.iter_mut())
        {
            item.quantity = 0;
            item.id = EItemId::invalid;
        }
    }

    /// Empties every slot across all 456 item slots except those that hold one of `kept`.
    pub fn clear_items_except(&mut self, kept: &[EItemId]) {
        for item in self
            .save_items
            .iter_mut()
            .chain(self.save_items_ext.iter_mut())
        {
            if !kept.contains(&item.id) {
                item.quantity = 0;
                item.id = EItemId::invalid;
            }
        }
    }

    /// How many of the consumable `id` this inventory holds across all 456 item slots.
    pub fn consumable_count(&self, id: EItemId) -> i32 {
        self.save_items
            .iter()
            .chain(self.save_items_ext.iter())
            .find(|slot| slot.id == id)
            .map_or(0, |slot| slot.quantity)
    }

    /// Makes this inventory hold `count` of the consumable `id` across all 456 item slots: in the slot that holds it, or in the first empty one; zero or negative empties its slot, and `false` means no slot held it and none was empty.
    pub fn set_consumable(&mut self, id: EItemId, count: i32) -> bool {
        if count <= 0 {
            if let Some(slot) = self
                .save_items
                .iter_mut()
                .chain(self.save_items_ext.iter_mut())
                .find(|slot| slot.id == id)
            {
                slot.quantity = 0;
                slot.id = EItemId::invalid;
            }
            return true;
        }
        if let Some(slot) = self
            .save_items
            .iter_mut()
            .chain(self.save_items_ext.iter_mut())
            .find(|slot| slot.id == id)
        {
            slot.quantity = count;
            return true;
        }
        let Some(slot) = self
            .save_items
            .iter_mut()
            .chain(self.save_items_ext.iter_mut())
            .find(|slot| slot.id == EItemId::invalid)
        else {
            return false;
        };
        slot.id = id;
        slot.quantity = count;
        true
    }

    /// Iterates through all owned chips, whether equipped or not.
    pub fn iter_chips(&self) -> Vec<&PluginChip> {
        self.plugin_chips
            .iter()
            .filter(|item| item.id > -1)
            .collect()
    }

    /// Mutably iterates through all owned chips, whether equipped or not.
    pub fn iter_chips_mut(&mut self) -> Vec<&mut PluginChip> {
        self.plugin_chips
            .iter_mut()
            .filter(|item| item.id > -1)
            .collect()
    }

    ///Returns the currently active [ChipSet] (e.g. [ChipSet::A])
    pub const fn get_cur_pluginchip_set(&self) -> ChipSet {
        self.cur_chip_set
    }

    ///Unequips and removes all [PluginChip]s
    pub fn clear_chips(&mut self) {
        for chip in self.plugin_chips.iter_mut() {
            *chip = PluginChip::EMPTY;
        }
    }
}

impl PlayerInventoryWithCounters {
    /// Adds a chip to the player's inventory.
    /// If `weight` is `None`, the chip's default max capacity is used.
    pub fn add_chip(&mut self, id: EItemId, quantity: u32, weight: Option<u32>) {
        unsafe {
            let size = match weight {
                Some(w) => w as i32,
                None => GetChipDefaultCapacity(
                    game_globals().g_PSkillInfoTable.as_ptr(),
                    transmute_copy::<_, i32>(&id),
                ),
            };
            PlayerInventoryWithCounters_AddChip(self, id, quantity as i32, size);
        }
    }

    /// Same as the free `add_item`, except that weapons go to the player data this inventory points at and chips are added through this inventory.
    #[allow(deprecated)]
    #[inline(never)]
    pub fn add_item(&mut self, id: EItemId, quantity: u32) {
        let item_id: i32 = unsafe { transmute_copy(&id) };
        match id.get_item_type() {
            Some(ItemType::Item) => unsafe {
                PlayerItemManager_AddItem(
                    game_globals().g_PlayerItemManager.as_ptr(),
                    id,
                    quantity as i32,
                );
            },
            Some(ItemType::Weapon) => unsafe {
                (*self.player_data_0x0).add_weapon(item_id, 1);
            },
            Some(ItemType::Chip) => {
                self.add_chip(id, quantity, None);
            }
            Some(ItemType::Archievement) => {
                unlock_achievement(item_id);
            }
            Some(ItemType::PodProgram) => unsafe {
                PlayerItemManager_AddItem(
                    game_globals().g_PlayerItemManager.as_ptr(),
                    id,
                    quantity as i32,
                );
            },
            Some(ItemType::Capacity) => {}
            None => unsafe {
                PlayerItemManager_AddItem(
                    game_globals().g_PlayerItemManager.as_ptr(),
                    id,
                    quantity as i32,
                );
            },
            _ => unsafe {
                PlayerItemManager_AddItem(
                    game_globals().g_PlayerItemManager.as_ptr(),
                    id,
                    quantity as i32,
                );
            },
        }
    }
}
