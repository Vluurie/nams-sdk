//! Which file a loaded texture came from.
//!
//! The runtime registry stores textures by numeric id and keeps no file name, so the name has to
//! come back from the archive the object was spawned with. A spawned object keeps a pointer to
//! that archive, the archive's name table lists its sub files, and a WTA/WTB bank inside it lists
//! the ids of the textures it contributed. Matching the id against those lists names both the
//! container and the entry within it.

use crate::bindings::cModel::Behavior::{Behavior, DATHeader};
use crate::bindings::Hw::cFmerge;
use crate::gameext::dat_parser::DatArchive;
use crate::gameext::wtb_parser::WtbArchive;

/// Where a texture is stored on disk.
pub struct TextureSource {
    /// Sub file holding the texture headers, e.g. `g11420.wta`.
    pub bank: String,
    /// Position of the texture within that bank.
    pub index: usize,
    /// Whether the bank came from the model archive or its texture archive.
    pub from_dtt: bool,
}

/// Bytes of a DAT archive, sized from the file the archive itself says comes last.
fn archive_bytes(header: *const DATHeader) -> Option<&'static [u8]> {
    let head = unsafe { header.as_ref() }?;
    let count = head.dwFileCount as usize;
    if count == 0 {
        return None;
    }
    let base = header as *const u8;
    let offsets = head.dwFileTableOffset as usize;
    let sizes = head.dwSizeTableOffset as usize;
    let mut end = 0usize;
    for i in 0..count {
        let offset = unsafe { (base.add(offsets + i * 4) as *const u32).read_unaligned() } as usize;
        let size = unsafe { (base.add(sizes + i * 4) as *const u32).read_unaligned() } as usize;
        end = end.max(offset + size);
    }
    (end != 0).then(|| unsafe { std::slice::from_raw_parts(base, end) })
}

/// Names of every sub file in the archives an object was spawned from.
pub fn spawn_files(behavior: &Behavior) -> Vec<String> {
    let mut out = Vec::new();
    for (header, _) in archives(behavior) {
        let Some(bytes) = archive_bytes(header) else {
            continue;
        };
        let Some(archive) = DatArchive::parse(bytes) else {
            continue;
        };
        out.extend(archive.file_names().map(str::to_owned));
    }
    out
}

fn archives(behavior: &Behavior) -> Vec<(*const DATHeader, bool)> {
    let info: &cFmerge = if behavior.p_grid_ext_info.is_null() {
        &behavior.obj_ext_info
    } else {
        unsafe { &*behavior.p_grid_ext_info }
    };
    let mut out = Vec::new();
    if !info.dat.is_null() {
        out.push((info.dat as *const DATHeader, false));
    }
    if !info.dtt.is_null() {
        out.push((info.dtt as *const DATHeader, true));
    }
    out
}

/// The bank and position `texture_id` is stored at, searching the archives `behavior` was spawned
/// from. `None` when the object carries no archive or no bank claims the id.
pub fn texture_source(behavior: &Behavior, texture_id: u32) -> Option<TextureSource> {
    for (header, from_dtt) in archives(behavior) {
        let Some(bytes) = archive_bytes(header) else {
            continue;
        };
        let Some(archive) = DatArchive::parse(bytes) else {
            continue;
        };
        for name in archive.file_names() {
            let lower = name.to_ascii_lowercase();
            if !lower.ends_with(".wta") && !lower.ends_with(".wtb") {
                continue;
            }
            let Some(bank) = archive.file_bytes(name) else {
                continue;
            };
            let Ok(wtb) = WtbArchive::parse(bank) else {
                continue;
            };
            if let Some(index) = wtb
                .index_of_id(texture_id)
                .and_then(|index| usize::try_from(index).ok())
            {
                return Some(TextureSource {
                    bank: name.to_owned(),
                    index,
                    from_dtt,
                });
            }
        }
    }
    None
}
