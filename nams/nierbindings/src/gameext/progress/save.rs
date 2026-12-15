//! Token-scoped save data, game data, and graphics configuration views.

#![deny(unsafe_op_in_unsafe_fn)]

use std::fs;
use std::marker::PhantomData;
use std::mem::offset_of;
use std::path::PathBuf;
use std::ptr::NonNull;

use crate::bindings::BOOL;
use crate::bindings::GameGlobals;
use crate::bindings::Hw::Graphics::GraphicsConfig;
use crate::bindings::Hw::SaveData::{
    BodyData, BuddyCombatStyle, ColosseumRecord, ControllerKeybinds, EKeyboardAction, EPodProgram,
    EWeapon, LastPlayedAt, PlayerCharacterType, PlayerData, SaveData, SaveDataPhase,
    SaveDataPhaseFlags, SaveSlot, SaveSlotHeaders, SaveSlotSummary, Settings, SettingsExt,
    UnkwnSaveData1,
};
use crate::bindings::Math::cVec4;
use crate::bindings::app::Enums::{Difficulty, WindowMode, eObj};
use crate::bindings::app::QuestManager::QuestStateValue;
use crate::bindings::cModel::Behavior::BAB::EItemId;
use crate::bindings::cModel::Behavior::BAB::Player::ActiveSkillSaveSlot;
use crate::bindings::cModel::CharaterController::InputIndex;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    GetCurSlotId, GetNieRSavePath, IsSaveLoadBusy, LoadFileToMemory, RequestSlotRewrite,
    SaveData_ctor, SetGameDifficulity,
};
use crate::bindings::hap::CoreLanguage;
use crate::gameext::runtime::stringext::CWcharArrayExt;
use crate::gameext::threads::{CanTouchEntities, Scene};
use crate::{CCharArrayExt, c_char, game_globals, wchar_t};

const SLOT_FILE_HEADER: usize = 0xc;
const SAVE_SIGNATURE: u16 = 0x5954;
const SAVE_VERSION_MASK: u16 = 0xff00;
const SAVE_VERSION_MAJOR: u16 = 0x0900;
const CHIP_ITEM_ID_BASE: u32 = 0xbb9;

fn msb_bit_get(words: &[u32], bit: usize) -> bool {
    words
        .get(bit >> 5)
        .is_some_and(|word| (word & (0x8000_0000u32 >> (bit & 31))) != 0)
}

fn msb_bit_set(words: &mut [u32], bit: usize, value: bool) -> bool {
    let Some(word) = words.get_mut(bit >> 5) else {
        return false;
    };
    let mask = 0x8000_0000u32 >> (bit & 31);
    if value {
        *word |= mask;
    } else {
        *word &= !mask;
    }
    true
}

fn lsb_byte_bit_get(bytes: &[u8], bit: usize) -> bool {
    bytes
        .get(bit >> 3)
        .is_some_and(|byte| (byte & (1u8 << (bit & 7))) != 0)
}

fn lsb_byte_bit_set(bytes: &mut [u8], bit: usize, value: bool) -> bool {
    let Some(byte) = bytes.get_mut(bit >> 3) else {
        return false;
    };
    let mask = 1u8 << (bit & 7);
    if value {
        *byte |= mask;
    } else {
        *byte &= !mask;
    }
    true
}

fn slot_file(save_slot_id: SaveSlot) -> Option<PathBuf> {
    let mut dir = [0 as c_char; 0x104];
    // SAFETY: `dir` has capacity 0x104 bytes matching the length argument.
    if !unsafe { GetNieRSavePath(dir.as_mut_ptr().cast(), 0x104) }.get() {
        return None;
    }
    let slot = u32::from(save_slot_id);
    Some(PathBuf::from(format!(
        "{}SlotData_{slot}.dat",
        dir.to_string_acp()
    )))
}

fn read_validated_slot_bytes(save_slot_id: SaveSlot) -> Option<Vec<u8>> {
    let file = fs::read(slot_file(save_slot_id)?).ok()?;
    let save = file.get(SLOT_FILE_HEADER..SLOT_FILE_HEADER + size_of::<SaveData>())?;
    let signature = u16::from_le_bytes([save[0], save[1]]);
    let version = u16::from_le_bytes([save[2], save[3]]);
    if signature != SAVE_SIGNATURE || (version & SAVE_VERSION_MASK) != SAVE_VERSION_MAJOR {
        return None;
    }
    Some(file)
}

fn summary_to_snapshot(summary: &SaveSlotSummary) -> SaveSlotSummarySnapshot {
    SaveSlotSummarySnapshot {
        last_played_at: summary.last_played_at,
        played_time_seconds: summary.playedTime_seconds,
        chapter: summary.chapter,
        endings_mask: summary.endings,
        name: summary.name.to_string_lossy(),
        flags: summary.flags,
        occupied: summary.name[0] != wchar_t::TERMINATOR
            || summary.playedTime_seconds != 0
            || summary.chapter != 0,
    }
}

/// Owned snapshot of a save slot summary header.
#[derive(Clone, Debug)]
pub struct SaveSlotSummarySnapshot {
    pub last_played_at: LastPlayedAt,
    pub played_time_seconds: u64,
    pub chapter: i32,
    pub endings_mask: u32,
    pub name: String,
    pub flags: u32,
    pub occupied: bool,
}

/// Currently loaded save data in memory.
pub fn save_data() -> &'static mut SaveData {
    &mut game_globals().CURRENT_LOADED_SAVEDATA
}

/// Loads a save slot from disk into memory, returning `false` if the save device is absent.
pub fn load_save_data(save_slot_id: SaveSlot) -> bool {
    // SAFETY: save device global pointer is null when uninitialized or valid for the process.
    let Some(device) = (unsafe { game_globals().DAT_SAVE_DATA_DEVICE.as_mut() }) else {
        return false;
    };
    *game_globals().g_nRequestedSaveSlot = i32::from(save_slot_id);
    device.base.operation_type = 0;
    // SAFETY: save device is initialized and requested slot has been set.
    unsafe { LoadFileToMemory() };
    true
}

/// Save slot whose file was modified most recently, or `None` if no slot file exists.
pub fn latest_slot() -> Option<SaveSlot> {
    SaveSlot::MEMBERS
        .into_iter()
        .filter_map(|slot| {
            let written = fs::metadata(slot_file(slot)?).ok()?.modified().ok()?;
            Some((written, slot))
        })
        .max_by_key(|(written, _)| *written)
        .map(|(_, slot)| slot)
}

/// Reads the settings block from a slot file on disk without mutating in-memory state.
pub fn slot_settings(save_slot_id: SaveSlot) -> Option<SettingsExt> {
    let file = read_validated_slot_bytes(save_slot_id)?;
    let save = &file[SLOT_FILE_HEADER..SLOT_FILE_HEADER + size_of::<SaveData>()];
    let settings = &save[offset_of!(SaveData, settings_ext)..];
    // SAFETY: `settings` points within a full `SaveData` buffer at the `SettingsExt` field offset.
    Some(unsafe { settings.as_ptr().cast::<SettingsExt>().read_unaligned() })
}

/// Reads a snapshot of the slot summary header from a slot file on disk.
pub fn slot_file_summary(save_slot_id: SaveSlot) -> Option<SaveSlotSummarySnapshot> {
    let file = read_validated_slot_bytes(save_slot_id)?;
    let save = &file[SLOT_FILE_HEADER..SLOT_FILE_HEADER + size_of::<SaveData>()];
    let summary = &save[offset_of!(SaveData, last_played_at)..];
    // SAFETY: `summary` points within a full `SaveData` buffer matching `SaveSlotSummary` layout.
    let raw = unsafe { summary.as_ptr().cast::<SaveSlotSummary>().read_unaligned() };
    Some(summary_to_snapshot(&raw))
}

/// Resets the loaded save data in memory to a freshly constructed state.
pub fn reset_save_data() {
    // SAFETY: `CURRENT_LOADED_SAVEDATA` points to the live `SaveData` instance.
    unsafe { SaveData_ctor(game_globals().CURRENT_LOADED_SAVEDATA.as_ptr()) };
}

/// Currently active save slot, or `None` when no slot is selected.
#[allow(deprecated)]
pub fn current_slot() -> Option<SaveSlot> {
    // SAFETY: `GetCurSlotId` reads global save state with no preconditions.
    let slot = unsafe { GetCurSlotId() };
    (i32::from(slot) >= 0).then_some(slot)
}

/// Requests that the save device rewrite the loaded save to its current slot.
#[allow(deprecated)]
pub fn request_slot_rewrite() {
    // SAFETY: `RequestSlotRewrite` sets the pending rewrite flag in global save state.
    unsafe { RequestSlotRewrite() };
}

/// Whether save or load I/O is currently in progress.
#[allow(deprecated)]
pub fn is_save_load_busy() -> bool {
    // SAFETY: `IsSaveLoadBusy` reads static save-state globals with no preconditions.
    unsafe { IsSaveLoadBusy() }
}

/// Sets the active combat difficulty on the current save.
#[allow(deprecated)]
pub fn set_game_difficulty(_scene: &mut Scene<'_>, difficulty: Difficulty) {
    // SAFETY: `&mut Scene` serializes writes to the active save settings.
    unsafe { SetGameDifficulity(difficulty) };
}

impl UnkwnSaveData1 {
    /// Whether a progress or ending unlock flag bit is set.
    pub fn has_progress_flag(&self, bit: usize) -> bool {
        msb_bit_get(&self.progress_and_ending_flags, bit)
    }
}

/// Read view of the loaded save data, valid while the token is borrowed.
#[derive(Clone, Copy)]
pub struct SaveDataRef<'t> {
    ptr: NonNull<SaveData>,
    _token: PhantomData<(&'t (), *const ())>,
}

impl<'t> SaveDataRef<'t> {
    /// Borrows the loaded save data for read-only inspection.
    pub fn of(_token: &'t impl CanTouchEntities) -> Self {
        // SAFETY: `GameGlobals::ptr()` is initialized and `_token` prevents concurrent scene writes.
        let ptr = unsafe {
            NonNull::new_unchecked((*GameGlobals::ptr()).CURRENT_LOADED_SAVEDATA.as_ptr())
        };
        Self {
            ptr,
            _token: PhantomData,
        }
    }

    fn data(self) -> &'t SaveData {
        // SAFETY: `self.ptr` points to live save data for `'t`.
        unsafe { self.ptr.as_ref() }
    }

    /// Read view of player progression, cosmetics, pod, and encyclopedia flags.
    pub fn player(self) -> SavePlayerRef<'t> {
        SavePlayerRef {
            ptr: NonNull::from(&self.data().player_data),
            _token: PhantomData,
        }
    }

    /// Read view of network, corpse body, tutorial, radar, and colosseum save fields.
    pub fn extras(self) -> SaveExtrasRef<'t> {
        SaveExtrasRef {
            ptr: NonNull::from(&self.data().unkwnsave1),
            _token: PhantomData,
        }
    }

    /// Read view of saved phase, transporter, spawn transform, and area progress flags.
    pub fn phase(self) -> SavePhaseRef<'t> {
        SavePhaseRef {
            ptr: NonNull::from(&self.data().savePhaseData),
            _token: PhantomData,
        }
    }

    /// Read view of active gameplay, camera, and audio settings.
    pub fn settings(self) -> SaveSettingsRef<'t> {
        SaveSettingsRef {
            ptr: NonNull::from(&self.data().settings_ext.settings),
            _token: PhantomData,
        }
    }

    /// Read view of backup settings captured during Bunker wakeup setup.
    pub fn wakeup_saved_settings(self) -> SaveSettingsRef<'t> {
        SaveSettingsRef {
            ptr: NonNull::from(&self.data().settings_ext.wakeup_saved_settings),
            _token: PhantomData,
        }
    }

    /// Read view of the controller button-to-input mapping table.
    pub fn controller_keybinds(self) -> SaveKeybindsRef<'t> {
        SaveKeybindsRef {
            ptr: NonNull::from(&self.data().settings_ext.controller_keybinds),
            _token: PhantomData,
        }
    }

    /// Save file format signature.
    pub fn signature(self) -> u16 {
        self.data().sig
    }

    /// Save file format version.
    pub fn version(self) -> u16 {
        self.data().version
    }

    /// Save timestamp in minutes since 2016-01-01 00:00.
    pub fn save_timestamp_minutes(self) -> u32 {
        self.data().save_timestamp_minutes
    }

    /// Calendar date when this save was last written.
    pub fn last_played_at(self) -> LastPlayedAt {
        self.data().last_played_at
    }

    /// Total elapsed playtime in seconds.
    pub fn played_time_seconds(self) -> u64 {
        self.data().playedTime_seconds
    }

    /// Last recorded chapter index, or negative when unset.
    pub fn chapter(self) -> i32 {
        self.data().chapter
    }

    /// Bitmask of completed endings recorded in the save header.
    pub fn endings_mask(self) -> u32 {
        self.data().endings
    }

    /// Whether the given ending bit index is set in the save header.
    pub fn has_ending_bit(self, bit: u32) -> bool {
        bit < 32 && (self.data().endings & (1u32 << bit)) != 0
    }

    /// Player-chosen save slot name decoded from UTF-16.
    pub fn name(self) -> String {
        self.data().name.to_string_lossy()
    }

    /// Header flags describing route state and area transfer state.
    pub fn slot_flags(self) -> u32 {
        self.data().slot_flags
    }

    /// Whether a given header flag bit is set.
    pub fn has_slot_flag(self, bit: u32) -> bool {
        bit < 32 && (self.data().slot_flags & (1u32 << bit)) != 0
    }

    /// Serialized HAP state text buffer stored in the save.
    pub fn hap_state_text(self) -> &'t str {
        self.data().pHapStateText.to_str().unwrap_or("")
    }

    /// Recorded Bunker wakeup setup input events.
    pub fn wakeup_input_records(self) -> &'t [u32; 256] {
        &self.data().wakeup_input_records
    }

    /// Accumulated 9S shortsless playtime counter in seconds.
    pub fn shortsless_playtime_9s(self) -> f32 {
        self.data().m_shortsless_playtime_9S
    }

    /// Cumulative animal riding distance for trophy progress.
    pub fn cumulative_riding_distance(self) -> f32 {
        self.data().m_cumulativeRidingDistance
    }

    /// Trophy fish caught bitmask words.
    pub fn trophy_fish_bitmask(self) -> [u32; 2] {
        self.data().m_fishCaughtBitmask
    }

    /// Whether a trophy fish bit index is marked caught.
    pub fn is_trophy_fish_caught(self, index: usize) -> bool {
        msb_bit_get(&self.data().m_fishCaughtBitmask, index)
    }

    /// Key table index bound to a keyboard action, or `None` if out of range.
    pub fn keyboard_key_slot(self, action: EKeyboardAction) -> Option<i32> {
        self.data()
            .pKeyboard_action_to_key_slot
            .get(usize::from(action))
            .copied()
    }

    /// Selected controller keybind preset index.
    pub fn controller_keybind_preset(self) -> i32 {
        self.data().m_iControllerKeybindPreset
    }
}

/// Write view of the loaded save data, valid while the token is borrowed exclusively.
pub struct SaveDataMut<'t> {
    ptr: NonNull<SaveData>,
    _token: PhantomData<(&'t mut (), *const ())>,
}

impl<'t> SaveDataMut<'t> {
    /// Borrows the loaded save data for exclusive mutation.
    pub fn of(_token: &'t mut impl CanTouchEntities) -> Self {
        // SAFETY: `GameGlobals::ptr()` is initialized and `_token` guarantees exclusive access.
        let ptr = unsafe {
            NonNull::new_unchecked((*GameGlobals::ptr()).CURRENT_LOADED_SAVEDATA.as_ptr())
        };
        Self {
            ptr,
            _token: PhantomData,
        }
    }

    fn data_mut(&mut self) -> &mut SaveData {
        // SAFETY: `&mut self` guarantees exclusive access to live save data for `'t`.
        unsafe { self.ptr.as_mut() }
    }

    /// A read view that cannot outlive this write view.
    pub fn as_ref(&self) -> SaveDataRef<'_> {
        SaveDataRef {
            ptr: self.ptr,
            _token: PhantomData,
        }
    }

    /// Read view of player progression, cosmetics, pod, and encyclopedia flags.
    pub fn player(&self) -> SavePlayerRef<'_> {
        self.as_ref().player()
    }

    /// Write view of player progression, cosmetics, pod, and encyclopedia flags.
    pub fn player_mut(&mut self) -> SavePlayerMut<'_> {
        SavePlayerMut {
            ptr: NonNull::from(&mut self.data_mut().player_data),
            _token: PhantomData,
        }
    }

    /// Read view of network, corpse body, tutorial, radar, and colosseum save fields.
    pub fn extras(&self) -> SaveExtrasRef<'_> {
        self.as_ref().extras()
    }

    /// Write view of network, corpse body, tutorial, radar, and colosseum save fields.
    pub fn extras_mut(&mut self) -> SaveExtrasMut<'_> {
        SaveExtrasMut {
            ptr: NonNull::from(&mut self.data_mut().unkwnsave1),
            _token: PhantomData,
        }
    }

    /// Read view of saved phase, transporter, spawn transform, and area progress flags.
    pub fn phase(&self) -> SavePhaseRef<'_> {
        self.as_ref().phase()
    }

    /// Write view of saved phase, transporter, spawn transform, and area progress flags.
    pub fn phase_mut(&mut self) -> SavePhaseMut<'_> {
        SavePhaseMut {
            ptr: NonNull::from(&mut self.data_mut().savePhaseData),
            _token: PhantomData,
        }
    }

    /// Read view of active gameplay, camera, and audio settings.
    pub fn settings(&self) -> SaveSettingsRef<'_> {
        self.as_ref().settings()
    }

    /// Write view of active gameplay, camera, and audio settings.
    pub fn settings_mut(&mut self) -> SaveSettingsMut<'_> {
        SaveSettingsMut {
            ptr: NonNull::from(&mut self.data_mut().settings_ext.settings),
            _token: PhantomData,
        }
    }

    /// Read view of backup settings captured during Bunker wakeup setup.
    pub fn wakeup_saved_settings(&self) -> SaveSettingsRef<'_> {
        self.as_ref().wakeup_saved_settings()
    }

    /// Write view of backup settings captured during Bunker wakeup setup.
    pub fn wakeup_saved_settings_mut(&mut self) -> SaveSettingsMut<'_> {
        SaveSettingsMut {
            ptr: NonNull::from(&mut self.data_mut().settings_ext.wakeup_saved_settings),
            _token: PhantomData,
        }
    }

    /// Read view of the controller button-to-input mapping table.
    pub fn controller_keybinds(&self) -> SaveKeybindsRef<'_> {
        self.as_ref().controller_keybinds()
    }

    /// Write view of the controller button-to-input mapping table.
    pub fn controller_keybinds_mut(&mut self) -> SaveKeybindsMut<'_> {
        SaveKeybindsMut {
            ptr: NonNull::from(&mut self.data_mut().settings_ext.controller_keybinds),
            _token: PhantomData,
        }
    }

    /// Loads `slot` from disk into memory, returning `false` if the save device is absent.
    pub fn load_slot(&mut self, slot: SaveSlot) -> bool {
        load_save_data(slot)
    }

    /// Resets the loaded save data in memory to a freshly constructed state.
    pub fn reset(&mut self) {
        reset_save_data();
    }

    /// Requests that the save device rewrite the loaded save to its current slot.
    pub fn request_rewrite(&mut self) {
        request_slot_rewrite();
    }

    /// Sets the save timestamp in minutes since 2016-01-01 00:00.
    pub fn set_save_timestamp_minutes(&mut self, minutes: u32) {
        self.data_mut().save_timestamp_minutes = minutes;
    }

    /// Sets the calendar date when this save was last written.
    pub fn set_last_played_at(&mut self, date: LastPlayedAt) {
        self.data_mut().last_played_at = date;
    }

    /// Sets the total elapsed playtime in seconds.
    pub fn set_played_time_seconds(&mut self, seconds: u64) {
        self.data_mut().playedTime_seconds = seconds;
    }

    /// Sets the recorded chapter index.
    pub fn set_chapter(&mut self, chapter: i32) {
        self.data_mut().chapter = chapter;
    }

    /// Sets the completed endings bitmask in the save header.
    pub fn set_endings_mask(&mut self, mask: u32) {
        self.data_mut().endings = mask;
    }

    /// Sets or clears a single ending bit index in the save header.
    pub fn set_ending_bit(&mut self, bit: u32, unlocked: bool) {
        if bit >= 32 {
            return;
        }
        let mask = 1u32 << bit;
        if unlocked {
            self.data_mut().endings |= mask;
        } else {
            self.data_mut().endings &= !mask;
        }
    }

    /// Writes the player-chosen save slot name as null-terminated UTF-16.
    pub fn set_name(&mut self, name: &str) {
        self.data_mut().name.set_from_str(name);
    }

    /// Sets the header flags word.
    pub fn set_slot_flags(&mut self, flags: u32) {
        self.data_mut().slot_flags = flags;
    }

    /// Sets or clears a single header flag bit.
    pub fn set_slot_flag(&mut self, bit: u32, enabled: bool) {
        if bit >= 32 {
            return;
        }
        let mask = 1u32 << bit;
        if enabled {
            self.data_mut().slot_flags |= mask;
        } else {
            self.data_mut().slot_flags &= !mask;
        }
    }

    /// Mutable recorded Bunker wakeup setup input events.
    pub fn wakeup_input_records_mut(&mut self) -> &mut [u32; 256] {
        &mut self.data_mut().wakeup_input_records
    }

    /// Sets the accumulated 9S shortsless playtime counter in seconds.
    pub fn set_shortsless_playtime_9s(&mut self, seconds: f32) {
        self.data_mut().m_shortsless_playtime_9S = seconds;
    }

    /// Sets the cumulative animal riding distance.
    pub fn set_cumulative_riding_distance(&mut self, distance: f32) {
        self.data_mut().m_cumulativeRidingDistance = distance;
    }

    /// Replaces the trophy fish caught bitmask words.
    pub fn set_trophy_fish_bitmask(&mut self, mask: [u32; 2]) {
        self.data_mut().m_fishCaughtBitmask = mask;
    }

    /// Marks or unmarks a trophy fish bit index.
    pub fn set_trophy_fish_caught(&mut self, index: usize, caught: bool) -> bool {
        msb_bit_set(&mut self.data_mut().m_fishCaughtBitmask, index, caught)
    }

    /// Binds a keyboard action to a key table index, returning `false` if out of range.
    pub fn set_keyboard_key_slot(&mut self, action: EKeyboardAction, key_slot: i32) -> bool {
        let Some(entry) = self
            .data_mut()
            .pKeyboard_action_to_key_slot
            .get_mut(usize::from(action))
        else {
            return false;
        };
        *entry = key_slot;
        true
    }

    /// Sets the selected controller keybind preset index.
    pub fn set_controller_keybind_preset(&mut self, preset: i32) {
        self.data_mut().m_iControllerKeybindPreset = preset;
    }
}

/// Read view of player save progression, cosmetics, pod, and encyclopedia flags.
#[derive(Clone, Copy)]
pub struct SavePlayerRef<'t> {
    ptr: NonNull<PlayerData>,
    _token: PhantomData<(&'t (), *const ())>,
}

impl<'t> SavePlayerRef<'t> {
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
    fn data_mut(&mut self) -> &mut PlayerData {
        // SAFETY: `&mut self` guarantees exclusive access to live `PlayerData` for `'t`.
        unsafe { self.ptr.as_mut() }
    }

    /// A read view that cannot outlive this write view.
    pub fn as_ref(&self) -> SavePlayerRef<'_> {
        SavePlayerRef {
            ptr: self.ptr,
            _token: PhantomData,
        }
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

/// Read view of network, corpse body, tutorial, radar, and colosseum save data.
#[derive(Clone, Copy)]
pub struct SaveExtrasRef<'t> {
    ptr: NonNull<UnkwnSaveData1>,
    _token: PhantomData<(&'t (), *const ())>,
}

impl<'t> SaveExtrasRef<'t> {
    fn data(self) -> &'t UnkwnSaveData1 {
        // SAFETY: `self.ptr` points to live `UnkwnSaveData1` for `'t`.
        unsafe { self.ptr.as_ref() }
    }

    /// Whether the network connectivity prompt has been answered.
    pub fn network_setting_chosen(self) -> bool {
        self.data().network_setting_chosen
    }

    /// Whether online network features are enabled on this save.
    pub fn network_enabled(self) -> bool {
        self.data().network_enabled
    }

    /// Whether the player currently has an unrecovered body in the world.
    pub fn has_own_body(self) -> bool {
        self.data().has_own_body
    }

    /// Read view of the saved player corpse body record.
    pub fn own_body(self) -> SaveBodyRef<'t> {
        SaveBodyRef {
            ptr: NonNull::from(&self.data().own_body),
            _token: PhantomData,
        }
    }

    /// Saved identifier of the player's own body.
    pub fn own_body_id(self) -> i32 {
        self.data().own_body_id
    }

    /// Selected death message composition mode.
    pub fn die_message_mode(self) -> i8 {
        self.data().die_message_mode
    }

    /// Selected death message phrase identifiers.
    pub fn die_message_ids(self) -> [i32; 3] {
        self.data().die_message_ids
    }

    /// Active objective purpose index, or negative when unset.
    pub fn purpose_index(self) -> i32 {
        self.data().purposeIdx
    }

    /// Hijacked machine object identifiers recorded for the Forest Colosseum.
    pub fn hacked_machine_obj_ids(self) -> &'t [eObj; 32] {
        &self.data().hacked_machine_obj_ids
    }

    /// Maximum hijacked machine levels recorded for the Forest Colosseum.
    pub fn hacked_machine_max_levels(self) -> &'t [i32; 32] {
        &self.data().hacked_machine_max_levels
    }

    /// Hijacked machine set-type bitmasks recorded for the Forest Colosseum.
    pub fn hacked_machine_set_type_masks(self) -> &'t [u32; 32] {
        &self.data().hacked_machine_set_type_masks
    }

    /// Whether a tutorial bit index is unlocked.
    pub fn is_tutorial_unlocked(self, bit: usize) -> bool {
        msb_bit_get(&self.data().tutorial_unlocked_flags, bit)
    }

    /// Whether a tutorial popup dialog bit index has been shown.
    pub fn is_tutorial_dialog_seen(self, bit: usize) -> bool {
        msb_bit_get(&self.data().tutorial_dialog_seen_flags, bit)
    }

    /// Whether a progress or ending unlock flag bit is set.
    pub fn has_progress_flag(self, bit: usize) -> bool {
        self.data().has_progress_flag(bit)
    }

    /// Whether a radar map area bit index is unlocked.
    pub fn is_radar_map_area_unlocked(self, area: usize) -> bool {
        msb_bit_get(&[self.data().unlocked_radar_map_areas], area)
    }

    /// Colosseum best record for an arena and difficulty index.
    pub fn colosseum_record(self, arena: usize, difficulty: usize) -> Option<&'t ColosseumRecord> {
        self.data().colosseum_records.get(arena)?.get(difficulty)
    }
}

/// Write view of network, corpse body, tutorial, radar, and colosseum save data.
pub struct SaveExtrasMut<'t> {
    ptr: NonNull<UnkwnSaveData1>,
    _token: PhantomData<(&'t mut (), *const ())>,
}

impl<'t> SaveExtrasMut<'t> {
    fn data_mut(&mut self) -> &mut UnkwnSaveData1 {
        // SAFETY: `&mut self` guarantees exclusive access to live `UnkwnSaveData1` for `'t`.
        unsafe { self.ptr.as_mut() }
    }

    /// A read view that cannot outlive this write view.
    pub fn as_ref(&self) -> SaveExtrasRef<'_> {
        SaveExtrasRef {
            ptr: self.ptr,
            _token: PhantomData,
        }
    }

    /// Read view of the saved player corpse body record.
    pub fn own_body(&self) -> SaveBodyRef<'_> {
        self.as_ref().own_body()
    }

    /// Write view of the saved player corpse body record.
    pub fn own_body_mut(&mut self) -> SaveBodyMut<'_> {
        SaveBodyMut {
            ptr: NonNull::from(&mut self.data_mut().own_body),
            _token: PhantomData,
        }
    }

    /// Sets whether the network connectivity prompt has been answered.
    pub fn set_network_setting_chosen(&mut self, chosen: bool) {
        self.data_mut().network_setting_chosen = chosen;
    }

    /// Enables or disables online network features on this save.
    pub fn set_network_enabled(&mut self, enabled: bool) {
        self.data_mut().network_enabled = enabled;
    }

    /// Sets whether the player has an unrecovered body in the world.
    pub fn set_has_own_body(&mut self, present: bool) {
        self.data_mut().has_own_body = present;
    }

    /// Sets the identifier of the player's own body.
    pub fn set_own_body_id(&mut self, id: i32) {
        self.data_mut().own_body_id = id;
    }

    /// Sets the selected death message composition mode.
    pub fn set_die_message_mode(&mut self, mode: i8) {
        self.data_mut().die_message_mode = mode;
    }

    /// Sets the selected death message phrase identifiers.
    pub fn set_die_message_ids(&mut self, ids: [i32; 3]) {
        self.data_mut().die_message_ids = ids;
    }

    /// Sets the active objective purpose index.
    pub fn set_purpose_index(&mut self, index: i32) {
        self.data_mut().purposeIdx = index;
    }

    /// Mutable hijacked machine object identifiers recorded for the Forest Colosseum.
    pub fn hacked_machine_obj_ids_mut(&mut self) -> &mut [eObj; 32] {
        &mut self.data_mut().hacked_machine_obj_ids
    }

    /// Mutable maximum hijacked machine levels recorded for the Forest Colosseum.
    pub fn hacked_machine_max_levels_mut(&mut self) -> &mut [i32; 32] {
        &mut self.data_mut().hacked_machine_max_levels
    }

    /// Mutable hijacked machine set-type bitmasks recorded for the Forest Colosseum.
    pub fn hacked_machine_set_type_masks_mut(&mut self) -> &mut [u32; 32] {
        &mut self.data_mut().hacked_machine_set_type_masks
    }

    /// Marks or unmarks a tutorial bit index as unlocked.
    pub fn set_tutorial_unlocked(&mut self, bit: usize, unlocked: bool) -> bool {
        msb_bit_set(&mut self.data_mut().tutorial_unlocked_flags, bit, unlocked)
    }

    /// Marks or unmarks a tutorial popup dialog bit index as shown.
    pub fn set_tutorial_dialog_seen(&mut self, bit: usize, seen: bool) -> bool {
        msb_bit_set(&mut self.data_mut().tutorial_dialog_seen_flags, bit, seen)
    }

    /// Sets or clears a progress or ending unlock flag bit.
    pub fn set_progress_flag(&mut self, bit: usize, enabled: bool) -> bool {
        msb_bit_set(&mut self.data_mut().progress_and_ending_flags, bit, enabled)
    }

    /// Marks or unmarks a radar map area bit index as unlocked.
    pub fn set_radar_map_area_unlocked(&mut self, area: usize, unlocked: bool) -> bool {
        let mut words = [self.data_mut().unlocked_radar_map_areas];
        let ok = msb_bit_set(&mut words, area, unlocked);
        self.data_mut().unlocked_radar_map_areas = words[0];
        ok
    }

    /// Mutable colosseum best record for an arena and difficulty index.
    pub fn colosseum_record_mut(
        &mut self,
        arena: usize,
        difficulty: usize,
    ) -> Option<&mut ColosseumRecord> {
        self.data_mut()
            .colosseum_records
            .get_mut(arena)?
            .get_mut(difficulty)
    }
}

/// Read view of a saved player corpse body record.
#[derive(Clone, Copy)]
pub struct SaveBodyRef<'t> {
    ptr: NonNull<BodyData>,
    _token: PhantomData<(&'t (), *const ())>,
}

impl<'t> SaveBodyRef<'t> {
    fn data(self) -> &'t BodyData {
        // SAFETY: `self.ptr` points to live `BodyData` for `'t`.
        unsafe { self.ptr.as_ref() }
    }

    /// Whether this body belongs to a remote network player.
    pub fn is_network_body(self) -> bool {
        self.data().is_network_body.get()
    }

    /// Network account identifier for this body.
    pub fn uid(self) -> u64 {
        self.data().uid
    }

    /// ASCII account username stored on this body.
    pub fn user_name(self) -> &'t str {
        self.data().user_name.to_str().unwrap_or("")
    }

    /// UTF-16 player name stored on this body.
    pub fn player_name(self) -> String {
        self.data().player_name.to_string_lossy()
    }

    /// Whether this body was left by 9S.
    pub fn is_9s(self) -> bool {
        self.data().is_9s.get()
    }

    /// Character level stored on this body.
    pub fn level(self) -> i32 {
        self.data().level
    }

    /// Grade stored on this body.
    pub fn grade(self) -> i32 {
        self.data().grade
    }

    /// Experience delta stored on this body.
    pub fn exp_delta(self) -> i32 {
        self.data().exp_delta
    }

    /// Weapon category identifier stored on this body.
    pub fn weapon_category(self) -> i32 {
        self.data().weapon_category
    }

    /// Passive chip skill identifiers stored on this body.
    pub fn passive_skill_ids(self) -> [i16; 3] {
        self.data().passive_skill_ids
    }

    /// Passive chip skill levels stored on this body.
    pub fn passive_skill_levels(self) -> [i16; 3] {
        self.data().passive_skill_levels
    }

    /// Death message composition mode stored on this body.
    pub fn die_message_mode(self) -> i32 {
        self.data().die_message_mode
    }

    /// Death message phrase identifiers stored on this body.
    pub fn die_message_ids(self) -> [i32; 3] {
        self.data().die_message_ids
    }

    /// Server timestamp recorded when this body was uploaded.
    pub fn steam_server_time(self) -> u32 {
        self.data().steam_server_time
    }

    /// Local body entry identifier.
    pub fn local_id(self) -> i32 {
        self.data().local_id
    }

    /// Body kind identifier.
    pub fn body_type(self) -> i32 {
        self.data().body_type
    }

    /// World position of this body.
    pub fn position(self) -> cVec4 {
        self.data().position
    }

    /// World rotation of this body.
    pub fn rotation(self) -> cVec4 {
        self.data().rotation
    }
}

/// Write view of a saved player corpse body record.
pub struct SaveBodyMut<'t> {
    ptr: NonNull<BodyData>,
    _token: PhantomData<(&'t mut (), *const ())>,
}

impl<'t> SaveBodyMut<'t> {
    fn data_mut(&mut self) -> &mut BodyData {
        // SAFETY: `&mut self` guarantees exclusive access to live `BodyData` for `'t`.
        unsafe { self.ptr.as_mut() }
    }

    /// A read view that cannot outlive this write view.
    pub fn as_ref(&self) -> SaveBodyRef<'_> {
        SaveBodyRef {
            ptr: self.ptr,
            _token: PhantomData,
        }
    }

    /// Sets whether this body belongs to a remote network player.
    pub fn set_is_network_body(&mut self, is_network: bool) {
        self.data_mut().is_network_body = BOOL::from(is_network);
    }

    /// Writes the ASCII account username stored on this body.
    pub fn set_user_name(&mut self, name: &str) {
        self.data_mut().user_name.set_from_str(name);
    }

    /// Writes the UTF-16 player name stored on this body.
    pub fn set_player_name(&mut self, name: &str) {
        self.data_mut().player_name.set_from_str(name);
    }

    /// Sets whether this body was left by 9S.
    pub fn set_is_9s(&mut self, is_9s: bool) {
        self.data_mut().is_9s = BOOL::from(is_9s);
    }

    /// Sets the character level stored on this body.
    pub fn set_level(&mut self, level: i32) {
        self.data_mut().level = level;
    }

    /// Sets the grade stored on this body.
    pub fn set_grade(&mut self, grade: i32) {
        self.data_mut().grade = grade;
    }

    /// Sets the experience delta stored on this body.
    pub fn set_exp_delta(&mut self, exp_delta: i32) {
        self.data_mut().exp_delta = exp_delta;
    }

    /// Sets the weapon category identifier stored on this body.
    pub fn set_weapon_category(&mut self, category: i32) {
        self.data_mut().weapon_category = category;
    }

    /// Sets the passive chip skill identifiers stored on this body.
    pub fn set_passive_skill_ids(&mut self, ids: [i16; 3]) {
        self.data_mut().passive_skill_ids = ids;
    }

    /// Sets the passive chip skill levels stored on this body.
    pub fn set_passive_skill_levels(&mut self, levels: [i16; 3]) {
        self.data_mut().passive_skill_levels = levels;
    }

    /// Sets the death message composition mode stored on this body.
    pub fn set_die_message_mode(&mut self, mode: i32) {
        self.data_mut().die_message_mode = mode;
    }

    /// Sets the death message phrase identifiers stored on this body.
    pub fn set_die_message_ids(&mut self, ids: [i32; 3]) {
        self.data_mut().die_message_ids = ids;
    }

    /// Sets the world position of this body.
    pub fn set_position(&mut self, position: cVec4) {
        self.data_mut().position = position;
    }

    /// Sets the world rotation of this body.
    pub fn set_rotation(&mut self, rotation: cVec4) {
        self.data_mut().rotation = rotation;
    }
}

/// Read view of saved phase, transporter, spawn transform, and area progress flags.
#[derive(Clone, Copy)]
pub struct SavePhaseRef<'t> {
    ptr: NonNull<SaveDataPhase>,
    _token: PhantomData<(&'t (), *const ())>,
}

impl<'t> SavePhaseRef<'t> {
    fn data(self) -> &'t SaveDataPhase {
        // SAFETY: `self.ptr` points to live `SaveDataPhase` for `'t`.
        unsafe { self.ptr.as_ref() }
    }

    /// Phase save state flags bitmask.
    pub fn flags(self) -> SaveDataPhaseFlags {
        self.data().game_state_flags
    }

    /// Numeric phase group identifier.
    pub fn phase(self) -> u32 {
        self.data().phase
    }

    /// Saved subphase name.
    pub fn sub_phase(self) -> &'t str {
        self.data().subPhase.to_str().unwrap_or("")
    }

    /// Saved transporter name for fast travel or reload.
    pub fn transporter(self) -> &'t str {
        self.data().transporter.to_str().unwrap_or("")
    }

    /// Saved player spawn position.
    pub fn player_pos(self) -> cVec4 {
        self.data().player_pos
    }

    /// Saved player spawn rotation.
    pub fn player_rot(self) -> cVec4 {
        self.data().player_rot
    }

    /// Whether the saved travel point is visible.
    pub fn is_travel_point_visible(self) -> bool {
        self.data().isTravelPointVisible.get()
    }

    /// Whether the collapsed City Ruins building state is active.
    pub fn is_r100_building_broken(self) -> bool {
        self.data().is_r100_building_broken
    }

    /// Whether the first conditional minimap overlay part is enabled.
    pub fn minimap_ui_child_31_enabled(self) -> bool {
        self.data().minimap_ui_child_31_enabled.get()
    }

    /// Whether the second conditional minimap overlay part is enabled.
    pub fn minimap_ui_child_32_enabled(self) -> bool {
        self.data().minimap_ui_child_32_enabled.get()
    }

    /// Tower share ratio percentage.
    pub fn tower_share_ratio(self) -> f32 {
        self.data().tower_share_ratio
    }

    /// Whether a DLC area progress flag bit is set.
    pub fn has_dlc_area_progress_flag(self, bit: usize) -> bool {
        msb_bit_get(&[self.data().dlc_area_progress_flags], bit)
    }

    /// Whether a specific Tower access key (`0..3`) is owned.
    pub fn has_access_key(self, index: usize) -> bool {
        self.data()
            .has_item_uq_access_keys
            .get(index)
            .is_some_and(|flag| flag.get())
    }
}

/// Write view of saved phase, transporter, spawn transform, and area progress flags.
pub struct SavePhaseMut<'t> {
    ptr: NonNull<SaveDataPhase>,
    _token: PhantomData<(&'t mut (), *const ())>,
}

impl<'t> SavePhaseMut<'t> {
    fn data_mut(&mut self) -> &mut SaveDataPhase {
        // SAFETY: `&mut self` guarantees exclusive access to live `SaveDataPhase` for `'t`.
        unsafe { self.ptr.as_mut() }
    }

    /// A read view that cannot outlive this write view.
    pub fn as_ref(&self) -> SavePhaseRef<'_> {
        SavePhaseRef {
            ptr: self.ptr,
            _token: PhantomData,
        }
    }

    /// Sets the phase save state flags bitmask.
    pub fn set_flags(&mut self, flags: SaveDataPhaseFlags) {
        self.data_mut().game_state_flags = flags;
    }

    /// Sets the numeric phase group identifier.
    pub fn set_phase(&mut self, phase: u32) {
        self.data_mut().phase = phase;
    }

    /// Sets the saved subphase name.
    pub fn set_sub_phase(&mut self, name: &str) {
        self.data_mut().subPhase.set_from_str(name);
    }

    /// Sets the saved transporter name.
    pub fn set_transporter(&mut self, name: &str) {
        self.data_mut().transporter.set_from_str(name);
    }

    /// Sets the saved player spawn position.
    pub fn set_player_pos(&mut self, pos: cVec4) {
        self.data_mut().player_pos = pos;
    }

    /// Sets the saved player spawn rotation.
    pub fn set_player_rot(&mut self, rot: cVec4) {
        self.data_mut().player_rot = rot;
    }

    /// Sets whether the saved travel point is visible.
    pub fn set_travel_point_visible(&mut self, visible: bool) {
        self.data_mut().isTravelPointVisible = BOOL::from(visible);
    }

    /// Sets whether the collapsed City Ruins building state is active.
    pub fn set_r100_building_broken(&mut self, broken: bool) {
        self.data_mut().is_r100_building_broken = broken;
    }

    /// Sets whether the first conditional minimap overlay part is enabled.
    pub fn set_minimap_ui_child_31_enabled(&mut self, enabled: bool) {
        self.data_mut().minimap_ui_child_31_enabled = BOOL::from(enabled);
    }

    /// Sets whether the second conditional minimap overlay part is enabled.
    pub fn set_minimap_ui_child_32_enabled(&mut self, enabled: bool) {
        self.data_mut().minimap_ui_child_32_enabled = BOOL::from(enabled);
    }

    /// Sets the Tower share ratio percentage.
    pub fn set_tower_share_ratio(&mut self, ratio: f32) {
        self.data_mut().tower_share_ratio = ratio;
    }

    /// Sets or clears a DLC area progress flag bit.
    pub fn set_dlc_area_progress_flag(&mut self, bit: usize, enabled: bool) -> bool {
        let mut words = [self.data_mut().dlc_area_progress_flags];
        let ok = msb_bit_set(&mut words, bit, enabled);
        self.data_mut().dlc_area_progress_flags = words[0];
        ok
    }

    /// Sets ownership of a specific Tower access key (`0..3`).
    pub fn set_access_key(&mut self, index: usize, owned: bool) -> bool {
        let Some(entry) = self.data_mut().has_item_uq_access_keys.get_mut(index) else {
            return false;
        };
        *entry = BOOL::from(owned);
        true
    }
}

/// Read view of saved gameplay, camera, and audio settings.
#[derive(Clone, Copy)]
pub struct SaveSettingsRef<'t> {
    ptr: NonNull<Settings>,
    _token: PhantomData<(&'t (), *const ())>,
}

impl<'t> SaveSettingsRef<'t> {
    fn data(self) -> &'t Settings {
        // SAFETY: `self.ptr` points to live `Settings` for `'t`.
        unsafe { self.ptr.as_ref() }
    }

    /// Selected combat difficulty.
    pub fn difficulty(self) -> Difficulty {
        self.data().difficulty
    }

    /// Selected partner AI combat style.
    pub fn partner_combat_style(self) -> BuddyCombatStyle {
        self.data().partner_combat_style
    }

    /// Whether minimap rotation follows the camera.
    pub fn minimap_rotation(self) -> bool {
        self.data().minimap_rotation.get()
    }

    /// Whether self-destruct input is enabled.
    pub fn suicide_enabled(self) -> bool {
        self.data().suicide_enabled.get()
    }

    /// Controller vibration setting value.
    pub fn vibration(self) -> i32 {
        self.data().vibration
    }

    /// Background music volume slider value.
    pub fn music_volume(self) -> u32 {
        self.data().music_volume
    }

    /// Sound effects volume slider value.
    pub fn sfx_volume(self) -> u32 {
        self.data().sfx_volume
    }

    /// Voice volume slider value.
    pub fn voice_volume(self) -> u32 {
        self.data().voice_volume
    }

    /// Audio output device mode.
    pub fn audio_output(self) -> u32 {
        self.data().audio_output
    }

    /// Voice changer effect level.
    pub fn voice_effect_level(self) -> i32 {
        self.data().voice_effect_level
    }

    /// Screen brightness setting value.
    pub fn screen_brightness(self) -> u32 {
        self.data().screen_brightness
    }

    /// Vertical camera control orientation setting.
    pub fn vertical_orientation(self) -> u32 {
        self.data().verticalOrientation
    }

    /// Horizontal camera control orientation setting.
    pub fn horizontal_orientation(self) -> u32 {
        self.data().hori_orientation
    }

    /// Vertical map control inversion setting.
    pub fn vertical_map_controls(self) -> u32 {
        self.data().verticalMapControls
    }

    /// Horizontal map control inversion setting.
    pub fn horizontal_map_controls(self) -> u32 {
        self.data().horizontalMapControls
    }

    /// Left-stick map pan orientation setting.
    pub fn left_stick_map_controls(self) -> u32 {
        self.data().leftStickMapControls
    }

    /// Standard camera follow distance slider value.
    pub fn cam_distance_standard(self) -> i32 {
        self.data().cam_distanceStandard
    }

    /// Combat camera follow distance slider value.
    pub fn cam_distance_combat(self) -> i32 {
        self.data().cam_distanceCombat
    }

    /// Vertical camera rotation speed slider value.
    pub fn vertical_rotation_speed(self) -> i32 {
        self.data().verticalRotationSpeed
    }

    /// Horizontal camera rotation speed slider value.
    pub fn horizontal_rotation_speed(self) -> i32 {
        self.data().horizontalRotationSpeed
    }

    /// Vertical camera auto-adjust speed slider value.
    pub fn vertical_auto_adjust(self) -> i32 {
        self.data().verticalAutoAdjust
    }

    /// Horizontal camera auto-adjust speed slider value.
    pub fn horizontal_auto_adjust(self) -> i32 {
        self.data().horizontalAutoAdjust
    }

    /// Free-camera enemy tracking slider value.
    pub fn free_enemy_tracking(self) -> i32 {
        self.data().freeEnemyTracking
    }

    /// Camera zoom speed slider value.
    pub fn zoom_speed(self) -> i32 {
        self.data().zoomSpeed
    }

    /// Camera pursuit speed slider value.
    pub fn pursuit_speed(self) -> i32 {
        self.data().pursuitSpeed
    }

    /// Locked-on enemy tracking slider value.
    pub fn locked_enemy_tracking(self) -> i32 {
        self.data().lockedEnemyTracking
    }

    /// Automatic camera enemy tracking value.
    pub fn camera_auto_enemy_tracking(self) -> i32 {
        self.data().camera_auto_enemy_tracking
    }

    /// Whether simulation continues while the window is unfocused.
    pub fn play_in_background(self) -> bool {
        self.data().play_in_background.get()
    }

    /// Whether audio continues while the window is unfocused.
    pub fn sound_in_background(self) -> bool {
        self.data().sound_in_background.get()
    }
}

/// Write view of saved gameplay, camera, and audio settings.
pub struct SaveSettingsMut<'t> {
    ptr: NonNull<Settings>,
    _token: PhantomData<(&'t mut (), *const ())>,
}

impl<'t> SaveSettingsMut<'t> {
    fn data_mut(&mut self) -> &mut Settings {
        // SAFETY: `&mut self` guarantees exclusive access to live `Settings` for `'t`.
        unsafe { self.ptr.as_mut() }
    }

    /// A read view that cannot outlive this write view.
    pub fn as_ref(&self) -> SaveSettingsRef<'_> {
        SaveSettingsRef {
            ptr: self.ptr,
            _token: PhantomData,
        }
    }

    /// Sets the selected combat difficulty.
    pub fn set_difficulty(&mut self, difficulty: Difficulty) {
        self.data_mut().difficulty = difficulty;
    }

    /// Sets the selected partner AI combat style.
    pub fn set_partner_combat_style(&mut self, style: BuddyCombatStyle) {
        self.data_mut().partner_combat_style = style;
    }

    /// Sets whether minimap rotation follows the camera.
    pub fn set_minimap_rotation(&mut self, enabled: bool) {
        self.data_mut().minimap_rotation = BOOL::from(enabled);
    }

    /// Enables or disables self-destruct input.
    pub fn set_suicide_enabled(&mut self, enabled: bool) {
        self.data_mut().suicide_enabled = BOOL::from(enabled);
    }

    /// Sets the controller vibration setting value.
    pub fn set_vibration(&mut self, value: i32) {
        self.data_mut().vibration = value;
    }

    /// Sets the background music volume slider value.
    pub fn set_music_volume(&mut self, value: u32) {
        self.data_mut().music_volume = value;
    }

    /// Sets the sound effects volume slider value.
    pub fn set_sfx_volume(&mut self, value: u32) {
        self.data_mut().sfx_volume = value;
    }

    /// Sets the voice volume slider value.
    pub fn set_voice_volume(&mut self, value: u32) {
        self.data_mut().voice_volume = value;
    }

    /// Sets the audio output device mode.
    pub fn set_audio_output(&mut self, mode: u32) {
        self.data_mut().audio_output = mode;
    }

    /// Sets the voice changer effect level.
    pub fn set_voice_effect_level(&mut self, level: i32) {
        self.data_mut().voice_effect_level = level;
    }

    /// Sets the screen brightness setting value.
    pub fn set_screen_brightness(&mut self, value: u32) {
        self.data_mut().screen_brightness = value;
    }

    /// Sets the vertical camera control orientation setting.
    pub fn set_vertical_orientation(&mut self, value: u32) {
        self.data_mut().verticalOrientation = value;
    }

    /// Sets the horizontal camera control orientation setting.
    pub fn set_horizontal_orientation(&mut self, value: u32) {
        self.data_mut().hori_orientation = value;
    }

    /// Sets the vertical map control inversion setting.
    pub fn set_vertical_map_controls(&mut self, value: u32) {
        self.data_mut().verticalMapControls = value;
    }

    /// Sets the horizontal map control inversion setting.
    pub fn set_horizontal_map_controls(&mut self, value: u32) {
        self.data_mut().horizontalMapControls = value;
    }

    /// Sets the left-stick map pan orientation setting.
    pub fn set_left_stick_map_controls(&mut self, value: u32) {
        self.data_mut().leftStickMapControls = value;
    }

    /// Sets the standard camera follow distance slider value.
    pub fn set_cam_distance_standard(&mut self, value: i32) {
        self.data_mut().cam_distanceStandard = value;
    }

    /// Sets the combat camera follow distance slider value.
    pub fn set_cam_distance_combat(&mut self, value: i32) {
        self.data_mut().cam_distanceCombat = value;
    }

    /// Sets the vertical camera rotation speed slider value.
    pub fn set_vertical_rotation_speed(&mut self, value: i32) {
        self.data_mut().verticalRotationSpeed = value;
    }

    /// Sets the horizontal camera rotation speed slider value.
    pub fn set_horizontal_rotation_speed(&mut self, value: i32) {
        self.data_mut().horizontalRotationSpeed = value;
    }

    /// Sets the vertical camera auto-adjust speed slider value.
    pub fn set_vertical_auto_adjust(&mut self, value: i32) {
        self.data_mut().verticalAutoAdjust = value;
    }

    /// Sets the horizontal camera auto-adjust speed slider value.
    pub fn set_horizontal_auto_adjust(&mut self, value: i32) {
        self.data_mut().horizontalAutoAdjust = value;
    }

    /// Sets the free-camera enemy tracking slider value.
    pub fn set_free_enemy_tracking(&mut self, value: i32) {
        self.data_mut().freeEnemyTracking = value;
    }

    /// Sets the camera zoom speed slider value.
    pub fn set_zoom_speed(&mut self, value: i32) {
        self.data_mut().zoomSpeed = value;
    }

    /// Sets the camera pursuit speed slider value.
    pub fn set_pursuit_speed(&mut self, value: i32) {
        self.data_mut().pursuitSpeed = value;
    }

    /// Sets the locked-on enemy tracking slider value.
    pub fn set_locked_enemy_tracking(&mut self, value: i32) {
        self.data_mut().lockedEnemyTracking = value;
    }

    /// Sets the automatic camera enemy tracking value.
    pub fn set_camera_auto_enemy_tracking(&mut self, value: i32) {
        self.data_mut().camera_auto_enemy_tracking = value;
    }

    /// Sets whether simulation continues while the window is unfocused.
    pub fn set_play_in_background(&mut self, enabled: bool) {
        self.data_mut().play_in_background = BOOL::from(enabled);
    }

    /// Sets whether audio continues while the window is unfocused.
    pub fn set_sound_in_background(&mut self, enabled: bool) {
        self.data_mut().sound_in_background = BOOL::from(enabled);
    }
}

/// Read view of the saved controller button-to-input mapping table.
#[derive(Clone, Copy)]
pub struct SaveKeybindsRef<'t> {
    ptr: NonNull<ControllerKeybinds>,
    _token: PhantomData<(&'t (), *const ())>,
}

impl<'t> SaveKeybindsRef<'t> {
    fn data(self) -> &'t ControllerKeybinds {
        // SAFETY: `self.ptr` points to live `ControllerKeybinds` for `'t`.
        unsafe { self.ptr.as_ref() }
    }

    /// Logical input bound to a physical controller button index, or `None` if unbound.
    pub fn binding(self, button: usize) -> Option<InputIndex> {
        let raw = *self.data().controller_keybinds.get(button)?;
        if raw < 0 {
            return None;
        }
        // SAFETY: `InputIndex` accepts any underlying integer representation.
        Some(unsafe { InputIndex::new_unchecked(raw) })
    }
}

/// Write view of the saved controller button-to-input mapping table.
pub struct SaveKeybindsMut<'t> {
    ptr: NonNull<ControllerKeybinds>,
    _token: PhantomData<(&'t mut (), *const ())>,
}

impl<'t> SaveKeybindsMut<'t> {
    fn data_mut(&mut self) -> &mut ControllerKeybinds {
        // SAFETY: `&mut self` guarantees exclusive access to live `ControllerKeybinds` for `'t`.
        unsafe { self.ptr.as_mut() }
    }

    /// A read view that cannot outlive this write view.
    pub fn as_ref(&self) -> SaveKeybindsRef<'_> {
        SaveKeybindsRef {
            ptr: self.ptr,
            _token: PhantomData,
        }
    }

    /// Binds a physical controller button index to a logical input.
    pub fn set_binding(&mut self, button: usize, input: InputIndex) -> bool {
        let Some(entry) = self.data_mut().controller_keybinds.get_mut(button) else {
            return false;
        };
        *entry = i32::from(input);
        true
    }

    /// Clears the binding for a physical controller button index.
    pub fn clear_binding(&mut self, button: usize) -> bool {
        let Some(entry) = self.data_mut().controller_keybinds.get_mut(button) else {
            return false;
        };
        *entry = -1;
        true
    }
}

/// Read view of a single save slot summary entry in global game data.
#[derive(Clone, Copy)]
pub struct SaveSlotSummaryRef<'t> {
    ptr: NonNull<SaveSlotSummary>,
    _token: PhantomData<(&'t (), *const ())>,
}

impl<'t> SaveSlotSummaryRef<'t> {
    fn data(self) -> &'t SaveSlotSummary {
        // SAFETY: `self.ptr` points to live `SaveSlotSummary` for `'t`.
        unsafe { self.ptr.as_ref() }
    }

    /// Calendar date when this slot summary was last saved.
    pub fn last_played_at(self) -> LastPlayedAt {
        self.data().last_played_at
    }

    /// Total playtime in seconds recorded in this slot summary.
    pub fn played_time_seconds(self) -> u64 {
        self.data().playedTime_seconds
    }

    /// Recorded chapter index in this slot summary.
    pub fn chapter(self) -> i32 {
        self.data().chapter
    }

    /// Completed endings bitmask in this slot summary.
    pub fn endings_mask(self) -> u32 {
        self.data().endings
    }

    /// Save slot name decoded from UTF-16.
    pub fn name(self) -> String {
        self.data().name.to_string_lossy()
    }

    /// Summary flags word.
    pub fn flags(self) -> u32 {
        self.data().flags
    }

    /// Whether this summary slot contains populated save metadata.
    pub fn is_occupied(self) -> bool {
        let data = self.data();
        data.name[0] != wchar_t::TERMINATOR || data.playedTime_seconds != 0 || data.chapter != 0
    }

    /// Copies this slot summary into an owned snapshot.
    pub fn snapshot(self) -> SaveSlotSummarySnapshot {
        summary_to_snapshot(self.data())
    }
}

/// Write view of a single save slot summary entry in global game data.
pub struct SaveSlotSummaryMut<'t> {
    ptr: NonNull<SaveSlotSummary>,
    _token: PhantomData<(&'t mut (), *const ())>,
}

impl<'t> SaveSlotSummaryMut<'t> {
    fn data_mut(&mut self) -> &mut SaveSlotSummary {
        // SAFETY: `&mut self` guarantees exclusive access to live `SaveSlotSummary` for `'t`.
        unsafe { self.ptr.as_mut() }
    }

    /// A read view that cannot outlive this write view.
    pub fn as_ref(&self) -> SaveSlotSummaryRef<'_> {
        SaveSlotSummaryRef {
            ptr: self.ptr,
            _token: PhantomData,
        }
    }

    /// Writes the save slot name as null-terminated UTF-16.
    pub fn set_name(&mut self, name: &str) {
        self.data_mut().name.set_from_str(name);
    }
}

/// Read view of global game data holding slot summaries, languages, and online counters.
#[derive(Clone, Copy)]
pub struct GameDataRef<'t> {
    ptr: NonNull<SaveSlotHeaders>,
    _token: PhantomData<(&'t (), *const ())>,
}

impl<'t> GameDataRef<'t> {
    /// Borrows global game data for read-only inspection.
    pub fn of(_token: &'t impl CanTouchEntities) -> Self {
        // SAFETY: `GameGlobals::ptr()` is initialized and `_token` prevents concurrent scene writes.
        let ptr =
            unsafe { NonNull::new_unchecked((*GameGlobals::ptr()).SLOT_HEADERS_COPY.as_ptr()) };
        Self {
            ptr,
            _token: PhantomData,
        }
    }

    fn data(self) -> &'t SaveSlotHeaders {
        // SAFETY: `self.ptr` points to live `SaveSlotHeaders` for `'t`.
        unsafe { self.ptr.as_ref() }
    }

    /// Read view of summary metadata for a save slot.
    pub fn slot(self, slot: SaveSlot) -> Option<SaveSlotSummaryRef<'t>> {
        let entry = self.data().slots.get(usize::from(slot))?;
        Some(SaveSlotSummaryRef {
            ptr: NonNull::from(entry),
            _token: PhantomData,
        })
    }

    /// Whether a global ending flag bit is set across all slots.
    pub fn has_global_ending_flag(self, bit: usize) -> bool {
        msb_bit_get(&self.data().global_ending_flags, bit)
    }

    /// Whether a DLC mount bit is active in global game data.
    pub fn is_dlc_slot_mounted(self, bit: usize) -> bool {
        msb_bit_get(&[self.data().dlc_mounted_bitfield], bit)
    }

    /// Number of times Ending K has been triggered across all saves.
    pub fn ending_k_trigger_count(self) -> u32 {
        self.data().ending_k_trigger_count
    }

    /// Selected voice language.
    pub fn voice_language(self) -> CoreLanguage {
        self.data().voice_language
    }

    /// Selected UI and subtitle text language.
    pub fn text_language(self) -> CoreLanguage {
        self.data().text_language
    }

    /// Selected keyboard layout option value.
    pub fn keyboard_layout(self) -> i32 {
        self.data().keyboard_layout
    }

    /// Online counter for prayers offered at player bodies.
    pub fn online_stat_prayed(self) -> u32 {
        self.data().online_stat_prayed
    }

    /// Online counter for uploaded player body records.
    pub fn online_stat_uploaded(self) -> u32 {
        self.data().online_stat_uploaded
    }

    /// Online counter for repaired player bodies.
    pub fn online_stat_corpse_repaired(self) -> u32 {
        self.data().online_stat_corpse_repaired
    }

    /// Online counter for combat encounters alongside repaired bodies.
    pub fn online_stat_corpse_combat(self) -> u32 {
        self.data().online_stat_corpse_combat
    }

    /// Online ranking stat counters array.
    pub fn online_ranking_stats(self) -> [u32; 5] {
        self.data().online_ranking_stats
    }

    /// Number of times all save slots have been wiped.
    pub fn save_wipe_count(self) -> u32 {
        self.data().save_wipe_count
    }
}

/// Write view of global game data holding slot summaries, languages, and online counters.
pub struct GameDataMut<'t> {
    ptr: NonNull<SaveSlotHeaders>,
    _token: PhantomData<(&'t mut (), *const ())>,
}

impl<'t> GameDataMut<'t> {
    /// Borrows global game data for exclusive mutation.
    pub fn of(_token: &'t mut impl CanTouchEntities) -> Self {
        // SAFETY: `GameGlobals::ptr()` is initialized and `_token` guarantees exclusive access.
        let ptr =
            unsafe { NonNull::new_unchecked((*GameGlobals::ptr()).SLOT_HEADERS_COPY.as_ptr()) };
        Self {
            ptr,
            _token: PhantomData,
        }
    }

    fn data_mut(&mut self) -> &mut SaveSlotHeaders {
        // SAFETY: `&mut self` guarantees exclusive access to live `SaveSlotHeaders` for `'t`.
        unsafe { self.ptr.as_mut() }
    }

    /// A read view that cannot outlive this write view.
    pub fn as_ref(&self) -> GameDataRef<'_> {
        GameDataRef {
            ptr: self.ptr,
            _token: PhantomData,
        }
    }

    /// Read view of summary metadata for a save slot.
    pub fn slot(&self, slot: SaveSlot) -> Option<SaveSlotSummaryRef<'_>> {
        self.as_ref().slot(slot)
    }

    /// Write view of summary metadata for a save slot.
    pub fn slot_mut(&mut self, slot: SaveSlot) -> Option<SaveSlotSummaryMut<'_>> {
        let entry = self.data_mut().slots.get_mut(usize::from(slot))?;
        Some(SaveSlotSummaryMut {
            ptr: NonNull::from(entry),
            _token: PhantomData,
        })
    }

    /// Sets or clears a global ending flag bit across all slots.
    pub fn set_global_ending_flag(&mut self, bit: usize, enabled: bool) -> bool {
        msb_bit_set(&mut self.data_mut().global_ending_flags, bit, enabled)
    }

    /// Sets or clears a DLC mount bit in global game data.
    pub fn set_dlc_slot_mounted(&mut self, bit: usize, mounted: bool) -> bool {
        let mut words = [self.data_mut().dlc_mounted_bitfield];
        let ok = msb_bit_set(&mut words, bit, mounted);
        self.data_mut().dlc_mounted_bitfield = words[0];
        ok
    }

    /// Sets the global Ending K trigger count.
    pub fn set_ending_k_trigger_count(&mut self, count: u32) {
        self.data_mut().ending_k_trigger_count = count;
    }

    /// Sets the selected voice language.
    pub fn set_voice_language(&mut self, language: CoreLanguage) {
        self.data_mut().voice_language = language;
    }

    /// Sets the selected UI and subtitle text language.
    pub fn set_text_language(&mut self, language: CoreLanguage) {
        self.data_mut().text_language = language;
    }

    /// Sets the selected keyboard layout option value.
    pub fn set_keyboard_layout(&mut self, layout: i32) {
        self.data_mut().keyboard_layout = layout;
    }
}

/// Read view of the active graphics configuration persisted in `SystemData.dat`.
#[derive(Clone, Copy)]
pub struct GraphicsConfigRef<'t> {
    ptr: NonNull<GraphicsConfig>,
    _token: PhantomData<(&'t (), *const ())>,
}

impl<'t> GraphicsConfigRef<'t> {
    /// Borrows the active graphics configuration for read-only inspection.
    pub fn of(_token: &'t impl CanTouchEntities) -> Self {
        // SAFETY: `GameGlobals::ptr()` is initialized and `_token` prevents concurrent scene writes.
        let ptr =
            unsafe { NonNull::new_unchecked((*GameGlobals::ptr()).g_GraphicsConfig.as_ptr()) };
        Self {
            ptr,
            _token: PhantomData,
        }
    }

    fn data(self) -> &'t GraphicsConfig {
        // SAFETY: `self.ptr` points to live `GraphicsConfig` for `'t`.
        unsafe { self.ptr.as_ref() }
    }

    /// Configured display width and height in pixels.
    pub fn resolution(self) -> (u32, u32) {
        let data = self.data();
        (data.m_uWidth, data.m_uHeight)
    }

    /// Configured window presentation mode.
    pub fn window_mode(self) -> WindowMode {
        self.data().m_WindowMode
    }

    /// Effects quality tier.
    pub fn effects_quality(self) -> i32 {
        self.data().m_iEffectsQuality
    }

    /// Selected display monitor index.
    pub fn monitor_index(self) -> u32 {
        self.data().m_uGpuMonitorSelection
    }

    /// Whether vertical sync is enabled.
    pub fn vsync_enabled(self) -> bool {
        self.data().m_bVsyncEnabled != 0
    }

    /// Anti-aliasing quality option value.
    pub fn anti_aliasing(self) -> i32 {
        self.data().m_iAntiAliasing
    }

    /// Texture filtering quality tier.
    pub fn texture_quality(self) -> i32 {
        self.data().m_iTextureQuality
    }

    /// Whether motion blur is enabled.
    pub fn blur_enabled(self) -> bool {
        self.data().m_bBlurEnabled != 0
    }

    /// Shadow quality tier.
    pub fn shadow_quality(self) -> i32 {
        self.data().m_iShadowQuality
    }

    /// Whether ambient occlusion is enabled.
    pub fn ambient_occlusion_enabled(self) -> bool {
        self.data().m_bAOEnabled != 0
    }

    /// Whether upscaling is enabled.
    pub fn upscaling_enabled(self) -> bool {
        self.data().m_bUpscalingEnabled != 0
    }

    /// Minimum dynamic resolution scale percentage.
    pub fn dynamic_resolution_min(self) -> i32 {
        self.data().m_iDynamicResolutionMin
    }

    /// Global illumination quality tier.
    pub fn gi_quality(self) -> i32 {
        self.data().m_iGIQuality
    }
}

/// Write view of the active graphics configuration persisted in `SystemData.dat`.
pub struct GraphicsConfigMut<'t> {
    ptr: NonNull<GraphicsConfig>,
    _token: PhantomData<(&'t mut (), *const ())>,
}

impl<'t> GraphicsConfigMut<'t> {
    /// Borrows the active graphics configuration for exclusive mutation.
    pub fn of(_token: &'t mut impl CanTouchEntities) -> Self {
        // SAFETY: `GameGlobals::ptr()` is initialized and `_token` guarantees exclusive access.
        let ptr =
            unsafe { NonNull::new_unchecked((*GameGlobals::ptr()).g_GraphicsConfig.as_ptr()) };
        Self {
            ptr,
            _token: PhantomData,
        }
    }

    fn data_mut(&mut self) -> &mut GraphicsConfig {
        // SAFETY: `&mut self` guarantees exclusive access to live `GraphicsConfig` for `'t`.
        unsafe { self.ptr.as_mut() }
    }

    /// A read view that cannot outlive this write view.
    pub fn as_ref(&self) -> GraphicsConfigRef<'_> {
        GraphicsConfigRef {
            ptr: self.ptr,
            _token: PhantomData,
        }
    }

    /// Sets the display width and height in pixels.
    pub fn set_resolution(&mut self, width: u32, height: u32) {
        let data = self.data_mut();
        data.m_uWidth = width;
        data.m_uHeight = height;
    }

    /// Sets the window presentation mode.
    pub fn set_window_mode(&mut self, mode: WindowMode) {
        self.data_mut().m_WindowMode = mode;
    }

    /// Sets the effects quality tier.
    pub fn set_effects_quality(&mut self, quality: i32) {
        self.data_mut().m_iEffectsQuality = quality;
    }

    /// Sets the selected display monitor index.
    pub fn set_monitor_index(&mut self, monitor: u32) {
        self.data_mut().m_uGpuMonitorSelection = monitor;
    }

    /// Enables or disables vertical sync.
    pub fn set_vsync_enabled(&mut self, enabled: bool) {
        self.data_mut().m_bVsyncEnabled = u32::from(enabled);
    }

    /// Sets the anti-aliasing quality option value.
    pub fn set_anti_aliasing(&mut self, mode: i32) {
        self.data_mut().m_iAntiAliasing = mode;
    }

    /// Sets the texture filtering quality tier.
    pub fn set_texture_quality(&mut self, quality: i32) {
        self.data_mut().m_iTextureQuality = quality;
    }

    /// Enables or disables motion blur.
    pub fn set_blur_enabled(&mut self, enabled: bool) {
        self.data_mut().m_bBlurEnabled = u32::from(enabled);
    }

    /// Sets the shadow quality tier.
    pub fn set_shadow_quality(&mut self, quality: i32) {
        self.data_mut().m_iShadowQuality = quality;
    }

    /// Enables or disables ambient occlusion.
    pub fn set_ambient_occlusion_enabled(&mut self, enabled: bool) {
        self.data_mut().m_bAOEnabled = u32::from(enabled);
    }

    /// Enables or disables upscaling.
    pub fn set_upscaling_enabled(&mut self, enabled: bool) {
        self.data_mut().m_bUpscalingEnabled = u32::from(enabled);
    }

    /// Sets the minimum dynamic resolution scale percentage.
    pub fn set_dynamic_resolution_min(&mut self, min_scale: i32) {
        self.data_mut().m_iDynamicResolutionMin = min_scale;
    }

    /// Sets the global illumination quality tier.
    pub fn set_gi_quality(&mut self, quality: i32) {
        self.data_mut().m_iGIQuality = quality;
    }
}
