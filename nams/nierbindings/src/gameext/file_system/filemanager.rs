//! # File manager
//!
//! Wrappers around the engine's central file/resource manager. The manager owns
//! a fixed-capacity pool of entries; each entry represents one on-disk file and
//! carries its name, a stable handle, a load state, reference/keep-alive counts,
//! and (once loaded) a pointer to the decompressed file buffer plus its size.
//!
//! ## Lifetime of an entry
//!
//! An entry is created the first time a file is requested and starts in an idle
//! state. Each tick a small state machine advances it: it queries the file size,
//! allocates a buffer, kicks off an asynchronous read, waits for that read to
//! finish, then dispatches a "load complete" notification and marks the entry
//! loaded. Only in the fully-loaded state is the file buffer valid to read.
//!
//! Entries are kept alive by two independent counts — a reference count (active
//! users) and a keep-alive count (pinning). When both reach zero, the same state
//! machine walks the entry back down through an unload sequence, frees its
//! buffer, and returns the slot to the pool. A file that is requested again
//! before its slot is reused simply resurrects the existing entry.
//!
//! Under memory pressure a garbage-collection pass marks the least-recently-used
//! loaded entry as evictable; the unload sequence then reclaims it on a
//! subsequent tick. This is throttled with hysteresis so it never evicts more
//! than necessary.
//!
//! ## Two indexes
//!
//! The manager exposes its entries two ways, and this wrapper uses each for what
//! it is good at:
//! - a **flat array** of all live entries, used for iteration (listing every
//!   entry, or scanning by path). This is what the engine itself walks, so it is
//!   safe and cheap — no recursion, no tree traversal.
//! - a **balanced tree keyed by handle**, used for O(log n) lookup of a single
//!   entry when you already hold its handle.
//!
//! ## Safety notes
//!
//! Entry slots live in memory other threads change while a file streams in or
//! out. Reads here therefore hold the manager's own mutex, which is held around
//! the file tick, the handle lookups and the creation of entries, and read the
//! two counts and the load state atomically, since those also change outside
//! the mutex. The array scan is bounded by the array's capacity and null-checks
//! every slot, and buffer access is gated on the loaded state and sliced to the
//! recorded size. A buffer outlives one job only while a [`FileRef`] pins its
//! entry through the keep-alive count.
#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]
#![allow(deprecated)]

use std::ffi::{CString, c_void};
use std::marker::PhantomData;
use std::mem::ManuallyDrop;
use std::ptr::{NonNull, addr_eq, from_ref, null_mut};
use std::slice;
use std::sync::atomic::{AtomicI32, AtomicU32, Ordering};

use crate::bindings::FileRead::{
    self, FM_GarbageCollectorState, FileHandle, FileLoadStage, FileLoadType,
};
use crate::bindings::GameGlobals;
use crate::bindings::Hw::cFmerge;
use crate::bindings::cModel::Behavior::DATHeader;
use crate::bindings::cModel::Collision::COLHdr;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    FileRead_Manager_findWork, FileRead_Manager_getData, FileRead_Manager_isReadEnd,
    FileRead_Manager_requestEnd, FileRead_Manager_useCountDown, FileRead_Manager_useCountUp,
    FileSystem_FileExists, FileSystem_GetSize, GetGameFileParts, GetGameFileSize, Hw_cFmerge_Set,
    load_subfile,
};
use crate::bindings::sys::ResourceMutex;
use crate::gameext::bxm_parser::{BxmNode, parse_bxm};
use crate::gameext::dat_parser::DatArchive;
use crate::gameext::threads::Scene;
use crate::{NAMSToString, c_char, c_str, zeroed_unchecked};

/// The manager as the lookups take it; no reference to it is formed, since other threads write
/// it at the same time.
fn manager_ptr() -> *mut FileRead::Manager {
    // SAFETY: only the field's address is taken.
    unsafe { (*GameGlobals::ptr()).g_File_Manager.as_ptr() }
}

/// Runs `f` under the manager's mutex, which is held around the file tick, the handle lookups and
/// the creation of entries. The mutex is re-entrant, so calls inside `f` take it again. `f` takes
/// no other lock: while the mutex is held only the heap locks and the object-read work lock are
/// taken, never a UI lock, so file-manager calls made while a UI lock is held cannot deadlock
/// against it.
fn locked<R>(f: impl FnOnce() -> R) -> R {
    // SAFETY: the mutex lives in the globals for the process and is reached through its address
    // alone, since other threads lock it at the same time.
    unsafe {
        ResourceMutex::with_raw(
            &raw mut (*(*GameGlobals::ptr()).g_File_Manager.as_ptr()).mutex,
            f,
        )
    }
}

/// `name` as the lookups take it; `None` for an empty name or one holding a NUL, which would be
/// read as a different name.
fn lookup_name(name: &str) -> Option<CString> {
    if name.is_empty() {
        return None;
    }
    CString::new(name).ok()
}

/// Whether the NUL-terminated `name` reads `path`, compared without building a string.
fn name_is(name: &[c_char], path: &str) -> bool {
    let len = name.iter().position(|&c| c == 0).unwrap_or(name.len());
    name[..len]
        .iter()
        .map(|&c| c.cast_unsigned())
        .eq(path.bytes())
}

/// The entry carrying `handle`; `None` when no entry does.
fn entry_of(handle: FileHandle) -> Option<NonNull<FileRead::Work>> {
    // SAFETY: the lookup takes the manager's mutex itself.
    NonNull::new(unsafe { FileRead_Manager_findWork(manager_ptr(), handle) })
}

/// The load state of `entry`, read atomically; the load calls write it atomically.
///
/// # Safety
/// `entry` is an entry of the pool and the manager's mutex is held.
unsafe fn load_state_of(entry: NonNull<FileRead::Work>) -> FileLoadStage {
    // SAFETY: the state is a `u32` changed with locked instructions; the mutex orders its plain
    // writes before this read.
    let raw = unsafe { AtomicU32::from_ptr((&raw mut (*entry.as_ptr()).load_state).cast()) }
        .load(Ordering::Relaxed);
    // SAFETY: any value of the repr is a valid state.
    unsafe { FileLoadStage::new_unchecked(raw) }
}

/// A count of the manager or of an entry, changed with locked instructions and read the same way.
///
/// # Safety
/// `field` is a count of the manager or of an entry of the pool, and the manager's mutex is held.
unsafe fn count_of(field: *mut i32) -> i32 {
    // SAFETY: an aligned count that stays allocated; the mutex orders its plain writes before
    // this read.
    unsafe { AtomicI32::from_ptr(field) }.load(Ordering::Relaxed)
}

/// The bytes of a loaded entry; `None` while it is not loaded.
///
/// The bytes are borrowed as unchanging: the reader that asked for a file finishes any patching
/// of its buffer before the entry counts as loaded, and the buffer is not written afterwards. Only
/// the file tick unloads a loaded entry or loads it again into a fresh buffer, which a keep-alive
/// count stops.
///
/// # Safety
/// `entry` is an entry of the pool, the manager's mutex is held, and the entry is not unloaded
/// during `'a`.
unsafe fn loaded_bytes<'a>(entry: NonNull<FileRead::Work>) -> Option<&'a [u8]> {
    // SAFETY: the caller's contract.
    unsafe { bytes_while(entry, is_loaded) }
}

const fn is_loaded(state: FileLoadStage) -> bool {
    state.to_repr() == FileLoadStage::LOADED.to_repr()
}

/// Whether an entry in `state` holds its whole file: loaded, or dispatching its load-complete
/// event, which runs in the two other states once the read has finished. The first of them also
/// covers the read itself, but a pointer into a file comes from its contents, so nothing holds
/// one before the read finished.
const fn holds_file(state: FileLoadStage) -> bool {
    let raw = state.to_repr();
    raw == FileLoadStage::LOADED.to_repr()
        || raw == FileLoadStage::READING.to_repr()
        || raw == FileLoadStage::USE_READY_WAIT.to_repr()
}

/// The bytes of an entry whose state `holds` accepts.
///
/// # Safety
/// As [`loaded_bytes`], and `holds` accepts only states whose buffer holds the whole file.
unsafe fn bytes_while<'a>(
    entry: NonNull<FileRead::Work>,
    holds: fn(FileLoadStage) -> bool,
) -> Option<&'a [u8]> {
    // SAFETY: the caller holds the mutex on a pooled entry.
    let state = unsafe { load_state_of(entry) };
    // SAFETY: plain reads of two fields that change only under the mutex; no reference to the
    // entry is formed, since other threads change its counts at the same time.
    let (buffer, size) = unsafe { ((*entry.as_ptr()).fileDataBuffer, (*entry.as_ptr()).fileSize) };
    if !holds(state) || size == 0 {
        return None;
    }
    let buffer = NonNull::new(buffer)?;
    let size = usize::try_from(size).ok()?;
    // SAFETY: a loaded entry owns `fileSize` bytes at its buffer, and the caller keeps it loaded
    // for `'a`.
    Some(unsafe { slice::from_raw_parts(buffer.as_ptr().cast::<u8>(), size) })
}

/// What an entry held when it was read.
#[derive(Clone)]
pub struct FileManagerEntryInfo {
    pub path: String,
    pub handle: FileHandle,
    pub ref_count: i32,
    pub keep_alive_count: i32,
    pub load_state: FileLoadStage,
    pub file_type: FileLoadType,
    pub file_size: u64,
    /// The address of the entry's buffer, for telling which loaded file a pointer belongs to. It
    /// is not a pointer, so the snapshot can go to other threads.
    pub buffer: usize,
}

impl FileManagerEntryInfo {
    /// # Safety
    /// `entry` is an entry of the pool and the manager's mutex is held.
    unsafe fn read(entry: NonNull<FileRead::Work>) -> Self {
        let raw = entry.as_ptr();
        // SAFETY: the caller holds the mutex on a pooled entry. Its name changes only under the
        // mutex, when the slot is reused, so only that array is borrowed; the other fields are
        // read whole through the place, and the counts and the state atomically, since other
        // threads change those with locked instructions outside the mutex.
        unsafe {
            Self {
                path: (*raw).fileName.to_string(),
                handle: (*raw).handle,
                ref_count: count_of(&raw mut (*raw).request_count),
                keep_alive_count: count_of(&raw mut (*raw).use_count),
                load_state: load_state_of(entry),
                file_type: (*raw).fileType,
                file_size: (*raw).fileSize,
                buffer: (*raw).fileDataBuffer.addr(),
            }
        }
    }

    /// True when the entry was fully loaded at the moment this snapshot was read.
    pub fn is_loaded(&self) -> bool {
        self.load_state == FileLoadStage::LOADED
    }
}

impl FileHandle {
    /// No file.
    pub const fn new() -> Self {
        Self { handle: 0 }
    }

    /// True for any handle but 0, the handle of no file; whether an entry carries it is not checked.
    pub const fn is_valid(self) -> bool {
        self.handle != 0
    }

    /// What the entry carrying this handle holds now; `None` when no entry does.
    pub fn info(self) -> Option<FileManagerEntryInfo> {
        locked(|| {
            let entry = entry_of(self)?;
            // SAFETY: a pooled entry, read under the mutex.
            Some(unsafe { FileManagerEntryInfo::read(entry) })
        })
    }

    /// True when an entry carries this handle and is fully loaded; false when no entry carries it.
    pub fn is_loaded(self) -> bool {
        self.load_state() == Some(FileLoadStage::LOADED)
    }

    /// Whether the entry is neither loading nor unloading; also `true` when no entry carries the
    /// handle.
    #[allow(deprecated)]
    pub fn load_finished(self) -> bool {
        // SAFETY: the check takes the manager's mutex itself.
        unsafe { FileRead_Manager_isReadEnd(manager_ptr(), self) }.get()
    }

    /// The entry's load state; `None` when no entry carries the handle.
    pub fn load_state(self) -> Option<FileLoadStage> {
        locked(|| {
            let entry = entry_of(self)?;
            // SAFETY: a pooled entry under the mutex.
            Some(unsafe { load_state_of(entry) })
        })
    }

    /// The size the entry records for its file; 0 when no entry carries the handle.
    pub fn file_size(self) -> u64 {
        locked(|| {
            let entry = entry_of(self)?;
            // SAFETY: a plain read of a field that changes only under the mutex, which is held.
            Some(unsafe { (*entry.as_ptr()).fileSize })
        })
        .unwrap_or(0)
    }

    /// The file name the entry carrying this handle records (its path, at most 64 bytes); `None` when no entry carries it.
    pub fn file_name(self) -> Option<String> {
        self.info().map(|info| info.path)
    }

    /// The entry's reference count; 0 when no entry carries the handle.
    pub fn ref_count(self) -> i32 {
        locked(|| {
            let entry = entry_of(self)?;
            // SAFETY: a count of a pooled entry, read under the mutex.
            Some(unsafe { count_of(&raw mut (*entry.as_ptr()).request_count) })
        })
        .unwrap_or(0)
    }

    /// The entry's buffer, for passing to functions that take a file's data; null until the entry
    /// is loaded. Reading through it is up to the caller.
    pub fn buffer_ptr(self) -> *mut c_str {
        // SAFETY: the lookup returns the buffer only for a loaded entry.
        unsafe { FileRead_Manager_getData(manager_ptr(), self) }
    }

    /// The loaded file's bytes for as long as the scene is borrowed; `None` until the entry is
    /// loaded.
    ///
    /// Scene borrows exist only inside tasks, and the update job runs every task to its end
    /// before it returns. The main loop runs the file tick, the only place an entry is unloaded,
    /// after both the update and the draw job have returned, so the bytes stay while the borrow
    /// lasts. Bytes that have to outlive one job take a [`FileRef`].
    pub fn bytes<'s>(self, _scene: &'s Scene<'_>) -> Option<&'s [u8]> {
        locked(|| {
            let entry = entry_of(self)?;
            // SAFETY: a pooled entry under the mutex; the file tick cannot run while the scene is
            // borrowed.
            unsafe { loaded_bytes(entry) }
        })
    }

    /// The loaded file parsed as BXM into a node tree; `None` while the entry is not loaded or when the bytes are not valid BXM.
    pub fn parse_bxm(self, scene: &Scene<'_>) -> Option<BxmNode> {
        parse_bxm(self.bytes(scene)?).ok()
    }

    /// Gives up a reference to the entry.
    ///
    /// # Safety
    /// The caller owns a reference to the entry, taken by the load call that returned the handle,
    /// and does not use the file afterwards.
    pub unsafe fn release(self) {
        // SAFETY: the caller gives up its own reference.
        unsafe { FileRead_Manager_requestEnd(manager_ptr(), self) }
    }
}

impl Default for FileHandle {
    fn default() -> Self {
        Self::new()
    }
}

/// A file kept loaded while this lives, by its keep-alive count: the entry is not unloaded, and
/// memory pressure does not evict it. Not `Send`: it is taken and given back on one thread.
pub struct FileRef {
    handle: FileHandle,
    _not_send: PhantomData<*const ()>,
}

impl FileRef {
    /// Pins the entry carrying `handle`; `None` when no entry carries it. A pin keeps a requested
    /// or loaded file; it does not request one, so an idle entry has to be loaded first.
    #[allow(deprecated)]
    pub fn pin(handle: FileHandle) -> Option<Self> {
        locked(|| {
            entry_of(handle)?;
            // SAFETY: the count of an entry that exists; the mutex keeps the file tick from
            // releasing it in between.
            unsafe { FileRead_Manager_useCountUp(0, handle) };
            Some(Self {
                handle,
                _not_send: PhantomData,
            })
        })
    }

    /// The handle of the pinned file.
    pub fn handle(&self) -> FileHandle {
        self.handle
    }

    /// Gives up the guard and keeps the pin, for a pin that outlives one frame; it is held until
    /// [`FileRef::from_raw`] takes it back and drops it.
    pub fn into_raw(self) -> FileHandle {
        ManuallyDrop::new(self).handle
    }

    /// Takes back a pin [`FileRef::into_raw`] gave up.
    ///
    /// # Safety
    /// `handle` came from [`FileRef::into_raw`], and each such handle is taken back once.
    pub unsafe fn from_raw(handle: FileHandle) -> Self {
        Self {
            handle,
            _not_send: PhantomData,
        }
    }

    /// The file's bytes once its entry is loaded; the pin keeps them while `self` is borrowed.
    pub fn bytes(&self) -> Option<&[u8]> {
        locked(|| {
            let entry = entry_of(self.handle)?;
            // SAFETY: a pooled entry under the mutex, which the pin keeps loaded while `self`
            // lives.
            unsafe { loaded_bytes(entry) }
        })
    }

    /// The file `ptr` points at inside the pinned one: in an archive, the sub-file whose data
    /// starts at `ptr`, also inside the archives it holds; otherwise the whole pinned file when
    /// `ptr` is its start. `None` for any other pointer, or while the file does not hold its bytes.
    pub fn file_at<T>(&self, ptr: *const T) -> Option<&[u8]> {
        // Deeper than any archive nesting shipped: core archives hold archives of effect models.
        const MAX_NESTING: u32 = 4;
        let bytes = self.held_bytes()?;
        let offset = ptr.addr().checked_sub(bytes.as_ptr().addr())?;
        match DatArchive::parse(bytes) {
            Some(archive) => archive.file_at(offset, MAX_NESTING),
            None => (offset == 0).then_some(bytes),
        }
    }

    /// The `len` bytes at `ptr` inside the pinned file; `None` when they reach past it, or while
    /// it does not hold its file.
    pub fn bytes_at<T>(&self, ptr: *const T, len: usize) -> Option<&[u8]> {
        let bytes = self.held_bytes()?;
        let offset = ptr.addr().checked_sub(bytes.as_ptr().addr())?;
        bytes.get(offset..offset.checked_add(len)?)
    }

    /// The pinned file's bytes, also while its load-complete event is dispatched.
    fn held_bytes(&self) -> Option<&[u8]> {
        locked(|| {
            let entry = entry_of(self.handle)?;
            // SAFETY: a pooled entry under the mutex, which the pin keeps holding its file while
            // `self` lives.
            unsafe { bytes_while(entry, holds_file) }
        })
    }
}

impl Drop for FileRef {
    #[allow(deprecated)]
    fn drop(&mut self) {
        // SAFETY: gives back the count `pin` took.
        unsafe { FileRead_Manager_useCountDown(0, self.handle) }
    }
}

/// The manager's pool and garbage collection when they were read.
#[derive(Clone, Copy, Debug)]
pub struct FileManagerState {
    /// Slots in the entry pool.
    pub pool_capacity: i32,
    /// Slots of the pool that hold no entry.
    pub free_slots: i32,
    /// The flag the garbage collection runs under; while it is clear, nothing is evicted.
    pub sync_load_flag: i32,
    /// Ticks of memory pressure; past its threshold the least recently used motion is evicted.
    pub gc_counter: i32,
    pub gc_state: FM_GarbageCollectorState,
}

impl FileRead::Manager {
    /// The pool and the garbage collection as they are now.
    pub fn state() -> FileManagerState {
        locked(|| {
            let fm = manager_ptr();
            // SAFETY: plain reads of fields that change only under the mutex, and atomic reads of
            // the two that also change outside it.
            unsafe {
                FileManagerState {
                    pool_capacity: (*fm).poolCapacity,
                    free_slots: count_of(&raw mut (*fm).freeCount),
                    sync_load_flag: count_of(&raw mut (*fm).nSync_load_flag),
                    gc_counter: (*fm).gc_counter,
                    gc_state: (*fm).gc_state_flag,
                }
            }
        })
    }

    /// Visits the entries in array order under the manager's mutex, at most as many as the array
    /// holds.
    fn walk<R>(mut visit: impl FnMut(NonNull<FileRead::Work>) -> Option<R>) -> Option<R> {
        locked(|| {
            let fm = manager_ptr();
            // SAFETY: plain reads of three fields that change only under the mutex; no reference
            // to the manager is formed.
            let (array, count, capacity) = unsafe {
                (
                    (*fm).entryPointerArray,
                    (*fm).numEntries,
                    (*fm).entryPointerCapacity,
                )
            };
            if array.is_null() {
                return None;
            }
            let count = usize::try_from(count.min(capacity)).ok()?;
            for index in 0..count {
                // SAFETY: `index` lies inside the array's capacity, and the mutex keeps the array
                // as it is.
                let entry = unsafe { array.add(index).read() };
                if let Some(found) = NonNull::new(entry).and_then(&mut visit) {
                    return Some(found);
                }
            }
            None
        })
    }

    /// The pooled entry for `path`; the caller holds the manager's mutex to use it.
    fn entry_at(path: &str) -> Option<NonNull<FileRead::Work>> {
        Self::walk(|raw| {
            // SAFETY: an entry of the pool, read under the mutex `walk` holds; its name changes
            // only under that mutex.
            let name = unsafe { (*raw.as_ptr()).fileName };
            name_is(&name, path).then_some(raw)
        })
    }

    /// What every entry holds now, in array order.
    pub fn entries() -> Vec<FileManagerEntryInfo> {
        let mut entries = Vec::new();
        Self::walk(|entry| {
            // SAFETY: a pooled entry, read under the mutex `walk` holds.
            entries.push(unsafe { FileManagerEntryInfo::read(entry) });
            None::<()>
        });
        entries
    }

    /// What the entry for `path` holds now.
    pub fn find(path: &str) -> Option<FileManagerEntryInfo> {
        locked(|| {
            let entry = Self::entry_at(path)?;
            // SAFETY: a pooled entry, read under the mutex.
            Some(unsafe { FileManagerEntryInfo::read(entry) })
        })
    }

    /// Number of entries the manager's entry array holds right now, null slots skipped; 0 while the array does not exist.
    pub fn entry_count() -> usize {
        let mut count = 0;
        Self::walk(|_| {
            count += 1;
            None::<()>
        });
        count
    }

    /// The names of the files in the loaded archive at `path`.
    pub fn dat_entry_names(path: &str) -> Option<Vec<String>> {
        let file = FileRef::pin(Self::find(path)?.handle)?;
        Some(
            DatArchive::parse(file.bytes()?)?
                .file_names()
                .map(str::to_owned)
                .collect(),
        )
    }

    /// The loaded file at `path`, pinned, when its buffer starts at `start`; `None` when no entry
    /// is at `path`, it is not loaded, or its buffer starts elsewhere.
    pub fn pin_at<T>(path: &str, start: *const T) -> Option<FileRef> {
        locked(|| {
            let entry = Self::entry_at(path)?;
            // SAFETY: a pooled entry under the mutex; the state is read atomically, the buffer
            // and the handle, which change only under the mutex, through the place.
            let (state, buffer, handle) = unsafe {
                (
                    load_state_of(entry),
                    (*entry.as_ptr()).fileDataBuffer,
                    (*entry.as_ptr()).handle,
                )
            };
            if state != FileLoadStage::LOADED || !addr_eq(buffer, start) {
                return None;
            }
            FileRef::pin(handle)
        })
    }

    /// The loaded file whose buffer holds `ptr`, by the size its entry records; `None` when no
    /// loaded file does.
    pub fn entry_containing<T>(ptr: *const T) -> Option<FileHandle> {
        Self::entry_holding(ptr.cast(), is_loaded)
    }

    /// The file whose buffer holds `ptr`, in a state `holds` accepts, pinned; `None` when no such
    /// file holds it. Accepts files whose load-complete event is being dispatched, so banks
    /// loaded from those events find their archive. The lookup and the pin run under one hold of
    /// the manager's mutex, so the entry found is the entry pinned.
    pub fn pin_containing<T>(ptr: *const T) -> Option<FileRef> {
        locked(|| FileRef::pin(Self::entry_holding(ptr.cast(), holds_file)?))
    }

    fn entry_holding(ptr: *const u8, holds: fn(FileLoadStage) -> bool) -> Option<FileHandle> {
        let addr = ptr.addr();
        Self::walk(|entry| {
            // SAFETY: a pooled entry under the mutex `walk` holds; the state is read atomically,
            // the buffer, the size and the handle, which change only under the mutex, through the
            // place.
            let (state, buffer, size, handle) = unsafe {
                (
                    load_state_of(entry),
                    (*entry.as_ptr()).fileDataBuffer,
                    (*entry.as_ptr()).fileSize,
                    (*entry.as_ptr()).handle,
                )
            };
            let start = buffer.addr();
            let size = usize::try_from(size).ok()?;
            let inside = start != 0 && addr >= start && addr - start < size;
            (holds(state) && inside).then_some(handle)
        })
    }

    /// Runs `f` on the entry for `path` under the manager's mutex, for tools that change its
    /// counts or flags in place; `None` when no entry is at `path`.
    ///
    /// # Safety
    /// Other threads change the counts and the load state outside the mutex, so `f` writes those
    /// atomically, forms no references to the entry and takes no other lock. A count is never
    /// lowered below what the outstanding pins and load references hold, or the entry unloads
    /// while their bytes are still borrowed.
    pub unsafe fn with_entry<R>(
        path: &str,
        f: impl FnOnce(NonNull<FileRead::Work>) -> R,
    ) -> Option<R> {
        locked(|| Self::entry_at(path).map(f))
    }

    /// Whether `path` exists in the mounted file system.
    pub fn file_exists(path: &str) -> bool {
        let Some(name) = lookup_name(path) else {
            return false;
        };
        // SAFETY: the name is only read, and lives through the call.
        unsafe { FileSystem_FileExists(name.as_ptr().cast_mut().cast()) }.get()
    }

    /// The size of `path` in the mounted file system; 0 when it does not exist.
    pub fn file_size(path: &str) -> u64 {
        let Some(name) = lookup_name(path) else {
            return 0;
        };
        // SAFETY: the name is only read, and lives through the call.
        unsafe { FileSystem_GetSize(name.as_ptr().cast_mut().cast()) }
    }
}

fn aligned_dat_header_ptr(ptr: *mut c_str) -> Option<*mut DATHeader> {
    if ptr.is_null() {
        return Some(null_mut());
    }
    let raw: *mut c_void = ptr.cast();
    if !raw.addr().is_multiple_of(align_of::<DATHeader>()) {
        return None;
    }
    Some(raw.cast::<DATHeader>())
}

impl cFmerge {
    /// The info for a loaded `.dat` and the `.dtt` loaded with it; `None` while the `.dat` is not
    /// loaded.
    pub fn from(dat: FileHandle, dtt: FileHandle) -> Option<cFmerge> {
        let dat_ptr = dat.buffer_ptr();
        if dat_ptr.is_null() {
            return None;
        }
        let dat = aligned_dat_header_ptr(dat_ptr)?;
        let dtt = aligned_dat_header_ptr(dtt.buffer_ptr())?;
        // SAFETY: all zero is a valid info: two null pointers and the empty owner marker.
        let mut info: cFmerge = unsafe { zeroed_unchecked() };
        info.dat = dat;
        info.dtt = dtt;
        Some(info)
    }

    /// The size the archive's directory records for `file`; 0 when it lists no such file.
    ///
    /// # Safety
    /// `self` is the info of a loaded archive.
    #[allow(deprecated)]
    pub unsafe fn game_file_size(&self, file: &str) -> u64 {
        let Some(name) = lookup_name(file) else {
            return 0;
        };
        // SAFETY: the caller vouches for the archive; it and the name are only read.
        u64::from(unsafe {
            GetGameFileSize(from_ref(self).cast_mut(), name.as_ptr().cast_mut().cast())
        })
    }

    /// Where `file` starts in the archive and the size its directory records; null and 0 when it
    /// lists no such file.
    ///
    /// # Safety
    /// `self` is the info of a loaded archive.
    #[allow(deprecated)]
    pub unsafe fn game_file_blob(&self, file: &str) -> (*mut (), u64) {
        let Some(name) = lookup_name(file) else {
            return (null_mut(), 0);
        };
        // SAFETY: the caller vouches for the archive; it and the name are only read.
        let start =
            unsafe { GetGameFileParts(from_ref(self).cast_mut(), name.as_ptr().cast_mut().cast()) };
        // SAFETY: as above.
        (start, unsafe { self.game_file_size(file) })
    }

    /// The bytes of `file` in the archive, as many as its directory records; `None` when it lists
    /// no such file. For an archive held by a [`FileRef`], `DatArchive::parse(file.bytes()?)` reads
    /// the same bytes bounds-checked, in safe code.
    ///
    /// # Safety
    /// `self` is the info of a loaded archive that stays loaded while the bytes are used, and the
    /// archive's directory places its files inside its buffer.
    pub unsafe fn file_bytes(&self, file: &str) -> Option<&[u8]> {
        // SAFETY: the caller vouches for the archive.
        let (start, size) = unsafe { self.game_file_blob(file) };
        let start = NonNull::new(start)?;
        let size = usize::try_from(size).ok()?;
        // SAFETY: the caller keeps the archive loaded and vouches that its directory places `file`
        // inside its buffer.
        Some(unsafe { slice::from_raw_parts(start.as_ptr().cast::<u8>(), size) })
    }

    /// Where `file` starts in the archive, as a `T`.
    ///
    /// # Safety
    /// `self` is the info of a loaded archive; reading the pointer as a `T` is up to the caller.
    #[allow(deprecated)]
    pub unsafe fn get_game_file_parts<T>(&self, file: &str) -> Option<NonNull<T>> {
        let name = lookup_name(file)?;
        // SAFETY: the caller vouches for the archive; it and the name are only read.
        let start =
            unsafe { GetGameFileParts(from_ref(self).cast_mut(), name.as_ptr().cast_mut().cast()) };
        NonNull::new(start.cast::<T>())
    }

    /// Where the `index`-th file with `extension` starts in the archive, as a `T`.
    ///
    /// # Safety
    /// `self` is the info of a loaded archive; reading the pointer as a `T` is up to the caller.
    #[allow(deprecated)]
    pub unsafe fn load_subfile<T>(&self, extension: &str, index: u32) -> Option<NonNull<T>> {
        let name = lookup_name(extension)?;
        // SAFETY: the caller vouches for the archive; it and the name are only read.
        let start = unsafe {
            load_subfile(
                from_ref(self).cast_mut(),
                name.as_ptr().cast_mut().cast(),
                index,
            )
        };
        NonNull::new(start.cast::<T>())
    }

    /// The archive's `.bxm` `file`, parsed from the bytes its directory records.
    ///
    /// # Safety
    /// As [`cFmerge::file_bytes`].
    pub unsafe fn parse_game_bxm(&self, file: &str) -> Option<BxmNode> {
        // SAFETY: the caller's contract is the one `file_bytes` asks for.
        parse_bxm(unsafe { self.file_bytes(file) }?).ok()
    }

    /// The archive's collision header.
    ///
    /// # Safety
    /// As [`cFmerge::load_subfile`].
    pub unsafe fn get_col_hdr(&self) -> Option<NonNull<COLHdr>> {
        // SAFETY: the caller's contract is the one `load_subfile` asks for.
        unsafe { self.load_subfile("col", 0) }
    }

    /// Points the info at a `.dat` and its `.dtt`.
    ///
    /// # Safety
    /// Both pointers start loaded archives, or are null.
    #[allow(deprecated)]
    pub unsafe fn set(&mut self, dat: *mut DATHeader, dtt: *mut DATHeader) {
        // SAFETY: the caller vouches for both pointers.
        unsafe { Hw_cFmerge_Set(self, dat, dtt) }
    }

    /// Opens a nested `.dat`/`.dtt` sub-container by file names inside `self`.
    ///
    /// # Safety
    /// `self` must reference a live archive whose sub-archive buffers stay valid while used.
    pub unsafe fn open_sub_container(&self, evn_name: &str, evt_name: &str) -> Option<cFmerge> {
        // SAFETY: caller vouches for `self`.
        let dat = unsafe { self.get_game_file_parts::<DATHeader>(evn_name) }?.as_ptr();
        let dtt = unsafe { self.get_game_file_parts::<DATHeader>(evt_name) }
            .map_or(null_mut(), NonNull::as_ptr);
        // SAFETY: zeroed `cFmerge` is valid before setting `dat`/`dtt`.
        let mut out: cFmerge = unsafe { zeroed_unchecked() };
        out.dat = dat;
        out.dtt = dtt;
        Some(out)
    }
}
