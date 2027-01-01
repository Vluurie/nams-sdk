# `nierbindings::gameext::inventory`

_Generated from the comments in the source._

## `nierbindings::gameext::inventory`

Contains extension methods for inventory related things like `items` or `pluginchips`

Source: [mod.rs](../../../../nams/nierbindings/src/gameext/inventory/mod.rs)

| Item | What it does |
| --- | --- |
| `fn player_data() -> &'static mut PlayerData` | The player data of the current save: money, item slots, weapons, pod programs, chips and archive slots. |

## `nierbindings::gameext::inventory::archives`

Source: [archives.rs](../../../../nams/nierbindings/src/gameext/inventory/archives.rs)

| Item | What it does |
| --- | --- |
| `fn EItemId::is_archive(self) -> bool` | True for ids from 1,000,000 to 1,999,999, the range of the archive (`file_…`) items. |
| `fn EItemId::is_archive_category_header(self) -> bool` | True for an archive id that is a multiple of 1000, a category header row of the Archives list that opens and closes its category. |
| `fn EItemId::is_archive_item_variant(self) -> bool` | True for an archive id shown as an indented child row of the Archives list: not a multiple of 1000 and its item name does not start with `file_h_` (1,090,050 is looked up as `file_h_robo_5`). |
| `fn EItemId::archive_category(self) -> EItemId` | The id rounded down to a multiple of 1000, which for an archive is the id of its category header. |
| `fn EItemId::archive_group(self) -> EItemId` | The id rounded down to a multiple of 100. |
| `fn EItemId::archive_name_crc(self) -> crc` | Text id of the archive's title, the CRC of `CORE_ARCHIVE_ccc_nnn` built from id − 1,000,000 (ccc its thousands, nnn the rest, three digits each); `file_h_robo_5` takes the text of 1,090,050, and `EItemId::invalid` gives 0. |
| `fn EItemId::archive_text_crc(self) -> crc` | Text id of the archive's body text in its detail panel, the CRC of `PAUSE_ARCHIVE_ccc_nnn` built from id − 1,000,000 (ccc its thousands, nnn the rest, three digits each); `file_h_robo_5` takes the text of 1,090,050, and `EItemId::invalid` gives 0. |
| `fn EItemId::has_archive_picture(self) -> bool` | True when the archive is one of the nine that show a picture in their detail panel; false for `EItemId::invalid`. |
| `fn GameGlobals::has_any_archive(&mut self) -> bool` | True when the archive slots hold at least one archive that is not a category header. |
| `fn GameGlobals::archive_collection_rate(&mut self) -> f32` | Archives held out of 56 as a fraction, truncated to a whole percent first (0.25 for 25 %); not capped at 1 when more than 56 slots are filled. |
| `fn GameGlobals::archive_count(&mut self) -> i32` | Number of filled archive slots, not counting category headers. |
| `fn GameGlobals::can_sell_archive(&mut self) -> bool` | Whether any sellable archive entries exist. |
| `fn GameGlobals::sell_archive(&mut self)` | Sells all sellable archive entries. |
| `fn GameGlobals::archive_slots(&mut self) -> &mut [ArchiveSlot]` | The 96 archive slots of the player data the Archives list reads, each an archive id and its new mark; empty when no player data is set there. |
| `fn GameGlobals::archive_item_at(&mut self, index: u32) -> EItemId` | The archive id in slot `index`; `EItemId::invalid` when the slot is empty, `index` is 96 or more, or no player data is set. |
| `fn GameGlobals::is_archive_new(&mut self, item_id: EItemId) -> bool` | Whether the archive shows the new mark; for a category header, whether any other archive of its category does; false for a non-archive id or one no slot holds (1,090,050 is looked up as `file_h_robo_5`). |
| `fn GameGlobals::set_archive_new(&mut self, item_id: EItemId, is_new: bool)` | Sets or clears the new mark of the slot holding `item_id`; does nothing for a non-archive id or one no slot holds (1,090,050 is looked up as `file_h_robo_5`). |

## `nierbindings::gameext::inventory::box_rewards`

Rewards of item boxes.

Source: [box_rewards.rs](../../../../nams/nierbindings/src/gameext/inventory/box_rewards.rs)

| Item | What it does |
| --- | --- |
| `fn roll_box_drops(_scene: &Scene<'_>, box_kind: eObj, table: u32, mut position: cVec3) -> Option<DropRoll>` | Rolls the box drop table row that a box object of kind `box_kind` with item table `table` at `position` uses, without the drop rate chip, and spawns or grants nothing; `None` when no row matches or no box data is loaded; steps the main RNG. |

## `nierbindings::gameext::inventory::items`

Source: [items.rs](../../../../nams/nierbindings/src/gameext/inventory/items.rs)

| Item | What it does |
| --- | --- |
| `fn item_manager() -> &'static mut ItemManager` | The global item manager, which holds the definition of every item: consumables, weapons, pod programs, chips, archives, chip storage upgrades, picture-book entries and achievements. |
| `fn player_item_manager() -> &'static mut PlayerItemManager` | The player's item manager, which points at the current save's player data. |
| `fn ItemManager::can_use_recovery_item(&mut self, item: EItemId) -> bool` | True when using `item` has an effect on the controlled character: always for items other than `item_rec_S`/`M`/`L`/`All`, `item_recAll` and `item_recSt_Drk`/`Hrg`/`Ctrl`/`All`; for the first five while health is not at maximum or no character is controlled; for the status ones while the character has an abnormality of their group (1–5 `Drk`, 6–8 `Hrg`, 13–19 `Ctrl`, any of them `item_recSt_All` and `item_recAll`); always false in phase group 0x400 and while state flag 0x40000 is set. |
| `fn ItemManager::add_item(&mut self, item: EItemId, quantity: i32) -> bool` | Adds `quantity` of `item` to the current save; a negative `quantity` removes only consumables, clearing the slot below 1 with the `ON_GET_ITEM` signal and `true`, an unheld consumable gives `false`, going over the max count clamps the slot and gives `false` with no signal, weapons, pod programs, archives and picture books ignore `quantity` and are only added, and chips with `quantity` 0 or less add nothing but still signal and give `true`. |
| `fn ItemManager::add_item_by_name(&mut self, name: &CStr, quantity: i32) -> bool` | Adds `quantity` of the item with the data name `name` to the current save; a negative `quantity` removes only consumables. |
| `fn ItemManager::item_id(&mut self, name: &CStr) -> Option<EItemId>` | The id of the item whose data name is `name` (such as `item_rec_S`), looked up by the name's CRC among every item kind; `None` when no item has that name. |
| `fn ItemManager::usable_item_info(&mut self, item: EItemId) -> Option<ItemUseInfo>` | Use data of `item`, whose heal share is 0.25, 0.5, 0.75 or 1 of maximum health for `item_rec_S`/`M`/`L`/`All` and 0 for every other item; `None` for an item that cannot be used, such as a material, a quest item, a weapon or a chip. |
| `fn ItemManager::is_item_usable(&mut self, item: EItemId) -> bool` | True when `usable_item_info` gives `Some`; false for materials, quest items, weapons and chips. |
| `fn ItemManager::item_count(&mut self, item: EItemId) -> i32` | How many of `item` the current save holds: the quantity of a consumable, the number of chips with that id not marked for deletion, and 1 or 0 for a weapon, pod program, archive or picture book, where archive 0x10a202 counts as `file_h_robo_5`. |
| `fn ItemManager::has_item(&mut self, item: EItemId) -> bool` | True when the current save holds at least one `item`: a consumable in a slot, a chip not flagged as pending deletion, or an owned weapon, pod program, archive or picture-book entry. |
| `fn ItemManager::use_item(&mut self, item: EItemId) -> bool` | Uses one `item` on the controlled character as the item menu does, at full heal strength; see `use_item_with_healing_multiplier`. |
| `fn ItemManager::use_item_with_healing_multiplier(&mut self, item: EItemId, multiplier: f32) -> bool` | Uses one `item` on the controlled character as the item menu does, the heal of `item_rec_S`/`M`/`L`/`All` scaled by `multiplier` (share of maximum health × `multiplier`): recovery and buff items take effect, count as used and lose one, wearable items are put on or taken off; false when the item cannot be used, no character is controlled, or an active session rule blocks item use. |
| `fn ItemManager::buy_price(&mut self, item: EItemId) -> i32` | Base buy price of `item` in G before any shop rate multiplier. |
| `fn ItemManager::sell_price(&mut self, item: EItemId) -> i32` | Sell price of `item` in G. |
| `fn ItemManager::set_buy_price(&mut self, item: EItemId, price: i32) -> bool` | Sets the buy price of `item` in G across all shop price tiers; returns `false` when `item` has no info entry. |
| `fn ItemManager::set_sell_price(&mut self, item: EItemId, price: i32) -> bool` | Sets the sell price of `item` in G across all shop price tiers; returns `false` when `item` has no info entry. |
| `fn ItemManager::item_id_type(&mut self, item: EItemId) -> EItemIdType` | Category enum of `item` as classified by the item manager. |
| `fn ItemManager::grant_reward(reward_id: u32)` | Grants the item and currency bundle identified by `reward_id`. |
| `fn is_accessory_equipped(item_id: EItemId) -> bool` | Whether accessory `item_id` is currently equipped on the player. |
| `fn ActiveSkillIdSlots::pod_program_slot(&mut self, item_id: EItemId) -> EPodProgram` | Returns the pod program slot corresponding to `item_id`. |
| `fn total_weapon_count() -> u32` | Total weapon count denominator used for completion rates. |
| `fn owned_weapon_count() -> i32` | Number of owned weapons in the active player inventory. |
| `fn has_max_level_weapons_without_cruel_lament() -> bool` | Whether the player holds a level-4 weapon and does not own Cruel Lament. |
| `fn PlayerItemManager::add_money(&mut self, amount: i32)` | Adds `amount` G to the current save's money, negative to spend; the total is clamped to 0..=9999999, so the change can be smaller than `amount`, and every call that leaves 100000 G or more unlocks the `Desire_Without_Emotion` achievement. |
| `fn PlayerItemManager::count_item_pickup(&mut self)` | Adds one to the current save's count of collected items, capped at 99999999; a pickup counts this way only for `It0000` objects. |
| `fn PlayerItemManager::item_slot(&self, slot: usize) -> Option<&InventoryItem>` | Consumable slot `slot` of the current save: 0..=255 are the main slots and 256..=455 the extra ones, the prologue corpse slots between them are not reachable, and any other index is `None`. |
| `fn PlayerItemManager::find_item_slot(&mut self, item: EItemId) -> Option<usize>` | Index of the consumable slot that holds `item`, for `PlayerItemManager::item_slot`; only the 456 consumable slots are searched, so weapons, chips, pod programs, archives and picture-book entries are never found. |
| `fn PlayerItemManager::item_count_by_name(&mut self, name: &CStr) -> i32` | How many of the item with the data name `name` the current save holds: the quantity of a consumable, the number of chips with that id not marked for deletion, and 1 or 0 for the other kinds. |
| `fn PlayerItemManager::use_item_by_name(&mut self, name: &CStr) -> bool` | Uses the item identified by `name` through this player item manager. |
| `fn PlayerItemManager::has_active_set_item(&self, mut item_handle: EntityHandle) -> bool` | Whether `item_handle` matches an active tracked set item in this manager's list. |
| `fn PlayerItemManager::find_nearest_feed_item(&self, _scene: &Scene<'_>, mut animal_handle: EntityHandle, mut animal_pos: cVec3) -> Option<NearestFeedItem>` | Nearest placed feed item within range of `animal_pos` not already claimed by `animal_handle`, or `None` when none qualifies or `animal_pos` is not finite. |
| `struct NearestFeedItem` | Result returned when searching for the nearest available animal feed item. |
| `enum ItemType` |  |
| `fn EItemId::name_hash(self) -> u32` | Localization hash of this item's display name. |
| `fn EItemId::help_hash(self) -> u32` | Localization hash of this item's help/description text. |
| `fn EItemId::get_item_type(&self) -> Option<ItemType>` | The item kind by id range (see `ItemType::id_ranges`), `None` outside every range; 4001–4008 are the chip storage `capacity_*` items but come back as `Archievement`, and `Capacity` is never returned. |
| `fn ItemType::id_ranges(&self) -> &'static [(u32, u32)]` | Inclusive numeric id ranges this type occupies. Mirrors `EItemId::get_item_type`. Some types (Achievement) span two ranges. Use this to enumerate items by id — `EItemId::iter()` only yields the named enum variants, which do NOT cover the chip range, so iterating the enum silently drops chips. |
| `fn InventoryItem::get_item_type(&self) -> Option<ItemType>` | The kind of this slot's item by id range, as `EItemId::get_item_type`. |
| `fn add_weapon(weapon_id: i32, level: u32) -> bool` | Gives the current save the weapon `weapon_id` (its item id) at `level`: an owned weapon is raised to `level` when that is higher, otherwise the first slot whose id is 0 or -1 takes it, and either way its new flag is set; false when it is not owned and all 80 weapon slots are taken. |
| `fn remove_weapon(weapon_id: i32) -> bool` | Removes the weapon `weapon_id` from the current save, clearing its slot to empty (`-1`), level 0 and no new flag; false when it is not owned. |
| `fn get_weapon_level(weapon_id: i32) -> i32` | Level of the weapon `weapon_id` in the current save, -1 when it is not owned. |
| `fn set_weapon_level(weapon_id: i32, level: i32)` | Sets the upgrade level of an unlocked weapon in the current save. |
| `fn get_chip_count(item_id: i32) -> i32` | Number of chips with item id `item_id` in the current save, not counting chips flagged as pending deletion. |
| `fn remove_chip(item_id: i32) -> bool` | Deletes the first chip with item id `item_id` from the current save, equipped or not, by emptying its slot (every field -1); chips flagged as pending deletion are skipped, and false means none was found. |
| `fn eitemid_to_achievement(item_id: i32) -> Option<Achievement_ALL>` | The achievement an item id stands for: 4001–4008 (the chip storage `capacity_*` items) give achievements 0–7 and 5020–5047 give 8–35; `None` for every other id. |
| `fn unlock_achievement(item_id: i32) -> bool` | Unlocks the achievement `eitemid_to_achievement` maps `item_id` to and returns true; false, with nothing unlocked, for an id it does not map. |
| `fn has_achievement(item_id: i32) -> bool` | Whether the achievement `eitemid_to_achievement` maps `item_id` to is unlocked; false for an id it does not map. |
| `fn has_pod_program(item_id: i32) -> bool` | True when the current save has obtained the pod program `item_id`; false for an id that is not a pod program. |
| `fn remove_pod_program(item_id: EItemId) -> bool` | Removes the pod program `item_id` from the current save and unequips it from any pod slot; false when it is not obtained or not a pod program. |
| `fn remove_item(id: EItemId) -> bool` | Removes one `id` from the current save: a weapon, chip, or pod program through its dedicated remover, any other kind by taking 1 from its slot across all 456 item slots and emptying the slot at 0; false for an id outside every item range or when no slot holds it. |
| `fn add_item(id: EItemId, quantity: u32)` | Adds `quantity` of `id` to the current save: a weapon at level 1 (an owned one keeps its level), a chip through `add_chip` with its default weight, ids 4001–4008 and 5020–5047 unlock their achievement instead, and every other id goes through `ItemManager::add_item`. |
| `fn add_chip(id: EItemId, quantity: u32, weight: Option<u32>)` | Adds a chip to the player's inventory. If `weight` is `None`, the chip's default max capacity is used. |
| `fn get_player_item_count(item_id: u32) -> i32` | Returns how many of the given item the player currently holds. 0 = not owned, 1 = owned (binary categories), N = actual count (consumables/materials). |
| `fn gold() -> Option<i32>` | Money in G in the current save; never `None`, the save pointer it reads is set statically. |
| `fn upgrade_price(item: EItemId, target_level: i32) -> i32` | Upgrade cost in G for upgrading `item` (weapon or pod) to `target_level`. |
| `fn chip_fusion_cost(item: EItemId) -> i32` | Fusion cost in G for fusing plug-in chip `item`. |
| `fn unlock_chip_storage_expansion(item: EItemId) -> bool` | Unlocks the plug-in chip storage expansion represented by `item` on the current save. |
| `fn acquire_item(item: EItemId, show_notification: bool, play_sound: bool, allow_ground_drop: bool, force_ground_drop: bool) -> bool` | Acquires one `item` into the current save with optional HUD notice, pickup sound, and ground-drop fallback on full inventory. |
| `fn set_gold(amount: i32)` | Sets the current save's money in G, clamped to 0..=9999999. |
| `fn add_gold(amount: i32)` | Adds `amount` G to the current save's money, negative to spend, clamped to 0..=9999999. |
| `fn add_exp(amount: i32)` | Adds `amount` experience points to the current save the way a defeated enemy does, capped at 9,999,999, and shows the number over the controlled character; nothing is added for `amount <= 0`, with no controlled character, or while experience is blocked (accessory 19 worn or a NAMS effect rule). |
| `fn Pl0000::exp(&mut self) -> i32` | Experience points this character's level is computed from: its own value for pl0300, pl0400, pl0500 and pl0600, the current save's for every other character; setting a level or adding experience writes only the save's value. |
| `fn Pl0000::next_level_exp(&mut self) -> i32` | Minimum experience points of the level after this character's current one; at level 99, or past the last row of its experience table, the last row's own threshold. |
| `fn ExExpInfo::row_for_exp(&mut self, exp: i32) -> &Level_t` | Level row for `exp` experience points: scanning up from row 0, the last row whose minimum experience is at or below `exp`, and row 0 below the first threshold or for an empty table; enemy experience gain also looks up its own table with a level instead of experience. |
| `fn ExExpInfo::row_for_level(&self, level: i32) -> &Level_t` | Level row for 1-based `level`, clamped to the table's populated level range and inline array bounds. |
| `fn ExExpInfo::level_count(&self) -> usize` | Number of populated level entries in this table. |
| `fn ExExpInfo::init_default_level_table(&mut self)` | Populates the table with the built-in default progression stats across all 99 levels. |
| `fn iter_items() -> Vec<InventoryItem>` | Copies of the filled slots (quantity not 0) across all 456 item slots of the current save. |
| `fn iter_items_mut<'a>() -> Vec<&'a mut InventoryItem>` | The filled slots (quantity not 0) across all 456 item slots of the current save, mutable. |
| `fn clear_items()` | Empties all 456 item slots of the current save (id `invalid`, quantity 0). |
| `trait ItemExt` |  |
| `fn PlayerData::remove_chip(&mut self, item_id: i32) -> bool` | Deletes the first chip with item id `item_id` from this player data, equipped or not, by emptying its slot (every field -1); chips flagged as pending deletion are skipped, and false means none was found. |
| `fn PlayerData::add_weapon(&mut self, weapon_id: i32, level: u32) -> bool` | Gives this player data the weapon `weapon_id` (its item id) at `level`: an owned weapon is raised to `level` when that is higher, otherwise the first slot whose id is 0 or -1 takes it, and either way its new flag is set; false when it is not owned and all 80 weapon slots are taken. |
| `fn PlayerData::remove_weapon(&mut self, weapon_id: i32) -> bool` | Removes the weapon `weapon_id` from this player data, clearing its slot to empty (`-1`), level 0 and no new flag; false when it is not owned. |
| `fn PlayerData::remove_pod_program(&mut self, item_id: EItemId) -> bool` | Removes the pod program `item_id` from this player data and unequips it from any pod slot; false when it is not obtained or not a pod program. |
| `fn PlayerData::get_weapon_level(&self, weapon_id: i32) -> i32` | Level of the weapon `weapon_id` in this player data, -1 when it is not owned. |
| `fn PlayerData::remove_item(&mut self, id: EItemId) -> bool` | Removes one `id` from this player data: a weapon, chip, or pod program through its dedicated remover, any other kind by taking 1 from its slot across all 456 item slots and emptying the slot at 0; false for an id outside every item range or when no slot holds it. |
| `fn PlayerData::iter_items(&self) -> Vec<InventoryItem>` | Copies of the filled slots (quantity not 0) across all 456 item slots of this player data. |
| `fn PlayerData::iter_items_mut(&mut self) -> Vec<&mut InventoryItem>` | The filled slots (quantity not 0) across all 456 item slots of this player data, mutable. |
| `fn PlayerData::clear_items(&mut self)` | Empties all 456 item slots of this player data (id `invalid`, quantity 0). |
| `fn PlayerData::clear_items_except(&mut self, kept: &[EItemId])` | Empties every slot across all 456 item slots except those that hold one of `kept`. |
| `fn PlayerData::consumable_count(&self, id: EItemId) -> i32` | How many of the consumable `id` this inventory holds across all 456 item slots. |
| `fn PlayerData::set_consumable(&mut self, id: EItemId, count: i32) -> bool` | Makes this inventory hold `count` of the consumable `id` across all 456 item slots: in the slot that holds it, or in the first empty one; zero or negative empties its slot, and `false` means no slot held it and none was empty. |
| `fn PlayerData::iter_chips(&self) -> Vec<&PluginChip>` | Iterates through all owned chips, whether equipped or not. |
| `fn PlayerData::iter_chips_mut(&mut self) -> Vec<&mut PluginChip>` | Mutably iterates through all owned chips, whether equipped or not. |
| `const fn PlayerData::get_cur_pluginchip_set(&self) -> ChipSet` | Returns the currently active [ChipSet] (e.g. `ChipSet::A`) |
| `fn PlayerData::clear_chips(&mut self)` | Unequips and removes all `PluginChip`s |
| `fn PlayerInventoryWithCounters::add_chip(&mut self, id: EItemId, quantity: u32, weight: Option<u32>)` | Adds a chip to the player's inventory. If `weight` is `None`, the chip's default max capacity is used. |
| `fn PlayerInventoryWithCounters::add_item(&mut self, id: EItemId, quantity: u32)` | Same as the free `add_item`, except that weapons go to the player data this inventory points at and chips are added through this inventory. |

## `nierbindings::gameext::inventory::pluginchips`

Contains methods for clearing, viewing and equipping `PluginChip`s

Source: [pluginchips.rs](../../../../nams/nierbindings/src/gameext/inventory/pluginchips.rs)

| Item | What it does |
| --- | --- |
| `fn owned_chips() -> Vec<(usize, &'static PluginChip)>` | Every chip instance the player owns, as (save slot index, chip). |
| `fn chip_weight_range(item_id: i32) -> (i32, i32)` | (min, max) storage cost the game itself rolls for this chip item id. A chip at min cost is what the game marks with the diamond. |
| `fn chip_category(chip_index: ChipId) -> i32` | The category, 0 to 4, that chip type `chip_index` belongs to in a fixed table; -1 for a type outside 1 to 63. |
| `fn set_chip_weight(slot: usize, weight: u32) -> bool` | Sets the slot cost of the chip in chip slot `slot` of the current save; false when `slot` is 300 or more, the slot is empty, or its chip is flagged as pending deletion. |
| `fn remove_chip_at(slot: usize) -> bool` | Empties chip slot `slot` of the current save (every field -1, which also clears its set positions); false when `slot` is 300 or more or the slot is already empty. |
| `fn PluginChip::new(basecode: u32, id: u32, chip_index: ChipId, chip_level: u32, slot_cost: u32, slot_a_pos: u32, slot_b_pos: u32, slot_c_pos: u32) -> Self` | Makes a new `PluginChip` |
| `fn PluginChip::is_equipped(&self, player_data: &PlayerData) -> bool` | Whether or not the chip is currently equipped, takes the currently active `ChipSet` into account |
| `fn PluginChip::equip(&mut self, chipset: ChipSet)` | equips a plugin chip in the active `ChipSet` into account |

## `nierbindings::gameext::inventory::shop`

Shop stock lists.

Source: [shop.rs](../../../../nams/nierbindings/src/gameext/inventory/shop.rs)

| Item | What it does |
| --- | --- |
| `fn shop_items(_scene: &mut Scene<'_>, shop: &CStr, state: &CStr) -> Option<Vec<EItemId>>` | Items the shop named `shop` sells in its state `state` (such as `Shop/2`), read from the shop table without the shop screen, with the items content mods add to that shop, the current shop and its list put back afterwards; a state the shop does not list reads as its first; `None` when the shop is not in the table (also for a shop only content mods define), the table is not loaded or `shop` is 32 bytes or longer. |
| `fn ItemManager::shop_stock(&self) -> &[EItemId]` | Current shop's populated item list (up to 64 entries). |
| `fn ItemManager::set_shop_stock(&mut self, items: &[EItemId])` | Replaces the current shop's item list with up to 64 entries from `items`, clearing unused slots. |

## `nierbindings::gameext::inventory::weapon_table`

Read views for the loaded weapon info and passive skill tables.

Source: [weapon_table.rs](../../../../nams/nierbindings/src/gameext/inventory/weapon_table.rs)

| Item | What it does |
| --- | --- |
| `enum WeaponCategory` | Weapon category stored in the weapon info table. |
| `struct WeaponEntryRef` | Read view of a single loaded weapon definition. |
| `fn WeaponEntryRef::unique_id(self) -> i32` | Unique weapon item identifier. |
| `fn WeaponEntryRef::obj_id(self) -> eObj` | Model object identifier for this weapon. |
| `fn WeaponEntryRef::category(self) -> WeaponCategory` | Weapon category classification. |
| `fn WeaponEntryRef::name(self) -> Option<&'t str>` | Internal weapon name string, or `None` when not valid UTF-8. |
| `fn WeaponEntryRef::level(self, index: usize) -> Option<&'t WeaponLevelInfo>` | Upgrade level metadata at `index` (0..5), or `None` when out of range. |
| `fn WeaponEntryRef::level_attack(self, index: usize) -> Option<i32>` | Base attack power at upgrade level `index` (0..5), or `None` when out of range. |
| `fn WeaponEntryRef::level_increase(self, index: usize) -> Option<i32>` | Attack spread increase at upgrade level `index` (0..5), or `None` when out of range. |
| `fn WeaponEntryRef::level_label(self, index: usize) -> Option<&'t str>` | Label string for upgrade level `index` (0..5), or `None` when out of range or invalid UTF-8. |
| `fn WeaponEntryRef::special1(self) -> i32` | First passive weapon ability identifier. |
| `fn WeaponEntryRef::special2(self) -> i32` | Second passive weapon ability identifier. |
| `struct WeaponTableRef` | Read view of the loaded weapon definition table. |
| `fn WeaponTableRef::of(_scene: &'t Scene<'_>) -> Self` | Borrows the loaded weapon table for reading on the scene thread. |
| `fn WeaponTableRef::len(self) -> usize` | Number of loaded weapon entries. |
| `fn WeaponTableRef::is_empty(self) -> bool` | Whether the weapon table holds no entries. |
| `fn WeaponTableRef::get(self, index: usize) -> Option<WeaponEntryRef<'t>>` | Weapon entry at `index`, or `None` when out of range. |
| `fn WeaponTableRef::find_by_id(self, unique_id: i32) -> Option<WeaponEntryRef<'t>>` | Finds the first weapon entry matching `unique_id`. |
| `fn WeaponTableRef::find_by_obj(self, obj_id: eObj) -> Option<WeaponEntryRef<'t>>` | Finds the first weapon entry matching model object `obj_id`. |
| `fn WeaponTableRef::iter(self) -> impl Iterator<Item = WeaponEntryRef<'t>>` | Iterates over all loaded weapon entries. |
| `struct SkillEntrySnapshot` | Owned copy of one passive skill table entry mapping an item to a chip and level. |
| `struct SkillTableRef` | Read view of the loaded passive skill chip definition table. |
| `fn SkillTableRef::of(_scene: &'t Scene<'_>) -> Self` | Borrows the loaded passive skill table for reading on the scene thread. |
| `fn SkillTableRef::len(self) -> usize` | Number of loaded passive skill entries. |
| `fn SkillTableRef::is_empty(self) -> bool` | Whether the passive skill table holds no entries. |
| `fn SkillTableRef::get(self, index: usize) -> Option<SkillEntrySnapshot>` | Passive skill entry at `index`, or `None` when out of range. |
| `fn SkillTableRef::find_by_item(self, item_id: EItemId) -> Option<SkillEntrySnapshot>` | Finds the passive skill entry matching inventory `item_id`. |
| `fn SkillTableRef::iter(self) -> impl Iterator<Item = SkillEntrySnapshot>` | Iterates over all loaded passive skill entries. |
