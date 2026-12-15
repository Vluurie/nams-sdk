use std::mem::size_of;

use nierbindings::abi::Abi;
use nierbindings::bindings::cModel::Behavior::BAB::EItemId;

use crate::services::signals::borrowed_str;

/// Mode of an active shop transaction or availability check.
#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Abi)]
pub enum ShopMode {
    Unknown = 0,
    Buy = 2,
    UpgradeWeapon = 3,
    Sell = 4,
    AchievementBuy = 5,
    UpgradePod = 6,
    MaintenanceBuy = 7,
    ChipFuse = 8,
}

impl ShopMode {
    /// Converts a raw shop mode discriminant into a [`ShopMode`].
    pub const fn from_raw(raw: u32) -> Self {
        match raw {
            2 => Self::Buy,
            3 => Self::UpgradeWeapon,
            4 => Self::Sell,
            5 => Self::AchievementBuy,
            6 => Self::UpgradePod,
            7 => Self::MaintenanceBuy,
            8 => Self::ChipFuse,
            _ => Self::Unknown,
        }
    }
}

/// Shop transaction handed to `set_on_shop_transaction` before items or money change.
#[repr(C)]
#[non_exhaustive]
#[derive(Clone, Copy, Abi)]
pub struct ShopTransactionEvent {
    /// Byte size of this struct in the sender's ABI.
    pub size: u32,
    pub(crate) mode: u32,
    /// Item id selected in the shop list.
    pub item_id: EItemId,
    /// Transaction quantity (1 for single-item transactions).
    pub quantity: i32,
    /// Unit price in G before multiplying by `quantity`.
    pub unit_price: i32,
    /// Total price in G for this transaction.
    pub total_price: i32,
    /// Selected row index in the current shop list.
    pub selected_index: i32,
    /// Shop category value on the shop menu.
    pub shop_category: i32,
    /// Shop type value on the shop menu.
    pub shop_type: i32,
    pub(crate) shop_name_ptr: *const u8,
    pub(crate) shop_name_len: usize,
}

impl ShopTransactionEvent {
    /// Builds a shop transaction event borrowing `shop_name`.
    ///
    /// # Safety
    /// The returned value must not outlive `shop_name`.
    #[doc(hidden)]
    #[allow(clippy::too_many_arguments)]
    pub const unsafe fn new(
        mode: ShopMode,
        item_id: EItemId,
        quantity: i32,
        unit_price: i32,
        total_price: i32,
        selected_index: i32,
        shop_category: i32,
        shop_type: i32,
        shop_name: &str,
    ) -> Self {
        Self {
            size: size_of::<Self>() as u32,
            mode: mode as u32,
            item_id,
            quantity,
            unit_price,
            total_price,
            selected_index,
            shop_category,
            shop_type,
            shop_name_ptr: shop_name.as_ptr(),
            shop_name_len: shop_name.len(),
        }
    }

    /// Shop mode for this transaction.
    pub const fn mode(&self) -> ShopMode {
        ShopMode::from_raw(self.mode)
    }

    /// Active shop identifier string (for example `"shop_RC_Item"`), or `""` when empty.
    pub fn shop_name(&self) -> &str {
        // SAFETY: `shop_name_ptr` points to `shop_name_len` valid UTF-8 bytes for this callback.
        unsafe { borrowed_str(self.shop_name_ptr, self.shop_name_len) }
    }
}

/// Decision returned from `set_on_shop_transaction`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShopTransactionResult {
    /// Proceed with the standard shop transaction.
    Allow,
    /// Cancel the transaction without changing money or inventory.
    Cancel,
    /// On purchase modes (`Buy`, `MaintenanceBuy`, `AchievementBuy`), charge `total_price` and
    /// grant `item_id` x `quantity`, then refresh the shop UI; ignored on non-purchase modes.
    ReplaceItem { item_id: EItemId, quantity: i32 },
    /// Skip the standard grant/charge because the plugin handled it, then refresh the shop UI.
    Handled,
}

/// Wire representation of [`ShopTransactionResult`].
#[repr(C)]
#[derive(Clone, Copy, Abi)]
pub struct ShopTransactionDecision {
    pub size: u32,
    pub action: u32,
    pub replacement_item: EItemId,
    pub replacement_quantity: i32,
}

impl ShopTransactionDecision {
    pub const ACTION_ALLOW: u32 = 0;
    pub const ACTION_CANCEL: u32 = 1;
    pub const ACTION_REPLACE_ITEM: u32 = 2;
    pub const ACTION_HANDLED: u32 = 3;

    pub const fn allow() -> Self {
        Self {
            size: size_of::<Self>() as u32,
            action: Self::ACTION_ALLOW,
            replacement_item: EItemId::invalid,
            replacement_quantity: 0,
        }
    }

    pub const fn from_result(result: ShopTransactionResult) -> Self {
        match result {
            ShopTransactionResult::Allow => Self::allow(),
            ShopTransactionResult::Cancel => Self {
                size: size_of::<Self>() as u32,
                action: Self::ACTION_CANCEL,
                replacement_item: EItemId::invalid,
                replacement_quantity: 0,
            },
            ShopTransactionResult::ReplaceItem { item_id, quantity } => Self {
                size: size_of::<Self>() as u32,
                action: Self::ACTION_REPLACE_ITEM,
                replacement_item: item_id,
                replacement_quantity: quantity,
            },
            ShopTransactionResult::Handled => Self {
                size: size_of::<Self>() as u32,
                action: Self::ACTION_HANDLED,
                replacement_item: EItemId::invalid,
                replacement_quantity: 0,
            },
        }
    }

    pub const fn to_result(&self) -> ShopTransactionResult {
        match self.action {
            Self::ACTION_CANCEL => ShopTransactionResult::Cancel,
            Self::ACTION_REPLACE_ITEM => ShopTransactionResult::ReplaceItem {
                item_id: self.replacement_item,
                quantity: self.replacement_quantity,
            },
            Self::ACTION_HANDLED => ShopTransactionResult::Handled,
            _ => ShopTransactionResult::Allow,
        }
    }
}

/// Shop item availability query handed to `set_on_shop_can_transact`.
#[repr(C)]
#[non_exhaustive]
#[derive(Clone, Copy, Abi)]
pub struct ShopCanTransactEvent {
    /// Byte size of this struct in the sender's ABI.
    pub size: u32,
    pub(crate) mode: u32,
    /// Item id being checked.
    pub item_id: EItemId,
    /// Computed unit price in G.
    pub unit_price: i32,
    pub(crate) default_allowed: u32,
    pub(crate) shop_name_ptr: *const u8,
    pub(crate) shop_name_len: usize,
}

impl ShopCanTransactEvent {
    /// Builds a shop availability query event borrowing `shop_name`.
    ///
    /// # Safety
    /// The returned value must not outlive `shop_name`.
    #[doc(hidden)]
    pub const unsafe fn new(
        mode: ShopMode,
        item_id: EItemId,
        unit_price: i32,
        default_allowed: bool,
        shop_name: &str,
    ) -> Self {
        Self {
            size: size_of::<Self>() as u32,
            mode: mode as u32,
            item_id,
            unit_price,
            default_allowed: default_allowed as u32,
            shop_name_ptr: shop_name.as_ptr(),
            shop_name_len: shop_name.len(),
        }
    }

    /// Shop mode for this availability query.
    pub const fn mode(&self) -> ShopMode {
        ShopMode::from_raw(self.mode)
    }

    /// Whether the built-in check allowed transacting this item before plugin overrides.
    pub const fn default_allowed(&self) -> bool {
        self.default_allowed != 0
    }

    #[doc(hidden)]
    pub fn set_default_allowed(&mut self, allowed: bool) {
        self.default_allowed = u32::from(allowed);
    }

    /// Active shop identifier string, or `""` when empty.
    pub fn shop_name(&self) -> &str {
        // SAFETY: `shop_name_ptr` points to `shop_name_len` valid UTF-8 bytes for this callback.
        unsafe { borrowed_str(self.shop_name_ptr, self.shop_name_len) }
    }
}
