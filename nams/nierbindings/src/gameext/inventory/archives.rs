use crate::bindings::BOOL;
use crate::bindings::GameGlobals;
use crate::bindings::Hw::SaveData::ArchiveSlot;
use crate::bindings::cModel::Behavior::BAB::EItemId;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    ArchiveItemsManager_can_sell, ArchiveItemsManager_sell, GetItemNameById,
};
use crate::bindings::hap::crc;
use crate::game_globals;
use crate::gameext::scenestate::{CrcFromText, decimal_digits};

const VANILLA_ARCHIVE_COUNT: i32 = 56;
const ARCHIVE_ID_BASE: u32 = 1_000_000;
const ARCHIVE_ID_SPAN: u32 = 1_000_000;
const ARCHIVE_CATEGORY_SIZE: u32 = 1000;
const ARCHIVE_GROUP_SIZE: u32 = 100;
const ROBO_5_TEXT_ID: EItemId = unsafe { EItemId::from_repr(0x10a202) };
const FILE_H_PREFIX: &[u8] = b"file_h_";

impl EItemId {
    /// True for ids from 1,000,000 to 1,999,999, the range of the archive (`file_…`) items.
    pub fn is_archive(self) -> bool {
        u32::from(self).wrapping_sub(ARCHIVE_ID_BASE) < ARCHIVE_ID_SPAN
    }

    /// True for an archive id that is a multiple of 1000, a category header row of the Archives list that opens and closes its category.
    pub fn is_archive_category_header(self) -> bool {
        self.is_archive() && u32::from(self) % ARCHIVE_CATEGORY_SIZE == 0
    }

    /// True for an archive id shown as an indented child row of the Archives list: not a multiple of 1000 and its item name does not start with `file_h_` (1,090,050 is looked up as `file_h_robo_5`).
    pub fn is_archive_item_variant(self) -> bool {
        if !self.is_archive() {
            return false;
        }
        let item_id = self.archive_slot_id();
        u32::from(item_id) % ARCHIVE_CATEGORY_SIZE != 0 && !item_id.has_file_h_name()
    }

    /// The id rounded down to a multiple of 1000, which for an archive is the id of its category header.
    pub fn archive_category(self) -> EItemId {
        let category = u32::from(self) / ARCHIVE_CATEGORY_SIZE * ARCHIVE_CATEGORY_SIZE;
        unsafe { EItemId::new_unchecked(category) }
    }

    /// The id rounded down to a multiple of 100.
    pub fn archive_group(self) -> EItemId {
        let group = u32::from(self) / ARCHIVE_GROUP_SIZE * ARCHIVE_GROUP_SIZE;
        unsafe { EItemId::new_unchecked(group) }
    }

    /// Text id of the archive's title, the CRC of `CORE_ARCHIVE_ccc_nnn` built from id − 1,000,000 (ccc its thousands, nnn the rest, three digits each); `file_h_robo_5` takes the text of 1,090,050, and `EItemId::invalid` gives 0.
    pub fn archive_name_crc(self) -> crc {
        self.archive_text_crc_with("CORE_ARCHIVE_")
    }

    /// Text id of the archive's body text in its detail panel, the CRC of `PAUSE_ARCHIVE_ccc_nnn` built from id − 1,000,000 (ccc its thousands, nnn the rest, three digits each); `file_h_robo_5` takes the text of 1,090,050, and `EItemId::invalid` gives 0.
    pub fn archive_text_crc(self) -> crc {
        self.archive_text_crc_with("PAUSE_ARCHIVE_")
    }

    /// True when the archive is one of the nine that show a picture in their detail panel; false for `EItemId::invalid`.
    pub fn has_archive_picture(self) -> bool {
        self != EItemId::invalid && game_globals().g_ArchivePictureItemIds.contains(&self)
    }

    fn archive_slot_id(self) -> EItemId {
        if self == ROBO_5_TEXT_ID {
            EItemId::file_h_robo_5
        } else {
            self
        }
    }

    fn archive_text_crc_with(self, prefix: &str) -> crc {
        if self == EItemId::invalid {
            return unsafe { crc::new_unchecked(0u32) };
        }
        let text_id = if self == EItemId::file_h_robo_5 {
            ROBO_5_TEXT_ID
        } else {
            self
        };
        let offset = u32::from(text_id).wrapping_sub(ARCHIVE_ID_BASE);
        crc::from_bytes(
            prefix
                .bytes()
                .chain(decimal_digits(offset / ARCHIVE_CATEGORY_SIZE, 3))
                .chain(b"_".iter().copied())
                .chain(decimal_digits(offset % ARCHIVE_CATEGORY_SIZE, 3)),
        )
    }

    fn has_file_h_name(self) -> bool {
        let name = unsafe { GetItemNameById(game_globals().ItemManager.as_ptr(), self).as_ref() };
        name.is_some_and(|name| {
            name.into_iter()
                .map(|&c| c as u8)
                .take(FILE_H_PREFIX.len())
                .eq(FILE_H_PREFIX.iter().copied())
        })
    }
}

impl GameGlobals {
    /// True when the archive slots hold at least one archive that is not a category header.
    pub fn has_any_archive(&mut self) -> bool {
        self.archive_count() > 0
    }

    /// Archives held out of 56 as a fraction, truncated to a whole percent first (0.25 for 25 %); not capped at 1 when more than 56 slots are filled.
    pub fn archive_collection_rate(&mut self) -> f32 {
        (self.archive_count() * 100 / VANILLA_ARCHIVE_COUNT) as f32 * *self.g_flConst0_01
    }

    /// Number of filled archive slots, not counting category headers.
    pub fn archive_count(&mut self) -> i32 {
        self.archive_slots()
            .iter()
            .filter(|slot| {
                slot.item_id != EItemId::invalid && !slot.item_id.is_archive_category_header()
            })
            .count() as i32
    }

    /// Whether any sellable archive entries exist.
    #[allow(deprecated)]
    pub fn can_sell_archive(&mut self) -> bool {
        // SAFETY: queries the global archive manager pointer slot.
        unsafe { ArchiveItemsManager_can_sell(self.g_ArchiveItemsManager.as_ptr()) != 0 }
    }

    /// Sells all sellable archive entries.
    #[allow(deprecated)]
    pub fn sell_archive(&mut self) {
        // SAFETY: sells through the global archive manager pointer slot.
        unsafe { ArchiveItemsManager_sell(self.g_ArchiveItemsManager.as_ptr()) };
    }

    /// The 96 archive slots of the player data the Archives list reads, each an archive id and its new mark; empty when no player data is set there.
    pub fn archive_slots(&mut self) -> &mut [ArchiveSlot] {
        match unsafe { self.g_ArchiveItemsManager.as_mut() } {
            Some(player_data) => &mut player_data.archive_slots,
            None => &mut [],
        }
    }

    /// The archive id in slot `index`; `EItemId::invalid` when the slot is empty, `index` is 96 or more, or no player data is set.
    pub fn archive_item_at(&mut self, index: u32) -> EItemId {
        self.archive_slots()
            .get(index as usize)
            .map_or(EItemId::invalid, |slot| slot.item_id)
    }

    /// Whether the archive shows the new mark; for a category header, whether any other archive of its category does; false for a non-archive id or one no slot holds (1,090,050 is looked up as `file_h_robo_5`).
    pub fn is_archive_new(&mut self, item_id: EItemId) -> bool {
        if !item_id.is_archive() {
            return false;
        }
        let item_id = item_id.archive_slot_id();
        let slots = self.archive_slots();
        if item_id.is_archive_category_header() {
            return slots.iter().any(|slot| {
                slot.item_id != item_id && slot.item_id.archive_category() == item_id && slot.is_new.get()
            });
        }
        slots
            .iter()
            .find(|slot| slot.item_id == item_id)
            .is_some_and(|slot| slot.is_new.get())
    }

    /// Sets or clears the new mark of the slot holding `item_id`; does nothing for a non-archive id or one no slot holds (1,090,050 is looked up as `file_h_robo_5`).
    pub fn set_archive_new(&mut self, item_id: EItemId, is_new: bool) {
        if !item_id.is_archive() {
            return;
        }
        let item_id = item_id.archive_slot_id();
        if let Some(slot) = self
            .archive_slots()
            .iter_mut()
            .find(|slot| slot.item_id == item_id)
        {
            slot.is_new = BOOL::from(is_new);
        }
    }
}
