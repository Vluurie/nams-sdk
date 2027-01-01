# `nierbindings::gameext::file_system`

_Generated from the comments in the source._

## `nierbindings::gameext::file_system::cpk_read`

Reading a file out of the game's archives.

Source: [cpk_read.rs](../../../../nams/nierbindings/src/gameext/file_system/cpk_read.rs)

| Item | What it does |
| --- | --- |
| `struct CpkLocation` |  |
| `fn locate(path: &str) -> Result<CpkLocation, String>` | Where the mounted archives keep `path`: the `.cpk` file, the byte offset and the stored and unpacked sizes; `Err` with a message when the path does not fit the system code page, no mounted slot answers for it, the answering slot is not an archive, the archive's table does not list it, or its archive number has no path. |
| `fn read(path: &str) -> Result<Vec<u8>, String>` | The bytes of `path`, read straight from the `.cpk` on disk that `locate` finds and unpacked when stored compressed; `Err` with a message when locating, reading or unpacking fails. |
| `struct CpkFile` |  |
| `fn mounts() -> u64` | A key for the archives mounted now; it changes when a slot binds or unbinds one. |
| `fn files() -> Vec<CpkFile>` | Every file the mounted archives carry, each path once, from the slot `locate` answers with. |
| `fn copies() -> Vec<CpkFile>` | Every copy of every file the mounted archives carry, in the order a lookup asks the slots. |
| `fn CpkLocation::read(&self, path: &str) -> Result<Vec<u8>, String>` | Reads the stored bytes from the archive on disk and unpacks them when they are CRILAYLA-compressed; `Err` on a file error, a bad compressed block, or an unpacked size other than `extract_size`. `path` only names the file in error messages. |
| `fn CpkLocation::read_head(&self, len: usize) -> Result<Option<Vec<u8>>, String>` | The first `len` bytes of the file, `None` when the archive stores it packed. |
| `fn CpkLocation::read_start(&self, len: usize) -> Result<Vec<u8>, String>` | The first `len` bytes of the unpacked file, read without unpacking it: when the archive stores it packed, at most the `crilayla::PREFIX` bytes the block keeps raw. |

## `nierbindings::gameext::file_system::filemanager`

Source: [filemanager.rs](../../../../nams/nierbindings/src/gameext/file_system/filemanager.rs)

| Item | What it does |
| --- | --- |
| `struct FileManagerEntryInfo` | What an entry held when it was read. |
| `fn FileManagerEntryInfo::is_loaded(&self) -> bool` | True when the entry was fully loaded at the moment this snapshot was read. |
| `const fn FileHandle::new() -> Self` | No file. |
| `const fn FileHandle::is_valid(self) -> bool` | True for any handle but 0, the handle of no file; whether an entry carries it is not checked. |
| `fn FileHandle::info(self) -> Option<FileManagerEntryInfo>` | What the entry carrying this handle holds now; `None` when no entry does. |
| `fn FileHandle::is_loaded(self) -> bool` | True when an entry carries this handle and is fully loaded; false when no entry carries it. |
| `fn FileHandle::load_finished(self) -> bool` | Whether the entry is neither loading nor unloading; also `true` when no entry carries the handle. |
| `fn FileHandle::load_state(self) -> Option<FileLoadStage>` | The entry's load state; `None` when no entry carries the handle. |
| `fn FileHandle::file_size(self) -> u64` | The size the entry records for its file; 0 when no entry carries the handle. |
| `fn FileHandle::file_name(self) -> Option<String>` | The file name the entry carrying this handle records (its path, at most 64 bytes); `None` when no entry carries it. |
| `fn FileHandle::ref_count(self) -> i32` | The entry's reference count; 0 when no entry carries the handle. |
| `fn FileHandle::buffer_ptr(self) -> *mut c_str` | The entry's buffer, for passing to functions that take a file's data; null until the entry is loaded. Reading through it is up to the caller. |
| `fn FileHandle::bytes<'s>(self, _scene: &'s Scene<'_>) -> Option<&'s [u8]>` | The loaded file's bytes for as long as the scene is borrowed; `None` until the entry is loaded. |
| `fn FileHandle::parse_bxm(self, scene: &Scene<'_>) -> Option<BxmNode>` | The loaded file parsed as BXM into a node tree; `None` while the entry is not loaded or when the bytes are not valid BXM. |
| `unsafe fn FileHandle::release(self)` | Gives up a reference to the entry. Safety: The caller owns a reference to the entry, taken by the load call that returned the handle, and does not use the file afterwards. |
| `struct FileRef` | A file kept loaded while this lives, by its keep-alive count: the entry is not unloaded, and memory pressure does not evict it. Not `Send`: it is taken and given back on one thread. |
| `fn FileRef::pin(handle: FileHandle) -> Option<Self>` | Pins the entry carrying `handle`; `None` when no entry carries it. A pin keeps a requested or loaded file; it does not request one, so an idle entry has to be loaded first. |
| `fn FileRef::handle(&self) -> FileHandle` | The handle of the pinned file. |
| `fn FileRef::into_raw(self) -> FileHandle` | Gives up the guard and keeps the pin, for a pin that outlives one frame; it is held until `FileRef::from_raw` takes it back and drops it. |
| `unsafe fn FileRef::from_raw(handle: FileHandle) -> Self` | Takes back a pin `FileRef::into_raw` gave up. Safety: `handle` came from `FileRef::into_raw`, and each such handle is taken back once. |
| `fn FileRef::bytes(&self) -> Option<&[u8]>` | The file's bytes once its entry is loaded; the pin keeps them while `self` is borrowed. |
| `fn FileRef::file_at<T>(&self, ptr: *const T) -> Option<&[u8]>` | The file `ptr` points at inside the pinned one: in an archive, the sub-file whose data starts at `ptr`, also inside the archives it holds; otherwise the whole pinned file when `ptr` is its start. `None` for any other pointer, or while the file does not hold its bytes. |
| `fn FileRef::bytes_at<T>(&self, ptr: *const T, len: usize) -> Option<&[u8]>` | The `len` bytes at `ptr` inside the pinned file; `None` when they reach past it, or while it does not hold its file. |
| `struct FileManagerState` | The manager's pool and garbage collection when they were read. |
| `fn FileRead::Manager::state() -> FileManagerState` | The pool and the garbage collection as they are now. |
| `fn FileRead::Manager::entries() -> Vec<FileManagerEntryInfo>` | What every entry holds now, in array order. |
| `fn FileRead::Manager::find(path: &str) -> Option<FileManagerEntryInfo>` | What the entry for `path` holds now. |
| `fn FileRead::Manager::entry_count() -> usize` | Number of entries the manager's entry array holds right now, null slots skipped; 0 while the array does not exist. |
| `fn FileRead::Manager::dat_entry_names(path: &str) -> Option<Vec<String>>` | The names of the files in the loaded archive at `path`. |
| `fn FileRead::Manager::pin_at<T>(path: &str, start: *const T) -> Option<FileRef>` | The loaded file at `path`, pinned, when its buffer starts at `start`; `None` when no entry is at `path`, it is not loaded, or its buffer starts elsewhere. |
| `fn FileRead::Manager::entry_containing<T>(ptr: *const T) -> Option<FileHandle>` | The loaded file whose buffer holds `ptr`, by the size its entry records; `None` when no loaded file does. |
| `fn FileRead::Manager::pin_containing<T>(ptr: *const T) -> Option<FileRef>` | The file whose buffer holds `ptr`, in a state `holds` accepts, pinned; `None` when no such file holds it. Accepts files whose load-complete event is being dispatched, so banks loaded from those events find their archive. The lookup and the pin run under one hold of the manager's mutex, so the entry found is the entry pinned. |
| `unsafe fn FileRead::Manager::with_entry<R>(path: &str, f: impl FnOnce(NonNull<FileRead::Work>) -> R) -> Option<R>` | Runs `f` on the entry for `path` under the manager's mutex, for tools that change its counts or flags in place; `None` when no entry is at `path`. Safety: Other threads change the counts and the load state outside the mutex, so `f` writes those atomically, forms no references to the entry and takes no other lock. A count is never lowered below what the outstanding pins and load references hold, or the entry unloads while their bytes are still borrowed. |
| `fn FileRead::Manager::file_exists(path: &str) -> bool` | Whether `path` exists in the mounted file system. |
| `fn FileRead::Manager::file_size(path: &str) -> u64` | The size of `path` in the mounted file system; 0 when it does not exist. |
| `fn cFmerge::from(dat: FileHandle, dtt: FileHandle) -> Option<cFmerge>` | The info for a loaded `.dat` and the `.dtt` loaded with it; `None` while the `.dat` is not loaded. |
| `unsafe fn cFmerge::game_file_size(&self, file: &str) -> u64` | The size the archive's directory records for `file`; 0 when it lists no such file. Safety: `self` is the info of a loaded archive. |
| `unsafe fn cFmerge::game_file_blob(&self, file: &str) -> (*mut (), u64)` | Where `file` starts in the archive and the size its directory records; null and 0 when it lists no such file. Safety: `self` is the info of a loaded archive. |
| `unsafe fn cFmerge::file_bytes(&self, file: &str) -> Option<&[u8]>` | The bytes of `file` in the archive, as many as its directory records; `None` when it lists no such file. For an archive held by a `FileRef`, `DatArchive::parse(file.bytes()?)` reads the same bytes bounds-checked, in safe code. Safety: `self` is the info of a loaded archive that stays loaded while the bytes are used, and the archive's directory places its files inside its buffer. |
| `unsafe fn cFmerge::get_game_file_parts<T>(&self, file: &str) -> Option<NonNull<T>>` | Where `file` starts in the archive, as a `T`. Safety: `self` is the info of a loaded archive; reading the pointer as a `T` is up to the caller. |
| `unsafe fn cFmerge::load_subfile<T>(&self, extension: &str, index: u32) -> Option<NonNull<T>>` | Where the `index`-th file with `extension` starts in the archive, as a `T`. Safety: `self` is the info of a loaded archive; reading the pointer as a `T` is up to the caller. |
| `unsafe fn cFmerge::parse_game_bxm(&self, file: &str) -> Option<BxmNode>` | The archive's `.bxm` `file`, parsed from the bytes its directory records. Safety: As `cFmerge::file_bytes`. |
| `unsafe fn cFmerge::get_col_hdr(&self) -> Option<NonNull<COLHdr>>` | The archive's collision header. Safety: As `cFmerge::load_subfile`. |
| `unsafe fn cFmerge::set(&mut self, dat: *mut DATHeader, dtt: *mut DATHeader)` | Points the info at a `.dat` and its `.dtt`. Safety: Both pointers start loaded archives, or are null. |
| `unsafe fn cFmerge::open_sub_container(&self, evn_name: &str, evt_name: &str) -> Option<cFmerge>` | Opens a nested `.dat`/`.dtt` sub-container by file names inside `self`. Safety: `self` must reference a live archive whose sub-archive buffers stay valid while used. |

## `nierbindings::gameext::file_system::model_files`

Model files held in memory.

Source: [model_files.rs](../../../../nams/nierbindings/src/gameext/file_system/model_files.rs)

| Item | What it does |
| --- | --- |
| `struct ModelFiles` | The files of one model, kept in memory while this request lives, together with the files the model needs along with them. |
| `fn ModelFiles::request(_scene: &mut Scene<'_>, id: eObj) -> Self` | Requests the files of the model `id`; they load over the next frames. |
| `fn ModelFiles::id(&self) -> eObj` | The model the files belong to. |
| `fn ModelFiles::is_ready(&self, _scene: &Scene<'_>) -> bool` | Whether the files are loaded. |
| `fn ModelFiles::release(self, _scene: &mut Scene<'_>)` | Gives the request back; the files stay while any other request or entity still holds them. |

## `nierbindings::gameext::file_system::obj_read_manager_ext`

The object read manager: the files behind an object id.

Source: [obj_read_manager_ext.rs](../../../../nams/nierbindings/src/gameext/file_system/obj_read_manager_ext.rs)

| Item | What it does |
| --- | --- |
| `fn cObjReadManager::request_start(&mut self, obj_id: eObj, set_type: i32)` | Requests the model data for the given eObj to be loaded. Increments the internal ref count. |
| `fn cObjReadManager::is_loaded(&mut self, obj_id: eObj, set_type: i32) -> bool` | Returns true if the model data for the given eObj has finished loading. |
| `fn cObjReadManager::decrement(&mut self, obj_id: eObj, set_type: i32)` | Decrements the ref count for the given eObj. No-op if obj_id is zero. |
| `fn cObjReadManager::use_count_down(&mut self, obj_id: eObj, set_type: i32)` | Decrements the usage counter for `obj_id` and `set_type`. |
| `fn cObjReadManager::remapped(obj_id: eObj) -> eObj` | The object whose files `obj_id` is read from: while the id remap is on, the object the remap table names for it (`pl0000` -> `pl000d`), else `obj_id`. |
| `fn cObjReadManager::read_with(&mut self, obj_id: eObj, set_type: i32) -> Vec<eObj>` | `obj_id` and the objects whose files come along with it for `set_type`, as the read-info table lists them, each after `Self::remapped`. `obj_id` is the remapped id, the one the table is keyed by. |
