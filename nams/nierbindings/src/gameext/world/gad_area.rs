//! Graphic adjust areas: where a room's look changes.
//!
//! Each loaded room brings a list of areas from its `GAArea.bxm`. An area is a volume in the room,
//! or the room itself, and names the look that holds while the player is in it. Every frame the
//! first area of the room that contains the player wins, and the GAD manager blends toward its
//! look. NAMS adds areas from `[[graphic_adjust]]`, and the graphic adjust editor moves them while
//! the game runs:
//!
//! ```toml
//! [[graphic_adjust]]
//! room = 0x110
//! name = "my_night_look"
//! filter_id = 0xee
//! transition_frame = 1
//!
//! [graphic_adjust.volume]
//! trans = [241.6, 9.5, 650.3]
//! top = 109.5
//! bottom = -90.5
//! points = [[291.6, 600.3], [291.6, 700.3], [191.6, 700.3], [191.6, 600.3]]
//! ```

use std::ffi::CStr;
use std::marker::PhantomData;
use std::ptr::{NonNull, null_mut};

use nams_sdk_derive::with_unchecked;

use crate::bindings::BOOL;
use crate::bindings::Hw::cVec3;
use crate::bindings::Managers::Parsing::Xml::PrimAtData::{PrimAtHexahedron, PrimAtHexahedronHigh};
use crate::bindings::Math::cVec4;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    PrimAtData_InitDefaultBox, PrimAtData_IsOutside, SetMapFilter, SetZoneFilter,
};
use crate::bindings::sys::{GraphicAdjustInfo, MapFilter, PrimAtData};
use crate::gameext::threads::Scene;
use crate::gameext::world::loaded_rooms::RoomLoadState;
use crate::{CCharArrayExt, CStrPtr, game_globals};

pub const PRIM_TYPE_HEXAHEDRON: u32 = 2;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hexahedron {
    pub points: [[f32; 2]; 4],
    pub top: f32,
    pub bottom: f32,
}

impl PrimAtData {
    /// Returns whether the given point lies outside this area primitive.
    #[allow(deprecated)]
    pub fn contains_point(&mut self, mut point: cVec4) -> bool {
        // SAFETY: `self` is a valid mutable `PrimAtData` and `point` is a valid local.
        unsafe { PrimAtData_IsOutside(self, &mut point) != 0 }
    }
}

impl PrimAtHexahedronHigh {
    /// Initializes this hexahedron volume to the default unit box.
    #[allow(deprecated)]
    pub fn init_default_box(&mut self) {
        // SAFETY: `self` is a live `PrimAtHexahedronHigh`, exclusively borrowed for initialization.
        unsafe { PrimAtData_InitDefaultBox(self) };
    }
}

impl PrimAtHexahedron {
    pub fn read_volume(&self) -> Hexahedron {
        Hexahedron {
            points: [
                [self.point0.x, self.point0.z],
                [self.point1.x, self.point1.z],
                [self.point2.x, self.point2.z],
                [self.point3.x, self.point3.z],
            ],
            top: self.top,
            bottom: self.bottom,
        }
    }

    pub fn write_volume(&mut self, volume: &Hexahedron) {
        self.point0.x = volume.points[0][0];
        self.point0.z = volume.points[0][1];
        self.point1.x = volume.points[1][0];
        self.point1.z = volume.points[1][1];
        self.point2.x = volume.points[2][0];
        self.point2.z = volume.points[2][1];
        self.point3.x = volume.points[3][0];
        self.point3.z = volume.points[3][1];
        self.top = volume.top;
        self.bottom = volume.bottom;
        self.refresh_edge_cache();
    }

    pub fn refresh_edge_cache(&mut self) {
        self.edge10.x = self.point1.x - self.point0.x;
        self.edge10.z = self.point1.z - self.point0.z;
        self.edge30.x = self.point3.x - self.point0.x;
        self.edge30.z = self.point3.z - self.point0.z;
        self.edge32.x = self.point3.x - self.point2.x;
        self.edge32.z = self.point3.z - self.point2.z;
        self.edge12.x = self.point1.x - self.point2.x;
        self.edge12.z = self.point1.z - self.point2.z;
    }

    pub fn translate(&mut self, delta: cVec3) {
        let mut volume = self.read_volume();
        for point in &mut volume.points {
            point[0] += delta.x;
            point[1] += delta.z;
        }
        volume.top += delta.y;
        volume.bottom += delta.y;
        self.write_volume(&volume);
    }

    pub fn contains(&self, x: f32, y: f32, z: f32) -> bool {
        let v = self.read_volume();
        if y < v.bottom || y >= v.top {
            return false;
        }
        let [p0, p1, p2, p3] = v.points;
        let (ax, az) = (x - p0[0], z - p0[1]);
        let (cx, cz) = (x - p2[0], z - p2[1]);
        let e01 = (p1[0] - p0[0], p1[1] - p0[1]);
        let e03 = (p3[0] - p0[0], p3[1] - p0[1]);
        let e23 = (p3[0] - p2[0], p3[1] - p2[1]);
        let e21 = (p1[0] - p2[0], p1[1] - p2[1]);

        ax * e01.1 <= az * e01.0
            && cx * e23.1 <= cz * e23.0
            && az * e03.0 <= ax * e03.1
            && cz * e21.0 <= cx * e21.1
    }

    pub fn center(&self) -> cVec3 {
        let volume = self.read_volume();
        let (mut x, mut z) = (0.0, 0.0);
        for point in &volume.points {
            x += point[0];
            z += point[1];
        }
        cVec3::new(x / 4.0, (volume.top + volume.bottom) * 0.5, z / 4.0)
    }
}

impl GraphicAdjustInfo {
    pub fn name(&self) -> String {
        self.filter_name.to_string_acp()
    }

    pub fn has_name(&self, name: &CStr) -> bool {
        self.filter_name
            .to_str()
            .is_ok_and(|n| name.to_str().is_ok_and(|other| n == other))
    }

    pub fn contains_point(&self, point: &mut cVec4) -> bool {
        if self.prim_at_data.is_null() {
            return false;
        }
        let res = unsafe { PrimAtData_IsOutside(self.prim_at_data, point) };
        res == 1
    }

    pub fn hexahedron(&self) -> Option<&PrimAtHexahedron> {
        let prim = unsafe { self.prim_at_data.as_ref()? };
        if u32::from(prim.typeOfPrim) != PRIM_TYPE_HEXAHEDRON {
            return None;
        }
        Some(unsafe { &*(prim as *const _ as *const PrimAtHexahedron) })
    }

    pub fn hexahedron_mut(&mut self) -> Option<&mut PrimAtHexahedron> {
        let prim = unsafe { self.prim_at_data.as_mut()? };
        if u32::from(prim.typeOfPrim) != PRIM_TYPE_HEXAHEDRON {
            return None;
        }
        Some(unsafe { &mut *(prim as *mut _ as *mut PrimAtHexahedron) })
    }
}

impl MapFilter {
    pub fn graphic_adjust_infos(&self) -> Vec<&'static mut GraphicAdjustInfo> {
        let mut out = Vec::new();
        let mut current = self.start;
        while !current.is_null() && current != self.end {
            let gai = unsafe { &mut *current };
            current = gai.next;
            out.push(gai);
        }
        out
    }

    pub fn remove_graphic_adjust_infos(&mut self, name: &CStr) -> usize {
        let mut removed = 0;
        for gai in self.graphic_adjust_infos() {
            if !gai.has_name(name) {
                continue;
            }
            let node = gai as *mut GraphicAdjustInfo;
            unsafe {
                let prev = (*node).prev;
                let next = (*node).next;
                if !prev.is_null() {
                    (*prev).next = next;
                }
                if !next.is_null() {
                    (*next).prev = prev;
                }
                if self.start == node {
                    self.start = next;
                }

                (*node).suspend = BOOL::TRUE;
                (*node).prim_at_data = null_mut();
                (*node).prev = null_mut();
                (*node).next = self.gai_2;
                if !self.gai_2.is_null() {
                    (*self.gai_2).prev = node;
                }
                self.gai_2 = node;
                self.gai_count -= 1;
            }
            removed += 1;
        }
        removed
    }

    pub fn find_graphic_adjust_info(&self, name: &CStr) -> Option<&'static mut GraphicAdjustInfo> {
        self.graphic_adjust_infos()
            .into_iter()
            .find(|gai| gai.has_name(name))
    }

    /// Takes a reference on the filter slot of `room_id`, claiming a free slot when the room has
    /// none yet; `None` when all 16 slots are taken.
    pub fn acquire(room_id: i32) -> Option<&'static mut MapFilter> {
        let filters = &mut game_globals().MAP_FILTER_ARR_16;
        let index = match filters
            .iter()
            .position(|f| f.state != 0 && f.room_id == room_id)
        {
            Some(index) => index,
            None => {
                let index = filters.iter().position(|f| f.state == 0)?;
                filters[index].room_id = room_id;
                filters[index].state = 1;
                index
            }
        };
        let filter = &mut filters[index];
        filter.refCount += 1;
        Some(filter)
    }

    /// Suspends or unsuspends every `GraphicAdjustInfo` of this room named `name`.
    #[allow(deprecated)]
    pub fn set_filter(&mut self, name: &CStr, suspend: bool) {
        // SAFETY: `self` is a valid room filter entry and `name` is NUL-terminated.
        unsafe { SetMapFilter(self, name.as_cptr(), BOOL::from(suspend)) }
    }
}

/// Iterator over the active `GraphicAdjustInfo` entries owned by a room filter slot.
pub struct GraphicAdjustIter<'t> {
    current: *const GraphicAdjustInfo,
    end: *const GraphicAdjustInfo,
    _token: PhantomData<&'t ()>,
}

impl<'t> Iterator for GraphicAdjustIter<'t> {
    type Item = &'t GraphicAdjustInfo;

    fn next(&mut self) -> Option<Self::Item> {
        if self.current.is_null() || self.current == self.end {
            return None;
        }
        // SAFETY: nodes between `start` and `end` form a live intrusive list for `'t`.
        let gai = unsafe { &*self.current };
        self.current = gai.next;
        Some(gai)
    }
}

/// Read view of an occupied room filter slot, valid while the scene token is borrowed.
#[derive(Clone, Copy)]
pub struct MapFilterRef<'t> {
    ptr: NonNull<MapFilter>,
    _token: PhantomData<&'t ()>,
}

impl<'t> MapFilterRef<'t> {
    /// Borrows the active filter slot for `room_id`, if occupied.
    pub fn of(_scene: &'t Scene<'_>, room_id: i32) -> Option<Self> {
        let slot = game_globals()
            .MAP_FILTER_ARR_16
            .iter()
            .find(|slot| slot.state != 0 && slot.room_id == room_id)?;
        Some(Self {
            ptr: NonNull::from(slot),
            _token: PhantomData,
        })
    }

    /// Iterates read views of every occupied room filter slot.
    pub fn all(_scene: &'t Scene<'_>) -> impl Iterator<Item = Self> {
        game_globals()
            .MAP_FILTER_ARR_16
            .iter()
            .filter(|slot| slot.state != 0)
            .map(|slot| Self {
                ptr: NonNull::from(slot),
                _token: PhantomData,
            })
    }

    fn slot(self) -> &'t MapFilter {
        // SAFETY: `&Scene` prevents concurrent mutation of the room filter table for `'t`.
        unsafe { self.ptr.as_ref() }
    }

    /// Room id owned by this slot.
    pub fn room_id(self) -> i32 {
        self.slot().room_id
    }

    /// Current loading state of this room slot.
    pub fn state(self) -> Option<RoomLoadState> {
        RoomLoadState::from_raw(self.slot().state)
    }

    /// Active reference count holding this room slot loaded.
    pub fn ref_count(self) -> i32 {
        self.slot().refCount
    }

    /// Iterates the active graphic adjust entries of this room slot.
    pub fn entries(self) -> GraphicAdjustIter<'t> {
        let slot = self.slot();
        GraphicAdjustIter {
            current: slot.start,
            end: slot.end,
            _token: PhantomData,
        }
    }

    /// Whether any graphic adjust entry in this room matches `name`.
    pub fn has_filter(self, name: &CStr) -> bool {
        self.entries().any(|gai| gai.has_name(name))
    }

    /// Whether every graphic adjust entry named `name` is suspended; `None` when none match.
    pub fn is_filter_suspended(self, name: &CStr) -> Option<bool> {
        let mut found = false;
        let mut all_suspended = true;
        for gai in self.entries() {
            if gai.has_name(name) {
                found = true;
                if !gai.suspend.get() {
                    all_suspended = false;
                }
            }
        }
        found.then_some(all_suspended)
    }
}

/// Write view of an occupied room filter slot, valid while the scene token is borrowed exclusively.
pub struct MapFilterMut<'t> {
    ptr: NonNull<MapFilter>,
    _token: PhantomData<&'t mut ()>,
}

impl<'t> MapFilterMut<'t> {
    /// Borrows the active filter slot for `room_id` for mutation, if occupied.
    pub fn of(_scene: &'t mut Scene<'_>, room_id: i32) -> Option<Self> {
        let slot = game_globals()
            .MAP_FILTER_ARR_16
            .iter_mut()
            .find(|slot| slot.state != 0 && slot.room_id == room_id)?;
        Some(Self {
            ptr: NonNull::from(slot),
            _token: PhantomData,
        })
    }

    fn slot_mut(&mut self) -> &mut MapFilter {
        // SAFETY: `&mut Scene` guarantees exclusive scene-thread access for `'t`.
        unsafe { self.ptr.as_mut() }
    }

    /// A read view that cannot outlive this write view.
    pub fn as_ref(&self) -> MapFilterRef<'_> {
        MapFilterRef {
            ptr: self.ptr,
            _token: PhantomData,
        }
    }

    /// Suspends or unsuspends every graphic adjust entry of this room named `name`.
    pub fn set_filter(&mut self, name: &CStr, suspend: bool) {
        self.slot_mut().set_filter(name, suspend);
    }

    /// Removes every graphic adjust entry of this room named `name` and returns the count removed.
    pub fn remove_filters(&mut self, name: &CStr) -> usize {
        self.slot_mut().remove_graphic_adjust_infos(name)
    }
}

pub fn loaded_map_filters() -> Vec<&'static mut MapFilter> {
    game_globals()
        .MAP_FILTER_ARR_16
        .iter_mut()
        .filter(|f| f.room_id != 0 && !f.start.is_null())
        .collect()
}

pub fn find_map_filter(room_id: i32) -> Option<&'static mut MapFilter> {
    game_globals()
        .MAP_FILTER_ARR_16
        .iter_mut()
        .find(|f| f.room_id == room_id)
}

/// Suspends or unsuspends graphic adjust filter `ga_name` in zone `zone_no`.
#[with_unchecked]
#[allow(deprecated)]
pub fn set_zone_filter(_scene: &mut Scene<'_>, zone_no: i32, ga_name: &CStr, suspend: bool) {
    // SAFETY: `ga_name` is NUL-terminated and `&mut Scene` or caller guarantees exclusive scene access.
    unsafe { SetZoneFilter(zone_no, ga_name.as_cptr(), BOOL::from(suspend)) };
}
