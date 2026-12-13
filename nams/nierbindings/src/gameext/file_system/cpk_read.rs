//! Reading a file out of the game's archives.
//!
//! The game's data sits in `.cpk` archives. The engine finds a file by asking its mounted slots
//! which archive carries the path, and that archive's own table answers with the offset and the
//! stored and unpacked sizes. This module takes that answer and reads the bytes itself, straight
//! from the archive on disk, unpacking them when the archive stored them compressed. No engine
//! loader is involved, so a vanilla file can be read at any moment without being shipped in a mod.
//!
//! ```text
//!   "effect/r200.eff" ──► mounted slot ──► archive table ──► data010.cpk @ offset, sizes
//!                                                              └─► read, unpack if compressed
//! ```
//!
//! A `[[global_effect]]` with `from_room = 0x200` and `sst_no = 17` names an effect the room's
//! container already carries; its bytes are read this way the first time the effect starts.

use std::collections::HashSet;
use std::collections::hash_map::DefaultHasher;
use std::fs::File;
use std::hash::{Hash, Hasher};
use std::io::{Read, Seek, SeekFrom};
use std::mem::zeroed;
use std::path::PathBuf;

use crate::bindings::Hw::{CpkContentsFile, CriFsBinderFileInfo, FsBinderKind};
use crate::bindings::criware::cri_file_system_h::CriFsBinderStatus;
use crate::bindings::funcgen::Funcs::{
    FileSystem_FindSlotForPath, criCpkTocInfo_GetNumFiles,
    criFsBinder_Find, criFsBinder_GetContentsFileInfoByIndexForInternal,
    crifsbinder_getBinderFromBID,
};
use crate::bindings::hap::CriSlotType;
use crate::gameext::crilayla;
use crate::{CCharArrayExt, CStrPtr, acp_cstring_from_str, game_globals};




fn custom_archive_path(_number: i32) -> Option<PathBuf> {
    None
}

#[derive(Debug, Clone)]
pub struct CpkLocation {
    pub archive: PathBuf,
    pub offset: u64,
    pub stored_size: u64,
    pub extract_size: u64,
}

/// Where the mounted archives keep `path`: the `.cpk` file, the byte offset and the stored and unpacked sizes; `Err` with a message when the path does not fit the system code page, no mounted slot answers for it, the answering slot is not an archive, the archive's table does not list it, or its archive number has no path.
pub fn locate(path: &str) -> Result<CpkLocation, String> {
    let c_path = acp_cstring_from_str(path)
        .ok_or_else(|| format!("{path}: not representable in the system codepage"))?;
    let slot = unsafe { FileSystem_FindSlotForPath(c_path.as_cptr()).as_ref() }
        .ok_or_else(|| format!("{path}: no mounted archive carries it"))?;
    if slot.slot_type != CriSlotType::CRIWARE_BINDED || slot.binder_handle.is_null() {
        return Err(format!("{path}: the slot that answered is not an archive"));
    }
    let mut info: CriFsBinderFileInfo = unsafe { zeroed() };
    let mut exist = 0i32;
    let error =
        unsafe { criFsBinder_Find(slot.binder_handle, c_path.as_cptr(), &mut info, &mut exist) };
    if error != 0 || exist == 0 {
        return Err(format!("{path}: binder lookup failed ({error:?})"));
    }
    let archive = archive_path(slot.archive_num)
        .ok_or_else(|| format!("{path}: archive number {} has no path", slot.archive_num))?;
    Ok(CpkLocation {
        archive,
        offset: info.offset,
        stored_size: info.read_size,
        extract_size: info.extract_size,
    })
}

/// The bytes of `path`, read straight from the `.cpk` on disk that `locate` finds and unpacked when stored compressed; `Err` with a message when locating, reading or unpacking fails.
pub fn read(path: &str) -> Result<Vec<u8>, String> {
    locate(path)?.read(path)
}

const BINDER_COMPLETE: CriFsBinderStatus = unsafe { CriFsBinderStatus::from_repr(2) };

#[derive(Debug, Clone)]
pub struct CpkFile {
    pub path: String,
    pub location: CpkLocation,
}

/// A key for the archives mounted now; it changes when a slot binds or unbinds one.
pub fn mounts() -> u64 {
    let mut hasher = DefaultHasher::new();
    for (index, slot) in game_globals().g_CpkSlots.iter().enumerate() {
        if slot.slot_type == CriSlotType::CRIWARE_BINDED && slot.bind_status == BINDER_COMPLETE {
            (index, slot.archive_num, slot.bind_id).hash(&mut hasher);
        }
    }
    hasher.finish()
}

/// Every file the mounted archives carry, each path once, from the slot [`locate`] answers with.
pub fn files() -> Vec<CpkFile> {
    let mut seen = HashSet::new();
    copies()
        .into_iter()
        .filter(|file| seen.insert(file.path.clone()))
        .collect()
}

/// Every copy of every file the mounted archives carry, in the order a lookup asks the slots.
pub fn copies() -> Vec<CpkFile> {
    let mut files = Vec::new();
    for slot in game_globals().g_CpkSlots.iter().rev() {
        if slot.slot_type != CriSlotType::CRIWARE_BINDED || slot.bind_status != BINDER_COMPLETE {
            continue;
        }
        let Some(archive) = archive_path(slot.archive_num) else {
            continue;
        };
        for entry in contents(slot.bind_id) {
            let Some(path) = entry_path(&entry) else {
                continue;
            };
            files.push(CpkFile {
                path,
                location: CpkLocation {
                    archive: archive.clone(),
                    offset: entry.offset,
                    stored_size: entry.read_size.into(),
                    extract_size: entry.extract_size.into(),
                },
            });
        }
    }
    files
}

/// The table of contents of the archive bound as `bind_id`.
fn contents(bind_id: u32) -> Vec<CpkContentsFile> {
    // SAFETY: the lookup takes the binder lock; the binder stays bound while its slot is.
    let Some(binder) = (unsafe { crifsbinder_getBinderFromBID(bind_id).as_mut() }) else {
        return Vec::new();
    };
    if binder.kind != FsBinderKind::CRIFSBINDER_KIND_CPK
        && binder.kind != FsBinderKind::CRIFSBINDER_KIND_FILE
    {
        return Vec::new();
    }
    let Some(cpk) = (unsafe { binder.cpk.as_mut() }) else {
        return Vec::new();
    };
    let count = unsafe { criCpkTocInfo_GetNumFiles(&mut cpk.core.toc) };
    let Ok(len) = usize::try_from(count) else {
        return Vec::new();
    };
    let mut entries: Vec<CpkContentsFile> = (0..len).map(|_| unsafe { zeroed() }).collect();
    // SAFETY: `entries` holds the `count` entries the call writes; it does not check the range.
    let error = unsafe {
        criFsBinder_GetContentsFileInfoByIndexForInternal(bind_id, 0, entries.as_mut_ptr(), count)
    };
    if error != 0 {
        return Vec::new();
    }
    entries
}

fn entry_path(entry: &CpkContentsFile) -> Option<String> {
    let name = unsafe { entry.filename.as_ref() }?.to_string_acp();
    match unsafe { entry.directory.as_ref() }.map(|dir| dir.to_string_acp()) {
        Some(dir) if !dir.is_empty() => Some(format!("{dir}/{name}")),
        _ => Some(name),
    }
}

impl CpkLocation {
    /// Reads the stored bytes from the archive on disk and unpacks them when they are CRILAYLA-compressed; `Err` on a file error, a bad compressed block, or an unpacked size other than `extract_size`. `path` only names the file in error messages.
    pub fn read(&self, path: &str) -> Result<Vec<u8>, String> {
        let mut file =
            File::open(&self.archive).map_err(|e| format!("{}: {e}", self.archive.display()))?;
        file.seek(SeekFrom::Start(self.offset))
            .map_err(|e| format!("{}: seek {}: {e}", self.archive.display(), self.offset))?;
        let mut bytes = vec![0u8; self.stored_size as usize];
        file.read_exact(&mut bytes).map_err(|e| {
            format!(
                "{}: read {} bytes: {e}",
                self.archive.display(),
                self.stored_size
            )
        })?;
        if !crilayla::is_compressed(&bytes) {
            return Ok(bytes);
        }
        let unpacked = crilayla::decompress(&bytes).map_err(|e| format!("{path}: {e}"))?;
        if unpacked.len() as u64 != self.extract_size {
            return Err(format!(
                "{path}: unpacked to {} bytes, the archive says {}",
                unpacked.len(),
                self.extract_size
            ));
        }
        Ok(unpacked)
    }

    /// The first `len` bytes of the file, `None` when the archive stores it packed.
    pub fn read_head(&self, len: usize) -> Result<Option<Vec<u8>>, String> {
        if self.stored_size != self.extract_size {
            return Ok(None);
        }
        let bytes = self.read_stored(0, len)?;
        Ok((!crilayla::is_compressed(&bytes)).then_some(bytes))
    }

    /// The first `len` bytes of the unpacked file, read without unpacking it: when the archive
    /// stores it packed, at most the [`crilayla::PREFIX`] bytes the block keeps raw.
    pub fn read_start(&self, len: usize) -> Result<Vec<u8>, String> {
        if let Some(head) = self.read_head(len)? {
            return Ok(head);
        }
        let header = self.read_stored(0, crilayla::HEADER)?;
        let at = crilayla::prefix_at(&header)
            .ok_or_else(|| format!("{}: packed, but not CRILAYLA", self.archive.display()))?;
        self.read_stored(at as u64, len.min(crilayla::PREFIX))
    }

    /// Up to `len` stored bytes from `from` bytes into the file.
    fn read_stored(&self, from: u64, len: usize) -> Result<Vec<u8>, String> {
        let len = (len as u64).min(self.stored_size.saturating_sub(from)) as usize;
        let at = self.offset + from;
        let mut file =
            File::open(&self.archive).map_err(|e| format!("{}: {e}", self.archive.display()))?;
        file.seek(SeekFrom::Start(at))
            .map_err(|e| format!("{}: seek {at}: {e}", self.archive.display()))?;
        let mut bytes = vec![0u8; len];
        file.read_exact(&mut bytes)
            .map_err(|e| format!("{}: read {len} bytes: {e}", self.archive.display()))?;
        Ok(bytes)
    }
}

fn archive_path(number: i32) -> Option<PathBuf> {
    let gg = game_globals();
    let sets = gg
        .ROF_OVERRIDE_FOLDER_SET_1
        .iter()
        .chain(gg.ROF_OVERRIDE_FOLDER_SET_2.iter());
    for item in sets {
        if item.number1 as i32 != number {
            continue;
        }
        let Some(name) = (unsafe { item.str.as_ref() }) else {
            continue;
        };
        return Some(PathBuf::from(format!(
            "{}{}.cpk",
            gg.game_data_dir.to_string_acp(),
            name.to_string_acp()
        )));
    }
    custom_archive_path(number)
}
