//! Allocating from an engine heap, and running jobs.
//!
//! The engine's memory is a tree of heaps. A root heap takes its arena from the memory device, in
//! multiples of 16 KiB, and every other heap is one allocation carved out of its parent, so the
//! budget is partitioned top-down with a fixed size per heap. `hw` describes the tree and the
//! allocator inside a heap.
//!
//! ```text
//!   memory device ── arenas from the OS
//!     └─ root heap ─────────────────────────────────────────┐
//!         ├─ child heap      one block inside the parent     │
//!         │    └─ child heap                                 │
//!         └─ child heap                                      │
//!     └─ root heap ─────────────────────────────────────────┘
//! ```
//!
//! An allocation asks one heap for a block of a size at an alignment, or at the heap's default
//! alignment. The heap takes a free block that fits, places the payload at that alignment, and
//! returns what is left in front of and behind the payload to its free lists when that is more
//! than 80 bytes. When a heap has no fitting block, its fallback heap is asked instead.
//!
//! ```text
//!   ┌─ node, 64 bytes ─────────────┬─ payload ───────────────────────┬─ footer ─┐
//!   │ owner heap, size, in use,    │ pad │ node ptr │ user pointer ►  │ distance │
//!   │ live-list links              │     │  8 bytes │                 │ to node  │
//!   └──────────────────────────────┴─────┴──────────┴─────────────────┴──────────┘
//! ```
//!
//! The node records the owning heap and the requested size and is linked into the heap's list of
//! live blocks. The eight bytes in front of the user pointer hold the node, so a free needs nothing
//! but the pointer: the node is unlinked from the owner's list, the block is merged with a free
//! neighbour on either side, found through the footer, and goes back to the free lists.
//!
//! Not every block comes from a heap. The engine also allocates from the C runtime, and such a
//! block carries the address of a tag in the eight bytes in front of it instead of a node. A
//! release looks there first and gives the block back to whichever side it came from.
//!
//! The job manager is the engine's worker pool, one slot per thread. A job is a function with a
//! context pointer, set on one slot or on all of them. A dispatch wakes the workers, runs the first
//! slot's job on the calling thread, and returns once every worker has reported back.

#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

#[cfg(debug_assertions)]
use std::any::type_name;
use std::fmt::Debug;
use std::ptr::{NonNull, copy_nonoverlapping, write_bytes};

use crate::{
    bindings::{
        GameGlobals,
        Hw::JobManager,
        func_ptr::JobFn,
        funcgen::Funcs::{_free_base, JobManager_Run, JobManager_SetJob, allocate},
    },
    nierbindings::cHeapInfo,
};

#[allow(
    clippy::undocumented_unsafe_blocks,
    reason = "becomes an unsafe pair with a written contract and a scoped run"
)]
impl JobManager {
    /// Sets `func` with `context` on `worker`, or on every worker when `worker` is -1.
    pub fn schedule_job<T>(&mut self, func: JobFn, context: *mut T, worker: i32) {
        unsafe { JobManager_SetJob(self, func, context.cast(), worker) }
    }

    /// Runs the set jobs on `thread_count` workers and returns once all of them are done.
    pub fn run_job(&mut self, thread_count: u32) {
        unsafe { JobManager_Run(self, thread_count) }
    }
}

/// Compile-time guard that a game-hardcoded array stride still matches the Rust type's size.
/// A `const fn` because `generic_const_exprs` rejects control flow inside a generic constant.
pub const fn assert_stride_matches(stride: usize, size: usize) {
    assert!(
        stride == size,
        "array stride != size_of::<T>(): fix the struct layout or stride at this call site",
    );
}

impl cHeapInfo {
    /// Allocates `size` bytes from this heap at its default alignment and returns an uninitialised `T`; panics when `size` does not fit a `u64`, is smaller than `T`, or the allocation fails.
    ///
    /// # Safety
    /// The heap must be live and initialized, `T` must be aligned for the returned block and initialized before reading, and the caller must uphold aliasing rules for `&'static mut T`.
    #[track_caller]
    #[inline]
    pub unsafe fn allocate<T, U: TryInto<u64>>(&self, size: U) -> &'static mut T
    where
        <U as TryInto<u64>>::Error: Debug,
    {
        // SAFETY: caller upholds `allocate_ex` preconditions for default alignment and mode.
        unsafe { self.allocate_ex(size, 0, 0) }
    }

    /// As `allocate`, then zeroes the first `size_of::<T>()` bytes; the rest of `size` stays uninitialised.
    ///
    /// # Safety
    /// The heap must be live and initialized, an all-zero bit pattern must be valid for `T`, `T` must be aligned for the returned block, and the caller must uphold aliasing rules for `&'static mut T`.
    #[track_caller]
    #[inline]
    pub unsafe fn allocate_zeroed<T: Sized, U: TryInto<u64>>(&self, size: U) -> &'static mut T
    where
        <U as TryInto<u64>>::Error: Debug,
    {
        // SAFETY: caller upholds `allocate_ex` preconditions; zeroing `size_of::<T>()` bytes stays within the block.
        unsafe {
            let a: &'static mut T = self.allocate_ex::<T, _>(size, 0, 0);
            write_bytes((a as *mut T).cast::<u8>(), 0, size_of::<T>());
            a
        }
    }

    /// Allocates `size` bytes with `align` (0 = heap default) and `alloc_mode` (1 = back of block, 2 = exact fit).
    ///
    /// # Safety
    /// The heap must be live and initialized, the returned block must be aligned for `T`, `T` must be initialized before reading, and the caller must uphold aliasing rules for `&'static mut T`.
    #[track_caller]
    #[inline]
    pub unsafe fn allocate_ex<T, U: TryInto<u64>>(
        &self,
        size: U,
        align: i64,
        alloc_mode: i32,
    ) -> &'static mut T
    where
        <U as TryInto<u64>>::Error: Debug,
    {
        let size = size.try_into().unwrap();
        // Release builds name no type: its path would show the crate's module tree.
        #[cfg(debug_assertions)]
        assert!(
            size_of::<T>() <= size as usize,
            "allocation of {} bytes is smaller than {} ({} bytes)",
            size,
            type_name::<T>(),
            size_of::<T>(),
        );
        #[cfg(not(debug_assertions))]
        assert!(
            size_of::<T>() <= size as usize,
            "allocation of {} bytes is smaller than its type ({} bytes)",
            size,
            size_of::<T>(),
        );
        // SAFETY: caller guarantees this heap is live and the returned pointer is aligned for `T`.
        let result: Option<&'static mut T> = unsafe {
            allocate((&raw const *self).cast_mut(), size, align, alloc_mode)
                .cast::<T>()
                .as_mut()
        };
        result.unwrap()
    }

    /// Allocates a `count`-element array of `T`, plus `EXTRA` leading header bytes.
    ///
    /// # Safety
    /// The heap must be live and initialized, `EXTRA + STRIDE * count` must not overflow, the allocation must be initialized before reading, and the caller must uphold aliasing rules for `&'static mut T`.
    #[track_caller]
    #[inline]
    pub unsafe fn allocate_array<T, const STRIDE: usize, const EXTRA: usize>(
        &self,
        count: usize,
    ) -> &'static mut T {
        const { assert_stride_matches(STRIDE, size_of::<T>()) };
        // SAFETY: caller upholds `allocate_ex` preconditions for the computed byte size.
        unsafe { self.allocate_ex(EXTRA + STRIDE * count, 0, 0) }
    }

    /// As `allocate_ex`, then zeroes the first `size_of::<T>()` bytes; the rest of `size` stays uninitialised.
    ///
    /// # Safety
    /// The heap must be live and initialized, an all-zero bit pattern must be valid for `T`, `T` must be aligned for the returned block, and the caller must uphold aliasing rules for `&'static mut T`.
    #[track_caller]
    #[inline]
    pub unsafe fn allocate_ex_zeroed<T, U: TryInto<u64>>(
        &self,
        size: U,
        align: i64,
        alloc_mode: i32,
    ) -> &'static mut T
    where
        <U as TryInto<u64>>::Error: Debug,
    {
        // SAFETY: caller upholds `allocate_ex` preconditions; zeroing `size_of::<T>()` bytes stays within the block.
        unsafe {
            let a: &'static mut T = self.allocate_ex::<T, _>(size, align, alloc_mode);
            write_bytes((a as *mut T).cast::<u8>(), 0, size_of::<T>());
            a
        }
    }
}

/// One allocation from the engine heap: `EXTRA` header bytes, then the elements.
///
/// The allocator that produced it is not a choice the caller gets to make, so it is decided
/// here: [`cHeapInfo::free`] expects a heap node in the eight bytes ahead of the block and
/// unlinks it from its heap through that, while a CRT block carries the CRT block tag there and
/// has to go back through `_free_base`.
pub struct EngineArray<const EXTRA: usize>;

impl<const EXTRA: usize> EngineArray<EXTRA> {
    /// The count needs the last eight bytes of the header, aligned for a `u64`.
    const COUNT_FITS: () = assert!(
        EXTRA >= size_of::<u64>() && EXTRA.is_multiple_of(align_of::<u64>()),
        "a counted array needs a header of a multiple of eight bytes, at least eight"
    );

    /// Start of the block, from its first element. Private: reaching it is what makes freeing
    /// through the wrong allocator possible, so the only way out of this type is
    /// [`Self::release`].
    ///
    /// # Safety
    ///
    /// `first` is the first element of such an allocation.
    #[inline]
    unsafe fn block<T>(first: *mut T) -> *mut u8 {
        // SAFETY: the caller's contract: the block starts `EXTRA` bytes before `first`.
        unsafe { first.cast::<u8>().sub(EXTRA) }
    }

    /// Element count, for the allocations that keep one in their header.
    ///
    /// # Safety
    ///
    /// `first` must be the first element of an allocation whose header holds a count.
    #[inline]
    pub unsafe fn count<T>(first: *mut T) -> u64 {
        let () = Self::COUNT_FITS;
        // SAFETY: the caller's contract: the count is the header's last eight bytes, aligned.
        unsafe { first.cast::<u64>().sub(1).read() }
    }

    /// Allocate `count` elements of `T` from `heap` behind a header whose last eight bytes hold
    /// the count, and return the first element; `None` when the heap is full or the first element
    /// would not be aligned for `T`. Reaches the heap through its address alone.
    ///
    /// # Safety
    ///
    /// As [`cHeapInfo::alloc_raw`]. The elements are uninitialised; give the allocation back
    /// through [`Self::release`].
    #[inline]
    pub unsafe fn allocate_counted_at<T, const STRIDE: usize>(
        heap: NonNull<cHeapInfo>,
        count: usize,
    ) -> Option<NonNull<T>> {
        const { assert_stride_matches(STRIDE, size_of::<T>()) };
        let () = Self::COUNT_FITS;
        let size = STRIDE.checked_mul(count)?.checked_add(EXTRA)?;
        let stored = u64::try_from(count).ok()?;
        // SAFETY: the caller's contract.
        let block = unsafe { cHeapInfo::alloc_raw(heap, size, 0) }?;
        // SAFETY: `EXTRA` bytes into the block, which holds the header and the elements.
        let first = unsafe { block.add(EXTRA) }.cast::<T>();
        if !first.as_ptr().is_aligned() || !first.cast::<u64>().as_ptr().is_aligned() {
            // SAFETY: the block was just allocated and nothing refers to it.
            unsafe { cHeapInfo::free(block.as_ptr()) };
            return None;
        }
        // SAFETY: the header's last eight bytes, within the block and aligned, checked above.
        unsafe { first.cast::<u64>().sub(1).write(stored) };
        Some(first)
    }

    /// Give the allocation back to the heap or the C runtime it came from. The elements are not
    /// torn down: unless they are plain data, tear them down first through their own destroy
    /// function.
    ///
    /// # Safety
    ///
    /// `first` must be the first element of such an allocation, still live and not yet released.
    #[inline]
    pub unsafe fn release<T>(first: *mut T) {
        // SAFETY: the caller's contract.
        let block = unsafe { Self::block(first) };
        // SAFETY: the eight bytes before `block` hold either the heap node or the CRT block tag.
        let tag_ptr = unsafe { block.sub(size_of::<usize>()) };
        let mut raw = [0u8; size_of::<usize>()];
        // SAFETY: `tag_ptr` points to the initialized eight-byte header immediately before `block`.
        unsafe { copy_nonoverlapping(tag_ptr, raw.as_mut_ptr(), raw.len()) };
        let tag = usize::from_ne_bytes(raw);
        // SAFETY: only the global's address is taken.
        let crt_tag = unsafe { (*GameGlobals::ptr()).g_CrtBlockTag.as_ptr() };
        if tag == crt_tag.addr() {
            // SAFETY: a C runtime block, whose allocation starts at the tag.
            unsafe { _free_base(tag_ptr.cast()) }
        } else {
            // SAFETY: a heap block, which finds its heap through its node.
            unsafe { cHeapInfo::free(block) }
        }
    }
}
