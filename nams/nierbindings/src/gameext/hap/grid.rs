//! The grid HAP registry.

use crate::bindings::Hw::cHeapInfo;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{HapGridGroup_LoadHapGrids, HapGridGroup_updateLoadByID};
use crate::bindings::hap::GridCategories::{Entry, GridCategory};
use crate::bindings::hap::cRoomReadInfo;

impl GridCategory {
    /// Registered grid HAPs, one per loaded grid.
    pub fn entries(&self) -> &[Entry] {
        self.static_arr_entries_32.as_slice()
    }

    /// The id of the HAP group that holds the grid HAP of `grid_id`, `None` when no grid HAP with that id is registered.
    pub fn group_of(&self, grid_id: i32) -> Option<u32> {
        self.entries()
            .iter()
            .find(|entry| entry.gridID == grid_id)
            .map(|entry| entry.group)
    }

    /// Creates a HAP group named `g` plus the grid id in five hex digits for the grid `rri` reads, registers it, loads that grid's HAP from its file into it and, when that load succeeds, checks the tokens of every loaded group again; grid ids 0x5000 to 0x6000, 0x20000 to 0x2ffff and 0x40000 to 0x4ffff and an id already registered do nothing, and with the registry full nothing is registered or loaded.
    #[allow(deprecated)]
    pub fn load_grid(&mut self, rri: &mut cRoomReadInfo) {
        unsafe { HapGridGroup_LoadHapGrids(self, rri) }
    }

    /// When the grid `rri` reads has a registered grid HAP and its id lies outside 0x5000 to 0x6000, 0x20000 to 0x2ffff and 0x40000 to 0x4ffff, checks the tokens of every loaded group against the current state again; otherwise does nothing.
    #[allow(deprecated)]
    pub fn apply_grid_loaded(&mut self, rri: &mut cRoomReadInfo) {
        unsafe { HapGridGroup_updateLoadByID(self, rri) }
    }

    /// Grid HAPs the registry can hold. `LoadHapGrids` skips a grid's HAP once the registry is
    /// full, so this must stay above the number of grids resident at once.
    pub fn entry_capacity(&self) -> usize {
        self.static_arr_entries_32.capacity()
    }

    /// Repoints the registry at `capacity` entries allocated from `heap`, past the 32 inline
    /// slots. The inline storage is part of the global and stays unused.
    ///
    /// # Safety
    /// Runs after `HapGroupGrid::Init` set the vtables and before any grid loads, and `heap`
    /// outlives the registry's use.
    pub unsafe fn grow_registry(&mut self, capacity: usize, heap: &mut cHeapInfo) -> bool {
        if capacity <= self.static_arr_entries_32.capacity() {
            return true;
        }
        let entries = heap.alloc_array::<Entry>(capacity);
        let ids = heap.alloc_array::<i32>(capacity);
        if entries.is_null() || ids.is_null() {
            return false;
        }
        unsafe {
            self.static_arr_entries_32.rebind_storage(entries, capacity);
            self.arr_int.rebind_storage(ids, capacity);
        }
        true
    }
}
