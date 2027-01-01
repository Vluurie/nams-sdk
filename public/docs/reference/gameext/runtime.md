# `nierbindings::gameext::runtime`

_Generated from the comments in the source._

## `nierbindings::gameext::runtime::game_state`

Game state globals: whether the main loop is in play or loading, and which situation flags are set, a cutscene for example.

Source: [game_state.rs](../../../../nams/nierbindings/src/gameext/runtime/game_state.rs)

| Item | What it does |
| --- | --- |
| `fn game_flags() -> &'static mut GameFlagSets` | The global flag sets: three words each of state, stop, graphic and game flags. |
| `fn scene_state() -> MainSceneState` | The scene manager's main state: `STATE_LOADINGSCREEN` while the scene's loading step runs, `STATE_PLAY` while the scene is ticked, then `STATE_FADEOUT_AND_SUSPEND`, `STATE_3` and `CLEANUP` while it is faded out and torn down. |
| `fn is_loading() -> bool` | True while `scene_state` is `STATE_LOADINGSCREEN`. |
| `fn is_playing() -> bool` | True while `scene_state` is `STATE_PLAY`; false during a loading screen, the fade-out and the cleanup. |
| `fn is_scene_ticking() -> bool` | Whether the scene update tick is currently running. |
| `fn scene_delta_time() -> f32` | Delta time in seconds recorded by the scene manager for the current frame. |
| `fn scene_fade_color() -> u32` | Packed fade color stored on the scene manager. |
| `fn scene_fade_id() -> i32` | Identifier of the active scene fade, or a negative sentinel when none is active. |
| `fn in_cutscene() -> bool` | True while the `STA_EVENT` or the `STA_SOFT_EVENT` state flag is set. |
| `fn colosseum_score() -> i32` | Current colosseum score. |
| `fn GameFlagSets::has_state_flags(&self, flags: STA_FLAGS_BITS_0) -> bool` | Whether every flag of `flags` is set among the first state flags. |
| `fn GameFlagSets::set_state_flags(&mut self, flags: STA_FLAGS_BITS_0, enabled: bool)` | Sets every flag of `flags` among the first state flags when `enabled`, clears them otherwise; the other flags stay as they are. |
| `fn GameFlagSets::has_state_flags_1(&self, flags: STA_FLAGS_BITS_1) -> bool` | Whether every flag of `flags` is set among the second state flags. |
| `fn GameFlagSets::set_state_flags_1(&mut self, flags: STA_FLAGS_BITS_1, enabled: bool)` | Sets every flag of `flags` among the second state flags when `enabled`, clears them otherwise; the other flags stay as they are. |
| `fn GameFlagSets::has_stop_flags(&self, flags: STOP_FLAGS_BITS_0) -> bool` | Whether every flag of `flags` is set among the first stop flags, which hold back parts of the game such as the player's camera keys. |
| `fn GameFlagSets::set_stop_flags(&mut self, flags: STOP_FLAGS_BITS_0, enabled: bool)` | Sets every flag of `flags` among the first stop flags when `enabled`, clears them otherwise; the other flags stay as they are. |
| `fn GameFlagSets::has_game_flags(&self, flags: GAME_FLAGS_BITS_1) -> bool` | Whether every flag of `flags` is set among the second game flags. |
| `fn GameFlagSets::set_game_flags(&mut self, flags: GAME_FLAGS_BITS_1, enabled: bool)` | Sets every flag of `flags` among the second game flags when `enabled`, clears them otherwise; the other flags stay as they are. |
| `fn GameFlagSets::set_stop_flag_bit(&mut self, bit_idx: u32, on: bool)` | Sets or clears bit `bit_idx` across `STOP_FLAGS_0..=STOP_FLAGS_2`. |
| `fn GameFlagSets::set_sta_flag_bit(&mut self, bit_idx: u32, on: bool)` | Sets or clears bit `bit_idx` across `STA_FLAGS_0..=STA_FLAGS_2`. |
| `fn GameFlagSets::set_graphic_flag_bit(&mut self, bit_idx: u32, on: bool)` | Sets or clears bit `bit_idx` across `GRAPHIC_FLAGS_0..=GRAPHIC_FLAGS_2`. |
| `fn GameFlagSets::set_game_flag_bit(&mut self, bit_idx: u32, on: bool)` | Sets or clears bit `bit_idx` across `GAME_FLAGS_1..=GAME_FLAGS_2`. |
| `fn DispFlagSet::set_disp_flag_bit(&mut self, bit_idx: u32, on: bool)` | Sets or clears bit `bit_idx` across `DISP_FLAGS_0..=DISP_FLAGS_1`. |
| `fn can_read_player_data() -> bool` | Whether it is safe to read player data (position, transform, etc.). Returns false during loading screens, title/START phase, and loading phases (0xFXX) — except the debug room (0xFA0/START). |
| `fn can_render_primitives() -> bool` | Whether primitive overlays can be drawn in the current state. Returns false during loading phases `0xFXX` (except the debug room `0xFA0/START`), cutscenes, loading screens, and non-map menu tabs. |
| `fn input_disabled() -> bool` | Whether player input is currently disabled. |
| `fn hud_shown() -> bool` | Whether the HUD is drawn: the scene is in play, UI updates are not paused and no UI fade is active. |
| `fn event_mode_on() -> bool` | Checks if the script event mode is on |
| `fn fast_travel_active() -> bool` | Whether a fast travel is in progress. |
| `fn enemies_wait_active() -> bool` | Whether enemy wait mode is active (debug wait flag or scripted wait status flag). |
| `fn test_win_focus_flags(mask: WinFocusFlags) -> WinFocusFlags` | Window focus bits of `mask` that are currently set. |
| `fn pause_or_equip_menu_open(_input: &impl CanReadInput) -> bool` | Whether the pause manager is in its open-menu or its equipment-options state. |
| `fn pause_menu_active() -> bool` | Whether the pause manager is in its open-menu, system-interference or pause state. |
| `fn window_close_requested() -> bool` | Whether the game window has been asked to close. |
| `fn set_ghost_state(enabled: bool)` | Sets players to be displayed into ghost state or not based on `enabled` |
| `fn read_controller_state(_update: &mut Update)` | Polls the pads again into `pad_device`. |
| `fn is_dlc_installed() -> bool` | Whether the downloadable content is installed. |
| `fn scene_tick_counter() -> u32` | Active scene tick counter value. |
| `fn main_char_model_index() -> eObj` | Current main character model object identifier. |
| `fn team_manager() -> Option<&'static mut TeamManagerImplement>` | Active team manager instance, if allocated. |
| `fn GameGlobals::is_trial_version(&self) -> bool` | Whether this build is running in trial mode. |

## `nierbindings::gameext::runtime::hashed_str`

Hashed strings.

Source: [hashed_str.rs](../../../../nams/nierbindings/src/gameext/runtime/hashed_str.rs)

| Item | What it does |
| --- | --- |
| `struct HashedStr` | One owned reference to a string of the hashed string pool; the string stays alive and unchanged while this value lives. |
| `fn HashedStr::find_existing_bytes(bytes: &[u8]) -> Option<Self>` | Looks up `bytes` in the hashed string pool without inserting a new entry; `None` if absent. |
| `fn HashedStr::find_existing(text: &str) -> Option<Self>` | Looks up `text` in the hashed string pool without inserting a new entry; `None` if absent. |
| `fn HashedStr::new(text: &str) -> Option<Self>` | Interns `text` and takes one reference to it; `None` for a text with a NUL byte and while the pool hands out no string. Texts with the same CRC-32 share one string, the one interned first. |
| `fn HashedStr::from_c_str(text: &CStr) -> Option<Self>` | Interns a NUL-terminated `CStr` and takes one reference to it; `None` while the pool hands out no string. |
| `fn HashedStr::from_handle(handle: &HashedString, _token: &impl CanTouchEntities) -> Option<Self>` | Takes an own reference to the string `handle` points at; `None` for an empty handle. The token keeps the owner of `handle` from releasing it during the call. |
| `fn HashedStr::from_quest_id(quest_id: QuestId) -> Option<Self>` | Interns and returns the quest name for `quest_id` (`"qXXX"`, `"qXXX_Y"`, `"INVALID_QUESTID"`, or custom quest stem). |
| `fn HashedStr::crc(&self) -> crc` | Hash the pool keys this string by: the CRC-32 of the text it was first interned with. |
| `fn HashedStr::as_c_str(&self) -> &CStr` | The text as the pool stores it. |
| `fn HashedStr::to_str(&self) -> Option<&str>` | The text when it is valid UTF-8. |
| `fn HashedStr::as_handle(&self) -> &HashedString` | The same string as a `HashedString`, the handle type struct fields hold, lent while this value is borrowed. |
| `fn HashedStr::into_handle(self) -> HashedString` | Turns this reference into a `HashedString` that owns it, for storing into a struct field. |
| `const fn HashedString::empty() -> Self` | An empty handle holding no pool reference. |
| `fn HashedString::get_crc(&self) -> u32` | CRC-32 of the interned string, or 0 for an empty handle. |
| `fn HashedString::is_empty(&self) -> bool` | Whether this handle is empty or points to an empty string. |
| `fn HashedString::as_c_str(&self) -> Option<&CStr>` | Borrows the interned C string, or `None` when the handle or its text pointer is null. |
| `fn HashedString::to_str(&self) -> Option<&str>` | Borrows the interned text as UTF-8, or `None` when the handle is empty or the bytes are not valid UTF-8. |
| `fn HashedString::assign_reference(&mut self, source: Option<&HashedString>, _token: &impl CanTouchEntities)` | Releases any current reference in `self` and assigns a reference from `source` (`None` clears `self`). |

## `nierbindings::gameext::runtime::heap`

Allocating from an engine heap, and running jobs.

Source: [heap.rs](../../../../nams/nierbindings/src/gameext/runtime/heap.rs)

| Item | What it does |
| --- | --- |
| `fn JobManager::schedule_job<T>(&mut self, func: JobFn, context: *mut T, worker: i32)` | Sets `func` with `context` on `worker`, or on every worker when `worker` is -1. |
| `fn JobManager::run_job(&mut self, thread_count: u32)` | Runs the set jobs on `thread_count` workers and returns once all of them are done. |
| `const fn assert_stride_matches(stride: usize, size: usize)` | Compile-time guard that a game-hardcoded array stride still matches the Rust type's size. A `const fn` because `generic_const_exprs` rejects control flow inside a generic constant. |
| `unsafe fn cHeapInfo::allocate<T, U: TryInto<u64>>(&self, size: U) -> &'static mut T` | Allocates `size` bytes from this heap at its default alignment and returns an uninitialised `T`; panics when `size` does not fit a `u64`, is smaller than `T`, or the allocation fails. Safety: The heap must be live and initialized, `T` must be aligned for the returned block and initialized before reading, and the caller must uphold aliasing rules for `&'static mut T`. |
| `unsafe fn cHeapInfo::allocate_zeroed<T: Sized, U: TryInto<u64>>(&self, size: U) -> &'static mut T` | As `allocate`, then zeroes the first `size_of::<T>()` bytes; the rest of `size` stays uninitialised. Safety: The heap must be live and initialized, an all-zero bit pattern must be valid for `T`, `T` must be aligned for the returned block, and the caller must uphold aliasing rules for `&'static mut T`. |
| `unsafe fn cHeapInfo::allocate_ex<T, U: TryInto<u64>>(&self, size: U, align: i64, alloc_mode: i32) -> &'static mut T` | Allocates `size` bytes with `align` (0 = heap default) and `alloc_mode` (1 = back of block, 2 = exact fit). Safety: The heap must be live and initialized, the returned block must be aligned for `T`, `T` must be initialized before reading, and the caller must uphold aliasing rules for `&'static mut T`. |
| `unsafe fn cHeapInfo::allocate_array<T, const STRIDE: usize, const EXTRA: usize>(&self, count: usize) -> &'static mut T` | Allocates a `count`-element array of `T`, plus `EXTRA` leading header bytes. Safety: The heap must be live and initialized, `EXTRA + STRIDE * count` must not overflow, the allocation must be initialized before reading, and the caller must uphold aliasing rules for `&'static mut T`. |
| `unsafe fn cHeapInfo::allocate_ex_zeroed<T, U: TryInto<u64>>(&self, size: U, align: i64, alloc_mode: i32) -> &'static mut T` | As `allocate_ex`, then zeroes the first `size_of::<T>()` bytes; the rest of `size` stays uninitialised. Safety: The heap must be live and initialized, an all-zero bit pattern must be valid for `T`, `T` must be aligned for the returned block, and the caller must uphold aliasing rules for `&'static mut T`. |
| `struct EngineArray` | One allocation from the engine heap: `EXTRA` header bytes, then the elements. |
| `unsafe fn EngineArray::count<T>(first: *mut T) -> u64` | Element count, for the allocations that keep one in their header. Safety: `first` must be the first element of an allocation whose header holds a count. |
| `unsafe fn EngineArray::allocate_counted_at<T, const STRIDE: usize>(heap: NonNull<cHeapInfo>, count: usize) -> Option<NonNull<T>>` | Allocate `count` elements of `T` from `heap` behind a header whose last eight bytes hold the count, and return the first element; `None` when the heap is full or the first element would not be aligned for `T`. Reaches the heap through its address alone. Safety: As `cHeapInfo::alloc_raw`. The elements are uninitialised; give the allocation back through `Self::release`. |
| `unsafe fn EngineArray::release<T>(first: *mut T)` | Give the allocation back to the heap or the C runtime it came from. The elements are not torn down: unless they are plain data, tear them down first through their own destroy function. Safety: `first` must be the first element of such an allocation, still live and not yet released. |

## `nierbindings::gameext::runtime::message_slot`

Source: [message_slot.rs](../../../../nams/nierbindings/src/gameext/runtime/message_slot.rs)

| Item | What it does |
| --- | --- |
| `fn slot_hub() -> &'static SlotHub` | The global slot hub, which owns the core game event slots. |
| `struct SlotListener` | A callback connected with `listen`. Dropping it disconnects the callback; `keep` keeps it connected for good. |
| `fn SlotListener::keep(mut self)` | Keeps the callback connected for the rest of the run. |
| `fn MessageSlot::signal(&self)` | Delivers the message to every listener and the first handler, or to the default function when no handler is connected. |
| `fn MessageSlot::listen(&self, _scene: &Scene<'_>, priority: i32, callback: impl Fn() + Send + Sync + 'static) -> Option<SlotListener>` | Calls `callback` every time this slot fires; listeners with a lower `priority` run first. Returns `None` while the slot's owner is not initialized yet. |
| `fn MessageSlot::signal(&self, value: bool)` | Delivers `value` to every listener and the first handler, or to the default function when no handler is connected. |
| `fn MessageSlot::listen(&self, _scene: &Scene<'_>, priority: i32, callback: impl Fn(bool) + Send + Sync + 'static) -> Option<SlotListener>` | Calls `callback` with the slot's value every time this slot fires; listeners with a lower `priority` run first. Returns `None` while the slot's owner is not initialized yet. |
| `fn MessageSlot::signal(&self, value: f32, frame: i32)` | Delivers `value` and `frame` to every listener and the first handler, or to the default function when no handler is connected. |
| `fn MessageSlot::listen(&self, _scene: &Scene<'_>, priority: i32, callback: impl Fn(f32, i32) + Send + Sync + 'static) -> Option<SlotListener>` | Calls `callback` with the slot's value and frame every time this slot fires; listeners with a lower `priority` run first. Returns `None` while the slot's owner is not initialized yet. |
| `fn MessageSlot::signal(&self, rri: &mut cRoomReadInfo)` | Delivers `rri` to every listener of this slot. |
| `fn MessageSlot::listen(&self, _scene: &Scene<'_>, priority: i32, callback: impl Fn(&cRoomReadInfo) + Send + Sync + 'static) -> Option<SlotListener>` | Calls `callback` with the room every time this slot fires; listeners with a lower `priority` run first. Returns `None` while the slot's owner is not initialized yet. |
| `unsafe fn MessageSlotImpl::emit_event_stopped(&mut self, id: &mut DataId, stop_reason: i32)` | Emits an event-stopped notification to connected listeners and the first handler. Safety: `self` must be a live event-stopped slot carrying callbacks matching `(DataId*, i32)`. |

## `nierbindings::gameext::runtime::ptr_chain`

Source: [ptr_chain.rs](../../../../nams/nierbindings/src/gameext/runtime/ptr_chain.rs)

| Item | What it does |
| --- | --- |
| `struct Ptr` |  |
| `fn Ptr::addr(&self) -> usize` | Get the raw address |
| `fn Ptr::as_ptr(&self) -> *mut T` | Get the raw pointer |

## `nierbindings::gameext::runtime::save_ptr`

Source: [save_ptr.rs](../../../../nams/nierbindings/src/gameext/runtime/save_ptr.rs)

| Item | What it does |
| --- | --- |
| `trait SavePtr` | Turns an `Option<&mut T>` into a raw pointer, so the object can still be reached after the `Option` was moved or consumed. |

## `nierbindings::gameext::runtime::slow_motion`

The slow-motion manager.

Source: [slow_motion.rs](../../../../nams/nierbindings/src/gameext/runtime/slow_motion.rs)

| Item | What it does |
| --- | --- |
| `struct SloMoRef` | Read view of the slow-motion manager, valid while the scene token is borrowed. |
| `fn SloMoRef::of(_scene: &'t Scene<'_>) -> Self` | Borrows the slow-motion manager for reading on the scene thread. |
| `fn SloMoRef::active(self) -> bool` | Whether the main slow motion runs; the hit, low-health, finish and BGM slows do not set it. |
| `fn SloMoRef::remaining_frames(self) -> f32` | Frames at 60 fps left of the main slow motion, counted down by the scene time scale. |
| `fn SloMoRef::duration_frames(self) -> Option<f32>` | Frames at 60 fps the main slow motion last started or extended with; `None` while none runs. |
| `fn SloMoRef::exempt_category(self) -> TimeScaleCategoryId` | Category the main slow motion spares, `Scene` when none; only `Player` keeps full speed. |
| `struct SloMoMut` | Write view of the slow-motion manager, valid while the scene token is borrowed exclusively. |
| `fn SloMoMut::of(_scene: &'t mut Scene<'_>) -> Self` | Borrows the slow-motion manager for changes on the scene thread. |
| `fn SloMoMut::as_ref(&self) -> SloMoRef<'_>` | A read view that cannot outlive this write view. |
| `fn SloMoMut::start(&mut self, speed: f32, duration_frames: f32, delay_frames: f32, exempt: TimeScaleCategoryId)` | Starts the main slow motion, in frames at 60 fps; no-op while blocked, a delay drops `exempt`, only `Player` keeps full speed. |
| `fn SloMoMut::start_now(&mut self, speed: f32, duration_frames: f32)` | Starts the main slow motion now, in frames at 60 fps; a running one keeps its speed, only a longer duration extends it. |
| `fn SloMoMut::set_player_hit_slow(&mut self, scale: f32, frames: i32)` | Scales `Player` by `scale` for `frames` frames, overwriting and ignoring blocks; `Enemy` and `Etc` slow down too. |
| `fn SloMoMut::set_low_health_slow(&mut self, scale: f32, frames: i32)` | Scales `Player` and `Enemy` by `scale` for `frames` frames; no sound, no effect, no block test. |
| `fn SloMoMut::start_finish_slow(&mut self, scale: f32, frames: i32)` | Scales `Player` and `Enemy` by `scale` for `frames` frames with sounds; no-op while blocked, one of two such channels. |
| `fn SloMoMut::start_bgm_slow(&mut self, scale: f32, frames: i32) -> bool` | Scales `Player` and `Enemy` by `scale`, not only the music, for `frames` frames; ignores blocks, false while one runs. |
| `fn SloMoMut::set_remaining_frames(&mut self, frames: f32)` | Sets the frames at 60 fps left of the running main slow motion, at least 0; no-op when none runs. |
| `fn SloMoMut::block(&mut self, frames: i32)` | Blocks `start` and `start_finish_slow` for `frames` frames and ends the main slow motion; other starts still run. |

## `nierbindings::gameext::runtime::stringext`

Extension methods to help with strings from C++

Source: [stringext.rs](../../../../nams/nierbindings/src/gameext/runtime/stringext.rs)

| Item | What it does |
| --- | --- |
| `const ANSI_TO_UTF8_BUFFER_SIZE` |  |
| `trait AnsiToUtf8` |  |
| `trait CWcharArrayExt` | Extension methods for bounded UTF-16 `wchar_t` buffers. |

## `nierbindings::gameext::runtime::sys`

Source: [sys.rs](../../../../nams/nierbindings/src/gameext/runtime/sys.rs)

| Item | What it does |
| --- | --- |
| `fn scene_time_scale() -> f32` | The time scale of the scene: the scene time-scale info value while set, else the scene category of the time-scale manager, else 1. |
| `fn scaled_frametime() -> f32` | Returns the frame time multiplied by the scene time scale. |
| `struct PerformanceCounter` |  |
| `fn PerformanceCounter::now() -> i64` | The current `QueryPerformanceCounter` value in ticks; divide a difference by `frequency` for seconds. |
| `fn PerformanceCounter::frequency() -> i64` | Ticks per second of the performance counter, from `QueryPerformanceFrequency`. |
| `fn ResourceMutex::init(&mut self) -> bool` | Initialises the critical section with the engine's spin count of 4000 unless it already is; true when this call initialised it. |
| `fn ResourceMutex::enter(&mut self)` | Enters the mutex's critical section, waiting while another thread holds it (the same thread may enter again); does nothing when the mutex was never initialised. |
| `fn ResourceMutex::leave(&mut self)` | Leaves the critical section once, to be paired with an `enter`; does nothing when the mutex was never initialised. |
| `fn ResourceMutex::with<R>(&mut self, f: impl FnOnce() -> R) -> R` | Runs `f` inside the critical section, which a panic in `f` leaves as well; a mutex whose `isInitialized` is not set runs `f` bare. |
| `unsafe fn ResourceMutex::with_raw<R>(mutex: *mut ResourceMutex, f: impl FnOnce() -> R) -> R` | Runs `f` inside the critical section of the mutex at `mutex` without forming a reference to it, for a mutex other threads lock at the same time. A panic in `f` leaves the section as well; a mutex that was never initialised runs `f` bare. Safety: `mutex` points at a mutex that stays alive through the call. |
| `fn CReadWriteLock::enter(&mut self)` | Enters the lock's critical section, exclusive for every caller and waiting while another thread holds it (the same thread may enter again); does nothing when the section was never initialised. |
| `fn CReadWriteLock::leave(&mut self)` | Leaves the lock's critical section once, to be paired with an `enter`; does nothing when the section was never initialised. |

## `nierbindings::gameext::runtime::tasks`

Work handed to the right thread.

Source: [tasks.rs](../../../../nams/nierbindings/src/gameext/runtime/tasks.rs)

| Item | What it does |
| --- | --- |
| `type RenderTask` | Work that must run on the thread that owns the D3D immediate context. |
| `fn queue_render(task: impl FnOnce(&ID3D11Device, &ID3D11DeviceContext) + Send + 'static)` | Queues work to run on the render thread with the game's device and context. |
| `fn has_pending_render_tasks() -> bool` | True while tasks queued with `queue_render` wait to run. |
| `fn set_timeout(milliseconds: u64, callback: impl Fn() + Send + 'static)` | Runs `callback` once, on the main queue at its first drain after `milliseconds` have passed; the wait is counted on a new thread spawned for it. |
| `fn queue_main(param_task: impl FnOnce() + Send + 'static)` | Queues `param_task` to run once at the next drain of the main queue, on the scene task each frame before the pre-update handlers. |
| `struct TaskNotify` | One-shot completion signal returned by `queue_main_await`. |
| `struct Notified` | Future resolving once its `TaskNotify` has been signalled. |
| `fn TaskNotify::notified(&self) -> Notified<'_>` | Returns a future that resolves once the queued task finishes. |
| `fn queue_main_await(param_task: impl FnOnce() + Send + 'static) -> Arc<TaskNotify>` | Queues a task to run at the start of the next frame and returns a completion signal. |

## `nierbindings::gameext::runtime::threads`

Threads of a frame.

Source: [threads.rs](../../../../nams/nierbindings/src/gameext/runtime/threads.rs)

| Item | What it does |
| --- | --- |
| `struct Window` | Main loop, pumping the window messages. |
| `unsafe fn Window::with<R>(f: impl for<'a> FnOnce(&mut Window<'a>) -> R) -> R` | Calls `f` with the token. Safety: The caller is the main loop pumping the window messages. |
| `struct Update` | Main loop, update job: input, then the tasks. `Draw` runs alongside. |
| `unsafe fn Update::with<R>(f: impl for<'a> FnOnce(&mut Update<'a>) -> R) -> R` | Calls `f` with the token. Safety: The caller is the main loop inside the update job, outside any task. No other `Update` or `Scene` token is in use on any thread: an outer one may only exist when it is lent as `&mut` to the call that reaches this `with` and nothing obtained through it is held across that call. Pass the outer token down instead of nesting where the code allows it. |
| `struct Scene` | A task thread (scene task among them) outside its parallel phases. `Draw` runs alongside. Tasks run one at a time, so while this token lives no other task does; it is the only token that may change UIs, which tasks alone build, re-parse and free. The scene task runs across 3 OS worker threads (not pinned to one OS thread), so never store cross-callback or re-entrancy state in `thread_local!`; use atomics or `ArcSwap` instead. |
| `unsafe fn Scene::with<R>(f: impl for<'a> FnOnce(&mut Scene<'a>) -> R) -> R` | Calls `f` with the token. Safety: The caller is a task thread outside its parallel phases, so no other task runs while the token lives. No other `Update` or `Scene` token is in use on any thread: an outer one may only exist when it is lent as `&mut` to the call that reaches this `with` and nothing obtained through it is held across that call. Pass the outer token down instead of nesting where the code allows it. |
| `struct Lane` | A gameplay worker inside a phase the scene task started. |
| `unsafe fn Lane::with<R>(f: impl for<'a> FnOnce(&mut Lane<'a>) -> R) -> R` | Calls `f` with the token. Safety: The caller is a gameplay worker inside a phase the scene task started. |
| `struct Draw` | Render dispatch worker. `Update`, the tasks and the workers run alongside. |
| `unsafe fn Draw::with<R>(f: impl for<'a> FnOnce(&mut Draw<'a>) -> R) -> R` | Calls `f` with the token. Safety: The caller is the render dispatch worker inside its job. |
| `struct Frame` | Main loop after both jobs: effect bank tick, esp gameplay tick, skinning, lights. |
| `unsafe fn Frame::with<R>(f: impl for<'a> FnOnce(&mut Frame<'a>) -> R) -> R` | Calls `f` with the token. Safety: The caller is the main loop after both jobs and before the sort. |
| `struct Audio` | Audio thread: 3D listeners and music. Runs alongside `Frame` after the bank tick. |
| `unsafe fn Audio::with<R>(f: impl for<'a> FnOnce(&mut Audio<'a>) -> R) -> R` | Calls `f` with the token. Safety: The caller is the audio thread between its wake and its done signal. |
| `struct Present` | Main loop, sorting the render lists and presenting. |
| `unsafe fn Present::with<R>(f: impl for<'a> FnOnce(&mut Present<'a>) -> R) -> R` | Calls `f` with the token. Safety: The caller is the main loop during sort and present. |
| `struct Init` | Main loop during startup. |
| `unsafe fn Init::with<R>(f: impl for<'a> FnOnce(&mut Init<'a>) -> R) -> R` | Calls `f` with the token. Safety: The caller is the main loop during startup, before the first frame. |
| `struct Loader` | Grid loader thread. |
| `unsafe fn Loader::with<R>(f: impl for<'a> FnOnce(&mut Loader<'a>) -> R) -> R` | Calls `f` with the token. Safety: The caller is the grid loader thread. |
| `trait CanPlay` | Threads that may play effects. |
| `trait CanTouchEntities` | Threads that may read and change entities. |
| `trait CanTouchUi` | Threads that may read and change the UI works. The UI tick, UI spawning and the UI cleanup are tasks, and tasks run one at a time; the render task only reads, under the list mutex. |
| `trait CanReadInput` | Threads that may read the frame's input. The update job reads the devices and builds the frame's keyboard, mouse and pad state before it runs the tasks, so the tasks and their workers see a finished frame. |
| `trait CanWriteInput` | Threads that may change the frame's input. The update job and the tasks run one at a time and never alongside the workers, so a change made there is seen whole by every later reader. |
| `struct ActionTick` | A HAP action's own execute or update hook, inside the HAP tick on the scene task. It may do what `Scene` does except read the HAP system, which is ticking the action. |
| `unsafe fn ActionTick::with<R>(f: impl for<'a> FnOnce(&mut ActionTick<'a>) -> R) -> R` | Calls `f` with the token. Safety: The caller is a HAP action's execute or update hook inside the HAP tick, and no `Update` or `Scene` token is in use. |
| `trait CanReadHap` | Threads that may read the HAP system. Only the scene task, outside its parallel phases and outside the HAP tick, changes it, and only with `&mut Scene`. |
| `struct PluginLoad` | NAMS loading a plugin: one plugin at a time, before the game starts. |
| `unsafe fn PluginLoad::with<R>(f: impl for<'a> FnOnce(&mut PluginLoad<'a>) -> R) -> R` | Calls `f` with the token. Safety: The caller is NAMS loading a plugin, before the game starts. |
| `trait CanRegisterActionClasses` | Threads that may register HAP action classes: plugin load, or the scene task with `&mut Scene`. |

## `nierbindings::gameext::runtime::time_scale`

Time scale of the object groups.

Source: [time_scale.rs](../../../../nams/nierbindings/src/gameext/runtime/time_scale.rs)

| Item | What it does |
| --- | --- |
| `fn Entity::time_scale_group(&self) -> TimeScaleCategoryId` | The group whose time scale this entity follows, `Etc` when it has no time scale of its own. |
| `fn Entity::time_scale(&mut self) -> f32` | How fast this entity runs, the scene's own factor when it has no time scale of its own. |
| `fn Entity::assign_time_scale_group(&mut self, _scene: &mut Scene<'_>, category: TimeScaleCategoryId) -> bool` | Assigns this entity to time-scale `category`, returning `false` when the manager is absent or its pool is full. |
| `fn Entity::set_base_time_scale(&mut self, scale: f32)` | Sets this entity's base time-scale factor before category multipliers are applied. |
| `fn cObj::set_time_scale_group(&mut self, _scene: &mut Scene<'_>, category: TimeScaleCategoryId) -> bool` | Assigns this object's entity (or the fallback time-scale entry when detached) to `category`. |
| `struct TimeScaleRef` | Read view of the group time scales, valid while the scene token is borrowed. |
| `fn TimeScaleRef::of(_scene: &'t Scene<'_>) -> Self` | Borrows the group time scales for reading on the scene thread. |
| `fn TimeScaleRef::group_scale(self, group: TimeScaleCategoryId) -> f32` | Factor of `group` this frame, game speed, slow motion, events and its own factor multiplied; 1 for an unknown id. |
| `fn TimeScaleRef::group_own_scale(self, group: TimeScaleCategoryId) -> f32` | The factor set on `group` alone by `set_group_own_scale`, 1 until set and for an unknown id. |
| `struct TimeScaleMut` | Write view of the group time scales, valid while the scene token is borrowed exclusively. |
| `fn TimeScaleMut::of(_scene: &'t mut Scene<'_>) -> Self` | Borrows the group time scales for changes on the scene thread. |
| `fn TimeScaleMut::as_ref(&self) -> TimeScaleRef<'_>` | A read view that cannot outlive this write view. |
| `fn TimeScaleMut::set_group_own_scale(&mut self, group: TimeScaleCategoryId, scale: f32) -> bool` | Multiplies only `group` by `scale` (at least 0) from the next frame until set again or the scene is torn down; false for an unknown id or a non-finite `scale`. |

## `nierbindings::gameext::runtime::variant_core`

Source: [variant_core.rs](../../../../nams/nierbindings/src/gameext/runtime/variant_core.rs)

| Item | What it does |
| --- | --- |
| `struct OwnedParams` | A parameter list of its own: names with values, the way scripts hand them to native methods. It is made, used and dropped on the thread that runs the scripts. |
| `fn OwnedParams::copy_of(source: &DynamicArray<pair<HashedString, Variant>>) -> Self` | A copy of `source` with its own copy of every value. |
| `fn OwnedParams::as_ptr(&mut self) -> *mut DynamicArray<pair<HashedString, Variant>>` | The list, for a native method that takes one. |
| `fn DynamicArray::variant(&self, name: &str) -> Option<&Variant>` | The variant stored under `name`. |
| `fn Variant::string(&self) -> Option<String>` | The variant's value as text, as its type hands it out; `None` when the type hands out none. |
| `fn Variant::inherits_from(&self, type_id: u32) -> bool` | True when the variant's type is `type_id` or one of its ancestors (for a reference to a script object, the object's class chain is walked); false for a variant without a type. |
| `fn Variant::get_by_id(&self) -> *mut c_void` | Resolves the referenced object via the variant's `vGetByID` vtable slot. |
| `fn Variant::get_by_id_ref(&self) -> *const c_void` | Resolves a read-only pointer to the payload via the variant's `vGetByID` vtable slot. |
| `fn Variant::get_by_id_mut(&mut self) -> *mut c_void` | Resolves a mutable pointer to the payload via the variant's `vGetByID` vtable slot. |
| `unsafe fn VariantCore::assign_value_with_alloc(&self, out_variant_id: &mut u64, value: *const c_void, allocator: &mut AllocateType) -> bool` | Stores `value` through this type's `vAssignValue` slot using `allocator`. Safety: `self.vt` must point to a valid `VariantCore` vtable and `value` must match this core's value type. |
| `unsafe fn VariantCore::assign_ref<T>(&self, value: &T) -> Option<Variant>` | Stores `value` through this type's assign slot and returns a variant with only the resulting id set, or `None` when the type has no vtable or the slot fails. Safety: `self.vt` must be null or point to a valid `VariantCore` vtable, `value` must match this core's expected value type, and this core's assign slot must accept a null allocator. |
| `fn Variant::from_action<T: IsActionChildClass>(action: &mut T) -> Option<Self>` | A variant referring to `action` by its id, of the type registered for the action class's name hash; `None` when the action has no class node or no type is registered for it. |
| `fn Variant::from_entity_layout(layout: &mut EntityLayout) -> Option<Self>` | A variant of type `app::EntityLayout` referring to `layout` by its scene id; `None` when that type is not registered. |
| `fn Variant::from_hap(hap: &mut Hap) -> Option<Self>` | A variant of type `hap::Hap` referring to `hap` by its id; `None` when that type is not registered. |
