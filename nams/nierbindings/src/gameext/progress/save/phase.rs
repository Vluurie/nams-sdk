//! Saved phase, transporter, spawn transform, and area progress views.

#![deny(unsafe_op_in_unsafe_fn)]

use std::marker::PhantomData;
use std::ptr::NonNull;

use crate::CCharArrayExt;
use crate::bindings::BOOL;
use crate::bindings::Hw::SaveData::{SaveDataPhase, SaveDataPhaseFlags};
use crate::bindings::Math::cVec4;
use crate::gameext::bytes::{msb_bit_get, msb_bit_set};

/// Read view of saved phase, transporter, spawn transform, and area progress flags.
#[derive(Clone, Copy)]
pub struct SavePhaseRef<'t> {
    ptr: NonNull<SaveDataPhase>,
    _token: PhantomData<(&'t (), *const ())>,
}

impl<'t> SavePhaseRef<'t> {
    pub(super) fn from_ptr(ptr: NonNull<SaveDataPhase>) -> Self {
        Self {
            ptr,
            _token: PhantomData,
        }
    }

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
    pub(super) fn from_ptr(ptr: NonNull<SaveDataPhase>) -> Self {
        Self {
            ptr,
            _token: PhantomData,
        }
    }

    fn data_mut(&mut self) -> &mut SaveDataPhase {
        // SAFETY: `&mut self` guarantees exclusive access to live `SaveDataPhase` for `'t`.
        unsafe { self.ptr.as_mut() }
    }

    /// A read view that cannot outlive this write view.
    pub fn as_ref(&self) -> SavePhaseRef<'_> {
        SavePhaseRef::from_ptr(self.ptr)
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
