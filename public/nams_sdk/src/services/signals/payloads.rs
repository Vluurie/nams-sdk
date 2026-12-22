#![deny(unsafe_op_in_unsafe_fn)]

use std::mem::size_of;

use nierbindings::abi::Abi;
use nierbindings::bindings::UI::Achievement_ALL;
use nierbindings::bindings::app::Enums::Difficulty;
use nierbindings::bindings::hap::CoreLanguage;

use super::{SignalPayload, borrowed_str, signal_hash};

macro_rules! impl_payload {
    ($ty:ty, $schema:literal, $packed_size:expr) => {
        const _: () = assert!(size_of::<$ty>() == $packed_size);

        // SAFETY: `$ty` is `#[repr(C)]`, starts with `pub size: u32`, has no implicit padding, and
        // accepts all-zero bytes for every field.
        unsafe impl SignalPayload for $ty {
            const SCHEMA_HASH: u64 = signal_hash($schema.as_bytes());

            fn payload_size(&self) -> u32 {
                self.size
            }
        }
    };
}

/// Bitmask flags on [`QuestStateSignal::flags`].
pub const QUEST_FLAG_CHANGED: u32 = 1 << 0;
pub const QUEST_FLAG_SUB_QUEST: u32 = 1 << 1;
pub const QUEST_FLAG_INITIALIZED: u32 = 1 << 2;

/// Payload for [`super::QUEST_STATE_CHANGED`].
#[repr(C)]
#[non_exhaustive]
#[derive(Abi)]
pub struct QuestStateSignal {
    pub size: u32,
    pub quest_id: u32,
    pub state: u32,
    pub flags: u32,
    pub(crate) raw_state: *const u8,
    pub(crate) raw_state_len: usize,
}
impl_payload!(
    QuestStateSignal,
    "nams.signal.QuestStateSignal.v1",
    size_of::<u32>() * 4 + size_of::<*const u8>() + size_of::<usize>()
);

impl QuestStateSignal {
    /// Builds a payload borrowing `raw_state`.
    ///
    /// # Safety
    /// The returned value must not outlive `raw_state`.
    #[doc(hidden)]
    pub unsafe fn new(quest_id: u32, state: u32, flags: u32, raw_state: &str) -> Self {
        Self {
            size: size_of::<Self>() as u32,
            quest_id,
            state,
            flags,
            raw_state: raw_state.as_ptr(),
            raw_state_len: raw_state.len(),
        }
    }

    pub fn changed(&self) -> bool {
        (self.flags & QUEST_FLAG_CHANGED) != 0
    }

    pub fn is_sub_quest(&self) -> bool {
        (self.flags & QUEST_FLAG_SUB_QUEST) != 0
    }

    pub fn is_initialized(&self) -> bool {
        (self.flags & QUEST_FLAG_INITIALIZED) != 0
    }

    pub fn raw_state(&self) -> &str {
        // SAFETY: constructed by host or `new` with a valid UTF-8 slice for this callback.
        unsafe { borrowed_str(self.raw_state, self.raw_state_len) }
    }
}

/// Bitmask flags on [`SceneStateSignal::flags`].
pub const SCENE_STATE_FLAG_ACTIVE: u32 = 1 << 0;
pub const SCENE_STATE_FLAG_RESTORE: u32 = 1 << 1;
pub const SCENE_STATE_FLAG_GROUP_CLEAR: u32 = 1 << 2;
pub const SCENE_STATE_FLAG_FULL_CLEAR: u32 = 1 << 3;

/// Payload for [`super::SCENE_STATE_SET`] and [`super::SCENE_STATE_CLEARED`].
#[repr(C)]
#[non_exhaustive]
#[derive(Abi)]
pub struct SceneStateSignal {
    pub size: u32,
    pub name_crc: u32,
    pub combined_crc: u32,
    pub flags: u32,
    pub(crate) name: *const u8,
    pub(crate) name_len: usize,
}
impl_payload!(
    SceneStateSignal,
    "nams.signal.SceneStateSignal.v1",
    size_of::<u32>() * 4 + size_of::<*const u8>() + size_of::<usize>()
);

impl SceneStateSignal {
    /// Builds a payload borrowing `name`.
    ///
    /// # Safety
    /// The returned value must not outlive `name`.
    #[doc(hidden)]
    pub unsafe fn new(name_crc: u32, combined_crc: u32, flags: u32, name: &str) -> Self {
        Self {
            size: size_of::<Self>() as u32,
            name_crc,
            combined_crc,
            flags,
            name: name.as_ptr(),
            name_len: name.len(),
        }
    }

    pub fn active(&self) -> bool {
        (self.flags & SCENE_STATE_FLAG_ACTIVE) != 0
    }

    pub fn is_restore(&self) -> bool {
        (self.flags & SCENE_STATE_FLAG_RESTORE) != 0
    }

    pub fn is_group_clear(&self) -> bool {
        (self.flags & SCENE_STATE_FLAG_GROUP_CLEAR) != 0
    }

    pub fn is_full_clear(&self) -> bool {
        (self.flags & SCENE_STATE_FLAG_FULL_CLEAR) != 0
    }

    pub fn name(&self) -> &str {
        // SAFETY: constructed by host or `new` with a valid UTF-8 slice for this callback.
        unsafe { borrowed_str(self.name, self.name_len) }
    }
}

/// Payload for [`super::SCENARIO_FLAG_CHANGED`].
#[repr(C)]
#[non_exhaustive]
#[derive(Abi)]
pub struct ScenarioFlagSignal {
    pub size: u32,
    pub name_crc: u32,
    pub value: u8,
    pub old_value: u8,
    pub _pad: [u8; 6],
    pub(crate) name: *const u8,
    pub(crate) name_len: usize,
}
impl_payload!(
    ScenarioFlagSignal,
    "nams.signal.ScenarioFlagSignal.v1",
    size_of::<u32>() * 2 + 2 + 6 + size_of::<*const u8>() + size_of::<usize>()
);

impl ScenarioFlagSignal {
    /// Builds a payload borrowing `name`.
    ///
    /// # Safety
    /// The returned value must not outlive `name`.
    #[doc(hidden)]
    pub unsafe fn new(name_crc: u32, old_value: bool, value: bool, name: &str) -> Self {
        Self {
            size: size_of::<Self>() as u32,
            name_crc,
            value: u8::from(value),
            old_value: u8::from(old_value),
            _pad: [0; 6],
            name: name.as_ptr(),
            name_len: name.len(),
        }
    }

    pub fn value(&self) -> bool {
        self.value != 0
    }

    pub fn old_value(&self) -> bool {
        self.old_value != 0
    }

    pub fn name(&self) -> &str {
        // SAFETY: constructed by host or `new` with a valid UTF-8 slice for this callback.
        unsafe { borrowed_str(self.name, self.name_len) }
    }
}

/// Payload for [`super::SCENARIO_VAR_CHANGED`].
#[repr(C)]
#[non_exhaustive]
#[derive(Abi)]
pub struct ScenarioVarSignal {
    pub size: u32,
    pub name_crc: u32,
    pub old_value: i32,
    pub new_value: i32,
    pub(crate) name: *const u8,
    pub(crate) name_len: usize,
}
impl_payload!(
    ScenarioVarSignal,
    "nams.signal.ScenarioVarSignal.v1",
    size_of::<u32>() * 2 + size_of::<i32>() * 2 + size_of::<*const u8>() + size_of::<usize>()
);

impl ScenarioVarSignal {
    /// Builds a payload borrowing `name`.
    ///
    /// # Safety
    /// The returned value must not outlive `name`.
    #[doc(hidden)]
    pub unsafe fn new(name_crc: u32, old_value: i32, new_value: i32, name: &str) -> Self {
        Self {
            size: size_of::<Self>() as u32,
            name_crc,
            old_value,
            new_value,
            name: name.as_ptr(),
            name_len: name.len(),
        }
    }

    pub fn name(&self) -> &str {
        // SAFETY: constructed by host or `new` with a valid UTF-8 slice for this callback.
        unsafe { borrowed_str(self.name, self.name_len) }
    }
}

/// Payload for [`super::HAP_SIGNAL`] and per-name HAP signal subscriptions.
#[repr(C)]
#[non_exhaustive]
#[derive(Abi)]
pub struct HapSignalEvent {
    pub size: u32,
    pub puid_id: u32,
    pub state_crc: u32,
    pub state_value: i32,
    pub(crate) name: *const u8,
    pub(crate) name_len: usize,
}
impl_payload!(
    HapSignalEvent,
    "nams.signal.HapSignalEvent.v1",
    size_of::<u32>() * 3 + size_of::<i32>() + size_of::<*const u8>() + size_of::<usize>()
);

impl HapSignalEvent {
    /// Builds a payload borrowing `name`.
    ///
    /// # Safety
    /// The returned value must not outlive `name`.
    #[doc(hidden)]
    pub unsafe fn new(puid_id: u32, state_crc: u32, state_value: i32, name: &str) -> Self {
        Self {
            size: size_of::<Self>() as u32,
            puid_id,
            state_crc,
            state_value,
            name: name.as_ptr(),
            name_len: name.len(),
        }
    }

    pub fn name(&self) -> &str {
        // SAFETY: constructed by host or `new` with a valid UTF-8 slice for this callback.
        unsafe { borrowed_str(self.name, self.name_len) }
    }
}

/// Payload for [`super::ACCESS_POINT_UNLOCKED`] and [`super::FAST_TRAVEL_STARTED`].
#[repr(C)]
#[non_exhaustive]
#[derive(Abi)]
pub struct AccessPointSignal {
    pub size: u32,
    pub is_first_unlock: u8,
    pub _pad: [u8; 3],
    pub(crate) codename: *const u8,
    pub(crate) codename_len: usize,
}
impl_payload!(
    AccessPointSignal,
    "nams.signal.AccessPointSignal.v1",
    size_of::<u32>() + 1 + 3 + size_of::<*const u8>() + size_of::<usize>()
);

impl AccessPointSignal {
    /// Builds a payload borrowing `codename`.
    ///
    /// # Safety
    /// The returned value must not outlive `codename`.
    #[doc(hidden)]
    pub unsafe fn new(is_first_unlock: bool, codename: &str) -> Self {
        Self {
            size: size_of::<Self>() as u32,
            is_first_unlock: u8::from(is_first_unlock),
            _pad: [0; 3],
            codename: codename.as_ptr(),
            codename_len: codename.len(),
        }
    }

    pub fn is_first_unlock(&self) -> bool {
        self.is_first_unlock != 0
    }

    pub fn codename(&self) -> &str {
        // SAFETY: constructed by host or `new` with a valid UTF-8 slice for this callback.
        unsafe { borrowed_str(self.codename, self.codename_len) }
    }
}

/// Payload for [`super::ENDING_UNLOCKED`].
#[repr(C)]
#[non_exhaustive]
#[derive(Abi)]
pub struct EndingSignal {
    pub size: u32,
    pub flag_bit: u32,
    pub ending_letter: u8,
    pub is_new: u8,
    pub _pad: u16,
}
impl_payload!(
    EndingSignal,
    "nams.signal.EndingSignal.v1",
    size_of::<u32>() * 2 + 2 + size_of::<u16>()
);

impl EndingSignal {
    pub fn new(ending_letter: u8, flag_bit: u32, is_new: bool) -> Self {
        Self {
            size: size_of::<Self>() as u32,
            flag_bit,
            ending_letter,
            is_new: u8::from(is_new),
            _pad: 0,
        }
    }

    pub fn letter(&self) -> char {
        self.ending_letter as char
    }

    pub fn is_new(&self) -> bool {
        self.is_new != 0
    }
}

/// Payload for [`super::ACHIEVEMENT_UNLOCKED`].
#[repr(C)]
#[non_exhaustive]
#[derive(Abi)]
pub struct AchievementSignal {
    pub size: u32,
    pub achievement: Achievement_ALL,
}
impl_payload!(
    AchievementSignal,
    "nams.signal.AchievementSignal.v1",
    size_of::<u32>() + size_of::<Achievement_ALL>()
);

impl AchievementSignal {
    pub fn new(achievement: Achievement_ALL) -> Self {
        Self {
            size: size_of::<Self>() as u32,
            achievement,
        }
    }
}

/// Payload for [`super::NEW_GAME`] and [`super::CONTINUE_GAME`].
#[repr(C)]
#[non_exhaustive]
#[derive(Abi)]
pub struct SessionLaunchSignal {
    pub size: u32,
    pub slot: i32,
    pub difficulty: Difficulty,
    pub is_new_game: u8,
    pub _pad: [u8; 3],
}
impl_payload!(
    SessionLaunchSignal,
    "nams.signal.SessionLaunchSignal.v1",
    size_of::<u32>() + size_of::<i32>() + size_of::<Difficulty>() + 1 + 3
);

impl SessionLaunchSignal {
    pub fn new(slot: i32, difficulty: Difficulty, is_new_game: bool) -> Self {
        Self {
            size: size_of::<Self>() as u32,
            slot,
            difficulty,
            is_new_game: u8::from(is_new_game),
            _pad: [0; 3],
        }
    }

    pub fn is_new_game(&self) -> bool {
        self.is_new_game != 0
    }
}

/// Payload for [`super::BACK_TO_TITLE`].
#[repr(C)]
#[non_exhaustive]
#[derive(Abi)]
pub struct BackToTitleSignal {
    pub size: u32,
    pub from_gameplay: u8,
    pub _pad: [u8; 3],
}
impl_payload!(
    BackToTitleSignal,
    "nams.signal.BackToTitleSignal.v1",
    size_of::<u32>() + 1 + 3
);

impl BackToTitleSignal {
    pub fn new(from_gameplay: bool) -> Self {
        Self {
            size: size_of::<Self>() as u32,
            from_gameplay: u8::from(from_gameplay),
            _pad: [0; 3],
        }
    }

    pub fn from_gameplay(&self) -> bool {
        self.from_gameplay != 0
    }
}

/// Payload for [`super::SAVE_DELETED`].
#[repr(C)]
#[non_exhaustive]
#[derive(Abi)]
pub struct SaveSlotSignal {
    pub size: u32,
    pub slot: i32,
}
impl_payload!(
    SaveSlotSignal,
    "nams.signal.SaveSlotSignal.v1",
    size_of::<u32>() + size_of::<i32>()
);

impl SaveSlotSignal {
    pub fn new(slot: i32) -> Self {
        Self {
            size: size_of::<Self>() as u32,
            slot,
        }
    }
}

/// Pause category codes on [`PauseSignal::kind`].
pub const PAUSE_KIND_UNKNOWN: u32 = 0;
pub const PAUSE_KIND_MAIN_MENU: u32 = 1;
pub const PAUSE_KIND_EVENT: u32 = 2;
pub const PAUSE_KIND_HACKING: u32 = 3;
pub const PAUSE_KIND_SHORTCUT: u32 = 4;
pub const PAUSE_KIND_CORPSE: u32 = 5;
pub const PAUSE_KIND_MOD_MENU: u32 = 6;

/// Payload for [`super::PAUSE_CHANGED`].
#[repr(C)]
#[non_exhaustive]
#[derive(Abi)]
pub struct PauseSignal {
    pub size: u32,
    pub kind: u32,
    pub paused: u8,
    pub _pad: [u8; 3],
}
impl_payload!(
    PauseSignal,
    "nams.signal.PauseSignal.v1",
    size_of::<u32>() * 2 + 1 + 3
);

impl PauseSignal {
    pub fn new(paused: bool, kind: u32) -> Self {
        Self {
            size: size_of::<Self>() as u32,
            kind,
            paused: u8::from(paused),
            _pad: [0; 3],
        }
    }

    pub fn paused(&self) -> bool {
        self.paused != 0
    }
}

/// Payload for [`super::DIFFICULTY_CHANGED`].
#[repr(C)]
#[non_exhaustive]
#[derive(Abi)]
pub struct DifficultyChangedSignal {
    pub size: u32,
    pub old_difficulty: Difficulty,
    pub new_difficulty: Difficulty,
}
impl_payload!(
    DifficultyChangedSignal,
    "nams.signal.DifficultyChangedSignal.v1",
    size_of::<u32>() + size_of::<Difficulty>() * 2
);

impl DifficultyChangedSignal {
    pub fn new(old_difficulty: Difficulty, new_difficulty: Difficulty) -> Self {
        Self {
            size: size_of::<Self>() as u32,
            old_difficulty,
            new_difficulty,
        }
    }
}

/// Payload for [`super::SHOP_STOCK_LOADED`].
#[repr(C)]
#[non_exhaustive]
#[derive(Abi)]
pub struct ShopStockSignal {
    pub size: u32,
    pub _pad: u32,
    pub(crate) shop_name: *const u8,
    pub(crate) shop_name_len: usize,
    pub(crate) state_name: *const u8,
    pub(crate) state_name_len: usize,
}
impl_payload!(
    ShopStockSignal,
    "nams.signal.ShopStockSignal.v1",
    size_of::<u32>() * 2 + (size_of::<*const u8>() + size_of::<usize>()) * 2
);

impl ShopStockSignal {
    /// Builds a payload borrowing `shop_name` and `state_name`.
    ///
    /// # Safety
    /// The returned value must not outlive `shop_name` or `state_name`.
    #[doc(hidden)]
    pub unsafe fn new(shop_name: &str, state_name: &str) -> Self {
        Self {
            size: size_of::<Self>() as u32,
            _pad: 0,
            shop_name: shop_name.as_ptr(),
            shop_name_len: shop_name.len(),
            state_name: state_name.as_ptr(),
            state_name_len: state_name.len(),
        }
    }

    pub fn shop_name(&self) -> &str {
        // SAFETY: constructed by host or `new` with a valid UTF-8 slice for this callback.
        unsafe { borrowed_str(self.shop_name, self.shop_name_len) }
    }

    pub fn state_name(&self) -> &str {
        // SAFETY: constructed by host or `new` with a valid UTF-8 slice for this callback.
        unsafe { borrowed_str(self.state_name, self.state_name_len) }
    }
}

/// Payload for [`super::LANGUAGE_CHANGED`].
#[repr(C)]
#[non_exhaustive]
#[derive(Abi)]
pub struct LanguageChangedSignal {
    pub size: u32,
    pub old_language: CoreLanguage,
    pub new_language: CoreLanguage,
}
impl_payload!(
    LanguageChangedSignal,
    "nams.signal.LanguageChangedSignal.v1",
    size_of::<u32>() + size_of::<CoreLanguage>() * 2
);

impl LanguageChangedSignal {
    pub fn new(old_language: CoreLanguage, new_language: CoreLanguage) -> Self {
        Self {
            size: size_of::<Self>() as u32,
            old_language,
            new_language,
        }
    }
}
