//! Network, corpse body, tutorial, radar, and colosseum save views.

#![deny(unsafe_op_in_unsafe_fn)]

use std::marker::PhantomData;
use std::ptr::NonNull;

use crate::CCharArrayExt;
use crate::bindings::BOOL;
use crate::bindings::Hw::SaveData::{BodyData, ColosseumRecord, UnkwnSaveData1};
use crate::bindings::Math::cVec4;
use crate::bindings::app::Enums::eObj;
use crate::gameext::bytes::{msb_bit_get, msb_bit_set};
use crate::gameext::runtime::stringext::CWcharArrayExt;

impl UnkwnSaveData1 {
    /// Whether a progress or ending unlock flag bit is set.
    pub fn has_progress_flag(&self, bit: usize) -> bool {
        msb_bit_get(&self.progress_and_ending_flags, bit)
    }
}

/// Read view of network, corpse body, tutorial, radar, and colosseum save data.
#[derive(Clone, Copy)]
pub struct SaveExtrasRef<'t> {
    ptr: NonNull<UnkwnSaveData1>,
    _token: PhantomData<(&'t (), *const ())>,
}

impl<'t> SaveExtrasRef<'t> {
    pub(super) fn from_ptr(ptr: NonNull<UnkwnSaveData1>) -> Self {
        Self {
            ptr,
            _token: PhantomData,
        }
    }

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
    pub(super) fn from_ptr(ptr: NonNull<UnkwnSaveData1>) -> Self {
        Self {
            ptr,
            _token: PhantomData,
        }
    }

    fn data_mut(&mut self) -> &mut UnkwnSaveData1 {
        // SAFETY: `&mut self` guarantees exclusive access to live `UnkwnSaveData1` for `'t`.
        unsafe { self.ptr.as_mut() }
    }

    /// A read view that cannot outlive this write view.
    pub fn as_ref(&self) -> SaveExtrasRef<'_> {
        SaveExtrasRef::from_ptr(self.ptr)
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
