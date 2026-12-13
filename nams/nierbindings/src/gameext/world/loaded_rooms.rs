//! Loaded rooms and room id lookups.

#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    GetHighresGridNrForLocation, GetPlayerLocation, GetRoomIdFromGrid,
};
use crate::bindings::sys::GlobalPhase;
use crate::game_globals;
use crate::gameext::threads::Scene;

/// Where a room of the room table stands in loading.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RoomLoadState {
    /// Taken; its files are requested on the next frame.
    Requested,
    /// Its `.dat` and `.dtt` archives and its effect file are being read.
    Reading,
    /// Its graphic adjust and mesh control data are being set up, over several frames.
    Building,
    /// Loaded; stays until its last holder lets it go.
    Ready,
    /// Let go; its data is taken down on the next frame.
    Unloading,
    /// Being freed; its files are released and the slot emptied a few frames later.
    Releasing,
}

impl RoomLoadState {
    pub(crate) const fn from_raw(raw: u32) -> Option<Self> {
        match raw {
            1 => Some(Self::Requested),
            2 => Some(Self::Reading),
            3 => Some(Self::Building),
            4 => Some(Self::Ready),
            5 => Some(Self::Unloading),
            6 => Some(Self::Releasing),
            _ => None,
        }
    }
}

/// One taken slot of the room table.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct LoadedRoom {
    /// Room id, `0x120` for the archive `st1/r120.dat`.
    pub room_id: i32,
    /// Where the room stands in loading.
    pub state: RoomLoadState,
}

impl LoadedRoom {
    /// Number of the `st` folder the room's archive lies in: the room id above its low 8 bits.
    pub const fn stage(&self) -> i32 {
        self.room_id >> 8
    }
}

/// Rooms of the room table in slot order, at most 16; empty slots are left out.
pub fn loaded_rooms(_scene: &Scene<'_>) -> Vec<LoadedRoom> {
    game_globals()
        .MAP_FILTER_ARR_16
        .iter()
        .filter_map(|slot| {
            Some(LoadedRoom {
                room_id: slot.room_id,
                state: RoomLoadState::from_raw(slot.state)?,
            })
        })
        .collect()
}

/// Room id belonging to `grid_nr` in the active phase group.
pub fn room_for_grid(_scene: &Scene<'_>, grid_nr: i32) -> i32 {
    room_no_from_grid_nr(grid_nr)
}

/// Room id at the player's current position, or 0 when unavailable.
pub fn current_room(_scene: &Scene<'_>) -> u32 {
    get_current_room_no()
}

/// Whether `room_id` occupies a slot in the room filter table.
pub fn is_room_filter_active(_scene: &Scene<'_>, room_id: i32) -> bool {
    room_filter_active(room_id)
}

/// Whether `room_id` is listed in the global room token group.
pub fn is_global_room_active(_scene: &Scene<'_>, room_id: u32) -> bool {
    global_room_active(room_id)
}

/// Room id belonging to `grid_nr` in the current phase group.
pub fn room_no_from_grid_nr(grid_nr: i32) -> i32 {
    let phase = GlobalPhase::current().group();
    // SAFETY: pure lookup against phase/grid tables.
    unsafe { GetRoomIdFromGrid(grid_nr, phase) }
}

/// Room id at the player's current position, or 0 when unavailable.
#[allow(deprecated)]
pub fn get_current_room_no() -> u32 {
    // SAFETY: null-checked player location pointer passed to grid and room lookups.
    unsafe {
        let location_ptr = GetPlayerLocation();
        if location_ptr.is_null() {
            return 0;
        }
        let grid_nr = GetHighresGridNrForLocation(&mut *location_ptr);
        room_no_from_grid_nr(grid_nr as i32) as u32
    }
}

/// Whether `room_id` currently occupies a slot in the room filter table.
pub fn room_filter_active(room_id: i32) -> bool {
    game_globals()
        .MAP_FILTER_ARR_16
        .iter()
        .any(|f| f.state != 0 && f.room_id == room_id)
}

/// Whether `room_id` is currently listed in `HapGroupGlobalRoom`.
pub fn global_room_active(room_id: u32) -> bool {
    game_globals()
        .HapGroupGlobalRoom
        .tokens
        .into_iter()
        .any(|token| u32::try_from(token.id).unwrap_or(0) == room_id)
}
