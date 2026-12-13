//! Memory heaps, graphics devices, and movie playback.
//!
//! Wrappers around the engine's heap system. A single memory device hands out raw arenas from
//! the OS and defines a default alignment per device type (work, buffer, GPU-RW, VRAM). All
//! game allocations then go through heaps built on those arenas.
//!
//! ## Heap tree
//!
//! Heaps form a tree of `cHeapInfo` handles. The handful of root heaps hang in the memory
//! device's root list; every other heap ("GLOBAL", "SOUND", the file and VRAM heaps, ...) is a
//! child of one of them and inherits its device type. Under NAMS every heap, root or child,
//! reserves address space of its own: its record sits at the start, and the arena behind it
//! commits pages as it fills, doubling its room each time, and gives the RAM of a large free
//! tail back to the system. A fixed pool gets exactly its slots. A destroyed heap's memory stays
//! mapped and is not handed to another heap for a short while.
//!
//! ## Allocator
//!
//! A growing heap serves small blocks from size classes and large ones through talc; a fixed pool
//! hands out one slot per allocation. The 8 bytes directly below a user pointer point to a header
//! inside the owning heap, whose allocation owner is that heap — that is how `free` and the owner
//! lookup find the heap, and why a user pointer is a plain untyped `*mut ()`. The heap keeps its
//! own record of every live allocation, newest first, and counts them. Every block is handed out
//! zeroed. Each heap has its own lock.
//!
//! A heap may name a fallback heap that a failed allocation retries on (the sound heap falls
//! back to the global heap).

pub mod graphics;
pub mod movie;

use std::{
    mem::{MaybeUninit, transmute},
    ptr::{NonNull, null_mut},
};

use crate::{
    AsCString, CStrPtr,
    bindings::{
        FileRead::{FileHandle, FileLoadType},
        Hw::{EMemDeviceType, cHeapAllocNode, cHeapInfo},
        funcgen::Funcs::{
            FileRead_Manager_requestStart, Hw_cHeapInstance_largest_free_block,
            MemorySystem_CreateChildHeap, MemorySystem_CreateChildHeapEx,
            MemorySystem_CreateFixedPoolChildHeap, MemorySystem_CreateHeap, allocate,
            cHeapInfo_destroy, cHeapInfo_free,
            compute_per_slot_budget,
        },
    },
    game_globals,
};

#[allow(deprecated)]
impl cHeapInfo {
    /// A heap handle with every field zero, holding no heap.
    pub const fn new() -> Self {
        unsafe { transmute([0u8; size_of::<Self>()]) }
    }

    /// Turns this handle into a root heap of `size` bytes on `device_type` memory, destroying the heap it held first; false when `size` is 0 or the memory cannot be reserved.
    pub fn init(&mut self, size: usize, device_type: EMemDeviceType) -> bool {
        unsafe { MemorySystem_CreateHeap(self, size as _, device_type) }.get()
    }

    /// Turns this handle into a growing child heap of `parent` for `size` bytes on the parent's memory type, destroying the heap it held first; `name` is not used, and false comes back when `size` is 0, `parent` holds no heap or the memory cannot be reserved.
    pub fn init_child_heap(&mut self, size: usize, parent: &mut Self, name: &str) -> bool {
        unsafe {
            MemorySystem_CreateChildHeap(self, size as _, parent, name.as_cstring().as_cptr())
                .get()
        }
    }

    /// disable_coalesce != 0 makes a fixed pool: `size` cut into `region_count` slots that hold
    /// one allocation each, never growing.
    pub fn init_child_heap_ex(
        &mut self,
        parent: &mut Self,
        region_count: i32,
        size: usize,
        disable_coalesce: u32,
    ) -> bool {
        unsafe {
            MemorySystem_CreateChildHeapEx(
                null_mut(),
                self,
                region_count,
                size as _,
                disable_coalesce,
                parent,
            )
            .get()
        }
    }

    /// A fixed pool of `slot_count` slots carved out of `parent`, each holding one allocation of up
    /// to `slot_size` bytes at `slot_align` (0: the parent's default alignment); false when
    /// `parent` has no heap.
    pub fn init_fixed_pool(
        &mut self,
        parent: &mut Self,
        slot_count: u32,
        slot_size: usize,
        slot_align: usize,
    ) -> bool {
        unsafe {
            MemorySystem_CreateFixedPoolChildHeap(
                self,
                slot_count,
                slot_size as _,
                slot_align as _,
                parent,
                null_mut(),
            )
            .get()
        }
    }

    /// Tears down this heap and its child heaps except the newest one; the memory stays mapped.
    pub fn destroy(&mut self) {
        unsafe { cHeapInfo_destroy(null_mut(), self) }
    }

    /// Allocation from the heap; falls back to m_pFallbackInfo once.
    /// align 0 uses the heap's defaultAlignment.
    pub fn alloc(&mut self, size: usize, align: i64) -> *mut () {
        let Ok(align) = usize::try_from(align) else {
            return null_mut();
        };
        // SAFETY: a heap behind a unique reference, so no other allocation from it runs here.
        unsafe { Self::alloc_raw(NonNull::from(self), size, align) }
            .map_or(null_mut(), |block| block.as_ptr().cast())
    }

    /// Uninitialised storage for `count` values of `T` at the heap's default alignment; null when
    /// the heap is exhausted.
    pub fn alloc_array<T>(&mut self, count: usize) -> *mut T {
        let Some(size) = count.checked_mul(size_of::<T>()) else {
            return null_mut();
        };
        self.alloc(size, 0).cast::<T>()
    }

    /// `size` zeroed bytes from `heap` at `align`, 0 for its default alignment; None when it and
    /// its fallback are full. Reaches the heap through its address alone. Every heap takes its
    /// own lock around taking and linking the block.
    ///
    /// # Safety
    /// `heap` points to a live heap, and the caller serialises allocations from it as that heap
    /// requires.
    pub unsafe fn alloc_raw(heap: NonNull<Self>, size: usize, align: usize) -> Option<NonNull<u8>> {
        let size = u64::try_from(size).ok()?;
        let align = i64::try_from(align).ok()?;
        // SAFETY: the caller's contract; the heap is reached through its address alone.
        NonNull::new(unsafe { allocate(heap.as_ptr(), size, align, 0) }.cast())
    }

    /// Room for one `T` from `heap`, aligned for it and uninitialised; None when the heap is
    /// full.
    ///
    /// # Safety
    /// As [`Self::alloc_raw`].
    pub unsafe fn alloc_uninit<T>(heap: NonNull<Self>) -> Option<NonNull<MaybeUninit<T>>> {
        // SAFETY: the caller's contract.
        unsafe { Self::alloc_raw(heap, size_of::<T>(), align_of::<T>()) }.map(NonNull::cast)
    }

    /// Frees a pointer returned by the game's allocate() — the owning heap is found via the
    /// node backpointer at userPtr-8.
    ///
    /// # Safety
    ///
    /// `user_ptr` must denote a currently live allocation returned by the engine allocator and
    /// must not have been freed already.
    pub unsafe fn free<T>(user_ptr: *mut T) {
        unsafe { cHeapInfo_free(user_ptr.cast()) }
    }

    /// Returns the owning `cHeapInfo` of a live allocation.
    ///
    /// Resolution is `userPtr - 8 -> cHeapAllocNode -> allocOwner -> ownerInfo`. Raw pointer on
    /// purpose: multiple allocations map to the same heap, a `&mut` return would let safe code
    /// alias it.
    ///
    /// # Safety
    ///
    /// `user_ptr` must point to a currently valid allocation produced by the engine allocator.
    pub unsafe fn of_allocation(user_ptr: *mut ()) -> Option<*mut Self> {
        unsafe {
            let node = user_ptr.cast::<*mut cHeapAllocNode>().sub(1).read();
            let info = node.as_ref()?.allocOwner.as_ref()?.ownerInfo;
            (!info.is_null()).then_some(info)
        }
    }

    /// Returns requestedSize for a live allocation; the engine returns 0 for a block that is
    /// no longer marked in use.
    ///
    /// # Safety
    ///
    /// `user_ptr` must have been returned by the engine allocator for this heap; once the block
    /// is recycled the backpointer slot at userPtr-8 may hold arbitrary payload bytes.
    pub unsafe fn alloc_size(&mut self, user_ptr: *mut ()) -> u64 {
        let Some(inst) = (unsafe { self.m_pHeap.as_mut() }) else {
            return 0;
        };
        unsafe { ((*inst.vt).vGetAllocSize)(&mut inst.base, user_ptr) }
    }

    /// Iterate live allocations: null returns the newest userPtr, else the one allocated before
    /// `current`.
    ///
    /// # Safety
    ///
    /// A non-null `current` must be a live allocation of this heap (the engine reads its
    /// backpointer at current-8).
    pub unsafe fn next_request(&mut self, current: *mut ()) -> *mut () {
        let Some(inst) = (unsafe { self.m_pHeap.as_mut() }) else {
            return null_mut();
        };
        unsafe { ((*inst.vt).vGetNextRequest)(&mut inst.base, current) }
    }

    /// How many blocks of this heap are allocated and not yet freed, 0 when the handle holds no heap.
    pub fn live_alloc_count(&self) -> i32 {
        unsafe { self.m_pHeap.as_ref() }.map_or(0, |inst| inst.liveAllocCount)
    }

    /// The alignment in bytes an allocation asking for alignment 0 gets: 16 on work memory, 32 on the other memory types, 0 when the handle holds no heap.
    pub fn default_alignment(&self) -> i64 {
        unsafe { self.m_pHeap.as_ref() }.map_or(0, |inst| inst.defaultAlignment)
    }

    /// 0 under NAMS: heaps keep no fixed free room to report, they grow as they fill, so this
    /// does not decide whether an allocation can still succeed.
    pub fn largest_free_block(&mut self) -> u64 {
        if self.m_pHeap.is_null() {
            return 0;
        }
        unsafe { Hw_cHeapInstance_largest_free_block(self.m_pHeap) }
    }

    /// (largest_free_block / num_slots) - defaultAlignment - 0x50: the per-slot size used for the
    /// map grid and cutscene child heaps; with `largest_free_block` at 0 under NAMS this is
    /// -(defaultAlignment + 0x50), and those children grow anyway.
    pub fn per_slot_budget(&mut self, num_slots: i32) -> i64 {
        unsafe { compute_per_slot_budget(self, num_slots) }
    }

    /// The heap this one is a child of, `None` for a root heap or an empty handle.
    pub fn parent(&self) -> Option<&Self> {
        unsafe { self.m_pParentInfo.as_ref() }
    }

    /// The heap an allocation retries on once when this heap cannot serve it, `None` when there is none.
    pub fn fallback(&self) -> Option<&Self> {
        unsafe { self.m_pFallbackInfo.as_ref() }
    }

    /// The engine uses mode 2 for map DAT/DTT loads.
    pub fn load_file_ex(&mut self, mode: u8, file_name: &str) -> FileHandle {
        unsafe {
            FileRead_Manager_requestStart(
                game_globals().g_File_Manager.as_ptr(),
                FileLoadType::new_unchecked(mode),
                file_name.as_cstring().as_cptr(),
                self,
                0,
                null_mut(),
            )
        }
    }
}

impl Default for cHeapInfo {
    fn default() -> Self {
        Self::new()
    }
}
