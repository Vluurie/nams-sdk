//! The map controller: the ring of grids kept loaded around the player.
//!
//! Streaming the open world is the work of two controllers built on `cMapControllerBase`, one for
//! the high-detail grids and one for the low-detail ones. The high controller owns seven slots, the
//! player's own hex tile and the six around it. The map manager works out from the player's tile
//! which grid number each slot should hold, then ticks the controller, and each slot follows its
//! wanted grid through the steps below. The file records the slots take are pooled, and each record
//! has a file heap and a video memory heap of its own. Switching the system off, as a phase with a
//! room of its own does, empties every slot first.
//!
//! ```text
//!   player tile (q, r) ──► seven wanted grid numbers ──► slot 0..6
//!                                                          │ takes a file record
//!                                                          ▼
//!   wd1\g11217.dat + .dtt read ──► room built ──► MapInstance spawned ──► stable
//!                                                          │ wanted grid moves on
//!                                                          ▼
//!                                           map object released, files given back
//! ```
//!
//! NAMS widens the ring: with extended grid rings enabled the controller keeps up to four rings,
//! and the heaps the slots draw from grow with it.

use std::ptr::{self, null_mut};
use std::slice;

use crate::bindings::BOOL;
use crate::bindings::FileRead::FileHandle;
use crate::bindings::Hw::cVec3;
use crate::bindings::Math::cVec4;
use crate::bindings::cModel::Behavior::BehaviorScr;
use crate::bindings::cModel::Collision::COLHdr;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    DisableMapGrid, EnableMapSystem, IsMapGridReady, MapChunkLoaderIsInactive,
    MapGridInfoWrapper_GridIsReady, MapLoadingGridStatus, RequestMapGridLoad,
};
use crate::bindings::hap::{
    GridFileInfo, GridFileState, GridState, LayoutFileHdr, MapControllerInner, MapGridInfo,
    cHighMapController, cLodSlot, cMapControllerBase,
};
use crate::game_globals;
use crate::gameext::threads::Scene;

impl GridFileInfo {
    /// Returns the file info to its unused state. The list links are left alone.
    pub fn clear_for_reuse(&mut self) {
        self.room_read_info.grid_nr_2 = -1;
        self.mci = null_mut();
        self.room_read_info.file_info_state = GridFileState::INITIAL_STATE;
        self.room_read_info.dat_file_handle = FileHandle::new();
        self.room_read_info.dtt_file_handle = FileHandle::new();
        self.room_read_info.loader_handle = 0;
        self.room_read_info.room_built = BOOL::FALSE;
        self.room_read_info.load_retry_countdown = 0;
        self.room_read_info.asset_grid_nr = 0;
        self.room_read_info.heap_slot_index = -1;
        self.refCount = 0;
    }

    pub fn has_collision_file(&self) -> bool {
        let rri = &self.room_read_info;
        rri.room_built.get()
            && !rri.ext_info.dat.is_null()
            && unsafe { rri.ext_info.load_subfile::<COLHdr>("col", 0) }.is_some()
    }

    pub fn has_layout_file(&self) -> bool {
        let rri = &self.room_read_info;
        rri.room_built.get()
            && !rri.ext_info.dat.is_null()
            && unsafe { rri.ext_info.get_game_file_parts::<LayoutFileHdr>("Layout.lay") }.is_some()
    }
}

impl MapGridInfo {
    /// Active streaming file record bound to this grid slot, if any.
    pub fn file_info(&self) -> Option<&GridFileInfo> {
        // SAFETY: the slot pointer is either null or points to a live pooled `GridFileInfo`.
        unsafe { self.file_info.as_ref() }
    }

    pub fn file_info_mut(&mut self) -> Option<&mut GridFileInfo> {
        unsafe { self.file_info.as_mut() }
    }

    pub fn map_instance_mut(&mut self) -> Option<&mut BehaviorScr> {
        unsafe { self.behavior.as_mut() }
    }
}

impl MapControllerInner {
    /// Stack of unused pool entries; `free_stack_top` indexes the last valid one.
    fn free_stack(&mut self) -> &mut [*mut GridFileInfo] {
        let count = self.file_info_pool_capacity.max(0) as usize;
        if self.file_info_free_stack.is_null() {
            return &mut [];
        }
        unsafe { slice::from_raw_parts_mut(self.file_info_free_stack, count) }
    }

    /// Index of `info` in the file-info pool, -1 when it is not pool memory. The index doubles as
    /// the heap slot the grid's files are loaded into.
    pub fn pool_index(&self, info: &GridFileInfo) -> i32 {
        let pool = self.file_info_pool;
        let count = self.file_info_pool_capacity.max(0) as usize;
        let ptr = info as *const GridFileInfo;
        if pool.is_null() || ptr < pool || ptr >= unsafe { pool.add(count) } {
            return -1;
        }
        unsafe { ptr.offset_from(pool) as i32 }
    }

    /// The active file info that streams `grid_id`, if any.
    pub fn find_file_info(&mut self, grid_id: i32) -> Option<&mut GridFileInfo> {
        let mut node = self.file_infos;
        while let Some(info) = unsafe { node.as_mut() } {
            if info.room_read_info.asset_grid_nr == grid_id {
                return Some(info);
            }
            node = info.next;
        }
        None
    }

    /// Pops an unused file info, binds it to `grid_id` and links it in front of the active list.
    /// `None` when every pool entry is in use.
    pub fn acquire_file_info(&mut self, grid_id: i32) -> Option<&mut GridFileInfo> {
        let top = self.free_stack_top;
        if top < 0 {
            return None;
        }
        let slot = self.free_stack().get_mut(top as usize)?;
        let info_ptr = std::mem::replace(slot, null_mut());
        self.free_stack_top -= 1;
        let info = unsafe { info_ptr.as_mut() }?;
        info.clear_for_reuse();
        let pool_index = self.pool_index(info);
        info.room_read_info.asset_grid_nr = grid_id;
        info.room_read_info.heap_slot_index = pool_index;
        info.mci = &raw mut *self;
        if let Some(head) = unsafe { self.file_infos.as_mut() } {
            head.prev = &raw mut *info;
        }
        info.prev = null_mut();
        info.next = self.file_infos;
        self.file_infos = &raw mut *info;
        Some(info)
    }
}

impl cMapControllerBase {
    /// Number of grid slots configured in this controller.
    pub fn max_count(&self) -> i32 {
        self.map_grid_info_wrapper.max_count
    }

    /// Whether this controller accepts grid updates.
    pub fn is_active(&self) -> bool {
        self.map_grid_info_wrapper.is_active.get()
    }

    /// Slice of grid slots up to `max_count`, or empty when unallocated.
    pub fn grid_infos(&self) -> &[MapGridInfo] {
        let count = self.map_grid_info_wrapper.max_count.max(0) as usize;
        // SAFETY: `grid_infos` holds `max_count` contiguous `MapGridInfo` entries when non-null.
        match unsafe { self.map_grid_info_wrapper.grid_infos.as_ref() } {
            Some(first) => unsafe { slice::from_raw_parts(first, count) },
            None => &[],
        }
    }

    /// Mutable slice of grid slots up to `max_count`, or empty when unallocated.
    pub fn grid_infos_mut(&mut self) -> &mut [MapGridInfo] {
        let count = self.map_grid_info_wrapper.max_count.max(0) as usize;
        // SAFETY: `grid_infos` holds `max_count` contiguous `MapGridInfo` entries when non-null.
        match unsafe { self.map_grid_info_wrapper.grid_infos.as_mut() } {
            Some(first) => unsafe { slice::from_raw_parts_mut(first, count) },
            None => &mut [],
        }
    }
}

impl cHighMapController {
    /// Number of slots in this controller.
    pub fn max_count(&self) -> i32 {
        self.base.max_count()
    }

    /// Whether the controller currently accepts grid updates.
    pub fn is_active(&self) -> bool {
        self.base.is_active()
    }

    /// Slot array. Length = `max_count`. Empty if the underlying
    /// `grid_infos` pointer is null.
    pub fn grid_infos(&self) -> &[MapGridInfo] {
        self.base.grid_infos()
    }

    pub fn grid_infos_mut(&mut self) -> &mut [MapGridInfo] {
        self.base.grid_infos_mut()
    }

    /// Resets the spawn-initiated flag — engine re-runs the spawn pass.
    pub fn invalidate_spawn(&mut self) {
        self.base.map_grid_info_wrapper.initial_spawn_done = BOOL::FALSE;
    }

    pub fn lod_slots(&self) -> &[cLodSlot; 7] {
        unsafe { &*(&self.lodslot_1 as *const cLodSlot as *const [cLodSlot; 7]) }
    }

    pub fn slot_index(&self, grid: &MapGridInfo) -> Option<usize> {
        let first = self.base.map_grid_info_wrapper.grid_infos.cast_const();
        let count = usize::try_from(self.max_count()).unwrap_or(0);
        (0..count).find(|&index| ptr::eq(first.wrapping_add(index), grid))
    }

    #[allow(deprecated)]
    pub fn grid_ready(&mut self, grid_id: i32) -> bool {
        let wrapper = &mut self.base.map_grid_info_wrapper;
        // SAFETY: `wrapper` is a valid mutable reference to the controller's grid info wrapper.
        unsafe { MapGridInfoWrapper_GridIsReady(wrapper, grid_id) }.get()
    }

    pub fn has_loaded_grid(&self, grid: u32) -> bool {
        if self.base.initialized == 0 {
            return false;
        }
        let mut node = self.base.mci.file_infos;
        while let Some(info) = unsafe { node.as_ref() } {
            if info.room_read_info.asset_grid_nr as u32 == grid {
                return true;
            }
            node = info.next;
        }
        self.grid_infos().iter().any(|slot| {
            slot.grid_load_state == GridState::STABLE
                && slot.current_grid_id >= 0
                && slot.current_grid_id as u32 == grid
        })
    }
}

pub fn grid_active(grid: u32) -> bool {
    game_globals().HIGHMAP_CONTROLLER.has_loaded_grid(grid)
}

/// Requests the map grid system on or off; `false` while a previous request is still pending.
#[allow(deprecated)]
pub fn set_map_system_enabled(enabled: bool) -> bool {
    // SAFETY: forwards a 4-byte `BOOL` flag to `EnableMapSystem`.
    unsafe { EnableMapSystem(u32::from(enabled)).get() }
}

/// Snapshot of one active high-detail map grid slot.
#[derive(Clone, Copy, Debug)]
pub struct LoadedGrid {
    pub slot: usize,
    pub current_grid_id: i32,
    pub desired_grid_id: i32,
    pub position: cVec3,
    pub state: GridState,
    pub is_loading: bool,
    pub objects_committed: bool,
}

/// Active and pending slots in the high-detail map controller.
pub fn loaded_grids(_scene: &Scene<'_>) -> Vec<LoadedGrid> {
    game_globals()
        .HIGHMAP_CONTROLLER
        .grid_infos()
        .iter()
        .enumerate()
        .filter(|(_, info)| info.current_grid_id != -1 || info.desired_grid_id != -1)
        .map(|(slot, info)| LoadedGrid {
            slot,
            current_grid_id: info.current_grid_id,
            desired_grid_id: info.desired_grid_id,
            position: info.grid_position,
            state: info.grid_load_state,
            is_loading: info.is_loading.get(),
            objects_committed: info.map_objects_committed.get(),
        })
        .collect()
}

/// Whether automatic distance-based map grid streaming is enabled.
pub fn map_streaming_enabled(_scene: &Scene<'_>) -> bool {
    game_globals().g_MapSystemFullyEnabled.get()
}

/// Whether the map chunk loader has no pending reset, load, or unload in flight.
#[allow(deprecated)]
pub fn map_loader_idle(_scene: &Scene<'_>) -> bool {
    // SAFETY: read-only status query gated by the scene token.
    unsafe { MapChunkLoaderIsInactive() }.get()
}

/// Requests `grid_id` into high-detail slot `slot` at `position` while streaming is disabled.
#[allow(deprecated)]
pub fn request_grid(_scene: &mut Scene<'_>, slot: usize, grid_id: i32, position: cVec3) -> bool {
    let Ok(slot_index) = i32::try_from(slot) else {
        return false;
    };
    let mut spawn_pos = cVec4::new(position.x, position.y, position.z, 1.0);
    // SAFETY: `&mut Scene` proves exclusive scene-thread access and `spawn_pos` is valid.
    unsafe { RequestMapGridLoad(slot_index, grid_id, &mut spawn_pos) }.get()
}

/// Clears the desired grid in high-detail slot `slot` while streaming is disabled.
#[allow(deprecated)]
pub fn release_grid(_scene: &mut Scene<'_>, slot: usize) -> bool {
    let Ok(slot_index) = i32::try_from(slot) else {
        return false;
    };
    // SAFETY: `&mut Scene` proves exclusive scene-thread access.
    unsafe { DisableMapGrid(slot_index) }.get()
}

/// Whether `grid_id` is loaded in the high-detail controller with its layout, room filter, and effects ready.
#[allow(deprecated)]
pub fn grid_is_ready(_scene: &mut Scene<'_>, grid_id: i32) -> bool {
    game_globals().HIGHMAP_CONTROLLER.grid_ready(grid_id)
        // SAFETY: `&mut Scene` proves exclusive scene-thread access.
        && unsafe { IsMapGridReady(grid_id) }.get()
}

/// Whether any map grid is currently loading.
pub fn map_loading_grid_status() -> bool {
    // SAFETY: read-only status query.
    unsafe { MapLoadingGridStatus() }.get()
}
