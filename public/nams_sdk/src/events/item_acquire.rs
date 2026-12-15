use std::mem::size_of;

use nierbindings::abi::Abi;
use nierbindings::bindings::cModel::Behavior::BAB::EItemId;

/// Entry path through which an item is being added to player inventory.
#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Abi)]
pub enum ItemAcquireSource {
    /// Standard item acquisition path.
    AcquireItem = 0,
    /// Direct item manager grant.
    DirectInventory = 1,
    /// Direct weapon unlock.
    WeaponDirect = 2,
    /// Direct pod program unlock.
    PodProgramDirect = 3,
    /// Direct plug-in chip grant.
    PluginChipDirect = 4,
}

impl ItemAcquireSource {
    /// Converts a raw source value into an [`ItemAcquireSource`].
    pub const fn from_raw(raw: u32) -> Self {
        match raw {
            1 => Self::DirectInventory,
            2 => Self::WeaponDirect,
            3 => Self::PodProgramDirect,
            4 => Self::PluginChipDirect,
            _ => Self::AcquireItem,
        }
    }
}

/// Item acquisition event handed to `set_on_item_acquire` before inventory is mutated.
#[repr(C)]
#[non_exhaustive]
#[derive(Clone, Copy, Abi)]
pub struct ItemAcquireEvent {
    /// Byte size of this struct in the sender's ABI.
    pub size: u32,
    /// Item being added.
    pub item_id: EItemId,
    /// Positive quantity being added.
    pub quantity: i32,
    pub(crate) source: u32,
    pub(crate) show_notification: u32,
    pub(crate) play_sound: u32,
}

impl ItemAcquireEvent {
    #[doc(hidden)]
    pub const fn new(
        item_id: EItemId,
        quantity: i32,
        source: ItemAcquireSource,
        show_notification: bool,
        play_sound: bool,
    ) -> Self {
        Self {
            size: size_of::<Self>() as u32,
            item_id,
            quantity,
            source: source as u32,
            show_notification: show_notification as u32,
            play_sound: play_sound as u32,
        }
    }

    /// Entry path that triggered this acquisition.
    pub const fn source(&self) -> ItemAcquireSource {
        ItemAcquireSource::from_raw(self.source)
    }

    /// Whether an item acquisition notification was requested.
    pub const fn show_notification(&self) -> bool {
        self.show_notification != 0
    }

    /// Whether a pickup sound was requested.
    pub const fn play_sound(&self) -> bool {
        self.play_sound != 0
    }
}

/// Decision returned from `set_on_item_acquire`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ItemAcquireResult {
    /// Allow the item acquisition unchanged.
    Allow,
    /// Cancel the acquisition without adding the item.
    Cancel,
    /// Grant `item_id` x `quantity` instead.
    Replace { item_id: EItemId, quantity: i32 },
}

/// Wire representation of [`ItemAcquireResult`].
#[repr(C)]
#[derive(Clone, Copy, Abi)]
pub struct ItemAcquireDecision {
    pub size: u32,
    pub action: u32,
    pub replacement_item: EItemId,
    pub replacement_quantity: i32,
}

impl ItemAcquireDecision {
    pub const ACTION_ALLOW: u32 = 0;
    pub const ACTION_CANCEL: u32 = 1;
    pub const ACTION_REPLACE: u32 = 2;

    pub const fn allow() -> Self {
        Self {
            size: size_of::<Self>() as u32,
            action: Self::ACTION_ALLOW,
            replacement_item: EItemId::invalid,
            replacement_quantity: 0,
        }
    }

    pub const fn from_result(result: ItemAcquireResult) -> Self {
        match result {
            ItemAcquireResult::Allow => Self::allow(),
            ItemAcquireResult::Cancel => Self {
                size: size_of::<Self>() as u32,
                action: Self::ACTION_CANCEL,
                replacement_item: EItemId::invalid,
                replacement_quantity: 0,
            },
            ItemAcquireResult::Replace { item_id, quantity } => Self {
                size: size_of::<Self>() as u32,
                action: Self::ACTION_REPLACE,
                replacement_item: item_id,
                replacement_quantity: quantity,
            },
        }
    }

    pub const fn to_result(&self) -> ItemAcquireResult {
        match self.action {
            Self::ACTION_CANCEL => ItemAcquireResult::Cancel,
            Self::ACTION_REPLACE => ItemAcquireResult::Replace {
                item_id: self.replacement_item,
                quantity: self.replacement_quantity,
            },
            _ => ItemAcquireResult::Allow,
        }
    }
}
