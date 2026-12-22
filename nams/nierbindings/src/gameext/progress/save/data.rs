//! Top-level read and write views of a save slot's `SaveData`.

#![deny(unsafe_op_in_unsafe_fn)]

use std::marker::PhantomData;
use std::ptr::NonNull;

use crate::CCharArrayExt;
use crate::bindings::GameGlobals;
use crate::bindings::Hw::SaveData::{EKeyboardAction, LastPlayedAt, SaveData, SaveSlot};
use crate::gameext::bytes::{msb_bit_get, msb_bit_set};
use crate::gameext::runtime::stringext::CWcharArrayExt;
use crate::gameext::threads::CanTouchEntities;

use super::extras::{SaveExtrasMut, SaveExtrasRef};
use super::files::{load_save_data, request_slot_rewrite, reset_save_data};
use super::phase::{SavePhaseMut, SavePhaseRef};
use super::player::{SavePlayerMut, SavePlayerRef};
use super::settings::{SaveKeybindsMut, SaveKeybindsRef, SaveSettingsMut, SaveSettingsRef};

/// Read view of the loaded save data, valid while the token is borrowed.
#[derive(Clone, Copy)]
pub struct SaveDataRef<'t> {
    ptr: NonNull<SaveData>,
    _token: PhantomData<(&'t (), *const ())>,
}

impl<'t> SaveDataRef<'t> {
    pub(super) fn from_ptr(ptr: NonNull<SaveData>) -> Self {
        Self {
            ptr,
            _token: PhantomData,
        }
    }

    /// Borrows the loaded save data for read-only inspection.
    pub fn of(_token: &'t impl CanTouchEntities) -> Self {
        // SAFETY: `GameGlobals::ptr()` is initialized and `_token` prevents concurrent scene writes.
        let ptr = unsafe {
            NonNull::new_unchecked((*GameGlobals::ptr()).CURRENT_LOADED_SAVEDATA.as_ptr())
        };
        Self::from_ptr(ptr)
    }

    fn data(self) -> &'t SaveData {
        // SAFETY: `self.ptr` points to live save data for `'t`.
        unsafe { self.ptr.as_ref() }
    }

    /// Read view of player progression, cosmetics, pod, and encyclopedia flags.
    pub fn player(self) -> SavePlayerRef<'t> {
        SavePlayerRef::from_ptr(NonNull::from(&self.data().player_data))
    }

    /// Read view of network, corpse body, tutorial, radar, and colosseum save fields.
    pub fn extras(self) -> SaveExtrasRef<'t> {
        SaveExtrasRef::from_ptr(NonNull::from(&self.data().unkwnsave1))
    }

    /// Read view of saved phase, transporter, spawn transform, and area progress flags.
    pub fn phase(self) -> SavePhaseRef<'t> {
        SavePhaseRef::from_ptr(NonNull::from(&self.data().savePhaseData))
    }

    /// Read view of active gameplay, camera, and audio settings.
    pub fn settings(self) -> SaveSettingsRef<'t> {
        SaveSettingsRef::from_ptr(NonNull::from(&self.data().settings_ext.settings))
    }

    /// Read view of backup settings captured during Bunker wakeup setup.
    pub fn wakeup_saved_settings(self) -> SaveSettingsRef<'t> {
        SaveSettingsRef::from_ptr(NonNull::from(&self.data().settings_ext.wakeup_saved_settings))
    }

    /// Read view of the controller button-to-input mapping table.
    pub fn controller_keybinds(self) -> SaveKeybindsRef<'t> {
        SaveKeybindsRef::from_ptr(NonNull::from(&self.data().settings_ext.controller_keybinds))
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
        SaveDataRef::from_ptr(self.ptr)
    }

    /// Read view of player progression, cosmetics, pod, and encyclopedia flags.
    pub fn player(&self) -> SavePlayerRef<'_> {
        self.as_ref().player()
    }

    /// Write view of player progression, cosmetics, pod, and encyclopedia flags.
    pub fn player_mut(&mut self) -> SavePlayerMut<'_> {
        SavePlayerMut::from_ptr(NonNull::from(&mut self.data_mut().player_data))
    }

    /// Read view of network, corpse body, tutorial, radar, and colosseum save fields.
    pub fn extras(&self) -> SaveExtrasRef<'_> {
        self.as_ref().extras()
    }

    /// Write view of network, corpse body, tutorial, radar, and colosseum save fields.
    pub fn extras_mut(&mut self) -> SaveExtrasMut<'_> {
        SaveExtrasMut::from_ptr(NonNull::from(&mut self.data_mut().unkwnsave1))
    }

    /// Read view of saved phase, transporter, spawn transform, and area progress flags.
    pub fn phase(&self) -> SavePhaseRef<'_> {
        self.as_ref().phase()
    }

    /// Write view of saved phase, transporter, spawn transform, and area progress flags.
    pub fn phase_mut(&mut self) -> SavePhaseMut<'_> {
        SavePhaseMut::from_ptr(NonNull::from(&mut self.data_mut().savePhaseData))
    }

    /// Read view of active gameplay, camera, and audio settings.
    pub fn settings(&self) -> SaveSettingsRef<'_> {
        self.as_ref().settings()
    }

    /// Write view of active gameplay, camera, and audio settings.
    pub fn settings_mut(&mut self) -> SaveSettingsMut<'_> {
        SaveSettingsMut::from_ptr(NonNull::from(&mut self.data_mut().settings_ext.settings))
    }

    /// Read view of backup settings captured during Bunker wakeup setup.
    pub fn wakeup_saved_settings(&self) -> SaveSettingsRef<'_> {
        self.as_ref().wakeup_saved_settings()
    }

    /// Write view of backup settings captured during Bunker wakeup setup.
    pub fn wakeup_saved_settings_mut(&mut self) -> SaveSettingsMut<'_> {
        SaveSettingsMut::from_ptr(NonNull::from(
            &mut self.data_mut().settings_ext.wakeup_saved_settings,
        ))
    }

    /// Read view of the controller button-to-input mapping table.
    pub fn controller_keybinds(&self) -> SaveKeybindsRef<'_> {
        self.as_ref().controller_keybinds()
    }

    /// Write view of the controller button-to-input mapping table.
    pub fn controller_keybinds_mut(&mut self) -> SaveKeybindsMut<'_> {
        SaveKeybindsMut::from_ptr(NonNull::from(
            &mut self.data_mut().settings_ext.controller_keybinds,
        ))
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
