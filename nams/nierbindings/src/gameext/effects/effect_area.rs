//! Effect areas: the effects a room plays by itself.
//!
//! Next to its effects, a room's container ships a list of what plays where. Each line names one
//! effect and the zone of the room it belongs to. A zone is a volume with a number. Zone 0 is the
//! whole room. A line may also carry a story phase. Every frame the room checks whether the camera
//! stands in the zone and whether the phase matches. If so, the effect is emitted. The room
//! remembers which lines it has emitted.
//!
//! One effect area is loaded per room.
//!
//! # Example
//!
//! A mod adds a line to that list, from the content guide:
//!
//! ```toml
//! [[effect_area]]
//! name = "camp_fire"
//! room = 0x110
//! file = "fire.sst"
//! pos  = [195.0, -1.5, 661.0]
//! ```
//!
//! The line is written into the room's list while the room loads, so it shows after a re-entry.

use std::mem::zeroed;

use crate::bindings::Effect::EffectAreaScrPlayerData;
use crate::bindings::Effect::{EffectContainerId, EffectContainerKind};
use crate::bindings::Hw::EffectResourceEntry;
use crate::bindings::Hw::cVec3;
use crate::bindings::Managers::Parsing::Xml::PrimAtData::{PrimAtCylinder, PrimAtHexahedron};
use crate::bindings::funcgen::Funcs::{
    Effect_ControllerNormalImpl_disable, EffectArea_ClearAreaFlags, EffectArea_SetAreaActive,
    EffectResourceId_Find, GetCurrentPhase, GetCurrentSubPhase, GetPhaseIDByCameraVPosition,
};
use crate::bindings::sys::{EffectArea, EffectAreaAtInfoData};
use crate::game_globals;
use crate::gameext::gad_area::PRIM_TYPE_HEXAHEDRON;

pub const PRIM_TYPE_CYLINDER: u32 = 1;
/// CommonFlag bit: test the player position instead of the camera (EffectArea::Tick pass 1).
pub const COMMON_FLAG_TEST_PLAYER_POS: u32 = 0x8000_0000;
/// area_no indexes SstBxm.area_flags\[64\]; the runtime rejects anything >= 0x40.
pub const MAX_AREA_NO: u16 = 0x40;

#[derive(Debug, Clone, Copy)]
pub struct SpawnedEffect {
    pub room_id: u32,
    pub area_no: u16,
    pub sst_no: u16,
}
#[derive(Debug, Clone, Copy)]
pub struct EffectEntryInfo {
    pub sst_no: u16,
    pub area_no: u16,
    pub phase_ok: bool,
    pub gaarea_count: i16,
    pub flag: u32,
    pub playing: bool,
}

/// One [`EffectEntryInfo`] per line of the effect list of room `room_id`, in list order, with its phase check against the current phase and its emitted mark in `playing`; empty when no effect area of that room is loaded.
pub fn effect_area_entries(room_id: u32) -> Vec<EffectEntryInfo> {
    let Some(ea) = find_effect_area(room_id) else {
        return Vec::new();
    };
    let packed = packed_phase();
    let sst = &ea.sst_bxm_file;
    ea.easpds()
        .iter()
        .enumerate()
        .map(|(i, e)| {
            let word = i >> 5;
            let playing = !sst.emitted_bitset.is_null()
                && (word as u32) < sst.emitted_bitset_words
                && unsafe { *sst.emitted_bitset.add(word) } & (0x8000_0000u32 >> (i & 0x1f)) != 0;
            EffectEntryInfo {
                sst_no: e.sst_no,
                area_no: e.area_no,
                phase_ok: e.allows_phase(packed),
                gaarea_count: e.phase_list_count,
                flag: ea.area_flag(e.area_no),
                playing,
            }
        })
        .collect()
}

/// Every effect area in the list of loaded effect areas, empty slots skipped.
pub fn loaded_effect_areas() -> Vec<&'static mut EffectArea> {
    let gg = game_globals();
    let mut out = Vec::new();
    for i in 0..gg.EFFECT_AREA_COUNT.max(0) as usize {
        let ea: *mut EffectArea = unsafe { *gg.EFFECT_AREAS.add(i) };
        if !ea.is_null() {
            out.push(unsafe { &mut *ea });
        }
    }
    out
}

/// The first loaded effect area of room `room_id`, `None` when none is loaded.
pub fn find_effect_area(room_id: u32) -> Option<&'static mut EffectArea> {
    loaded_effect_areas()
        .into_iter()
        .find(|ea| ea.room_id == room_id)
}

/// The room id looked up from the camera's position, the value every effect area compares with its own room each tick to keep its zone 0 on.
pub fn camera_room_id() -> u32 {
    unsafe { GetPhaseIDByCameraVPosition() as u32 }
}

/// phase << 16 | subphase, the packed value EffectArea::Tick compares phase lists against.
pub fn packed_phase() -> u32 {
    unsafe { ((GetCurrentPhase() as u32) << 16) | (GetCurrentSubPhase() & 0xffff) }
}

impl EffectArea {
    /// The zone volumes of this effect area, the ones it tests each tick, to change in place; empty when it has none.
    pub fn at_infos_mut(&mut self) -> &mut [EffectAreaAtInfoData] {
        if self.at_info_datas.is_null() || self.count_effect_area == 0 {
            return &mut [];
        }
        unsafe {
            std::slice::from_raw_parts_mut(self.at_info_datas, self.count_effect_area as usize)
        }
    }

    /// The lines of this effect area's list, each naming one room effect file and its zone; empty when there are none.
    pub fn easpds(&self) -> &[EffectAreaScrPlayerData] {
        let sst = &self.sst_bxm_file;
        if sst.easpd_arr.is_null() || sst.easpd_count == 0 {
            return &[];
        }
        unsafe { std::slice::from_raw_parts(sst.easpd_arr, sst.easpd_count as usize) }
    }

    /// The flag word of zone `area_no`, whose top bit is set while the zone is on; 0 for 64 or above.
    pub fn area_flag(&self, area_no: u16) -> u32 {
        if area_no >= MAX_AREA_NO {
            return 0;
        }
        self.sst_bxm_file.area_flags[area_no as usize] as u32
    }

    /// The first volume of zone `area_no`, to change in place; `None` when the zone has none.
    pub fn volume(&mut self, area_no: u16) -> Option<&mut EffectAreaAtInfoData> {
        self.at_infos_mut()
            .iter_mut()
            .find(|info| info.is_area(area_no))
    }

    /// Mutes or unmutes every volume of zone `area_no` as [`EffectAreaAtInfoData::set_muted`] does; `false` when the zone has no volume.
    pub fn set_area_muted(&mut self, area_no: u16, muted: bool) -> bool {
        let mut hit = false;
        for info in self.at_infos_mut() {
            if info.is_area(area_no) {
                info.set_muted(muted);
                hit = true;
            }
        }
        hit
    }

    /// True when at least one volume of zone `area_no` is muted.
    pub fn is_area_muted(&mut self, area_no: u16) -> bool {
        self.at_infos_mut()
            .iter()
            .any(|info| info.is_area(area_no) && info.is_muted())
    }

    /// Mutes every volume of zone `area_no` and clears the zone's on bit and its two per-tick request bits; zone 0 comes back on every tick the camera is in the room, and 64 or above does nothing.
    pub fn force_area_off(&mut self, area_no: u16) {
        if area_no >= MAX_AREA_NO {
            return;
        }
        self.set_area_muted(area_no, true);
        self.sst_bxm_file.area_flags[area_no as usize] &= 0x4fff_ffff;
    }

    /// Tick keeps area_flags[0] set for as long as the camera is in the room,
    /// so an entry without a volume of its own cannot be stopped through the
    /// flags. Marking it emitted is what holds.
    pub fn set_entry_emitted(&mut self, index: usize, emitted: bool) -> bool {
        let bitset = self.sst_bxm_file.emitted_bitset;
        let words = self.sst_bxm_file.emitted_bitset_words;
        if bitset.is_null() || index >= self.sst_bxm_file.easpd_count as usize {
            return false;
        }
        let word = index >> 5;
        if word as u32 >= words {
            return false;
        }
        let mask = 0x8000_0000u32 >> (index & 0x1f);
        unsafe {
            let slot = bitset.add(word);
            if emitted {
                *slot |= mask;
            } else {
                *slot &= !mask;
            }
        }
        true
    }

    /// Starts a fade of length `duration` on the effects line `index` started, on both of the area's sockets; an effect whose `MOVE` entry sets vanish times of its own fades by those instead, and `false` when there is no line `index`.
    #[allow(deprecated)]
    pub fn fade_out_entry(&mut self, index: usize, duration: f32) -> bool {
        let sst = &mut self.sst_bxm_file;
        if sst.easpd_arr.is_null() || index >= sst.easpd_count as usize {
            return false;
        }
        let easpd = unsafe { sst.easpd_arr.add(index) };
        unsafe {
            Effect_ControllerNormalImpl_disable(&mut sst.area_socket, easpd, duration);
            Effect_ControllerNormalImpl_disable(&mut sst.flicker_socket, easpd, duration);
        }
        true
    }

    /// True when line `index` carries the emitted mark, which keeps the area from emitting it again; `false` for an index past the marks.
    pub fn is_entry_emitted(&self, index: usize) -> bool {
        let bitset = self.sst_bxm_file.emitted_bitset;
        let word = index >> 5;
        if bitset.is_null() || word as u32 >= self.sst_bxm_file.emitted_bitset_words {
            return false;
        }
        unsafe { *bitset.add(word) & (0x8000_0000u32 >> (index & 0x1f)) != 0 }
    }
}

impl EffectAreaAtInfoData {
    /// True when this volume belongs to zone `area_no`; a volume with a negative zone number belongs to none.
    pub fn is_area(&self, area_no: u16) -> bool {
        self.area_no >= 0 && self.area_no as u16 == area_no
    }

    /// True when this volume is muted, so the effect area skips it in its tick and it no longer switches its zone.
    pub fn is_muted(&self) -> bool {
        self.custom_flag & 0x8000_0000 != 0
    }

    /// Mutes or unmutes this volume; a muted volume is skipped when the effect area tests its volumes each tick, so it no longer switches its zone on or off.
    pub fn set_muted(&mut self, muted: bool) {
        self.custom_flag = if muted {
            self.custom_flag | 0x8000_0000
        } else {
            self.custom_flag & 0x7fff_ffff
        };
    }

    /// The middle of this volume, a cylinder's axis or the mean of a hexahedron's four corners, at half its height; `None` for another shape or no shape data.
    pub fn center(&self) -> Option<cVec3> {
        at_info_center(self)
    }

    /// Moves this volume so that [`Self::center`] lands on `pos`, keeping its size; `false` and no change for another shape than cylinder or hexahedron, or no shape data.
    pub fn move_to(&mut self, pos: cVec3) -> bool {
        move_at_info_to(self, pos)
    }
}

impl EffectAreaScrPlayerData {
    /// True when the line's phase list counts at least one range.
    pub fn is_phase_bound(&self) -> bool {
        self.count_phaselists != 0
    }

    /// Sets how many ranges the line's phase list and not-phase list count, to `phases` and `not_phases`, or both to 0 when `bound` is false; the lists are not touched, so a count above what they hold reads past them.
    pub fn set_phase_bound(&mut self, bound: bool, phases: u16, not_phases: u16) {
        if bound {
            self.count_phaselists = phases;
            self.not_phase_list_count = not_phases;
        } else {
            self.count_phaselists = 0;
            self.not_phase_list_count = 0;
        }
    }

    /// How many ranges the line's phase list and not-phase list count, in that order.
    pub fn phase_counts(&self) -> (u16, u16) {
        (self.count_phaselists, self.not_phase_list_count)
    }

    /// Mirrors EffectArea::Tick: an empty PhaseList allows everything (the
    /// NotPhaseList is then never consulted); otherwise the exclusion wins.
    pub fn allows_phase(&self, packed: u32) -> bool {
        let phase_count = self.count_phaselists as usize;
        if phase_count == 0 {
            return true;
        }
        for i in 0..self.not_phase_list_count as usize {
            let d = unsafe { &*self.not_phase_list_arr.add(i) };
            if d.begin_phase_no <= packed && packed <= d.end_phase_no {
                return false;
            }
        }
        for i in 0..phase_count {
            let d = unsafe { &*self.phase_list_arr.add(i) };
            if d.begin_phase_no <= packed && packed <= d.end_phase_no {
                return true;
            }
        }
        false
    }
}

/// The middle of `info`'s volume, a cylinder's axis or the mean of a hexahedron's four corners, at half its height; `None` for another shape or no shape data.
pub fn at_info_center(info: &EffectAreaAtInfoData) -> Option<cVec3> {
    let prim = unsafe { info.prim_at_data.as_ref() }?;
    match info.prim_at_type {
        PRIM_TYPE_CYLINDER => {
            let cyl = unsafe { &*(prim as *const _ as *const PrimAtCylinder) };
            Some(cVec3::new(
                cyl.trans.x,
                (cyl.top + cyl.bottom) * 0.5,
                cyl.trans.z,
            ))
        }
        PRIM_TYPE_HEXAHEDRON => {
            let hex = unsafe { &*(prim as *const _ as *const PrimAtHexahedron) };
            Some(hex.center())
        }
        _ => None,
    }
}

/// Moves `info`'s volume so that [`at_info_center`] lands on `pos`, keeping its size; `false` and no change for another shape than cylinder or hexahedron, or no shape data.
pub fn move_at_info_to(info: &mut EffectAreaAtInfoData, pos: cVec3) -> bool {
    let Some(prim) = (unsafe { info.prim_at_data.as_mut() }) else {
        return false;
    };
    match info.prim_at_type {
        PRIM_TYPE_CYLINDER => {
            let cyl = unsafe { &mut *(prim as *mut _ as *mut PrimAtCylinder) };
            let height = cyl.top - cyl.bottom;
            cyl.old_trans.x = pos.x;
            cyl.old_trans.y = pos.y;
            cyl.old_trans.z = pos.z;
            cyl.trans.x = pos.x;
            cyl.trans.y = pos.y;
            cyl.trans.z = pos.z;
            cyl.top = pos.y + height * 0.5;
            cyl.bottom = pos.y - height * 0.5;
            true
        }
        PRIM_TYPE_HEXAHEDRON => {
            let hex = unsafe { &mut *(prim as *mut _ as *mut PrimAtHexahedron) };
            let center = hex.center();
            hex.translate(cVec3::new(
                pos.x - center.x,
                pos.y - center.y,
                pos.z - center.z,
            ));
            true
        }
        _ => false,
    }
}

/// Moves one of the current room's effect volumes onto `pos`, switches it to the
/// player-position test and releases its request flags so EffectArea::Tick
/// activates it naturally. Picks the first volume-bound effect whose phase list
/// admits the current phase and which has no GAArea coupling.
pub fn spawn_effect_area_at(pos: cVec3) -> Result<SpawnedEffect, String> {
    let room_id = camera_room_id();
    let ea = find_effect_area(room_id)
        .ok_or_else(|| format!("no effect areas loaded for room {room_id:#x}"))?;
    let packed = packed_phase();
    let area_no = ea
        .easpds()
        .iter()
        .filter(|e| e.area_no < MAX_AREA_NO && e.phase_list_count == 0)
        .find(|e| e.allows_phase(packed))
        .map(|e| e.area_no)
        .ok_or_else(|| {
            format!("room {room_id:#x}: no volume effect admissible in the current phase")
        })?;
    spawn_area_at(room_id, area_no, pos)
}

/// Same as [`spawn_effect_area_at`] for a caller that already knows which area
/// it wants, so the effect is picked by the user instead of by phase order.
pub fn spawn_area_at(room_id: u32, area_no: u16, pos: cVec3) -> Result<SpawnedEffect, String> {
    let ea = find_effect_area(room_id)
        .ok_or_else(|| format!("no effect areas loaded for room {room_id:#x}"))?;
    let sst_no = ea
        .easpds()
        .iter()
        .find(|e| e.area_no == area_no)
        .map(|e| e.sst_no)
        .ok_or_else(|| format!("room {room_id:#x}: area {area_no} has no effect entry"))?;

    let mut moved = false;
    for info in ea.at_infos_mut() {
        if !info.is_area(area_no) {
            continue;
        }
        info.set_muted(false);
        if move_at_info_to(info, pos) {
            info.common_flag |= COMMON_FLAG_TEST_PLAYER_POS;
            moved = true;
            break;
        }
    }
    if !moved {
        return Err(format!(
            "room {room_id:#x}: area {area_no} has no movable volume (cylinder/hexahedron)"
        ));
    }
    clear_effect_area_request(room_id, area_no);
    Ok(SpawnedEffect {
        room_id,
        area_no,
        sst_no,
    })
}

/// Clears the emitted flag of the volume-less binding for `sst_no` so the next
/// tick emits it again. This is how one-shot effects can be replayed through
/// the ambient machinery, which otherwise emits each entry exactly once.
pub fn clear_emitted_for(ea: &mut EffectArea, sst_no: u16) -> bool {
    let bitset = ea.sst_bxm_file.emitted_bitset;
    let words = ea.sst_bxm_file.emitted_bitset_words;
    if bitset.is_null() {
        return false;
    }
    let Some(index) = ea
        .easpds()
        .iter()
        .position(|e| e.sst_no == sst_no && e.area_no == 0xffff)
    else {
        return false;
    };
    let word = index >> 5;
    if word as u32 >= words {
        return false;
    }
    unsafe {
        let slot = bitset.add(word);
        *slot &= !(0x8000_0000u32 >> (index & 0x1f));
    }
    true
}

/// Switches zone `area_no` of the effect area of room `room_id` on or off and holds it there against its volumes until [`clear_effect_area_request`]; zone 0 still follows the camera every tick, `instant` is stored with the switch, and nothing happens for 64 or above or without a loaded effect area of that room.
#[allow(deprecated)]
pub fn set_effect_area_active(room_id: u32, area_no: u16, active: bool, instant: bool) {
    unsafe {
        EffectArea_SetAreaActive(
            room_id as i32,
            area_no,
            i32::from(active),
            i32::from(instant),
        )
    };
}

/// Releases zone `area_no` of the effect area of room `room_id` from [`set_effect_area_active`], so its volumes switch it again from the next tick while it keeps its current state; nothing happens for 64 or above or without a loaded effect area of that room.
#[allow(deprecated)]
pub fn clear_effect_area_request(room_id: u32, area_no: u16) {
    unsafe { EffectArea_ClearAreaFlags(room_id as i32, area_no) };
}

const SST_TREE_MAX_DEPTH: usize = 64;
const SST_LIST_MAX_LEN: usize = 256;
/// Rooms loaded from a standalone effect file register under this kind (the
/// same value EffectArea::Tick emits with); kind 3 is the rarer variant with
/// the effect file embedded in the room archive.
pub const ROOM_EFFECT_KINDS: [u32; 2] = [4, 3];

fn find_room_entry(room_id: u32) -> Option<&'static EffectResourceEntry> {
    for kind in ROOM_EFFECT_KINDS {
        let mut id: EffectContainerId = unsafe { zeroed() };
        id.kind = unsafe { EffectContainerKind::new_unchecked(kind) };
        id.id = room_id as i32;
        if let Some(entry) = unsafe { EffectResourceId_Find(&mut id).as_ref() } {
            return Some(entry);
        }
    }
    None
}

/// All effect ids currently registered on the room's effect container,
/// straight from its node list. Empty when the container has no entries.
pub fn room_effect_ids(room_id: u32) -> Vec<i32> {
    let Some(entry) = find_room_entry(room_id) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    let mut node = entry.node_list;
    for _ in 0..SST_LIST_MAX_LEN {
        let Some(n) = (unsafe { node.as_ref() }) else {
            break;
        };
        out.push(n.id);
        node = n.next;
    }
    out.sort_unstable();
    out
}

/// Read-only check whether the room's loaded effect container knows the given
/// file number, i.e. whether an emit for it would actually resolve. The tree
/// walk is null checked and depth bounded.
pub fn room_effect_mounted(room_id: u32, sst_no: u16) -> bool {
    let Some(entry) = find_room_entry(room_id) else {
        return false;
    };
    let want = 1000 + sst_no as i32;
    let mut cur = entry.node_tree;
    for _ in 0..SST_TREE_MAX_DEPTH {
        let Some(node) = (unsafe { cur.as_ref() }) else {
            return false;
        };
        if node.id == want {
            return true;
        }
        cur = if node.id < want {
            node.left
        } else {
            node.right
        };
    }
    false
}
