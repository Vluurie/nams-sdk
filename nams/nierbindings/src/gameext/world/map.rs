//! The map: grids and how one is loaded.
//!
//! The world is cut into grids. The open world is a hexagonal mesh of tiles, each about 87 metres
//! from its neighbours, and a grid number names a tile by its two axial coordinates with the world
//! layer in front: `g11217` lies in layer 1. The engine streams the tiles around the player in and
//! out. Layer 5 grids are rooms of their own, loaded for a phase instead of by distance; the debug
//! room and every custom map live there.
//!
//! A grid is one archive pair, `wd1\g11217.dat` with its `.dtt`. Loading it reads the dat, spawns
//! the map object with the grid's collision, and takes a layout slot: the layout file inside the
//! dat says which objects stand in the grid, and their archives are requested before the layout is
//! placed. Objects that have no collision of their own are skipped by that pass.
//!
//! # Example
//!
//! A mod's map, from the content guide:
//!
//! ```toml
//! [[map]]
//! name = "the_golden_house"
//! grids = ["g5f100"]
//! phase = "pe04"
//! player_pos = [-1135.71, -35.0, -459.29, 0.0]
//! ```

#![deny(unsafe_op_in_unsafe_fn)]
#![deny(clippy::undocumented_unsafe_blocks)]

use std::cmp::Ordering;
use std::fmt::{Debug, Formatter, Result as FmtResult};
use std::hash::{Hash, Hasher};

use nams_sdk_derive::with_unchecked;

use crate::bindings::BOOL;
use crate::bindings::Hw::cVec3;
use crate::bindings::Math::cVec4;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    AllLightSources_checkFlashLightState, CheckTriggers_FindHitDisabledArea,
    MaybeCheckTriggerTouched, PositionIsInReadyHighresGrid, hap_NoAnimalArea_get_by_animal_pos,
    hap_RecoveryArea_get_on_hit_by_pos, hap_RecoveryState_start_fade,
};
use crate::bindings::hap::{Action, NoAnimalArea, RecoveryArea, RecoveryState};
use crate::game_globals;
use crate::gameext::cmodelext::get_grid_nr;
use crate::gameext::entity::layout::LayoutSlotRef;
use crate::gameext::threads::{CanPlay, Scene};

const HEX_Q_ORIGIN: i32 = 12;
const HEX_R_ORIGIN: i32 = 17;
const HEX_Q_STEP_X: f32 = 150.0;
const HEX_Q_STEP_Z: f32 = 86.602_54;
const HEX_R_STEP_Z: f32 = 173.205_08;
const HEX_DIRECTIONS: [(i32, i32); 6] = [(0, -1), (1, -1), (1, 0), (0, 1), (-1, 1), (-1, 0)];

/// Distance from a hex tile center to the midpoint of an edge, in meters.
pub const DISTANCE_BETWEEN_MAP_CHUNKS: f32 = 86.602_54;

/// One hexagonal map grid tile with its BCD `(q, r)`, packed grid number, and world center.
#[derive(Copy)]
pub struct GridTile {
    q: i32,
    r: i32,
    grid_nr: u32,
    center: cVec3,
}

impl Clone for GridTile {
    fn clone(&self) -> Self {
        *self
    }
}

impl Ord for GridTile {
    fn cmp(&self, other: &Self) -> Ordering {
        self.grid_nr.cmp(&other.grid_nr)
    }
}

impl PartialOrd for GridTile {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Hash for GridTile {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.grid_nr.hash(state);
    }
}

impl PartialEq for GridTile {
    fn eq(&self, other: &Self) -> bool {
        self.grid_nr == other.grid_nr
    }
}

impl Eq for GridTile {}

impl Debug for GridTile {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        f.debug_struct("GridTile")
            .field("q", &format!("{:x?}", self.q))
            .field("r", &format!("{:x?}", self.r))
            .field("center", &self.center)
            .field("grid_nr", &format!("{:x?}", self.grid_nr))
            .finish()
    }
}

/// Decodes a BCD-encoded grid coordinate (e.g. `0x13` -> `13`).
pub const fn hex_literal_to_decimal(mut value: i32) -> i32 {
    let mut result = 0;
    let mut base = 1;

    while value > 0 {
        let digit = value % 16;
        result += digit * base;
        base *= 10;
        value /= 16;
    }

    result
}

/// Encodes a linear decimal grid coordinate into BCD (e.g. `13` -> `0x13`).
pub const fn decimal_literal_to_hex(value: i32) -> i32 {
    let mut result = 0;
    let mut base = 1;
    let mut n = value;

    while n > 0 {
        let digit = n % 10;
        if digit > 0xF {
            panic!("Invalid hex digit in input");
        }
        result += digit * base;
        base *= 16;
        n /= 10;
    }

    result
}

const _: () = assert!(hex_literal_to_decimal(0x13) == 13);
const _: () = assert!(decimal_literal_to_hex(13) == 0x13);

/// Whether a grid carries layout data (`wd2` and `wd4` have none).
pub const fn grid_has_layout(grid_nr: i32) -> bool {
    !matches!(grid_nr & 0xf0000, 0x20000 | 0x40000)
}

/// Whether `pos` lies inside a ready high-resolution map grid (or streaming is not fully enabled).
#[with_unchecked]
#[allow(deprecated)]
pub fn is_position_in_ready_highres_grid(_token: &impl CanPlay, mut pos: cVec3) -> bool {
    if !pos.is_finite() {
        return false;
    }
    // SAFETY: `pos` is a local read-only vector and caller upholds the thread invariant.
    unsafe { PositionIsInReadyHighresGrid(&mut pos) }.get()
}

/// Whether `pos` lies inside an active flashlight trigger volume.
#[with_unchecked]
#[allow(deprecated)]
pub fn is_in_flashlight_zone(_token: &impl CanPlay, mut pos: cVec3) -> bool {
    if !pos.is_finite() {
        return false;
    }
    // SAFETY: `pos` is a local read-only vector and caller upholds the thread invariant.
    unsafe { AllLightSources_checkFlashLightState(game_globals().LIGHT_SOURCES_LIST.as_ptr(), &mut pos) }
        .get()
}

/// Finds the closest point on an active path trigger curve near `pos`, returning `None` when none overlaps or `pos` is not finite.
#[with_unchecked]
#[allow(deprecated)]
pub fn find_closest_point_on_active_path_curve(
    _token: &impl CanPlay,
    pos: cVec3,
    check_active: bool,
    check_area: bool,
) -> Option<cVec3> {
    if !pos.is_finite() {
        return None;
    }
    let mut out = cVec3::ZERO;
    let mut query = cVec4::new(pos.x, pos.y, pos.z, 1.0);
    // SAFETY: `out` and `query` are valid locals and caller upholds the thread invariant.
    let hit = unsafe {
        MaybeCheckTriggerTouched(&mut out, &mut query, BOOL::from(check_active), BOOL::from(check_area))
    };
    hit.then_some(out)
}

/// Returns the active hit-disabled area action overlapping `pos`, or `None` when outside any disabled area.
#[with_unchecked]
#[allow(deprecated)]
pub fn find_hit_disabled_area<'t>(_token: &'t impl CanPlay, mut pos: cVec3) -> Option<&'t Action> {
    if !pos.is_finite() {
        return None;
    }
    // SAFETY: `pos` is a valid local and the returned action pointer is checked for null.
    unsafe { CheckTriggers_FindHitDisabledArea(&mut pos).as_ref() }
}

/// Returns the active recovery area overlapping `pos`, or `None` when outside any recovery area.
#[with_unchecked]
#[allow(deprecated)]
pub fn find_recovery_area<'t>(_token: &'t impl CanPlay, pos: cVec3) -> Option<&'t RecoveryArea> {
    if !pos.is_finite() {
        return None;
    }
    let mut query = cVec4::new(pos.x, pos.y, pos.z, 1.0);
    // SAFETY: `query` is a valid local and the returned recovery area pointer is checked for null.
    unsafe { hap_RecoveryArea_get_on_hit_by_pos(&mut query).as_ref() }
}

/// Returns the active no-animal area overlapping `pos`, or `None` when outside any no-animal area.
#[with_unchecked]
#[allow(deprecated)]
pub fn find_no_animal_area<'t>(_token: &'t impl CanPlay, pos: cVec3) -> Option<&'t NoAnimalArea> {
    if !pos.is_finite() {
        return None;
    }
    let mut query = cVec4::new(pos.x, pos.y, pos.z, 1.0);
    // SAFETY: `query` is a valid local and the returned no-animal area pointer is checked for null.
    unsafe { hap_NoAnimalArea_get_by_animal_pos(&mut query).as_ref() }
}

impl RecoveryState {
    /// Starts the fade-out recovery transition on this recovery state.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn start_fade(&mut self, _scene: &mut Scene<'_>) {
        // SAFETY: `self` is a live `RecoveryState` and caller upholds the thread invariant.
        unsafe { hap_RecoveryState_start_fade(self) };
    }
}

impl GridTile {
    /// Distance from a hex tile center to the midpoint of an edge, in meters.
    pub const TILE_DISTANCE: f32 = 86.60254;

    /// BCD-encoded `q` coordinate.
    pub const fn q(&self) -> i32 {
        self.q
    }

    /// BCD-encoded `r` coordinate.
    pub const fn r(&self) -> i32 {
        self.r
    }

    /// World-space center of this tile.
    pub const fn center(&self) -> cVec3 {
        self.center
    }

    /// Packed grid number including layer nibble and BCD coordinates.
    pub const fn grid_nr(&self) -> u32 {
        self.grid_nr
    }

    /// Builds a tile from its packed grid number and explicit world center.
    pub const fn new(room_nr: u32, center: cVec3) -> Self {
        let rest = room_nr & 0xFFFF;
        let q = ((rest >> 8) & 0xFF) as u8;
        let r = (rest & 0xFF) as u8;

        Self {
            center,
            q: q as i32,
            r: r as i32,
            grid_nr: room_nr,
        }
    }

    /// World center of the hex grid at linear axial coordinates `(q, r)`.
    pub const fn center_for_coords(q: i32, r: i32) -> cVec3 {
        let dq = (q - HEX_Q_ORIGIN) as f32;
        let dr = (r - HEX_R_ORIGIN) as f32;
        cVec3::new(
            dq * HEX_Q_STEP_X,
            0.0,
            dq * HEX_Q_STEP_Z + dr * HEX_R_STEP_Z,
        )
    }

    /// Linear axial coordinates `(q, r)` decoded from the BCD fields.
    pub const fn coords(&self) -> (i32, i32) {
        (hex_literal_to_decimal(self.q), hex_literal_to_decimal(self.r))
    }

    /// Grid tile at linear axial coordinates `(q, r)` for the active phase.
    pub fn from_coords(q: i32, r: i32, lowres: bool) -> Self {
        let grid_nr = get_grid_nr(q, r, lowres);
        Self::new(grid_nr, Self::center_for_coords(q, r))
    }

    /// Grid tile decoded from `grid_nr` with its computed hex world center.
    pub const fn from_grid_nr(grid_nr: u32) -> Self {
        let q_bcd = ((grid_nr >> 8) & 0xFF) as i32;
        let r_bcd = (grid_nr & 0xFF) as i32;
        let center = Self::center_for_coords(
            hex_literal_to_decimal(q_bcd),
            hex_literal_to_decimal(r_bcd),
        );
        Self::new(grid_nr, center)
    }

    /// The six adjacent hex tiles around this tile for the active phase.
    pub fn neighbors(&self, lowres: bool) -> [GridTile; 6] {
        let (q, r) = self.coords();
        HEX_DIRECTIONS.map(|(dq, dr)| Self::from_coords(q + dq, r + dr, lowres))
    }

    /// All hex tiles at exact hex distance `radius` from this tile (`radius == 0` returns `[self]`).
    pub fn ring(&self, radius: i32, lowres: bool) -> Vec<GridTile> {
        if radius < 0 {
            return Vec::new();
        }
        if radius == 0 {
            return vec![*self];
        }
        let (q0, r0) = self.coords();
        let mut out = Vec::with_capacity((6 * radius) as usize);
        for dq in -radius..=radius {
            for dr in -radius..=radius {
                let ds = -(dq + dr);
                if dq.abs().max(dr.abs()).max(ds.abs()) == radius {
                    out.push(Self::from_coords(q0 + dq, r0 + dr, lowres));
                }
            }
        }
        out
    }

    /// Grid tile for BCD-encoded `(q, r)`.
    #[deprecated(
        note = "takes BCD coordinates; use GridTile::from_coords(q, r, lowres) or GridTile::from_grid_nr(grid_nr) instead"
    )]
    pub fn from_qr(q: i32, r: i32) -> Option<Self> {
        if q < 0 || r < 0 {
            return None;
        }
        Some(Self::from_coords(
            hex_literal_to_decimal(q),
            hex_literal_to_decimal(r),
            false,
        ))
    }

    /// Whether this tile's layer carries layout data.
    pub const fn has_layout(&self) -> bool {
        grid_has_layout(self.grid_nr as i32)
    }

    /// Archive path `wd<layer>\g<grid_nr>.dat`.
    pub fn get_dat_path(&self) -> String {
        self.get_path("dat")
    }

    /// Archive path `wd<layer>\g<grid_nr>.dtt`.
    pub fn get_dtt_path(&self) -> String {
        self.get_path("dtt")
    }

    fn get_path(&self, extension: &str) -> String {
        let grid_nr = self.grid_nr();
        let first_num = grid_nr >> 0x10 & 0xf;
        format!("wd{first_num:x?}\\g{grid_nr:5x?}.{extension}")
    }

    /// Read view of the resident layout slot bound to this tile, if any.
    pub fn layout<'t>(&self, scene: &'t Scene<'_>) -> Option<LayoutSlotRef<'t>> {
        LayoutSlotRef::by_grid(scene, self.grid_nr as i32)
    }
}
