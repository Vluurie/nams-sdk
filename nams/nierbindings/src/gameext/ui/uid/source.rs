use std::collections::BTreeMap;

use crate::bindings::sys::UIClassCtorInfo;
use crate::gameext::cpk_read::{self, CpkLocation};
use crate::gameext::dat_parser::DatArchive;
use crate::gameext::mcd::McdFile;
use crate::gameext::threads::CanTouchUi;
use crate::gameext::ui::core::{
    class_ctor_table, resource_registry, ui_file_suffixes, uid_filename,
};
use crate::gameext::ui::uid::SpriteTable;
use crate::rtti::{Class, ClassOf};
use crate::{CCharArrayExt, game_globals};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UidSourceError {
    /// No mounted archive carries a UI archive of that name in any language.
    NotFound { name: String },
    Unreadable { path: String, reason: String },
    NotAnArchive { path: String },
    NoSuchPart { file: String },
    /// The archive holds the file, but its contents cannot be read.
    Malformed { file: String },
}

/// Where a UI's archive sits in the mounted archives. Finding it asks the file system, reading
/// it afterwards is plain file access.
pub struct UiLocation {
    name: String,
    path: String,
    at: CpkLocation,
}

impl UiLocation {
    fn archive_path(name: &str, suffix: &str) -> String {
        format!("ui/ui_{name}{suffix}.dat")
    }

    /// The archive `ui/ui_<name><language>.dat` of the current language, looked up in the order
    /// the UI system tries the language suffixes in.
    pub fn find(_ui: &impl CanTouchUi, name: &str) -> Result<Self, UidSourceError> {
        for suffix in ui_file_suffixes() {
            let path = Self::archive_path(name, suffix);
            if let Ok(at) = cpk_read::locate(&path) {
                return Ok(Self {
                    name: name.to_owned(),
                    path,
                    at,
                });
            }
        }
        Err(UidSourceError::NotFound {
            name: name.to_owned(),
        })
    }

    /// The archive's path, `ui/ui_<name><suffix>.dat` with the language suffix it was found under.
    pub fn path(&self) -> &str {
        &self.path
    }

    /// Reads the archive from where it was found; `Unreadable` when the read fails, `NotAnArchive` when the bytes are no `.dat` archive.
    pub fn read(&self) -> Result<UiArchive, UidSourceError> {
        let bytes = self
            .at
            .read(&self.path)
            .map_err(|reason| UidSourceError::Unreadable {
                path: self.path.clone(),
                reason,
            })?;
        UiArchive::unpacked(self.name.clone(), self.path.clone(), bytes)
    }
}

/// A UI archive read out of the mounted archives: the UID files of one UI name, one per part.
pub struct UiArchive {
    name: String,
    path: String,
    bytes: Vec<u8>,
}

impl UiArchive {
    /// The archive of the UI named `name`, found and read in one go.
    pub fn open(ui: &impl CanTouchUi, name: &str) -> Result<Self, UidSourceError> {
        UiLocation::find(ui, name)?.read()
    }

    fn unpacked(name: String, path: String, bytes: Vec<u8>) -> Result<Self, UidSourceError> {
        if DatArchive::parse(&bytes).is_none() {
            return Err(UidSourceError::NotAnArchive { path });
        }
        Ok(Self { name, path, bytes })
    }

    fn dat(&self) -> Result<DatArchive<'_>, UidSourceError> {
        DatArchive::parse(&self.bytes).ok_or_else(|| UidSourceError::NotAnArchive {
            path: self.path.clone(),
        })
    }

    /// The UI name the archive was opened for.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The path the archive was read from, `ui/ui_<name><suffix>.dat` with the language suffix it was found under.
    pub fn path(&self) -> &str {
        &self.path
    }

    /// The part indices the archive holds a UID file for, ascending.
    pub fn parts(&self) -> Vec<u32> {
        let Ok(dat) = self.dat() else {
            return Vec::new();
        };
        let mut parts: Vec<u32> = dat
            .file_names()
            .filter_map(|file| {
                let hex = file
                    .strip_prefix(self.name.as_str())?
                    .strip_suffix(".uid")?;
                if hex.len() != 4 || !hex.bytes().all(|byte| byte.is_ascii_hexdigit()) {
                    return None;
                }
                u32::from_str_radix(hex, 16).ok()
            })
            .collect();
        parts.sort_unstable();
        parts
    }

    /// The bytes of `<name><part_index:04x>.uid`.
    pub fn uid(&self, part_index: u32) -> Result<Vec<u8>, UidSourceError> {
        self.file(uid_filename(&self.name, part_index, ""))
    }

    /// The archive's message file, `mess<name>.mcd`, as it ships; message layers name it by the
    /// archive's name.
    pub fn messages(&self) -> Result<McdFile, UidSourceError> {
        let file = format!("mess{}.mcd", self.name);
        let bytes = self.file(file.clone())?;
        McdFile::open(&bytes).map_err(|_| UidSourceError::Malformed { file })
    }

    /// The archive's sprite table, `<name>.uvd`: its atlas textures and the sprites image and
    /// nine-grid layers name.
    pub fn sprites(&self) -> Result<SpriteTable, UidSourceError> {
        let file = format!("{}.uvd", self.name);
        let bytes = self.file(file.clone())?;
        SpriteTable::open(&bytes).map_err(|_| UidSourceError::Malformed { file })
    }

    fn file(&self, file: String) -> Result<Vec<u8>, UidSourceError> {
        self.dat()?
            .file_bytes(&file)
            .map(<[u8]>::to_vec)
            .ok_or(UidSourceError::NoSuchPart { file })
    }
}

/// A UI the resource registry names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UiCatalogEntry {
    pub ui_id: u32,
    pub name: String,
}

fn ui_id_for_name(name: &str) -> Option<i32> {
    resource_registry()
        .iter()
        .find(|entry| {
            entry
                .name
                .to_str()
                .ok()
                .is_some_and(|registered| registered.eq_ignore_ascii_case(name))
        })
        .map(|entry| entry.index)
}

fn resolve_ctor_class(_ui: &impl CanTouchUi, entry: &UIClassCtorInfo) -> Option<&'static str> {
    let globals = game_globals();
    if globals.g_UIWorkHeap.info.m_pHeap.is_null() {
        return None;
    }
    let heap = globals.g_UIWorkHeap.as_ptr();
    // SAFETY: the UI work heap is initialised and the token proves the UI thread.
    let work = unsafe { (entry.ctor)(heap) };
    let (class, vt) = {
        // SAFETY: a non-null factory result points to a constructed UI work instance.
        let work_ref = unsafe { work.as_ref() }?;
        (work_ref.class().map(Class::name), work_ref.vt)
    };
    if !vt.is_null() {
        // SAFETY: `vt` belongs to `work`, which is freed once with `delete_flag = 1`.
        unsafe { ((*vt).work_vt.vFree)(work.cast(), 1) };
    }
    class
}

impl UiCatalogEntry {
    /// The class behind `<name><part_index:04x>.uid`.
    pub fn class(&self, ui: &impl CanTouchUi, part_index: u32) -> Option<&'static str> {
        let ui_id = ui_id_for_name(&self.name)?;
        let part_index = i32::try_from(part_index).ok()?;
        let entry = class_ctor_table()
            .iter()
            .find(|entry| entry.ui_id == ui_id && entry.partIndex == part_index)?;
        resolve_ctor_class(ui, entry)
    }

    /// Every registered part index of this UI paired with its runtime class name.
    pub fn classes(&self, ui: &impl CanTouchUi) -> BTreeMap<u32, &'static str> {
        let Some(ui_id) = ui_id_for_name(&self.name) else {
            return BTreeMap::new();
        };
        let mut map = BTreeMap::new();
        for entry in class_ctor_table() {
            if entry.ui_id != ui_id {
                continue;
            }
            let Ok(part_index) = u32::try_from(entry.partIndex) else {
                continue;
            };
            if map.contains_key(&part_index) {
                continue;
            }
            if let Some(class) = resolve_ctor_class(ui, entry) {
                map.insert(part_index, class);
            }
        }
        map
    }
}

/// The UIs the resource registry names.
pub struct UiCatalog;

impl UiCatalog {
    /// Every UI the resource registry names, in registry order.
    pub fn read(_ui: &impl CanTouchUi) -> Vec<UiCatalogEntry> {
        resource_registry()
            .iter()
            .filter_map(|entry| {
                Some(UiCatalogEntry {
                    ui_id: u32::try_from(entry.index).ok()?,
                    name: entry.name.to_str().ok()?.to_owned(),
                })
            })
            .collect()
    }
}
