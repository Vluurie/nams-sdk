//! Clips: the mot files an animation manager plays, and the motion packs it finds them in.
//!
//! A clip is a `.mot` file inside an archive, asked for by a short name. An animation manager has
//! 4 motion packs, each pairing 1 archive with 1 name prefix: the object's own archive at spawn,
//! and the archives its class adds, such as a player model's clip archive or a weapon's class
//! archive. A name is looked up in the packs in order, each with its own prefix.

use std::{ffi::CStr, slice::from_raw_parts};

use super::AnimSlot;
use crate::{
    CCharArrayExt, CStrPtr, c_char,
    bindings::{
        Animation::{
            AnimationManager,
            Motion::{MotHeader, MotionNodeFlags},
            MotionPack,
        },
        FileRead,
        app::Enums::eObj,
        funcgen::Funcs::{AnimationManager_FindMotHeader, AnimationManager_PlayMot},
    },
    game_globals,
    gameext::filemanager::FileRef,
};

/// A clip one of the motion packs holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClipInfo {
    /// The pack it is found in, 0 to 3; a lookup searches the packs in this order.
    pub pack: usize,
    /// The name to play it by.
    pub name: String,
    /// Its file in the pack's archive.
    pub file: String,
}

impl AnimationManager {
    /// Every clip in the loaded motion packs, pack by pack in archive order, read from each
    /// archive's name table. A name an earlier pack holds as well plays that pack's clip.
    pub fn clips(&self) -> Vec<ClipInfo> {
        let mut clips = Vec::new();
        for (pack_index, pack) in self.motion_packs.iter().enumerate() {
            if !pack.is_loaded() {
                continue;
            }
            let prefix = pack.prefix.to_str().unwrap_or_default();
            for file in pack.file_names() {
                if let Some(stem) = file.strip_suffix(".mot") {
                    clips.push(ClipInfo {
                        pack: pack_index,
                        name: clip_name(prefix, stem),
                        file: file.to_owned(),
                    });
                }
            }
        }
        clips
    }

    /// The loaded mot called `name` (the file stem, e.g. `c"0000"`), without playing it.
    #[allow(deprecated)]
    pub fn find_mot(&mut self, name: &CStr) -> Option<&mut MotHeader> {
        unsafe { AnimationManager_FindMotHeader(self, name.as_cptr()).as_mut() }
    }

    /// Plays mot `name` (the file stem, e.g. `c"0000"`) on `slot`, or on no slot with `None`,
    /// faded in over `fade_secs` (0 cuts). Returns where the clip plays, as
    /// [`play_animation`](crate::bindings::cModel::Behavior::BAB::BehaviorAppBase::play_animation)
    /// does, and the clip's length in seconds; `None` when no loaded motion pack has the mot or
    /// the manager's clips are not bound.
    #[allow(deprecated)]
    pub fn play_mot(
        &mut self,
        name: &CStr,
        slot: Option<AnimSlot>,
        fade_secs: f32,
    ) -> Option<(AnimSlot, f32)> {
        self.play_mot_with(
            name,
            slot,
            fade_secs,
            MotionNodeFlags::None,
            1.0,
            -1.0,
            1.0,
        )
    }

    /// Plays mot `name` (the file stem, e.g. `c"0000"`) on `slot`, or on no slot with `None`,
    /// faded in over `fade_secs` (0 cuts) with explicit `flags`, `weight`, `start_secs`, and
    /// `speed`. Returns where the clip plays and the clip's length in seconds; `None` when no
    /// loaded motion pack has the mot or the manager's clips are not bound.
    #[allow(deprecated, clippy::too_many_arguments)]
    pub fn play_mot_with(
        &mut self,
        name: &CStr,
        slot: Option<AnimSlot>,
        fade_secs: f32,
        flags: MotionNodeFlags,
        weight: f32,
        start_secs: f32,
        speed: f32,
    ) -> Option<(AnimSlot, f32)> {
        // SAFETY: `self` is live and `name` is a valid C string for the mot lookup.
        let mot = unsafe { AnimationManager_FindMotHeader(self, name.as_cptr()) };
        // SAFETY: `mot` is null or points to a loaded `MotHeader` in a motion pack.
        let frames = unsafe { mot.as_ref() }?.frame_count;
        // SAFETY: `self`, `mot`, and `name` are valid for playing the clip.
        let raw = unsafe {
            AnimationManager_PlayMot(
                self,
                mot,
                name.as_cptr(),
                slot.map_or(u32::MAX, AnimSlot::raw),
                fade_secs,
                weight,
                flags,
                start_secs,
                speed,
            )
        };
        let played = AnimSlot::from_raw(raw)?;
        Some((
            played,
            f32::from(frames.saturating_sub(1)) * *game_globals().FLOAT_FRAMETIME,
        ))
    }

    /// The motion packs a clip lookup searches, in search order.
    pub fn loaded_motion_packs(&self) -> impl Iterator<Item = &MotionPack> {
        self.motion_packs.iter().filter(|pack| pack.is_loaded())
    }
}

impl MotionPack {
    /// Whether a clip lookup searches this pack: it names an archive and that archive's dat is
    /// loaded.
    pub fn is_loaded(&self) -> bool {
        self.archive != eObj::OBJ_INVALID && !self.dat.is_null()
    }

    /// The file names in this pack's archive, in archive order, read from its name table.
    pub fn file_names(&self) -> impl Iterator<Item = &str> {
        let base = self.dat.cast::<u8>().cast_const();
        let (count, table, len) = unsafe { self.dat.as_ref() }.map_or((0, 0, 0), |head| {
            let table = head.dwNameTableOffset as usize;
            let len = unsafe { base.add(table).cast::<u32>().read_unaligned() } as usize;
            (head.dwFileCount as usize, table + 4, len)
        });
        (0..count).filter_map(move |i| {
            let name: &[c_char] =
                unsafe { from_raw_parts(base.add(table + i * len).cast(), len) };
            name.to_str().ok()
        })
    }

    /// The path this pack's archive is loaded under, `<category>\<object>.dat`.
    pub fn archive_path(&self) -> String {
        let name = self.archive.to_name();
        let category = name.get(..2).unwrap_or_default();
        format!("{category}\\{name}.dat")
    }

    /// This pack's whole archive file, pinned as the file manager holds it; `None` when no loaded
    /// file entry is this pack's archive.
    pub fn archive(&self) -> Option<FileRef> {
        FileRead::Manager::pin_at(&self.archive_path(), self.dat)
    }

    /// Every file of this pack's archive with its name, in archive order.
    pub fn files(&self) -> impl Iterator<Item = (&str, &[u8])> {
        self.file_names()
            .enumerate()
            .filter_map(|(index, name)| Some((name, self.file_by_index(index)?)))
    }

    /// The file `name` of this pack's archive, as the bytes it was loaded with.
    pub fn file(&self, name: &str) -> Option<&[u8]> {
        let index = self.file_names().position(|file| file == name)?;
        self.file_by_index(index)
    }

    /// The file of this pack's archive whose bytes start at `data`, with its name.
    pub fn file_at(&self, data: *const u8) -> Option<(&str, &[u8])> {
        self.file_names().enumerate().find_map(|(index, name)| {
            let bytes = self.file_by_index(index)?;
            (bytes.as_ptr() == data).then_some((name, bytes))
        })
    }

    /// File `index` of the archive: its offset from the file table, its size from the size table;
    /// an offset of 0 is no file.
    fn file_by_index(&self, index: usize) -> Option<&[u8]> {
        let head = unsafe { self.dat.as_ref() }?;
        if index >= head.dwFileCount as usize {
            return None;
        }
        let base = self.dat.cast::<u8>().cast_const();
        let table = |at: u32| unsafe {
            base.add(at as usize + index * 4)
                .cast::<u32>()
                .read_unaligned() as usize
        };
        let offset = table(head.dwFileTableOffset);
        let size = table(head.dwSizeTableOffset);
        (offset != 0).then(|| unsafe { from_raw_parts(base.add(offset), size) })
    }
}

/// The name a lookup turns into `<stem>.mot` in a pack with `prefix`: the part after `<prefix>_`
/// when it starts with a digit or has at most 6 characters, else the whole stem.
fn clip_name(prefix: &str, stem: &str) -> String {
    match stem
        .strip_prefix(prefix)
        .and_then(|rest| rest.strip_prefix('_'))
    {
        Some(rest)
            if rest.starts_with(|c: char| c.is_ascii_digit())
                || (!rest.is_empty() && rest.len() <= 6) =>
        {
            rest.to_owned()
        }
        _ => stem.to_owned(),
    }
}
