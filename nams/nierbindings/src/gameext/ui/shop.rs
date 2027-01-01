//! Read and write views for the active shop menu.

#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

use std::ffi::CStr;
use std::marker::PhantomData;
use std::ptr::NonNull;

use crate::CStrPtr;
use crate::CCharArrayExt;
use crate::bindings::BOOL;
use crate::bindings::UI::{ShopMenu, ShopMenuMode};
use crate::bindings::cModel::Behavior::BAB::EItemId;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    AddItemOrChip, GetItemPrice, OpenShop, UIShopMenu_CalcDiscountedItemPrice,
    UIShopMenu_CanTransactItem, UIShopMenu_CanUpgradePod, UIShopMenu_CanUpgradeWeapon,
    UIShopMenu_GetMaxAffordableBuyCount,
};
use crate::game_globals;
use crate::gameext::threads::{CanTouchUi, Scene};

/// Read view of the shop menu, valid while a UI token is borrowed.
#[derive(Clone, Copy)]
pub struct ShopMenuRef<'t> {
    ptr: NonNull<ShopMenu>,
    _token: PhantomData<&'t ()>,
}

impl<'t> ShopMenuRef<'t> {
    /// Borrows the shop menu for reading on a UI-capable thread.
    pub fn of(_ui: &'t impl CanTouchUi) -> Self {
        Self {
            ptr: NonNull::from(&*game_globals().g_ShopMenu),
            _token: PhantomData,
        }
    }

    fn shop(self) -> &'t ShopMenu {
        // SAFETY: `CanTouchUi` prevents concurrent UI task mutation for `'t`.
        unsafe { self.ptr.as_ref() }
    }

    /// Active shop interaction mode.
    pub fn mode(self) -> ShopMenuMode {
        self.shop().mode
    }

    /// Whether the shop item list is currently active.
    pub fn is_item_list_active(self) -> bool {
        self.shop().item_list_active.get()
    }

    /// Identifier of the active shop vendor type.
    pub fn shop_type(self) -> i32 {
        self.shop().shop_type
    }

    /// Active shop tab or category filter index.
    pub fn shop_category(self) -> i32 {
        self.shop().shop_category
    }

    /// Slice of item identifiers currently listed in the shop.
    pub fn items(self) -> &'t [EItemId] {
        let shop = self.shop();
        let count = usize::try_from(shop.item_count)
            .unwrap_or(0)
            .min(shop.items.len());
        &shop.items[..count]
    }

    /// Zero-based index of the currently highlighted shop row, or `None` when out of bounds.
    pub fn selected_index(self) -> Option<usize> {
        let idx = usize::try_from(self.shop().selected_index).ok()?;
        (idx < self.items().len()).then_some(idx)
    }

    /// Item identifier at the currently highlighted shop row, or `None` when none is selected.
    pub fn selected_item(self) -> Option<EItemId> {
        self.items().get(self.selected_index()?).copied()
    }

    /// Index of the top visible row in the shop scroll list.
    pub fn first_visible_index(self) -> usize {
        usize::try_from(self.shop().first_visible_index).unwrap_or(0)
    }

    /// Quantity currently chosen in the buy or sell quantity selector.
    pub fn transaction_quantity(self) -> i32 {
        self.shop().transaction_quantity
    }

    /// Whether the transaction confirmation dialog is open.
    pub fn is_confirm_dialog_open(self) -> bool {
        self.shop().confirm_dialog_open.get()
    }

    /// Whether the transaction quantity selector is active.
    pub fn is_quantity_select_active(self) -> bool {
        self.shop().quantity_select_active
    }

    /// Whether a transaction confirmation response is pending.
    pub fn is_confirm_pending(self) -> bool {
        self.shop().confirm_pending
    }

    /// Item identifiers for the three upgradeable pods tracked by the shop.
    pub fn pod_item_ids(self) -> [EItemId; 3] {
        self.shop().pod_item_ids
    }

    /// Current stage of plug-in chip fusion.
    pub fn fuse_stage(self) -> i32 {
        self.shop().fuse_stage
    }

    /// Inventory index of the base chip selected for fusion.
    pub fn fuse_base_chip_index(self) -> i32 {
        self.shop().fuse_base_chip_index
    }

    /// Inventory index of the material chip selected for fusion.
    pub fn fuse_material_chip_index(self) -> i32 {
        self.shop().fuse_material_chip_index
    }

    /// Price percentage multiplier applied to items in this shop (100 is base price).
    pub fn price_rate_percent(self) -> i32 {
        self.shop().price_rate_percent
    }

    /// Internal name of the currently active shop.
    pub fn shop_name(self) -> String {
        game_globals().g_CurrentShop.to_string_acp()
    }

    /// Discounted price in G for `item_id` in achievement or maintenance shop modes.
    #[allow(deprecated)]
    pub fn discounted_price(self, item_id: EItemId) -> i32 {
        // SAFETY: `CanTouchUi` prevents concurrent UI mutation and the call only reads shop and price tables.
        unsafe { UIShopMenu_CalcDiscountedItemPrice(self.ptr.as_ptr(), item_id) }
    }

    /// Whether `item_id` can be bought or sold under the active shop mode and player inventory.
    #[allow(deprecated)]
    pub fn can_transact_item(self, item_id: EItemId) -> bool {
        // SAFETY: `CanTouchUi` prevents concurrent UI mutation and the call only reads shop and inventory state.
        unsafe { UIShopMenu_CanTransactItem(self.ptr.as_ptr(), item_id) }.get()
    }

    /// Maximum quantity of `item_id` the player can afford and hold in the current shop mode.
    #[allow(deprecated)]
    pub fn max_affordable_buy_count(self, item_id: EItemId) -> i32 {
        if self.mode() == ShopMenuMode::Buy {
            if game_globals().g_PlayerItemManager.player_data.is_null() {
                return 0;
            }
            // SAFETY: `ItemManager` is static and `-1` queries the item's base buy price.
            let base_price =
                unsafe { GetItemPrice(game_globals().ItemManager.as_ptr(), item_id, -1) };
            let unit_price = base_price.wrapping_mul(self.price_rate_percent()) / 100;
            if unit_price <= 0 {
                return 0;
            }
        }
        // SAFETY: `CanTouchUi` prevents concurrent UI mutation; `Buy` mode verified player data and a positive divisor.
        unsafe { UIShopMenu_GetMaxAffordableBuyCount(self.ptr.as_ptr(), item_id) }
    }

    /// Whether pod `pod_idx` (0..3) has the funds and materials required for its next upgrade.
    #[allow(deprecated)]
    pub fn can_upgrade_pod(self, pod_idx: u32) -> bool {
        // SAFETY: `CanTouchUi` prevents concurrent UI mutation and the call checks `pod_idx` bounds before reading.
        unsafe { UIShopMenu_CanUpgradePod(self.ptr.as_ptr(), pod_idx) }.get()
    }

    /// Whether weapon `weapon_id` has the funds and materials required for its next upgrade.
    #[allow(deprecated)]
    pub fn can_upgrade_weapon(self, weapon_id: i32) -> bool {
        // SAFETY: `CanTouchUi` prevents concurrent UI mutation and the call only reads inventory and recipe tables.
        unsafe { UIShopMenu_CanUpgradeWeapon(self.ptr.as_ptr(), weapon_id) }.get()
    }
}

/// Write view of the shop menu, valid while the scene token is borrowed exclusively.
pub struct ShopMenuMut<'t> {
    ptr: NonNull<ShopMenu>,
    _token: PhantomData<&'t mut ()>,
}

impl<'t> ShopMenuMut<'t> {
    /// Borrows the shop menu for changes on the scene thread.
    pub fn of(_scene: &'t mut Scene<'_>) -> Self {
        Self {
            ptr: NonNull::from(&mut *game_globals().g_ShopMenu),
            _token: PhantomData,
        }
    }

    /// A read view that cannot outlive this write view.
    pub fn as_ref(&self) -> ShopMenuRef<'_> {
        ShopMenuRef {
            ptr: self.ptr,
            _token: PhantomData,
        }
    }

    fn shop_mut(&mut self) -> &mut ShopMenu {
        // SAFETY: `&mut Scene` guarantees exclusive access to UI state for `'t`.
        unsafe { self.ptr.as_mut() }
    }

    /// Sets the price percentage multiplier applied to shop items, clamped at zero.
    pub fn set_price_rate_percent(&mut self, percent: i32) {
        self.shop_mut().price_rate_percent = percent.max(0);
    }

    /// Marks the shop item list and detail widgets to refresh on the next update.
    pub fn request_refresh(&mut self) {
        self.shop_mut().needs_refresh = BOOL::TRUE;
    }
}

impl ShopMenu {
    /// Whether `item_id` can be transacted under this shop menu's current mode and quantity.
    #[allow(deprecated)]
    pub fn can_transact_item(&mut self, item_id: EItemId) -> bool {
        // SAFETY: `self` is a live exclusively borrowed `ShopMenu`.
        unsafe { UIShopMenu_CanTransactItem(self, item_id) }.get()
    }

    /// Completes the buy or sell transaction for `item_id` through this shop menu.
    #[allow(deprecated)]
    pub fn add_item_or_chip(&mut self, item_id: EItemId) {
        // SAFETY: `self` is a live exclusively borrowed `ShopMenu`.
        unsafe { AddItemOrChip(self, item_id) };
    }
}

/// Opens the shop menu identified by `name`.
#[allow(deprecated)]
pub fn open_shop_by_name(name: &CStr) {
    // SAFETY: `name` is NUL-terminated for the duration of the call.
    unsafe { OpenShop(name.as_cptr()) };
}
