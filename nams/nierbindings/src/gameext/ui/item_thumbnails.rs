use crate::bindings::GameGlobals;
use crate::bindings::cModel::Behavior::BAB::EItemId;
use crate::bindings::funcgen::Funcs::{
    ItemIconCache_GetStoryTextureID, ItemIconCache_IsTextureReady,
    ItemIconCache_ReleaseAllThumbnails, ItemIconCache_ReleaseUnpinnedThumbnails,
    LoadItemThumbnail, SetItemIconRefFlag, SetPinnedItemThumbnail, UnloadItemThumbnail,
};

const PINNED_THUMBNAIL_SLOT: usize = 10;
const FISH_THUMBNAIL_ID_BASE: i32 = 0x2008;

impl GameGlobals {
    /// The item whose thumbnail is pinned, which unloading one item and releasing the unpinned thumbnails both leave loaded; `invalid` when none is.
    pub fn pinned_item_thumbnail(&self) -> EItemId {
        unsafe { EItemId::new_unchecked(self.g_ItemInfoCache[PINNED_THUMBNAIL_SLOT].item_id) }
    }

    /// Pins the thumbnail of `item_id` without loading it, `invalid` unpins; an id that has no thumbnail leaves the pin as it is.
    pub fn set_pinned_item_thumbnail(&mut self, item_id: EItemId) {
        unsafe { SetPinnedItemThumbnail(self.g_ItemInfoCache.as_ptr(), u32::from(item_id)) }
    }

    /// The thumbnail id of the story picture of weapon `weapon_id`, 11000 plus the picture's number; 10999, an id with no thumbnail, for an id without a story picture.
    pub fn story_texture_id(&mut self, weapon_id: EItemId) -> EItemId {
        let texture = unsafe {
            ItemIconCache_GetStoryTextureID(self.g_ItemInfoCache.as_ptr(), i32::from(weapon_id))
        };
        unsafe { EItemId::new_unchecked(texture) }
    }

    /// Starts loading the thumbnail of `item_id` into the ten-slot thumbnail cache, taking a free slot, else replacing a loaded one whose keep flag is 0, else one that is not done loading; true when it is cached or its load started, false for an id with no thumbnail or when no slot frees up.
    pub fn load_item_thumbnail(&mut self, item_id: EItemId) -> bool {
        unsafe { LoadItemThumbnail(self.g_ItemInfoCache.as_ptr(), u32::from(item_id)) }.get()
    }

    /// Releases the cached thumbnail of `item_id` and frees its slot; does nothing for the pinned item, four more protected ids, an id with no thumbnail or one not cached.
    pub fn unload_item_thumbnail(&mut self, item_id: EItemId) {
        unsafe { UnloadItemThumbnail(self.g_ItemInfoCache.as_ptr(), u32::from(item_id)) }
    }

    /// Sets the keep flag of the cached thumbnail of `item_id`: while it is not 0, a load that needs a slot does not replace this thumbnail once it is loaded; does nothing when it is not cached.
    pub fn set_item_icon_ref_flag(&mut self, item_id: EItemId, flag: u32) {
        unsafe { SetItemIconRefFlag(self.g_ItemInfoCache.as_ptr(), u32::from(item_id), flag) }
    }

    /// Whether the thumbnail of `item_id` is cached and done loading; false when it is not cached, true for `invalid` and every id that has no thumbnail.
    pub fn is_thumbnail_ready(&mut self, item_id: EItemId) -> bool {
        unsafe { ItemIconCache_IsTextureReady(self.g_ItemInfoCache.as_ptr(), u32::from(item_id)) }
            .get()
    }

    /// Releases every cached thumbnail except the pinned item's and those of four more protected ids, and frees their slots.
    pub fn release_unpinned_thumbnails(&mut self) {
        unsafe { ItemIconCache_ReleaseUnpinnedThumbnails(self.g_ItemInfoCache.as_ptr()) }
    }

    /// Releases every cached thumbnail and clears the pin and the four protected ids as well.
    pub fn release_all_thumbnails(&mut self) {
        unsafe { ItemIconCache_ReleaseAllThumbnails(self.g_ItemInfoCache.as_ptr()) }
    }

    /// The thumbnail id of the fish at position `index` of the Intel menu's fish list, the fish number plus 8200; `invalid` past the end of the list or for an empty entry.
    pub fn caught_fish_thumbnail_id(&self, index: i32) -> EItemId {
        match self.g_CaughtFishList.get(index as usize) {
            Some(&fish) if fish != -1 => unsafe {
                EItemId::new_unchecked(fish + FISH_THUMBNAIL_ID_BASE)
            },
            _ => EItemId::invalid,
        }
    }
}
