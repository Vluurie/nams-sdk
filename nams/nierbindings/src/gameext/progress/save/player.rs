//! Player progression, inventory, weapon, chip, cosmetic, pod, and encyclopedia save views.

#![deny(unsafe_op_in_unsafe_fn)]

use std::marker::PhantomData;
use std::ptr::NonNull;

use crate::bindings::BOOL;
use crate::bindings::Hw::SaveData::{
    EPodProgram, EWeapon, PlayerCharacterType, PlayerData, PluginChip, Weapon,
};
use crate::bindings::app::QuestManager::QuestStateValue;
use crate::bindings::cModel::Behavior::BAB::EItemId;
use crate::bindings::cModel::Behavior::BAB::Player::{ActiveSkillSaveSlot, InventoryItem};
use crate::gameext::bytes::{lsb_byte_bit_get, lsb_byte_bit_set, msb_bit_get, msb_bit_set};

const CHIP_ITEM_ID_BASE: u32 = 0xbb9;

/// Read view of player save progression, cosmetics, pod, and encyclopedia flags.
#[derive(Clone, Copy)]
pub struct SavePlayerRef<'t> {
    ptr: NonNull<PlayerData>,
    _token: PhantomData<(&'t (), *const ())>,
}

impl<'t> SavePlayerRef<'t> {
    pub(super) fn from_ptr(ptr: NonNull<PlayerData>) -> Self {
        Self {
            ptr,
            _token: PhantomData,
        }
    }

    fn data(self) -> &'t PlayerData {
        // SAFETY: `self.ptr` points to live `PlayerData` for `'t`.
        unsafe { self.ptr.as_ref() }
    }

    /// Current currency amount stored on this save.
    pub fn money(self) -> i32 {
        self.data().money
    }

    /// Total experience points on this save.
    pub fn exp(self) -> i32 {
        self.data().exp
    }

    /// Saved primary inventory item slots.
    pub fn save_items(self) -> &'t [InventoryItem; 256] {
        &self.data().save_items
    }

    /// Saved extended inventory item slots.
    pub fn save_items_ext(self) -> &'t [InventoryItem; 200] {
        &self.data().save_items_ext
    }

    /// Saved weapon records.
    pub fn unlocked_weapons(self) -> &'t [Weapon; 80] {
        &self.data().unlocked_weapons
    }

    /// Saved plug-in chip slots.
    pub fn plugin_chips(self) -> &'t [PluginChip; 300] {
        &self.data().plugin_chips
    }

    /// Bare-fist accumulated kill count stored in the final weapon record entry.
    pub fn bare_fist_kill_count(self) -> u32 {
        let weapons = &self.data().unlocked_weapons;
        weapons[weapons.len() - 1].kill_count
    }

    /// Whether the player has purchased a weapon at the Resistance Camp smith.
    pub fn has_bought_weapon_at_rc_smith(self) -> bool {
        self.data().has_bought_weapon_at_rc_smith.get()
    }

    /// Equipped weapon for a character row (`false` = 2B/A2, `true` = 9S) and weapon slot index.
    pub fn equipped_weapon(self, is_9s: bool, index: usize) -> Option<EWeapon> {
        self.data().equipped_weapons[usize::from(is_9s)]
            .get(index)
            .copied()
    }

    /// Unlocked active pod program skill entries.
    pub fn active_skills(self) -> &'t [ActiveSkillSaveSlot; 32] {
        &self.data().active_skills
    }

    /// Purchased chip storage expansion bitmask.
    pub fn chip_storage_expansions_mask(self) -> u32 {
        self.data().chip_storage_expansions_mask
    }

    /// Whether a plug-in chip item has ever been obtained.
    pub fn is_chip_obtained(self, item_id: EItemId) -> bool {
        let Some(bit) = u32::from(item_id).checked_sub(CHIP_ITEM_ID_BASE) else {
            return false;
        };
        lsb_byte_bit_get(&self.data().obtained_chip_flags, bit as usize)
    }

    /// Whether auto-chips are currently enabled.
    pub fn auto_chips_on(self) -> bool {
        self.data().auto_chips_on.get()
    }

    /// Hacking game stage status byte (`0` = locked, `1` = cleared/new, `2` = cleared/viewed).
    pub fn hacking_stage_status(self, stage: usize) -> Option<u8> {
        self.data().hacking_game_stage_status.get(stage).copied()
    }

    /// Tri-state dress module state for a character (`0` = destroyed, `1` = intact, `2` = dress module).
    pub fn dress_module_state(self, character: PlayerCharacterType) -> Option<u32> {
        self.data().dress_module_state.get(character).copied()
    }

    /// Whether a character currently has an accessory equipped.
    pub fn has_accessory_equipped(self, character: PlayerCharacterType) -> bool {
        self.data()
            .has_accessory_equipped
            .get(character)
            .is_some_and(|&v| v != 0)
    }

    /// Equipped accessory identifier for a character.
    pub fn equipped_accessory(self, character: PlayerCharacterType) -> Option<u32> {
        self.data().equipped_accessory.get(character).copied()
    }

    /// Equipped outfit identifier for a character.
    pub fn equipped_outfit(self, character: PlayerCharacterType) -> Option<u32> {
        self.data().equipped_outfit.get(character).copied()
    }

    /// Equipped pod skin identifier for a character (`-1` = default).
    pub fn equipped_pod_skin(self, character: PlayerCharacterType) -> Option<i32> {
        self.data()
            .equipped_pod_skin
            .get(character)
            .map(|&v| v as i32)
    }

    /// Per-character pod petting counter.
    pub fn pod_pet_count(self, character: PlayerCharacterType) -> Option<i32> {
        self.data().pod_pet_count.get(character).map(|&v| v as i32)
    }

    /// Equipped hair spray color index for a character.
    pub fn equipped_hair_spray(self, character: PlayerCharacterType) -> Option<u8> {
        self.data().equipped_hair_spray.get(character).copied()
    }

    /// Active pod bullet skin (`0` = default, `1` = skin 1, `2` = skin 2).
    pub fn gun_skin(self) -> u8 {
        self.data().gunSkin
    }

    /// Saved state for a normal quest index, including overflow quests.
    pub fn normal_quest_state(self, index: usize) -> Option<QuestStateValue> {
        let data = self.data();
        let base_len = data.normal_quest_state.len();
        if index < base_len {
            Some(data.normal_quest_state[index])
        } else {
            data.normal_quest_state_overflow
                .get(index - base_len)
                .copied()
        }
    }

    /// Unread notification flag for a normal quest index, including overflow quests.
    pub fn main_quest_unread(self, index: usize) -> bool {
        let data = self.data();
        let base_len = data.main_quest_flags.len();
        let flag = if index < base_len {
            Some(data.main_quest_flags[index])
        } else {
            data.main_quest_flags_overflow.get(index - base_len).copied()
        };
        flag.is_some_and(|v| v != 0)
    }

    /// Saved state for a sub-quest table index.
    pub fn sub_quest_state(self, index: usize) -> Option<QuestStateValue> {
        self.data().sub_quest_state.get(index).copied()
    }

    /// Total items used on this save.
    pub fn total_items_used(self) -> u32 {
        self.data().totalItemsUsed
    }

    /// Total items acquired on this save.
    pub fn item_get_count(self) -> u32 {
        self.data().itemGetCount
    }

    /// Total hacking minigames cleared on this save.
    pub fn hacking_clear_count(self) -> u32 {
        self.data().hackingClearCount
    }

    /// Total player deaths on this save.
    pub fn death_count(self) -> u32 {
        self.data().death_count
    }

    /// Number of Game Center milestone rewards claimed.
    pub fn gamecenter_rewards_claimed(self) -> i16 {
        self.data().gamecenter_rewards_claimed
    }

    /// Highest Game Center stage or score recorded.
    pub fn gamecenter_best_score(self) -> i16 {
        self.data().gamecenter_best_score
    }

    /// Currency invested in the Half-wit Inventor quest.
    pub fn q240_money(self) -> i32 {
        self.data().q240_money
    }

    /// Total enemies defeated on this save.
    pub fn total_enemy_kill_count(self) -> i32 {
        self.data().total_enemy_kill_count
    }

    /// Total machines remote-controlled via hacking.
    pub fn total_hacked_count(self) -> u32 {
        self.data().totalHackedCount
    }

    /// Total machines subjugated as allies via hacking.
    pub fn total_subjugated_count(self) -> u32 {
        self.data().totalSubjugatedCount
    }

    /// Character who claimed the one-time reward record.
    pub fn reward_0x7b_character(self) -> PlayerCharacterType {
        self.data().reward_0x7b_character
    }

    /// Playtime in seconds recorded at the last death.
    pub fn death_record_play_time(self) -> u64 {
        self.data().death_record_play_time
    }

    /// Enemies killed since the last death.
    pub fn kills_since_death(self) -> u32 {
        self.data().kills_since_death
    }

    /// Perfect evades performed since the last death.
    pub fn perfect_evades_since_death(self) -> u32 {
        self.data().perfect_evades_since_death
    }

    /// Finishing actions performed since the last death.
    pub fn qte_count_since_death(self) -> u32 {
        self.data().qte_count_since_death
    }

    /// Pod program uses recorded since the last death.
    pub fn pod_program_uses_since_death(self) -> u32 {
        self.data().pod_program_uses_since_death
    }

    /// Debug remaining lives counter stored in player data.
    pub fn player_rest(self) -> i32 {
        self.data().player_rest
    }

    /// Accumulated quest experience reward counter.
    pub fn reward_counter(self) -> u32 {
        self.data().reward_counter
    }

    /// Upgrade level of a Pod (`0` = A, `1` = B, `2` = C).
    pub fn pod_level(self, pod: usize) -> Option<i32> {
        self.data().pod_level.get(pod).copied()
    }

    /// Equipped program of a Pod (`0` = A, `1` = B, `2` = C).
    pub fn equipped_pod_program(self, pod: usize) -> Option<EPodProgram> {
        self.data().equipped_pod_programs.get(pod).copied()
    }

    /// Current local map identifier.
    pub fn current_map(self) -> i32 {
        self.data().current_map
    }

    /// Last recorded map area identifier.
    pub fn map_area(self) -> u32 {
        self.data().mapArea
    }

    /// Unit-data enemy unlock bitfield words on this save.
    pub fn enemy_list_unlocked_flags(self) -> [u32; 7] {
        self.data().enemy_list_unlocked_flags
    }

    /// Whether a unit-data enemy index is unlocked.
    pub fn is_enemy_unlocked(self, save_id: usize) -> bool {
        msb_bit_get(&self.data().enemy_list_unlocked_flags, save_id)
    }

    /// Whether a unit-data enemy index has been viewed.
    pub fn is_enemy_viewed(self, save_id: usize) -> bool {
        msb_bit_get(&self.data().enemy_list_viewed_flags, save_id)
    }

    /// Whether an enemy intel entry bit index is unlocked.
    pub fn is_enemy_intel_unlocked(self, bit: usize) -> bool {
        msb_bit_get(&self.data().enemy_intel_unlocked_flags, bit)
    }

    /// Whether an enemy intel entry bit index has been read.
    pub fn is_enemy_intel_read(self, bit: usize) -> bool {
        msb_bit_get(&self.data().enemy_intel_read_flags, bit)
    }

    /// Whether a fish encyclopedia bit index has been caught.
    pub fn is_fish_caught(self, bit: usize) -> bool {
        msb_bit_get(&self.data().fish_caught_flags, bit)
    }

    /// Whether a menu novel bit index has been read.
    pub fn is_novel_read(self, bit: usize) -> bool {
        msb_bit_get(&[self.data().novel_read_flags], bit)
    }
}

/// Write view of player save progression, cosmetics, pod, and encyclopedia flags.
pub struct SavePlayerMut<'t> {
    ptr: NonNull<PlayerData>,
    _token: PhantomData<(&'t mut (), *const ())>,
}

impl<'t> SavePlayerMut<'t> {
    pub(super) fn from_ptr(ptr: NonNull<PlayerData>) -> Self {
        Self {
            ptr,
            _token: PhantomData,
        }
    }

    fn data_mut(&mut self) -> &mut PlayerData {
        // SAFETY: `&mut self` guarantees exclusive access to live `PlayerData` for `'t`.
        unsafe { self.ptr.as_mut() }
    }

    /// A read view that cannot outlive this write view.
    pub fn as_ref(&self) -> SavePlayerRef<'_> {
        SavePlayerRef::from_ptr(self.ptr)
    }

    /// Sets the current currency amount stored on this save.
    pub fn set_money(&mut self, money: i32) {
        self.data_mut().money = money;
    }

    /// Sets the total experience points on this save.
    pub fn set_exp(&mut self, exp: i32) {
        self.data_mut().exp = exp;
    }

    /// Sets the bare-fist accumulated kill count.
    pub fn set_bare_fist_kill_count(&mut self, count: u32) {
        let weapons = &mut self.data_mut().unlocked_weapons;
        let last = weapons.len() - 1;
        weapons[last].kill_count = count;
    }

    /// Sets whether the player has purchased a weapon at the Resistance Camp smith.
    pub fn set_has_bought_weapon_at_rc_smith(&mut self, bought: bool) {
        self.data_mut().has_bought_weapon_at_rc_smith = BOOL::from(bought);
    }

    /// Sets the equipped weapon for a character row and weapon slot index.
    pub fn set_equipped_weapon(&mut self, is_9s: bool, index: usize, weapon: EWeapon) -> bool {
        let Some(entry) = self.data_mut().equipped_weapons[usize::from(is_9s)].get_mut(index)
        else {
            return false;
        };
        *entry = weapon;
        true
    }

    /// Mutable unlocked active pod program skill entries.
    pub fn active_skills_mut(&mut self) -> &mut [ActiveSkillSaveSlot; 32] {
        &mut self.data_mut().active_skills
    }

    /// Sets the purchased chip storage expansion bitmask.
    pub fn set_chip_storage_expansions_mask(&mut self, mask: u32) {
        self.data_mut().chip_storage_expansions_mask = mask;
    }

    /// Marks or unmarks a plug-in chip item as having been obtained.
    pub fn set_chip_obtained(&mut self, item_id: EItemId, obtained: bool) -> bool {
        let Some(bit) = u32::from(item_id).checked_sub(CHIP_ITEM_ID_BASE) else {
            return false;
        };
        lsb_byte_bit_set(&mut self.data_mut().obtained_chip_flags, bit as usize, obtained)
    }

    /// Enables or disables auto-chips.
    pub fn set_auto_chips_on(&mut self, enabled: bool) {
        self.data_mut().auto_chips_on = BOOL::from(enabled);
    }

    /// Sets a hacking game stage status byte.
    pub fn set_hacking_stage_status(&mut self, stage: usize, status: u8) -> bool {
        let Some(entry) = self.data_mut().hacking_game_stage_status.get_mut(stage) else {
            return false;
        };
        *entry = status;
        true
    }

    /// Sets the tri-state dress module state for a character.
    pub fn set_dress_module_state(&mut self, character: PlayerCharacterType, state: u32) -> bool {
        let Some(entry) = self.data_mut().dress_module_state.get_mut(character) else {
            return false;
        };
        *entry = state;
        true
    }

    /// Sets whether a character has an accessory equipped.
    pub fn set_has_accessory_equipped(
        &mut self,
        character: PlayerCharacterType,
        equipped: bool,
    ) -> bool {
        let Some(entry) = self.data_mut().has_accessory_equipped.get_mut(character) else {
            return false;
        };
        *entry = u32::from(equipped);
        true
    }

    /// Sets the equipped accessory identifier for a character.
    pub fn set_equipped_accessory(
        &mut self,
        character: PlayerCharacterType,
        accessory: u32,
    ) -> bool {
        let Some(entry) = self.data_mut().equipped_accessory.get_mut(character) else {
            return false;
        };
        *entry = accessory;
        true
    }

    /// Sets the equipped outfit identifier for a character.
    pub fn set_equipped_outfit(&mut self, character: PlayerCharacterType, outfit: u32) -> bool {
        let Some(entry) = self.data_mut().equipped_outfit.get_mut(character) else {
            return false;
        };
        *entry = outfit;
        true
    }

    /// Sets the equipped pod skin identifier for a character.
    pub fn set_equipped_pod_skin(&mut self, character: PlayerCharacterType, skin: i32) -> bool {
        let Some(entry) = self.data_mut().equipped_pod_skin.get_mut(character) else {
            return false;
        };
        *entry = skin as u32;
        true
    }

    /// Sets the per-character pod petting counter.
    pub fn set_pod_pet_count(&mut self, character: PlayerCharacterType, count: i32) -> bool {
        let Some(entry) = self.data_mut().pod_pet_count.get_mut(character) else {
            return false;
        };
        *entry = count as u32;
        true
    }

    /// Sets the equipped hair spray color index for a character.
    pub fn set_equipped_hair_spray(&mut self, character: PlayerCharacterType, color: u8) -> bool {
        let Some(entry) = self.data_mut().equipped_hair_spray.get_mut(character) else {
            return false;
        };
        *entry = color;
        true
    }

    /// Sets the active pod bullet skin (`0` = default, `1` = skin 1, `2` = skin 2).
    pub fn set_gun_skin(&mut self, skin: u8) {
        self.data_mut().gunSkin = skin;
    }

    /// Sets the saved state for a normal quest index, including overflow quests.
    pub fn set_normal_quest_state(&mut self, index: usize, state: QuestStateValue) -> bool {
        let data = self.data_mut();
        let base_len = data.normal_quest_state.len();
        if index < base_len {
            data.normal_quest_state[index] = state;
            true
        } else if let Some(entry) = data.normal_quest_state_overflow.get_mut(index - base_len) {
            *entry = state;
            true
        } else {
            false
        }
    }

    /// Sets the unread notification flag for a normal quest index, including overflow quests.
    pub fn set_main_quest_unread(&mut self, index: usize, unread: bool) -> bool {
        let data = self.data_mut();
        let base_len = data.main_quest_flags.len();
        let val = u8::from(unread);
        if index < base_len {
            data.main_quest_flags[index] = val;
            true
        } else if let Some(entry) = data.main_quest_flags_overflow.get_mut(index - base_len) {
            *entry = val;
            true
        } else {
            false
        }
    }

    /// Sets the saved state for a sub-quest table index.
    pub fn set_sub_quest_state(&mut self, index: usize, state: QuestStateValue) -> bool {
        let Some(entry) = self.data_mut().sub_quest_state.get_mut(index) else {
            return false;
        };
        *entry = state;
        true
    }

    /// Sets the total items used on this save.
    pub fn set_total_items_used(&mut self, count: u32) {
        self.data_mut().totalItemsUsed = count;
    }

    /// Sets the total items acquired on this save.
    pub fn set_item_get_count(&mut self, count: u32) {
        self.data_mut().itemGetCount = count;
    }

    /// Sets the total hacking minigames cleared on this save.
    pub fn set_hacking_clear_count(&mut self, count: u32) {
        self.data_mut().hackingClearCount = count;
    }

    /// Sets the total player deaths on this save.
    pub fn set_death_count(&mut self, count: u32) {
        self.data_mut().death_count = count;
    }

    /// Sets the number of Game Center milestone rewards claimed.
    pub fn set_gamecenter_rewards_claimed(&mut self, count: i16) {
        self.data_mut().gamecenter_rewards_claimed = count;
    }

    /// Sets the highest Game Center stage or score recorded.
    pub fn set_gamecenter_best_score(&mut self, score: i16) {
        self.data_mut().gamecenter_best_score = score;
    }

    /// Sets the currency invested in the Half-wit Inventor quest.
    pub fn set_q240_money(&mut self, money: i32) {
        self.data_mut().q240_money = money;
    }

    /// Sets the total enemies defeated on this save.
    pub fn set_total_enemy_kill_count(&mut self, count: i32) {
        self.data_mut().total_enemy_kill_count = count;
    }

    /// Sets the total machines remote-controlled via hacking.
    pub fn set_total_hacked_count(&mut self, count: u32) {
        self.data_mut().totalHackedCount = count;
    }

    /// Sets the total machines subjugated as allies via hacking.
    pub fn set_total_subjugated_count(&mut self, count: u32) {
        self.data_mut().totalSubjugatedCount = count;
    }

    /// Sets the character who claimed the one-time reward record.
    pub fn set_reward_0x7b_character(&mut self, character: PlayerCharacterType) {
        self.data_mut().reward_0x7b_character = character;
    }

    /// Sets the playtime in seconds recorded at the last death.
    pub fn set_death_record_play_time(&mut self, seconds: u64) {
        self.data_mut().death_record_play_time = seconds;
    }

    /// Sets the enemies killed since the last death.
    pub fn set_kills_since_death(&mut self, count: u32) {
        self.data_mut().kills_since_death = count;
    }

    /// Sets the perfect evades performed since the last death.
    pub fn set_perfect_evades_since_death(&mut self, count: u32) {
        self.data_mut().perfect_evades_since_death = count;
    }

    /// Sets the finishing actions performed since the last death.
    pub fn set_qte_count_since_death(&mut self, count: u32) {
        self.data_mut().qte_count_since_death = count;
    }

    /// Sets the pod program uses recorded since the last death.
    pub fn set_pod_program_uses_since_death(&mut self, count: u32) {
        self.data_mut().pod_program_uses_since_death = count;
    }

    /// Sets the debug remaining lives counter.
    pub fn set_player_rest(&mut self, rest: i32) {
        self.data_mut().player_rest = rest;
    }

    /// Sets the accumulated quest experience reward counter.
    pub fn set_reward_counter(&mut self, count: u32) {
        self.data_mut().reward_counter = count;
    }

    /// Sets the upgrade level of a Pod (`0` = A, `1` = B, `2` = C).
    pub fn set_pod_level(&mut self, pod: usize, level: i32) -> bool {
        let Some(entry) = self.data_mut().pod_level.get_mut(pod) else {
            return false;
        };
        *entry = level;
        true
    }

    /// Sets the equipped program of a Pod (`0` = A, `1` = B, `2` = C).
    pub fn set_equipped_pod_program(&mut self, pod: usize, program: EPodProgram) -> bool {
        let Some(entry) = self.data_mut().equipped_pod_programs.get_mut(pod) else {
            return false;
        };
        *entry = program;
        true
    }

    /// Sets the current local map identifier.
    pub fn set_current_map(&mut self, map_id: i32) {
        self.data_mut().current_map = map_id;
    }

    /// Sets the recorded map area identifier.
    pub fn set_map_area(&mut self, area: u32) {
        self.data_mut().mapArea = area;
    }

    /// Replaces the unit-data enemy unlock bitfield words on this save.
    pub fn set_enemy_list_unlocked_flags(&mut self, flags: [u32; 7]) {
        self.data_mut().enemy_list_unlocked_flags = flags;
    }

    /// Marks or unmarks a unit-data enemy index as unlocked.
    pub fn set_enemy_unlocked(&mut self, save_id: usize, unlocked: bool) -> bool {
        msb_bit_set(&mut self.data_mut().enemy_list_unlocked_flags, save_id, unlocked)
    }

    /// Marks or unmarks a unit-data enemy index as viewed.
    pub fn set_enemy_viewed(&mut self, save_id: usize, viewed: bool) -> bool {
        msb_bit_set(&mut self.data_mut().enemy_list_viewed_flags, save_id, viewed)
    }

    /// Marks or unmarks an enemy intel entry bit index as unlocked.
    pub fn set_enemy_intel_unlocked(&mut self, bit: usize, unlocked: bool) -> bool {
        msb_bit_set(&mut self.data_mut().enemy_intel_unlocked_flags, bit, unlocked)
    }

    /// Marks or unmarks an enemy intel entry bit index as read.
    pub fn set_enemy_intel_read(&mut self, bit: usize, read: bool) -> bool {
        msb_bit_set(&mut self.data_mut().enemy_intel_read_flags, bit, read)
    }

    /// Marks or unmarks a fish encyclopedia bit index as caught.
    pub fn set_fish_caught(&mut self, bit: usize, caught: bool) -> bool {
        msb_bit_set(&mut self.data_mut().fish_caught_flags, bit, caught)
    }

    /// Marks or unmarks a menu novel bit index as read.
    pub fn set_novel_read(&mut self, bit: usize, read: bool) -> bool {
        let mut words = [self.data_mut().novel_read_flags];
        let ok = msb_bit_set(&mut words, bit, read);
        self.data_mut().novel_read_flags = words[0];
        ok
    }
}
