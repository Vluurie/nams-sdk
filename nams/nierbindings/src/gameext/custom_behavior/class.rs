use std::ffi::CStr;
use std::mem::{size_of, transmute};
use std::ops::DerefMut;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::ptr::{null_mut, write_bytes};

use crate::bindings::Hw::cHeapInfo;
use crate::bindings::cModel::Behavior::BAB::VTableBehavior;
use crate::bindings::cModel::Behavior::Behavior;
use crate::gameext::custom_class::ClassVTable;

use super::base::BehaviorBase;

pub const MAX_VTABLE_QWORDS: usize = 600;
pub const BEHAVIOR_ALIGN: i64 = 0x20;

pub(crate) type SpawnFn = unsafe extern "C" fn(*mut Behavior) -> u32;
pub(crate) type FreeFn = unsafe extern "C" fn(*mut Behavior, u32) -> *mut Behavior;

pub type BehaviorVTable = ClassVTable<MAX_VTABLE_QWORDS>;

/// What `#[derive(CustomBehavior)]` generates.
///
/// # Safety
///
/// Only the derive implements it. The struct is `#[repr(C)]` with the base as its first field,
/// `init_fields` initialises every other field, and `drop_fields` drops exactly those.
pub unsafe trait BehaviorLayout: Sized + 'static + DerefMut<Target = Behavior> {
    type Base: BehaviorBase;

    /// The name an entity file's `class` picks this behavior by.
    const KEY: &'static str;
    /// The class name the engine reports for it.
    const CLASS: &'static CStr;

    fn slots() -> &'static BehaviorVTable;

    /// Writes every field but the base, after the base was constructed in place.
    ///
    /// # Safety
    ///
    /// `this` points to the behavior with its base constructed and the other fields uninitialised.
    unsafe fn init_fields(this: *mut Self);

    /// Drops every field but the base.
    ///
    /// # Safety
    ///
    /// `this` points to an initialised behavior whose fields are not used again.
    unsafe fn drop_fields(this: *mut Self);

    /// Enters every `#[attach]` field into the behavior's extension map; `false` when one found
    /// no room.
    ///
    /// # Safety
    ///
    /// `this` points to the behavior with every field written.
    unsafe fn attach_fields(this: *mut Self) -> bool;

    /// This behavior, when `behavior` is one of ours.
    fn instance(behavior: &mut Behavior) -> Option<&mut Self> {
        if !Self::slots().owns(behavior.vt) {
            return None;
        }
        unsafe { (behavior as *mut Behavior).cast::<Self>().as_mut() }
    }
}

/// Allocates the behavior on `heap`, constructs its base where it lies and writes its fields.
///
/// # Safety
///
/// `heap` must be null or point to a valid, mutable `cHeapInfo` with `B::Base`'s class state initialized.
pub unsafe extern "C" fn construct<B: BehaviorLayout>(heap: *mut cHeapInfo) -> *mut Behavior {
    unsafe {
        let Some(heap) = heap.as_mut() else {
            return null_mut();
        };
        let slots = B::slots();
        if !slots.is_registered() {
            return null_mut();
        }
        let this = heap.alloc(size_of::<B>(), BEHAVIOR_ALIGN).cast::<B>();
        if this.is_null() {
            return null_mut();
        }
        write_bytes(this.cast::<u8>(), 0, size_of::<B>());
        let behavior = this.cast::<Behavior>();
        B::Base::new(behavior);
        (&mut *behavior).vt = slots.get::<VTableBehavior>().cast();
        if catch_unwind(AssertUnwindSafe(|| B::init_fields(this))).is_err() {
            (&mut *behavior).vt = (base_vtable::<B>() as *const VTableBehavior).cast_mut().cast();
            let base_free: FreeFn = transmute(base_vtable::<B>().vFree);
            base_free(behavior, 1);
            return null_mut();
        }
        let attached = catch_unwind(AssertUnwindSafe(|| B::attach_fields(this))).unwrap_or(false);
        if !attached {
            (&mut *behavior).vt = (base_vtable::<B>() as *const VTableBehavior).cast_mut().cast();
            let _ = catch_unwind(AssertUnwindSafe(|| B::drop_fields(this)));
            let base_free: FreeFn = transmute(base_vtable::<B>().vFree);
            base_free(behavior, 1);
            return null_mut();
        }
        behavior
    }
}

/// An extension a behavior embeds as a field marked `#[attach]`, entered into the behavior's
/// extension map while the object is built, before its base spawns and fills the map. The base
/// detaches it after the fields are dropped, so the derive refuses a type that needs dropping.
pub trait AttachExtension {
    /// Enters the extension into `owner`'s extension map; `false` when the map had no room.
    fn attach(&mut self, owner: &mut Behavior) -> bool;
}

pub(crate) fn base_vtable<B: BehaviorLayout>() -> &'static VTableBehavior {
    unsafe { &*(B::Base::vtable_address() as *const VTableBehavior) }
}
