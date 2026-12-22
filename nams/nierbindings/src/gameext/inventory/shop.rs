//! Shop stock lists.

#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

use std::ffi::CStr;

use crate::bindings::Hw::ItemManager;
use crate::bindings::cModel::Behavior::BAB::EItemId;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::GetShopInfoXml;
use crate::gameext::threads::Scene;
use crate::{c_char, c_str, game_globals};

const SHOP_NAME_LEN: usize = 32;
const SHOP_LIST_LEN: usize = 64;

/// Items the shop named `shop` sells in its state `state` (such as `Shop/2`), read from the shop table without the shop screen, with the items content mods add to that shop, the current shop and its list put back afterwards; a state the shop does not list reads as its first; `None` when the shop is not in the table (also for a shop only content mods define), the table is not loaded or `shop` is 32 bytes or longer.
#[allow(deprecated)]
pub fn shop_items(_scene: &mut Scene<'_>, shop: &CStr, state: &CStr) -> Option<Vec<EItemId>> {
    let name = shop.to_bytes_with_nul();
    if name.len() > SHOP_NAME_LEN {
        return None;
    }
    let mut shop_name: [c_char; SHOP_NAME_LEN] = [0; SHOP_NAME_LEN];
    for (slot, &byte) in shop_name.iter_mut().zip(name) {
        *slot = byte as c_char;
    }
    let mut state_name: Vec<c_char> = state
        .to_bytes_with_nul()
        .iter()
        .map(|&byte| byte as c_char)
        .collect();
    let current = game_globals().g_CurrentShop.as_ptr();
    let manager = game_globals().ItemManager.as_ptr();
    // SAFETY: `&mut Scene` keeps every other task off the current shop name and the shop list until both are put back here, and the callee only reads both names.
    unsafe {
        let saved_name = current.read();
        let saved_items = (*manager).shop_unique_id_arr;
        let saved_count = (*manager).shop_unique_id_count;
        current.write(shop_name);
        let found = GetShopInfoXml(
            manager,
            current.cast::<c_str>(),
            state_name.as_mut_ptr().cast::<c_str>(),
        )
        .get();
        let count = ((*manager).shop_unique_id_count as usize).min(SHOP_LIST_LEN);
        let list = &(*manager).shop_unique_id_arr;
        let items = if found {
            Some(list[..count].to_vec())
        } else {
            None
        };
        current.write(saved_name);
        (*manager).shop_unique_id_arr = saved_items;
        (*manager).shop_unique_id_count = saved_count;
        items
    }
}

impl ItemManager {
    /// Current shop's populated item list (up to 64 entries).
    pub fn shop_stock(&self) -> &[EItemId] {
        let count = (self.shop_unique_id_count as usize).min(SHOP_LIST_LEN);
        &self.shop_unique_id_arr[..count]
    }

    /// Replaces the current shop's item list with up to 64 entries from `items`, clearing unused slots.
    pub fn set_shop_stock(&mut self, items: &[EItemId]) {
        let count = items.len().min(SHOP_LIST_LEN);
        self.shop_unique_id_arr[..count].copy_from_slice(&items[..count]);
        for slot in &mut self.shop_unique_id_arr[count..] {
            *slot = EItemId::invalid;
        }
        self.shop_unique_id_count = count as u32;
    }
}
