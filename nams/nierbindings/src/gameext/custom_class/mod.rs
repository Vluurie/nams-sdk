//! Vtable storage helpers shared by custom behavior and action classes.

use std::cell::UnsafeCell;
use std::hint::spin_loop;
use std::mem::MaybeUninit;
use std::ptr::copy_nonoverlapping;
use std::sync::atomic::{AtomicU8, Ordering};

const UNINIT: u8 = 0;
const INITIALIZING: u8 = 1;
const READY: u8 = 2;

pub(crate) struct Storage<T>(UnsafeCell<MaybeUninit<T>>);

unsafe impl<T> Sync for Storage<T> {}

impl<T> Storage<T> {
    pub(crate) const fn new() -> Self {
        Self(UnsafeCell::new(MaybeUninit::zeroed()))
    }

    pub(crate) fn get(&self) -> *mut T {
        self.0.get().cast()
    }
}

/// A custom class's copy of its base class's vtable, and whether the class is registered.
pub struct ClassVTable<const QWORDS: usize> {
    qwords: Storage<[usize; QWORDS]>,
    state: AtomicU8,
}

impl<const QWORDS: usize> ClassVTable<QWORDS> {
    /// An empty vtable copy, not registered.
    pub const fn new() -> Self {
        Self {
            qwords: Storage::new(),
            state: AtomicU8::new(UNINIT),
        }
    }

    /// Copies `slots` entries of the vtable at `base` and the RTTI locator before them.
    ///
    /// # Safety
    ///
    /// `base` is a vtable of the running game with at least `slots` entries.
    pub(crate) unsafe fn copy_from(&self, base: *const usize, slots: usize) {
        assert!(slots < QWORDS, "base vtable too large");
        unsafe { copy_nonoverlapping(base.sub(1), self.qwords.get().cast::<usize>(), slots + 1) }
    }

    /// The copy, past the RTTI locator.
    pub(crate) fn get<V>(&self) -> *mut V {
        unsafe { self.qwords.get().cast::<usize>().add(1).cast() }
    }

    pub(crate) fn mark_registered(&self) {
        self.state.store(READY, Ordering::Release);
    }

    /// Whether the vtable copy is built and the class registered; false while the build is still running.
    pub fn is_registered(&self) -> bool {
        self.state.load(Ordering::Acquire) == READY
    }

    pub(crate) fn register_once(&self, init: impl FnOnce()) -> bool {
        loop {
            match self.state.compare_exchange(
                UNINIT,
                INITIALIZING,
                Ordering::AcqRel,
                Ordering::Acquire,
            ) {
                Ok(_) => {
                    struct Reset<'a>(&'a AtomicU8, bool);
                    impl Drop for Reset<'_> {
                        fn drop(&mut self) {
                            if !self.1 {
                                self.0.store(UNINIT, Ordering::Release);
                            }
                        }
                    }
                    let mut guard = Reset(&self.state, false);
                    init();
                    self.state.store(READY, Ordering::Release);
                    guard.1 = true;
                    return true;
                }
                Err(READY) => return false,
                Err(_) => spin_loop(),
            }
        }
    }

    /// Whether an object with the vtable `vtable` is an instance of the registered class.
    pub(crate) fn owns<V>(&self, vtable: *const V) -> bool {
        self.is_registered() && vtable.cast::<()>() == self.get::<()>().cast_const()
    }
}

impl<const QWORDS: usize> Default for ClassVTable<QWORDS> {
    fn default() -> Self {
        Self::new()
    }
}
