//! What every image shares with the host: the registries a plugin fills once and the queues it
//! hands changes to. Each image holds a [`SharedState`] of its own; the host's is the one
//! that counts, reached through the [`RegistryApi`] it hands to plugins through the sdk.

#![deny(unsafe_op_in_unsafe_fn)]

use std::ffi::CStr;
use std::mem::size_of;
use std::ptr::{null_mut, read_unaligned};
use std::slice::from_raw_parts;
use std::str::from_utf8;
use std::sync::Arc;
use std::sync::atomic::{AtomicPtr, Ordering};

use arc_swap::ArcSwapOption;

use crate::abi::Abi;

mod act_events;
mod behaviors;
mod effects;
mod ui;
mod values;

pub use act_events::{ActEvents, ActEventsApi};
pub use behaviors::{Behaviors, BehaviorsApi};
pub use effects::{EffectCommand, EffectState, EffectsApi, HangCommand, RawBytes};
pub use ui::{ModOverride, NamedUid, RuntimeText, UiApi, UiState};
pub use values::{Values, ValuesApi, flags};

pub const REGISTRY_VERSION: u32 = 1;

/// Reason [`adopt_registry`] rejected the host's [`RegistryApi`] or one of its sub-tables.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RegistryMismatchKind {
    Version,
    Size,
    NullPointer,
    MisalignedPointer,
}

/// Diagnostic identifying which registry table failed validation and why.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RegistryError {
    pub table: &'static CStr,
    pub kind: RegistryMismatchKind,
    pub expected: u32,
    pub actual: u32,
}

pub struct SharedState {
    pub values: Values,
    pub behaviors: Behaviors,
    pub act_events: ActEvents,
    pub effects: EffectState,
    pub ui: UiState,
}

impl SharedState {
    pub const fn new() -> Self {
        Self {
            values: Values::new(),
            behaviors: Behaviors::new(),
            act_events: ActEvents::new(),
            effects: EffectState::new(),
            ui: UiState::new(),
        }
    }
}

impl Default for SharedState {
    fn default() -> Self {
        Self::new()
    }
}

/// C view of the host's [`SharedState`]. Each sub-table sits behind a raw pointer and starts with
/// its own `size: u32` so it can append functions independently without shifting later fields.
#[repr(C)]
#[derive(Abi)]
pub struct RegistryApi {
    pub size: u32,
    pub version: u32,
    pub values: *const ValuesApi,
    pub behaviors: *const BehaviorsApi,
    pub act_events: *const ActEventsApi,
    pub effects: *const EffectsApi,
    pub ui: *const UiApi,
}

unsafe impl Send for RegistryApi {}
unsafe impl Sync for RegistryApi {}

/// Validated references to every sub-table of [`RegistryApi`].
pub struct ResolvedRegistry {
    pub values: &'static ValuesApi,
    pub behaviors: &'static BehaviorsApi,
    pub act_events: &'static ActEventsApi,
    pub effects: &'static EffectsApi,
    pub ui: &'static UiApi,
}

static LOCAL: SharedState = SharedState::new();
static ADOPTED_KEEP: ArcSwapOption<Vec<Arc<ResolvedRegistry>>> = ArcSwapOption::const_empty();
static ADOPTED_PTR: AtomicPtr<ResolvedRegistry> = AtomicPtr::new(null_mut());

static VALUES_API: ValuesApi = ValuesApi::TABLE;
static BEHAVIORS_API: BehaviorsApi = BehaviorsApi::TABLE;
static ACT_EVENTS_API: ActEventsApi = ActEventsApi::TABLE;
static EFFECTS_API: EffectsApi = EffectsApi::TABLE;
static UI_API: UiApi = UiApi::TABLE;

static LOCAL_RESOLVED: ResolvedRegistry = ResolvedRegistry {
    values: &VALUES_API,
    behaviors: &BEHAVIORS_API,
    act_events: &ACT_EVENTS_API,
    effects: &EFFECTS_API,
    ui: &UI_API,
};

static REGISTRY_API: RegistryApi = RegistryApi {
    size: size_of::<RegistryApi>() as u32,
    version: REGISTRY_VERSION,
    values: &VALUES_API,
    behaviors: &BEHAVIORS_API,
    act_events: &ACT_EVENTS_API,
    effects: &EFFECTS_API,
    ui: &UI_API,
};

pub(super) unsafe fn arg<'a>(ptr: *const u8, len: usize) -> Option<&'a str> {
    if len == 0 {
        return Some("");
    }
    if ptr.is_null() || len > isize::MAX as usize {
        return None;
    }
    from_utf8(unsafe { from_raw_parts(ptr, len) }).ok()
}

pub(super) unsafe fn checked_sized_ref<'a, T>(ptr: *const T) -> Option<&'a T> {
    // SAFETY: caller upholds `checked_table_ref` readability requirements for `ptr`.
    unsafe { checked_table_ref(ptr, c"") }.ok()
}

unsafe fn checked_table_ref<'a, T>(
    ptr: *const T,
    table: &'static CStr,
) -> Result<&'a T, RegistryError> {
    if ptr.is_null() {
        return Err(RegistryError {
            table,
            kind: RegistryMismatchKind::NullPointer,
            expected: size_of::<T>() as u32,
            actual: 0,
        });
    }
    if !ptr.is_aligned() {
        return Err(RegistryError {
            table,
            kind: RegistryMismatchKind::MisalignedPointer,
            expected: size_of::<T>() as u32,
            actual: 0,
        });
    }
    // SAFETY: caller guarantees non-null aligned `ptr` has a readable leading `u32` size field.
    let reported = unsafe { read_unaligned(ptr.cast::<u32>()) } as usize;
    if reported < size_of::<T>() {
        return Err(RegistryError {
            table,
            kind: RegistryMismatchKind::Size,
            expected: size_of::<T>() as u32,
            actual: reported as u32,
        });
    }
    // SAFETY: `reported >= size_of::<T>()` guarantees `ptr` points to a full `T`.
    Ok(unsafe { &*ptr })
}

/// This image's own table. The host hands it to plugins through the sdk.
pub fn registry_api() -> &'static RegistryApi {
    &REGISTRY_API
}

/// Validates and points this image at the host's table. Returns the failing table and mismatch
/// details when the version, size, or any sub-table pointer/size is incompatible.
pub fn adopt_registry(api: &'static RegistryApi) -> Result<(), RegistryError> {
    if api.version != REGISTRY_VERSION {
        return Err(RegistryError {
            table: c"RegistryApi",
            kind: RegistryMismatchKind::Version,
            expected: REGISTRY_VERSION,
            actual: api.version,
        });
    }
    if (api.size as usize) < size_of::<RegistryApi>() {
        return Err(RegistryError {
            table: c"RegistryApi",
            kind: RegistryMismatchKind::Size,
            expected: size_of::<RegistryApi>() as u32,
            actual: api.size,
        });
    }
    // SAFETY: `api` is a validated `'static` host `RegistryApi` table.
    let values = unsafe { checked_table_ref(api.values, c"RegistryApi.values")? };
    // SAFETY: `api` is a validated `'static` host `RegistryApi` table.
    let behaviors = unsafe { checked_table_ref(api.behaviors, c"RegistryApi.behaviors")? };
    // SAFETY: `api` is a validated `'static` host `RegistryApi` table.
    let act_events = unsafe { checked_table_ref(api.act_events, c"RegistryApi.act_events")? };
    // SAFETY: `api` is a validated `'static` host `RegistryApi` table.
    let effects = unsafe { checked_table_ref(api.effects, c"RegistryApi.effects")? };
    // SAFETY: `api` is a validated `'static` host `RegistryApi` table.
    let ui = unsafe { checked_table_ref(api.ui, c"RegistryApi.ui")? };
    let resolved = Arc::new(ResolvedRegistry {
        values,
        behaviors,
        act_events,
        effects,
        ui,
    });
    let ptr = Arc::as_ptr(&resolved).cast_mut();
    ADOPTED_KEEP.rcu(|current| {
        let mut list = current.as_deref().cloned().unwrap_or_default();
        list.push(Arc::clone(&resolved));
        Some(Arc::new(list))
    });
    ADOPTED_PTR.store(ptr, Ordering::Release);
    Ok(())
}

/// The adopted table, or this image's own until one is adopted.
pub fn registry() -> &'static ResolvedRegistry {
    let ptr = ADOPTED_PTR.load(Ordering::Acquire);
    if ptr.is_null() {
        &LOCAL_RESOLVED
    } else {
        // SAFETY: every non-null pointer stored in `ADOPTED_PTR` is kept alive in `ADOPTED_KEEP`
        // for the lifetime of the process and never mutated after publication.
        unsafe { &*ptr }
    }
}

/// This image's store. Only the host reads it directly, from the ticks that take the queues.
pub fn shared_state() -> &'static SharedState {
    &LOCAL
}
