use std::mem::size_of;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::ptr::{self, null};
use std::sync::RwLock;

use crate::abi::Abi;
use crate::bindings::Hw::ActEventType;
use crate::gameext::act_event::CustomActEvent;

use super::{checked_sized_ref, shared_state};

/// The act events every image registers, each kept for the whole process.
pub struct ActEvents {
    events: RwLock<Vec<&'static CustomActEvent>>,
}

impl ActEvents {
    pub(super) const fn new() -> Self {
        Self {
            events: RwLock::new(Vec::new()),
        }
    }

    pub fn register(&self, event: &'static CustomActEvent) -> bool {
        let Ok(mut known) = self.events.write() else {
            return false;
        };
        if let Some(existing) = known.iter().find(|k| k.event_type == event.event_type) {
            return ptr::eq(*existing, event);
        }
        known.push(event);
        true
    }

    pub fn get(&self, event_type: ActEventType) -> Option<&'static CustomActEvent> {
        let known = self.events.read().ok()?;
        known.iter().copied().find(|e| e.event_type == event_type)
    }
}

/// C view of [`ActEvents`]; the lookup returns null when nothing is registered.
#[repr(C)]
#[derive(Abi)]
pub struct ActEventsApi {
    pub size: u32,
    pub register: extern "C" fn(*const CustomActEvent) -> bool,
    pub get: extern "C" fn(ActEventType) -> *const CustomActEvent,
}

impl ActEventsApi {
    pub(super) const TABLE: Self = Self {
        size: size_of::<Self>() as u32,
        register: register_impl,
        get: get_impl,
    };

    pub fn register(&self, event: &'static CustomActEvent) -> bool {
        (self.register)(event)
    }

    pub fn get(&self, event_type: ActEventType) -> Option<&'static CustomActEvent> {
        unsafe { checked_sized_ref((self.get)(event_type)) }
    }
}

extern "C" fn register_impl(event: *const CustomActEvent) -> bool {
    catch_unwind(AssertUnwindSafe(|| {
        unsafe { checked_sized_ref(event) }
            .is_some_and(|event| shared_state().act_events.register(event))
    }))
    .unwrap_or(false)
}

extern "C" fn get_impl(event_type: ActEventType) -> *const CustomActEvent {
    catch_unwind(AssertUnwindSafe(|| {
        shared_state()
            .act_events
            .get(event_type)
            .map_or(null(), |event| event)
    }))
    .unwrap_or(null())
}
