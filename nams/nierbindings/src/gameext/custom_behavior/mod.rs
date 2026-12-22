//! Behavior classes.
//!
//! A behavior class is what the construction table assigns to an object id, and an entity file's
//! `class` can name one of these instead of a built-in one. The engine then constructs,
//! ticks and frees that object itself. Classes are published per DLL into one shared
//! registry, because each image only sees its own.
//!
//! A puppet, shortened:
//!
//! ```ignore
//! #[derive(CustomBehavior)]
//! #[behavior(key = "puppet", class = "Puppet")]
//! #[repr(C)]
//! pub struct Puppet {
//!     #[base]
//!     base: EmBase,
//!     phase: Phase,
//! }
//!
//! impl BehaviorHooks for Puppet {
//!     fn update(&mut self) {
//!         self.think();
//!     }
//! }
//!
//! impl EmBaseHooks for Puppet {
//!     fn try_dodge(&mut self, _hit: &mut cDmgHitWk) -> Option<bool> {
//!         Some(self.dodge_incoming())
//!     }
//! }
//!
//! fn seize(holder: EntityHandle) {
//!     let Some(puppet) = holder
//!         .get_behavior_mut::<Behavior>()
//!         .and_then(Puppet::instance)
//!     else {
//!         return;
//!     };
//!     puppet.phase = Phase::Seize;
//! }
//! ```
//!
//! `entities/entity_em1076.toml` with `class = "puppet"` makes `em1076` a puppet.

mod base;
mod class;
mod hooks;
mod state;
mod vtable;

use std::ffi::{CStr, c_char};
use std::mem::{ManuallyDrop, size_of, zeroed};
use std::slice::from_raw_parts;
use std::str::from_utf8;

use crate::VTClass;
use crate::abi::Abi;
use crate::bindings::func_ptr::ConstructorInfo;
use crate::shared_state::registry;

pub use base::{
    AnimBase, BaBase, BabBase, BaseClass, BehaviorBase, BgBase, EmBaseBase, ItemBase, PlainBase,
    SetItemBase,
};
pub use class::{AttachExtension, BehaviorLayout, BehaviorVTable, construct};
pub use hooks::{
    BabHooks, BehaviorHooks, EmBaseHooks, InstallHooks, InstallOptInHooks, ItemHooks, SetItemHooks,
};
pub use nams_sdk_derive::CustomBehavior;
pub use state::{CUSTOM_STATE_BASE, PlayerState, StateOutcome};

/// Whether all zeroes is `None` for an `Option<T>`.
///
/// An assignment into zeroed memory drops what it overwrites, so a zeroed `Option<T>` is only
/// safe to assign over when its zeroes are `None`. Rust marks `None` in a value
/// `T` can never hold; when `T` has more than one such place, as a pointer next to a `bool` does,
/// it may pick one where zeroes are `Some` of a value never made, whose drop then crashes. Check it
/// in a `const` where `T` is defined, so a layout that breaks it fails the build:
///
/// ```ignore
/// const _: () = assert!(zero_is_none::<Playback>());
/// ```
pub const fn zero_is_none<T>() -> bool {
    // SAFETY: evaluated in a `const`, where invalid zeroes fail the build; only the variant is read and `ManuallyDrop` skips dropping.
    let value: Option<T> = unsafe { zeroed() };
    let none = value.is_none();
    let _ = ManuallyDrop::new(value);
    none
}

/// A custom behavior an entity TOML picks with `class = "<name>"`.
#[repr(C)]
#[derive(Abi)]
pub struct BehaviorClass {
    pub size: u32,
    name: *const u8,
    name_len: usize,
    c_name: *const c_char,
    pub constructor: ConstructorInfo,
    pub prepare: extern "C" fn(),
    base_name: *const u8,
    base_name_len: usize,
}

unsafe impl Sync for BehaviorClass {}

inventory::collect!(BehaviorClass);

impl BehaviorClass {
    /// The class record of `B`: its entity-file key, its class name, its constructor, `prepare`, and the name of its base class.
    pub const fn new<B: BehaviorLayout>(prepare: extern "C" fn()) -> Self {
        let base_name = <B::Base as BehaviorBase>::Class::CLASS_NAME;
        Self {
            size: size_of::<Self>() as u32,
            name: B::KEY.as_ptr(),
            name_len: B::KEY.len(),
            c_name: B::CLASS.as_ptr(),
            constructor: construct::<B>,
            prepare,
            base_name: base_name.as_ptr(),
            base_name_len: base_name.len(),
        }
    }

    /// The native class declared by the behavior's base field.
    pub fn base_name(&self) -> &str {
        if self.base_name.is_null() || self.base_name_len > isize::MAX as usize {
            return "";
        }
        from_utf8(unsafe { from_raw_parts(self.base_name, self.base_name_len) }).unwrap_or("")
    }

    /// The name an entity file's `class` picks this behavior by; empty when the stored name is missing or not UTF-8.
    pub fn name(&self) -> &str {
        if self.name.is_null() || self.name_len > isize::MAX as usize {
            return "";
        }
        from_utf8(unsafe { from_raw_parts(self.name, self.name_len) }).unwrap_or("")
    }

    /// The behavior's class name as a C string, empty when none is stored.
    pub fn c_name(&self) -> &CStr {
        if self.c_name.is_null() {
            return c"";
        }
        unsafe { CStr::from_ptr(self.c_name) }
    }
}

/// Publishes every [`BehaviorClass`] submitted in this image (NAMS or a plugin) to the one
/// shared registry. `inventory` only sees the image it is linked into, so each
/// image publishes its own. Returns the names another image already published.
pub fn publish_classes() -> Vec<&'static str> {
    inventory::iter::<BehaviorClass>()
        .filter(|class| !registry().behaviors.register_class(class))
        .map(|class| class.name())
        .collect()
}

/// The class published under `name`, from whichever image published it.
pub fn behavior_class(name: &str) -> Option<&'static BehaviorClass> {
    registry().behaviors.class(name)
}

/// Builds `B`'s vtable from its base class's on the first call and returns true; later calls return false, and a call made while another thread builds it waits for that build.
pub fn register<B>() -> bool
where
    B: BehaviorLayout + BehaviorHooks + InstallHooks<B::Base>,
{
    B::slots().register_once(|| vtable::build::<B>())
}

/// Builds `B`'s vtable with opt-in base hooks installed on the first call and returns true.
pub fn register_with_hooks<B>() -> bool
where
    B: BehaviorLayout + BehaviorHooks + InstallOptInHooks<B::Base>,
{
    B::slots().register_once(|| vtable::build_with_hooks::<B>())
}
