//! Disk save-file discovery, offline save file parsers, and live save helpers.

#![deny(unsafe_op_in_unsafe_fn)]

use std::fs;
use std::mem::offset_of;
use std::path::PathBuf;
use std::ptr::{NonNull, copy_nonoverlapping};

use crate::bindings::Hw::Graphics::GraphicsConfig;
use crate::bindings::Hw::SaveData::{
    LastPlayedAt, SaveData, SaveDataPhase, SaveLoadStep, SaveLoadingState, SaveSlot,
    SaveSlotHeaders, SaveSlotSummary, SettingsExt, UnkwnSaveData1,
};
use crate::bindings::app::Enums::Difficulty;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    GetCurSlotId, GetNieRSavePath, IsSaveLoadBusy, LoadFileToMemory,
    RequestLoadSaveFromSlotIndex, RequestSlotRewrite, SaveData_ctor, SetGameDifficulity,
};
use crate::gameext::bytes::Reader;
use crate::gameext::runtime::stringext::CWcharArrayExt;
use crate::gameext::threads::Scene;
use crate::{CCharArrayExt, c_char, game_globals, wchar_t};

use super::data::SaveDataRef;
use super::global::{GameDataRef, GraphicsConfigRef};

const SLOT_FILE_HEADER: usize = 0xc;
const SYSTEM_OR_GAME_FILE_HEADER: usize = 0x8;
const SAVE_SIGNATURE: u16 = 0x5954;
const SAVE_VERSION_MASK: u16 = 0xff00;
const SAVE_VERSION_MAJOR: u16 = 0x0900;

/// Active save folder path returned by `GetNieRSavePath`, if available.
pub fn save_directory() -> Option<PathBuf> {
    let mut dir = [0 as c_char; 0x104];
    // SAFETY: `dir` has capacity 0x104 bytes matching the length argument.
    if !unsafe { GetNieRSavePath(dir.as_mut_ptr().cast(), 0x104) }.get() {
        return None;
    }
    let path = dir.to_string_acp();
    (!path.is_empty()).then(|| PathBuf::from(path))
}

fn slot_file(save_slot_id: SaveSlot) -> Option<PathBuf> {
    let slot = u32::from(save_slot_id);
    Some(save_directory()?.join(format!("SlotData_{slot}.dat")))
}

fn read_validated_slot_bytes(save_slot_id: SaveSlot) -> Option<Vec<u8>> {
    let file = fs::read(slot_file(save_slot_id)?).ok()?;
    let save = file.get(SLOT_FILE_HEADER..SLOT_FILE_HEADER + size_of::<SaveData>())?;
    let r = Reader::new(save);
    let signature = r.u16_at(0)?;
    let version = r.u16_at(2)?;
    if signature != SAVE_SIGNATURE || (version & SAVE_VERSION_MASK) != SAVE_VERSION_MAJOR {
        return None;
    }
    Some(file)
}

pub(super) fn summary_to_snapshot(summary: &SaveSlotSummary) -> SaveSlotSummarySnapshot {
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

/// Owned offline `SlotData_<n>.dat` save buffer exposing [`SaveDataRef`].
pub struct SaveDataFile {
    header_word: u32,
    steam_id: u64,
    data: Box<SaveData>,
}

impl SaveDataFile {
    /// Parses and validates an on-disk `SlotData_<n>.dat` byte buffer.
    pub fn from_bytes(bytes: &[u8]) -> Option<Self> {
        let expected = SLOT_FILE_HEADER + size_of::<SaveData>();
        if bytes.len() != expected {
            return None;
        }
        let r = Reader::new(bytes);
        let header_word = r.u32_at(0)?;
        let steam_id = r.u64_at(4)?;
        let payload = r.bytes_at(SLOT_FILE_HEADER, size_of::<SaveData>())?;
        let pr = Reader::new(payload);
        let signature = pr.u16_at(0)?;
        let version = pr.u16_at(2)?;
        if signature != SAVE_SIGNATURE || (version & SAVE_VERSION_MASK) != SAVE_VERSION_MAJOR {
            return None;
        }
        let mut uninit = Box::<SaveData>::new_uninit();
        let dst = uninit.as_mut_ptr().cast::<u8>();
        // SAFETY: `payload` has exact `size_of::<SaveData>()` bytes and `dst` is uniquely owned heap storage.
        unsafe {
            copy_nonoverlapping(payload.as_ptr(), dst, size_of::<SaveData>());
            for bool_offset in [
                offset_of!(SaveData, unkwnsave1)
                    + offset_of!(UnkwnSaveData1, network_setting_chosen),
                offset_of!(SaveData, unkwnsave1) + offset_of!(UnkwnSaveData1, network_enabled),
                offset_of!(SaveData, unkwnsave1) + offset_of!(UnkwnSaveData1, has_own_body),
                offset_of!(SaveData, savePhaseData)
                    + offset_of!(SaveDataPhase, is_r100_building_broken),
            ] {
                let slot = dst.add(bool_offset);
                *slot = u8::from(*slot != 0);
            }
        }
        // SAFETY: every byte is initialized, all non-bool fields accept any bit pattern, and all `bool` fields were normalized to 0/1.
        let data = unsafe { uninit.assume_init() };
        Some(Self {
            header_word,
            steam_id,
            data,
        })
    }

    /// Leading 32-bit file header word before the SteamID64.
    pub fn header_word(&self) -> u32 {
        self.header_word
    }

    /// SteamID64 stored in the file header.
    pub fn steam_id(&self) -> u64 {
        self.steam_id
    }

    /// Borrowed safe read view of the parsed save data.
    pub fn as_ref(&self) -> SaveDataRef<'_> {
        SaveDataRef::from_ptr(NonNull::from(self.data.as_ref()))
    }
}

/// Owned offline `GameData.dat` buffer exposing [`GameDataRef`].
pub struct GameDataFile {
    steam_id: u64,
    data: Box<SaveSlotHeaders>,
}

impl GameDataFile {
    /// Parses and validates an on-disk `GameData.dat` byte buffer.
    pub fn from_bytes(bytes: &[u8]) -> Option<Self> {
        let expected = SYSTEM_OR_GAME_FILE_HEADER + size_of::<SaveSlotHeaders>();
        if bytes.len() != expected {
            return None;
        }
        let r = Reader::new(bytes);
        let steam_id = r.u64_at(0)?;
        let payload = r.bytes_at(SYSTEM_OR_GAME_FILE_HEADER, size_of::<SaveSlotHeaders>())?;
        let pr = Reader::new(payload);
        let signature = pr.u16_at(0)?;
        let version = pr.u16_at(2)?;
        if signature != SAVE_SIGNATURE || (version & SAVE_VERSION_MASK) != SAVE_VERSION_MAJOR {
            return None;
        }
        let mut uninit = Box::<SaveSlotHeaders>::new_uninit();
        // SAFETY: `payload` has exact `size_of::<SaveSlotHeaders>()` bytes and contains only primitive/newtype POD fields.
        let data = unsafe {
            copy_nonoverlapping(
                payload.as_ptr(),
                uninit.as_mut_ptr().cast::<u8>(),
                size_of::<SaveSlotHeaders>(),
            );
            uninit.assume_init()
        };
        Some(Self { steam_id, data })
    }

    /// SteamID64 stored in the file header.
    pub fn steam_id(&self) -> u64 {
        self.steam_id
    }

    /// Borrowed safe read view of the parsed global game data.
    pub fn as_ref(&self) -> GameDataRef<'_> {
        GameDataRef::from_ptr(NonNull::from(self.data.as_ref()))
    }
}

/// Owned offline `SystemData.dat` buffer exposing [`GraphicsConfigRef`].
pub struct SystemDataFile {
    steam_id: u64,
    data: Box<GraphicsConfig>,
}

impl SystemDataFile {
    /// Parses and validates an on-disk `SystemData.dat` byte buffer.
    pub fn from_bytes(bytes: &[u8]) -> Option<Self> {
        let expected = SYSTEM_OR_GAME_FILE_HEADER + size_of::<GraphicsConfig>();
        if bytes.len() != expected {
            return None;
        }
        let r = Reader::new(bytes);
        let steam_id = r.u64_at(0)?;
        let payload = r.bytes_at(SYSTEM_OR_GAME_FILE_HEADER, size_of::<GraphicsConfig>())?;
        let mut uninit = Box::<GraphicsConfig>::new_uninit();
        // SAFETY: `payload` has exact `size_of::<GraphicsConfig>()` bytes and contains only primitive/newtype POD fields.
        let data = unsafe {
            copy_nonoverlapping(
                payload.as_ptr(),
                uninit.as_mut_ptr().cast::<u8>(),
                size_of::<GraphicsConfig>(),
            );
            uninit.assume_init()
        };
        Some(Self { steam_id, data })
    }

    /// SteamID64 stored in the file header.
    pub fn steam_id(&self) -> u64 {
        self.steam_id
    }

    /// Borrowed safe read view of the parsed graphics configuration.
    pub fn as_ref(&self) -> GraphicsConfigRef<'_> {
        GraphicsConfigRef::from_ptr(NonNull::from(self.data.as_ref()))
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

/// Requests an asynchronous load of `save_slot_id` into memory without jumping to its saved phase.
#[allow(deprecated)]
pub fn request_load_save_slot(save_slot_id: SaveSlot) -> bool {
    // SAFETY: `RequestLoadSaveFromSlotIndex` checks device readiness and updates global save-load state.
    unsafe { RequestLoadSaveFromSlotIndex(save_slot_id) };
    *game_globals().SAVELOADING_STATE == SaveLoadingState::LOAD_FILE
}

/// Current save/load state machine status.
pub fn save_loading_state() -> SaveLoadingState {
    *game_globals().SAVELOADING_STATE
}

/// Arms the save loader to restore HAP checkpoints and world state on the next scene cleanup.
pub fn arm_save_restore_on_scene_cleanup() {
    *game_globals().SAVELOADING_STATE = SaveLoadingState::LOAD_FILE;
    *game_globals().g_SaveLoadStep = SaveLoadStep::SAVELOAD_STEP_AWAIT_SCENE_CLEANUP;
}

/// Sets the active combat difficulty on the current save.
#[allow(deprecated)]
pub fn set_game_difficulty(_scene: &mut Scene<'_>, difficulty: Difficulty) {
    // SAFETY: `&mut Scene` serializes writes to the active save settings.
    unsafe { SetGameDifficulity(difficulty) };
}
