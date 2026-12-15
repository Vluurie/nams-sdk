use std::mem::size_of;

use nierbindings::abi::Abi;

/// Source of a player currency (G) change.
#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Abi)]
pub enum MoneyChangeSource {
    /// Direct currency adjustment.
    Direct = 0,
    /// World pickup or drop collection.
    Pickup = 1,
    /// Quest completion reward.
    QuestReward = 2,
    /// Selling collected archives.
    ArchiveSell = 3,
    /// Shop transaction.
    Shop = 4,
    /// Container or box drop reward.
    BoxDrop = 5,
}

impl MoneyChangeSource {
    /// Converts a raw source discriminant into a [`MoneyChangeSource`].
    pub const fn from_raw(raw: u32) -> Self {
        match raw {
            1 => Self::Pickup,
            2 => Self::QuestReward,
            3 => Self::ArchiveSell,
            4 => Self::Shop,
            5 => Self::BoxDrop,
            _ => Self::Direct,
        }
    }
}

/// Currency delta handed to `set_on_money_change`; returning `0` cancels the change.
#[repr(C)]
#[non_exhaustive]
#[derive(Clone, Copy, Abi)]
pub struct MoneyChangeEvent {
    /// Byte size of this struct in the sender's ABI.
    pub size: u32,
    /// Proposed signed change in G (positive for gain, negative for spend).
    pub delta: i32,
    /// Player currency balance before this change.
    pub current_money: i32,
    pub(crate) source: u32,
}

impl MoneyChangeEvent {
    #[doc(hidden)]
    pub const fn new(delta: i32, current_money: i32, source: MoneyChangeSource) -> Self {
        Self {
            size: size_of::<Self>() as u32,
            delta,
            current_money,
            source: source as u32,
        }
    }

    /// Source that initiated this currency change.
    pub const fn source(&self) -> MoneyChangeSource {
        MoneyChangeSource::from_raw(self.source)
    }
}

/// Experience gain handed to `set_on_exp_modify`; returning `<= 0` cancels the gain.
#[repr(C)]
#[non_exhaustive]
#[derive(Clone, Copy, Abi)]
pub struct ExpModifyEvent {
    /// Byte size of this struct in the sender's ABI.
    pub size: u32,
    /// Proposed positive experience points to add.
    pub amount: i32,
    pub(crate) is_quest_reward: u32,
}

impl ExpModifyEvent {
    #[doc(hidden)]
    pub const fn new(amount: i32, is_quest_reward: bool) -> Self {
        Self {
            size: size_of::<Self>() as u32,
            amount,
            is_quest_reward: is_quest_reward as u32,
        }
    }

    /// Whether this experience gain came from a quest reward.
    pub const fn is_quest_reward(&self) -> bool {
        self.is_quest_reward != 0
    }
}
