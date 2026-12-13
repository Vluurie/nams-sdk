//! UI archive reads.
//!
//! A scene's UI archives are loaded through a read request that lists them. The UI tick loads
//! what a request lists and unloads what it leaves out, and UI layers draw their textures and
//! messages from the loaded archives.

#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

use std::marker::PhantomData;
use std::ptr::NonNull;
use std::slice;

use crate::bindings::Hw::cHeapInfo;
use crate::bindings::UI::UIReaderStatus;
use crate::bindings::funcgen::Funcs::{
    UIReadRequest_Begin, UIReadRequest_Commit, UIReadRequest_RequestLoadByIndex,
};
use crate::gameext::cpk_read;
use crate::gameext::threads::Scene;
use crate::gameext::ui::core::{resource_registry, ui_file_suffixes};
use crate::{CCharArrayExt, game_globals};

/// Why an archive did not join a read request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReadError {
    /// The UI resource registry names no archive of that name.
    NotInRegistry,
    /// No mounted archive carries the UI archive's `.dat`.
    NotFound,
    /// The request lists the archive already.
    AlreadyListed,
    /// The request holds as many archives as it can.
    Full,
}

/// The heap an archive's `.dat` goes into and the heap its `.dtt` goes into.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Heaps {
    file: NonNull<cHeapInfo>,
    vram: NonNull<cHeapInfo>,
}

impl Heaps {
    /// The UI heaps every scene reads its archives into.
    fn ui() -> Self {
        let gg = game_globals();
        Self {
            file: NonNull::from(&mut *gg.g_UiFileHeap),
            vram: NonNull::from(&mut *gg.g_UiVramHeap),
        }
    }
}

/// An archive the last read request lists, with the heaps it goes into.
pub struct ListedArchive {
    name: String,
    heaps: Heaps,
}

impl ListedArchive {
    /// The archive's name as the UI resource registry names it, the name [`ReadRequest::load`] takes.
    pub fn name(&self) -> &str {
        &self.name
    }
}

/// The UI archive reads, reached through the scene token, the only one that builds requests.
pub struct UiArchiveReads<'t> {
    _scene: PhantomData<&'t mut ()>,
}

impl<'t> UiArchiveReads<'t> {
    /// The UI archive reads, usable for as long as the scene token stays borrowed.
    pub fn of(_scene: &'t mut Scene<'_>) -> Self {
        Self {
            _scene: PhantomData,
        }
    }

    /// Whether no request is being built, synced or loaded.
    pub fn idle(&self) -> bool {
        *game_globals().g_UIReadRequestStatus == UIReaderStatus::NONE
    }

    /// The archives the last request lists, in request order. One whose files no mounted source
    /// carries is listed too; its reader finds nothing and stays empty.
    pub fn listed(&self) -> Vec<ListedArchive> {
        let gg = game_globals();
        let Ok(count) = usize::try_from(*gg.g_nUIReadRequestCount) else {
            return Vec::new();
        };
        if gg.g_pUIReadActiveFileNames.is_null() {
            return Vec::new();
        }
        // SAFETY: the request keeps `count` entries at the array; only a task changes them, and
        // the token proves no other task runs.
        let files = unsafe { slice::from_raw_parts(*gg.g_pUIReadActiveFileNames, count) };
        files
            .iter()
            .filter_map(|file| {
                Some(ListedArchive {
                    name: file.filename.to_str().ok()?.to_owned(),
                    heaps: Heaps {
                        file: NonNull::new(file.pHeap)?,
                        vram: NonNull::new(file.pVramHeap)?,
                    },
                })
            })
            .collect()
    }

    /// Starts a request for the platform and locale of the last one, so archives listed again
    /// keep their readers; `None` while another request is in flight.
    pub fn begin(self) -> Option<ReadRequest<'t>> {
        let gg = game_globals();
        let (platform, locale) = (*gg.g_CurrentUIReadPlatform, *gg.g_CurrentUIReadLocale);
        // SAFETY: the token proves a task thread, where requests are built; the begin only sets
        // the request state when no request is in flight.
        let begun = unsafe { UIReadRequest_Begin(platform, locale) } != 0;
        begun.then(|| ReadRequest {
            ours: true,
            _scene: PhantomData,
        })
    }

    /// The request the engine is building, between its begin and its commit; the engine commits
    /// it.
    pub fn building(self) -> Option<ReadRequest<'t>> {
        (*game_globals().g_UIReadRequestStatus == UIReaderStatus::READY).then_some(ReadRequest {
            ours: false,
            _scene: PhantomData,
        })
    }
}

/// A read request being built. One begun through [`UiArchiveReads::begin`] is committed when it
/// is dropped; the engine's own is left to the engine.
#[must_use = "a request begun here is committed when it is dropped"]
pub struct ReadRequest<'t> {
    ours: bool,
    _scene: PhantomData<&'t mut ()>,
}

impl ReadRequest<'_> {
    /// Lists `archive` again with the heaps it goes into, so it keeps its reader while it keeps
    /// its place.
    pub fn keep(&mut self, archive: &ListedArchive) -> Result<(), ReadError> {
        self.queue(&archive.name, archive.heaps)
    }

    /// Lists the UI archive named `name`, read into the UI heaps.
    pub fn load(&mut self, name: &str) -> Result<(), ReadError> {
        locate_archive(name)?;
        self.queue(name, Heaps::ui())
    }

    /// Commits a request begun here; the next UI ticks sync and load its readers.
    pub fn commit(self) {}

    fn queue(&mut self, name: &str, heaps: Heaps) -> Result<(), ReadError> {
        let entry = resource_registry()
            .iter()
            .find(|entry| entry.name.to_str().ok() == Some(name))
            .ok_or(ReadError::NotInRegistry)?;
        let gg = game_globals();
        let listed = *gg.g_nMaxPendingUIReadRequests;
        if listed >= *gg.g_nPendingRequestCount {
            return Err(ReadError::Full);
        }
        // SAFETY: the token proves a task thread, where requests are built, and the request is
        // being built; both heaps are live engine heaps the request may read into.
        unsafe {
            UIReadRequest_RequestLoadByIndex(
                i64::from(entry.index),
                heaps.file.as_ptr(),
                heaps.vram.as_ptr(),
            )
        };
        if *game_globals().g_nMaxPendingUIReadRequests > listed {
            Ok(())
        } else {
            Err(ReadError::AlreadyListed)
        }
    }
}

impl Drop for ReadRequest<'_> {
    fn drop(&mut self) {
        if self.ours {
            // SAFETY: the token proves a task thread; the request was begun here and is still
            // being built.
            unsafe { UIReadRequest_Commit() };
        }
    }
}

/// Whether a mounted archive carries the UI archive's `.dat`, in the current language or a
/// fallback one.
fn locate_archive(name: &str) -> Result<(), ReadError> {
    ui_file_suffixes()
        .iter()
        .any(|suffix| cpk_read::locate(&format!("ui/ui_{name}{suffix}.dat")).is_ok())
        .then_some(())
        .ok_or(ReadError::NotFound)
}
