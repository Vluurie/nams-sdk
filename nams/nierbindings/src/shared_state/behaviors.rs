use std::mem::size_of;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::ptr::{self, null};
use std::sync::RwLock;

use crate::abi::Abi;
use crate::gameext::custom_behavior::{BehaviorClass, PlayerState};

use super::{arg, checked_sized_ref, shared_state};

/// The behavior classes and states every image registers, each kept for the whole process.
pub struct Behaviors {
    classes: RwLock<Vec<&'static BehaviorClass>>,
    states: RwLock<Vec<&'static PlayerState>>,
}

impl Behaviors {
    pub(super) const fn new() -> Self {
        Self {
            classes: RwLock::new(Vec::new()),
            states: RwLock::new(Vec::new()),
        }
    }

    /// Adds a behavior class from any image. Fails when another class already holds the name;
    /// publishing the same class again succeeds.
    pub fn register_class(&self, class: &'static BehaviorClass) -> bool {
        let Ok(mut known) = self.classes.write() else {
            return false;
        };
        if let Some(existing) = known.iter().find(|k| k.name() == class.name()) {
            return ptr::eq(*existing, class);
        }
        known.push(class);
        true
    }

    pub fn class(&self, name: &str) -> Option<&'static BehaviorClass> {
        let known = self.classes.read().ok()?;
        known.iter().copied().find(|c| c.name() == name)
    }

    pub fn register_state(&self, state: &'static PlayerState) -> bool {
        let Ok(mut known) = self.states.write() else {
            return false;
        };
        if let Some(existing) = known.iter().find(|k| k.name() == state.name()) {
            return ptr::eq(*existing, state);
        }
        known.push(state);
        true
    }

    pub fn state_index(&self, name: &str) -> Option<usize> {
        let known = self.states.read().ok()?;
        known.iter().position(|s| s.name() == name)
    }

    pub fn state(&self, index: usize) -> Option<&'static PlayerState> {
        let known = self.states.read().ok()?;
        known.get(index).copied()
    }
}

/// C view of [`Behaviors`]. Strings are `(ptr, len)` UTF-8; lookups return null or `u32::MAX`
/// when nothing is registered.
#[repr(C)]
#[derive(Abi)]
pub struct BehaviorsApi {
    pub size: u32,
    pub register_class: extern "C" fn(*const BehaviorClass) -> bool,
    pub class: extern "C" fn(name: *const u8, name_len: usize) -> *const BehaviorClass,
    pub register_state: extern "C" fn(*const PlayerState) -> bool,
    pub state_index: extern "C" fn(name: *const u8, name_len: usize) -> u32,
    pub state: extern "C" fn(index: u32) -> *const PlayerState,
}

impl BehaviorsApi {
    pub(super) const TABLE: Self = Self {
        size: size_of::<Self>() as u32,
        register_class: register_class_impl,
        class: class_impl,
        register_state: register_state_impl,
        state_index: state_index_impl,
        state: state_impl,
    };

    pub fn register_class(&self, class: &'static BehaviorClass) -> bool {
        (self.register_class)(class)
    }

    pub fn class(&self, name: &str) -> Option<&'static BehaviorClass> {
        unsafe { checked_sized_ref((self.class)(name.as_ptr(), name.len())) }
    }

    pub fn register_state(&self, state: &'static PlayerState) -> bool {
        (self.register_state)(state)
    }

    pub fn state_index(&self, name: &str) -> Option<u32> {
        let index = (self.state_index)(name.as_ptr(), name.len());
        (index != u32::MAX).then_some(index)
    }

    pub fn state(&self, index: u32) -> Option<&'static PlayerState> {
        unsafe { checked_sized_ref((self.state)(index)) }
    }
}

extern "C" fn register_class_impl(class: *const BehaviorClass) -> bool {
    catch_unwind(AssertUnwindSafe(|| {
        unsafe { checked_sized_ref(class) }
            .is_some_and(|class| shared_state().behaviors.register_class(class))
    }))
    .unwrap_or(false)
}

extern "C" fn class_impl(name: *const u8, name_len: usize) -> *const BehaviorClass {
    catch_unwind(AssertUnwindSafe(|| {
        let Some(name) = (unsafe { arg(name, name_len) }) else {
            return null();
        };
        shared_state()
            .behaviors
            .class(name)
            .map_or(null(), |class| class)
    }))
    .unwrap_or(null())
}

extern "C" fn register_state_impl(state: *const PlayerState) -> bool {
    catch_unwind(AssertUnwindSafe(|| {
        unsafe { checked_sized_ref(state) }
            .is_some_and(|state| shared_state().behaviors.register_state(state))
    }))
    .unwrap_or(false)
}

extern "C" fn state_index_impl(name: *const u8, name_len: usize) -> u32 {
    catch_unwind(AssertUnwindSafe(|| {
        let Some(name) = (unsafe { arg(name, name_len) }) else {
            return u32::MAX;
        };
        shared_state()
            .behaviors
            .state_index(name)
            .and_then(|index| u32::try_from(index).ok())
            .unwrap_or(u32::MAX)
    }))
    .unwrap_or(u32::MAX)
}

extern "C" fn state_impl(index: u32) -> *const PlayerState {
    catch_unwind(AssertUnwindSafe(|| {
        shared_state()
            .behaviors
            .state(index as usize)
            .map_or(null(), |state| state)
    }))
    .unwrap_or(null())
}
