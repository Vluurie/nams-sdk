//! Act events: how an object makes the player react.
//!
//! An object that needs the player to react cannot change the player from its own lane. It queues
//! an act event, a request such as a knock-back, a catch or a talk, and the act event manager collects
//! the requests of a frame. Its tick then runs one of them at most, the lowest type queued, and
//! when several objects queued that type, the one nearest the player wins. While a cutscene or a
//! caption runs, nothing runs. Event types of our own go through the same queue, and their
//! handlers run right after the tick, on the main thread.

use std::mem::size_of;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::ptr::{from_ref, null_mut, read_unaligned};

use crate::abi::Abi;
use crate::bindings::Hw::{ActEvent, ActEventManager, ActEventType, cVec3};
use crate::bindings::cModel::Behavior::{Behavior, Entity};
use crate::bindings::cModel::Entity::EntityHandle;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    ActEventManager_IgnoreCategories, ActEventManager_IsCategoryIgnored, ActEventManager_PushEvent,
    ActEventManager_PushEventAt,
};
use crate::bindings::lib::Game::STA_FLAGS_BITS_0;
use crate::game_globals;
use crate::shared_state::registry;

/// The types the act event manager's own tick handles.
const VANILLA_TYPES: [u32; 24] = [
    0, 1, 2, 3, 4, 5, 6, 7, 10, 11, 12, 13, 14, 20, 21, 30, 40, 41, 42, 50, 51, 60, 61, 62,
];

/// An act event type of a plugin's own.
///
/// The type's number is its priority: the tick runs the lowest type it considers, while a
/// scripted player state or a menu suppresses act events only types below 9 are considered, and
/// the number divided by 10 is the category the manager can switch off. 8 is the one number below
/// 9 no vanilla type uses.
#[repr(C)]
#[derive(Abi)]
pub struct CustomActEvent {
    pub size: u32,
    pub event_type: ActEventType,
    start: fn(EntityHandle),
    run: extern "C" fn(*const CustomActEvent, EntityHandle),
}

inventory::collect!(CustomActEvent);

impl CustomActEvent {
    /// `start` runs with the object that queued the event when the tick picks it. In a `const`, a
    /// vanilla type's number or one outside `0..320` fails the build; at run time it panics.
    pub const fn new(event_type: u32, start: fn(EntityHandle)) -> Self {
        assert!(event_type < 320, "an act event type is below 320");
        let mut i = 0;
        while i < VANILLA_TYPES.len() {
            assert!(VANILLA_TYPES[i] != event_type, "a vanilla act event type");
            i += 1;
        }
        Self {
            size: size_of::<Self>() as u32,
            event_type: unsafe { ActEventType::from_repr(event_type) },
            start,
            run: run_event,
        }
    }

    /// Queues this event with `source` as the object that wants the player to react; `false`
    /// when `source` is gone, or another image published a different event under this number.
    pub fn push(&self, source: EntityHandle) -> bool {
        let ours = custom_act_event(self.event_type)
            .is_some_and(|published| published.start as usize == self.start as usize);
        let Some(entity) = source.get_entity_mut().filter(|_| ours) else {
            return false;
        };
        act_event_manager().push_event(self.event_type, entity);
        true
    }

    /// Starts this event's action for `source`.
    pub fn start(&'static self, source: EntityHandle) {
        (self.run)(self, source);
    }
}

extern "C" fn run_event(event: *const CustomActEvent, source: EntityHandle) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        if event.is_null() || !event.is_aligned() {
            return;
        }
        // SAFETY: `event` is non-null and aligned; checking its leading `size` field verifies
        // at least `size_of::<CustomActEvent>()` bytes before forming a reference.
        if (unsafe { read_unaligned(event.cast::<u32>()) } as usize) < size_of::<CustomActEvent>() {
            return;
        }
        if let Some(event) = unsafe { event.as_ref() } {
            (event.start)(source);
        }
    }));
}

/// Publishes every [`CustomActEvent`] submitted in this image (NAMS or a plugin) to the shared registry and returns the types it refused, those another event already holds.
pub fn publish_act_events() -> Vec<ActEventType> {
    inventory::iter::<CustomActEvent>()
        .filter(|event| !registry().act_events.register(event))
        .map(|event| event.event_type)
        .collect()
}

/// The custom act event published under `event_type`, from whichever image published it; `None` when none is.
pub fn custom_act_event(event_type: ActEventType) -> Option<&'static CustomActEvent> {
    registry().act_events.get(event_type)
}

/// The act event manager, the one global queue act events go through.
pub fn act_event_manager() -> &'static mut ActEventManager {
    &mut game_globals().ACT_EVENT_MANAGER
}

impl ActEventManager {
    /// Queues `event_type` from `source`; safe from the behavior lanes, the manager locks.
    #[allow(deprecated)]
    pub fn push_event(&mut self, event_type: ActEventType, source: &mut Entity) {
        unsafe { ActEventManager_PushEvent(self, event_type, source, null_mut()) }
    }

    /// Queues `event_type` from `source` at world `position` and `rotation` with `event_param`.
    #[allow(deprecated)]
    pub fn push_event_at(
        &mut self,
        event_type: ActEventType,
        source: &mut Entity,
        mut position: cVec3,
        mut rotation: cVec3,
        event_param: u32,
    ) {
        unsafe {
            ActEventManager_PushEventAt(
                self,
                event_type,
                source,
                &mut position,
                &mut rotation,
                event_param,
            );
        }
    }

    /// Marks the act-event categories given by `category_bits` as ignored for the current frame.
    #[allow(deprecated)]
    pub fn ignore_categories(&mut self, category_bits: u32) {
        // SAFETY: `self` is a live `ActEventManager` and the callee locks its internal mutex.
        unsafe { ActEventManager_IgnoreCategories(self, category_bits) };
    }

    /// Whether act-event `category` (`0..32`) is ignored or all categories are suppressed.
    #[allow(deprecated)]
    pub fn is_category_ignored(&self, category: u32) -> bool {
        if category >= 32 {
            return self.suppressed != 0;
        }
        // SAFETY: `category < 32` keeps the bitmask read within `ignored_categories` and the callee only reads it.
        unsafe { ActEventManager_IsCategoryIgnored(from_ref(self).cast_mut(), category) != 0 }
    }

    /// The events queued since the last tick, in queue order.
    pub fn events(&self) -> impl Iterator<Item = &ActEvent> + '_ {
        let end = self.event_end;
        let mut node = self.first_event;
        std::iter::from_fn(move || {
            while !node.is_null() && node != end {
                let current = unsafe { &*node };
                node = current.next;
                if let Some(event) = unsafe { current.event.as_ref() } {
                    return Some(event);
                }
            }
            None
        })
    }

    /// Whether a cutscene event or a caption makes the tick drop every queued event.
    pub fn blocked() -> bool {
        let blocking = STA_FLAGS_BITS_0::STA_EVENT
            | STA_FLAGS_BITS_0::STA_SOFT_EVENT
            | STA_FLAGS_BITS_0::STA_CAPTION;
        (game_globals().g_GameFlagSets.STA_FLAGS_0 & blocking).any()
    }

    /// The lowest queued event type; the tick runs at most one event, always of the lowest type
    /// it looks at.
    pub fn lowest_type(&self) -> Option<ActEventType> {
        self.events()
            .map(|event| event.event_type)
            .min_by_key(|event_type| i32::from(*event_type))
    }

    /// The source the tick picks among the queued `event_type` events: a later one replaces the
    /// pick only when both main bones resolve and its bone is strictly nearer to `pos`.
    pub fn nearest_source(&self, event_type: ActEventType, pos: cVec3) -> Option<EntityHandle> {
        let mut sources = self
            .events()
            .filter(|event| event.event_type == event_type)
            .map(|event| event.source);
        let mut chosen = sources.next()?;
        for source in sources {
            if let (Some(new), Some(current)) =
                (bone_distance(source, pos), bone_distance(chosen, pos))
                && new < current
            {
                chosen = source;
            }
        }
        Some(chosen)
    }

    /// Whether this frame's tick looks at `event_type`: while suppressed only types below 9,
    /// otherwise types whose category (type / 10) is not ignored. Valid once the tick ran.
    pub fn considers(&self, event_type: ActEventType) -> bool {
        let event_type = i32::from(event_type);
        if self.suppressed != 0 {
            return event_type < 9;
        }
        let category = event_type / 10;
        (0..32).contains(&category)
            && self.ignored_categories & (0x8000_0000u32 >> category) == 0
    }
}

fn bone_distance(source: EntityHandle, pos: cVec3) -> Option<f32> {
    let bone = source
        .get_behavior_mut::<Behavior>()?
        .main_bone()
        .get_pos();
    Some((bone - pos).length())
}
