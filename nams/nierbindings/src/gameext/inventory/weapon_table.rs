//! Read views for the loaded weapon info and passive skill tables.

#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

use std::marker::PhantomData;
use std::ptr::NonNull;

use crate::CCharArrayExt;
use crate::bindings::Hw::SaveData::ChipId;
use crate::bindings::app::Enums::eObj;
use crate::bindings::cModel::Behavior::BAB::Player::{SkillTable, SkillTableEntry};
use crate::bindings::cModel::Behavior::BAB::{
    EItemId, WeaponInfoEntry, WeaponInfoTable, WeaponLevelInfo,
};
use crate::game_globals;
use crate::gameext::threads::Scene;

/// Weapon category stored in the weapon info table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WeaponCategory {
    /// Small sword.
    SmallSword,
    /// Large sword.
    LargeSword,
    /// Spear.
    Spear,
    /// Combat bracer.
    CombatBracer,
    /// Any other raw category value.
    Other(i32),
}

impl WeaponCategory {
    fn from_raw(raw: i32) -> Self {
        match raw {
            0 => Self::SmallSword,
            1 => Self::LargeSword,
            2 => Self::Spear,
            3 => Self::CombatBracer,
            other => Self::Other(other),
        }
    }
}

/// Read view of a single loaded weapon definition.
#[derive(Clone, Copy)]
pub struct WeaponEntryRef<'t> {
    entry: &'t WeaponInfoEntry,
}

impl<'t> WeaponEntryRef<'t> {
    /// Unique weapon item identifier.
    pub fn unique_id(self) -> i32 {
        self.entry.UniqueID
    }

    /// Model object identifier for this weapon.
    pub fn obj_id(self) -> eObj {
        self.entry.ObjID
    }

    /// Weapon category classification.
    pub fn category(self) -> WeaponCategory {
        WeaponCategory::from_raw(self.entry.Category)
    }

    /// Internal weapon name string, or `None` when not valid UTF-8.
    pub fn name(self) -> Option<&'t str> {
        self.entry.Name.to_str().ok()
    }

    /// Upgrade level metadata at `index` (0..5), or `None` when out of range.
    pub fn level(self, index: usize) -> Option<&'t WeaponLevelInfo> {
        self.entry.Levels.get(index)
    }

    /// Base attack power at upgrade level `index` (0..5), or `None` when out of range.
    pub fn level_attack(self, index: usize) -> Option<i32> {
        self.level(index).map(|level| level.Attack)
    }

    /// Attack spread increase at upgrade level `index` (0..5), or `None` when out of range.
    pub fn level_increase(self, index: usize) -> Option<i32> {
        self.level(index).map(|level| level.Increase)
    }

    /// Label string for upgrade level `index` (0..5), or `None` when out of range or invalid UTF-8.
    pub fn level_label(self, index: usize) -> Option<&'t str> {
        self.level(index)?.Label.to_str().ok()
    }

    /// First passive weapon ability identifier.
    pub fn special1(self) -> i32 {
        self.entry.Special1
    }

    /// Second passive weapon ability identifier.
    pub fn special2(self) -> i32 {
        self.entry.Special2
    }
}

/// Read view of the loaded weapon definition table.
#[derive(Clone, Copy)]
pub struct WeaponTableRef<'t> {
    ptr: NonNull<WeaponInfoTable>,
    _token: PhantomData<&'t ()>,
}

impl<'t> WeaponTableRef<'t> {
    /// Borrows the loaded weapon table for reading on the scene thread.
    pub fn of(_scene: &'t Scene<'_>) -> Self {
        Self {
            ptr: NonNull::from(&*game_globals().WEAPON_INFO_TABLE),
            _token: PhantomData,
        }
    }

    fn table(self) -> &'t WeaponInfoTable {
        // SAFETY: the weapon table is populated during startup and immutable during scene ticks.
        unsafe { self.ptr.as_ref() }
    }

    /// Number of loaded weapon entries.
    pub fn len(self) -> usize {
        usize::try_from(self.table().Count)
            .unwrap_or(0)
            .min(self.table().Entries.len())
    }

    /// Whether the weapon table holds no entries.
    pub fn is_empty(self) -> bool {
        self.len() == 0
    }

    /// Weapon entry at `index`, or `None` when out of range.
    pub fn get(self, index: usize) -> Option<WeaponEntryRef<'t>> {
        self.table().Entries[..self.len()]
            .get(index)
            .map(|entry| WeaponEntryRef { entry })
    }

    /// Finds the first weapon entry matching `unique_id`.
    pub fn find_by_id(self, unique_id: i32) -> Option<WeaponEntryRef<'t>> {
        self.iter().find(|entry| entry.unique_id() == unique_id)
    }

    /// Finds the first weapon entry matching model object `obj_id`.
    pub fn find_by_obj(self, obj_id: eObj) -> Option<WeaponEntryRef<'t>> {
        self.iter().find(|entry| entry.obj_id() == obj_id)
    }

    /// Iterates over all loaded weapon entries.
    pub fn iter(self) -> impl Iterator<Item = WeaponEntryRef<'t>> {
        self.table().Entries[..self.len()]
            .iter()
            .map(|entry| WeaponEntryRef { entry })
    }
}

/// Owned copy of one passive skill table entry mapping an item to a chip and level.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SkillEntrySnapshot {
    /// Inventory item identifier for this chip.
    pub item_id: EItemId,
    /// Chip type identifier.
    pub chip_id: ChipId,
    /// Upgrade rank of this chip entry.
    pub chip_level: u32,
}

impl From<&SkillTableEntry> for SkillEntrySnapshot {
    fn from(entry: &SkillTableEntry) -> Self {
        Self {
            item_id: entry.item_id,
            chip_id: entry.chip_id,
            chip_level: entry.chip_level,
        }
    }
}

/// Read view of the loaded passive skill chip definition table.
#[derive(Clone, Copy)]
pub struct SkillTableRef<'t> {
    ptr: NonNull<SkillTable>,
    _token: PhantomData<&'t ()>,
}

impl<'t> SkillTableRef<'t> {
    /// Borrows the loaded passive skill table for reading on the scene thread.
    pub fn of(_scene: &'t Scene<'_>) -> Self {
        Self {
            ptr: NonNull::from(&*game_globals().g_PSkillInfoTable),
            _token: PhantomData,
        }
    }

    fn table(self) -> &'t SkillTable {
        // SAFETY: the passive skill table is populated during startup and immutable during scene ticks.
        unsafe { self.ptr.as_ref() }
    }

    /// Number of loaded passive skill entries.
    pub fn len(self) -> usize {
        usize::try_from(self.table().count)
            .unwrap_or(0)
            .min(self.table().entries.len())
    }

    /// Whether the passive skill table holds no entries.
    pub fn is_empty(self) -> bool {
        self.len() == 0
    }

    /// Passive skill entry at `index`, or `None` when out of range.
    pub fn get(self, index: usize) -> Option<SkillEntrySnapshot> {
        self.table().entries[..self.len()]
            .get(index)
            .map(SkillEntrySnapshot::from)
    }

    /// Finds the passive skill entry matching inventory `item_id`.
    pub fn find_by_item(self, item_id: EItemId) -> Option<SkillEntrySnapshot> {
        self.iter().find(|entry| entry.item_id == item_id)
    }

    /// Iterates over all loaded passive skill entries.
    pub fn iter(self) -> impl Iterator<Item = SkillEntrySnapshot> {
        self.table().entries[..self.len()]
            .iter()
            .map(SkillEntrySnapshot::from)
    }
}
