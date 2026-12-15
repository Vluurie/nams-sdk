use std::ffi::c_void;
use std::mem::{size_of, transmute};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::ptr::{null, read_unaligned};

use nierbindings::abi::Abi;
use nierbindings::bindings::app::Enums::AnimationState;
use nierbindings::bindings::cModel::Behavior::BAB::Pl0000::Pl0000;
use nierbindings::bindings::cModel::Entity::EntityHandle;
use nierbindings::gameext::threads::Lane;

use crate::plugin::plugin_name;

/// Outcome returned by a player state `pre_update` or `update` handler.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StateAction {
    /// This handler handled the frame; skip lower-priority handlers and the built-in step.
    Handled,
    /// Pass the frame to the next handler or the built-in step.
    RunOriginal,
    /// Return the player to the neutral state.
    GoNeutral,
    /// Transition the player to another state tuple.
    Transition {
        state: AnimationState,
        sub_state: u32,
        sub_sub_state: i32,
        variant: i32,
    },
}

impl StateAction {
    /// Transitions to `state` with zeroed sub-state parameters.
    pub const fn transition(state: AnimationState) -> Self {
        Self::Transition {
            state,
            sub_state: 0,
            sub_sub_state: 0,
            variant: 0,
        }
    }
}

/// C-ABI encoding of [`StateAction`].
#[doc(hidden)]
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Abi)]
pub struct RawStateAction {
    pub size: u32,
    pub kind: u32,
    pub state: u32,
    pub sub_state: u32,
    pub sub_sub_state: i32,
    pub variant: i32,
}

impl RawStateAction {
    pub const HANDLED: u32 = 0;
    pub const RUN_ORIGINAL: u32 = 1;
    pub const GO_NEUTRAL: u32 = 2;
    pub const TRANSITION: u32 = 3;

    pub const fn run_original() -> Self {
        Self {
            size: size_of::<Self>() as u32,
            kind: Self::RUN_ORIGINAL,
            state: 0,
            sub_state: 0,
            sub_sub_state: 0,
            variant: 0,
        }
    }

    fn from_action(action: StateAction) -> Self {
        match action {
            StateAction::Handled => Self {
                size: size_of::<Self>() as u32,
                kind: Self::HANDLED,
                state: 0,
                sub_state: 0,
                sub_sub_state: 0,
                variant: 0,
            },
            StateAction::RunOriginal => Self::run_original(),
            StateAction::GoNeutral => Self {
                size: size_of::<Self>() as u32,
                kind: Self::GO_NEUTRAL,
                state: 0,
                sub_state: 0,
                sub_sub_state: 0,
                variant: 0,
            },
            StateAction::Transition {
                state,
                sub_state,
                sub_sub_state,
                variant,
            } => Self {
                size: size_of::<Self>() as u32,
                kind: Self::TRANSITION,
                state: u32::from(state),
                sub_state,
                sub_sub_state,
                variant,
            },
        }
    }
}

/// Outcome returned by a player state transition interceptor.
#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Abi)]
pub enum TransitionAction {
    /// Proceed with the transition using the possibly updated [`StateTransition`] values.
    Allow = 0,
    /// Cancel the transition and keep the current state.
    Block = 1,
}

/// Mutable description of an upcoming player state transition.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Abi)]
pub struct StateTransition {
    pub size: u32,
    pub from_state: u32,
    pub to_state: u32,
    pub sub_state: u32,
    pub sub_sub_state: i32,
    pub variant: i32,
}

impl StateTransition {
    /// State the player is currently in.
    pub fn from(&self) -> AnimationState {
        // SAFETY: `AnimationState` is a transparent `u32` newtype holding built-in or custom ids.
        unsafe { AnimationState::new_unchecked(self.from_state) }
    }

    /// Target state requested for this transition.
    pub fn to(&self) -> AnimationState {
        // SAFETY: `AnimationState` is a transparent `u32` newtype holding built-in or custom ids.
        unsafe { AnimationState::new_unchecked(self.to_state) }
    }

    /// Redirects this transition to `state`.
    pub fn set_to(&mut self, state: AnimationState) {
        self.to_state = u32::from(state);
    }

    /// Replaces the full target state tuple.
    pub fn set(&mut self, state: AnimationState, sub_state: u32, sub_sub_state: i32, variant: i32) {
        self.to_state = u32::from(state);
        self.sub_state = sub_state;
        self.sub_sub_state = sub_sub_state;
        self.variant = variant;
    }
}

/// Notification delivered after `Pl0000::SetAnimationState` applies a state tuple.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Abi)]
pub struct AnimationStateEvent {
    pub size: u32,
    pub entity: EntityHandle,
    pub from_state: u32,
    pub to_state: u32,
    pub sub_state: u32,
    pub sub_sub_state: i32,
    pub variant: i32,
}

impl AnimationStateEvent {
    /// Entity handle of the player whose state was updated.
    pub fn entity(&self) -> EntityHandle {
        self.entity
    }

    /// State before this call.
    pub fn from(&self) -> AnimationState {
        // SAFETY: `AnimationState` is a transparent `u32` newtype holding built-in or custom ids.
        unsafe { AnimationState::new_unchecked(self.from_state) }
    }

    /// State after this call.
    pub fn to(&self) -> AnimationState {
        // SAFETY: `AnimationState` is a transparent `u32` newtype holding built-in or custom ids.
        unsafe { AnimationState::new_unchecked(self.to_state) }
    }

    /// Whether the state changed rather than re-entering the same state.
    pub fn state_changed(&self) -> bool {
        self.from_state != self.to_state
    }
}

/// Handler signature for `pre_update` and `update` steps.
pub type StateStepFn = fn(&mut Lane, &mut Pl0000) -> StateAction;
/// Handler signature for `on_enter` and `on_exit` edges.
pub type StateEdgeFn = fn(&mut Lane, &mut Pl0000, AnimationState);
/// Handler signature for global transition interception.
pub type StateTransitionFn = fn(&mut Lane, &mut Pl0000, &mut StateTransition) -> TransitionAction;
/// Handler signature for direct animation-state observation.
pub type AnimationStateFn = fn(&mut Lane, &mut Pl0000, &AnimationStateEvent);

/// Registration for overriding an existing `Pl0000` [`AnimationState`].
#[derive(Clone, Copy)]
pub struct StateOverride {
    pub state: AnimationState,
    pub priority: i32,
    pub pre_update: Option<StateStepFn>,
    pub on_enter: Option<StateEdgeFn>,
    pub update: Option<StateStepFn>,
    pub on_exit: Option<StateEdgeFn>,
}

impl StateOverride {
    /// Creates an empty override descriptor for `state` at priority `0`.
    pub const fn new(state: AnimationState) -> Self {
        Self {
            state,
            priority: 0,
            pre_update: None,
            on_enter: None,
            update: None,
            on_exit: None,
        }
    }

    /// Sets the override priority; higher values run first.
    pub const fn priority(mut self, priority: i32) -> Self {
        self.priority = priority;
        self
    }

    /// Sets the `pre_update` handler run before movement-state transition checks.
    pub const fn pre_update(mut self, handler: StateStepFn) -> Self {
        self.pre_update = Some(handler);
        self
    }

    /// Sets the `on_enter` handler run right after entering this state.
    pub const fn on_enter(mut self, handler: StateEdgeFn) -> Self {
        self.on_enter = Some(handler);
        self
    }

    /// Sets the `update` handler run in place of this state's movement step.
    pub const fn update(mut self, handler: StateStepFn) -> Self {
        self.update = Some(handler);
        self
    }

    /// Sets the `on_exit` handler run right before leaving this state.
    pub const fn on_exit(mut self, handler: StateEdgeFn) -> Self {
        self.on_exit = Some(handler);
        self
    }
}

/// Registration for a custom `Pl0000` state with full lifecycle callbacks.
#[derive(Clone, Copy)]
pub struct CustomPlayerState {
    pub name: &'static str,
    pub pre_update: Option<StateStepFn>,
    pub on_enter: Option<StateEdgeFn>,
    pub update: StateStepFn,
    pub on_exit: Option<StateEdgeFn>,
}

impl CustomPlayerState {
    /// Creates a custom state descriptor with `name` and per-frame `update` handler.
    pub const fn new(name: &'static str, update: StateStepFn) -> Self {
        Self {
            name,
            pre_update: None,
            on_enter: None,
            update,
            on_exit: None,
        }
    }

    /// Sets the `pre_update` handler for this custom state.
    pub const fn pre_update(mut self, handler: StateStepFn) -> Self {
        self.pre_update = Some(handler);
        self
    }

    /// Sets the `on_enter` handler for this custom state.
    pub const fn on_enter(mut self, handler: StateEdgeFn) -> Self {
        self.on_enter = Some(handler);
        self
    }

    /// Sets the `on_exit` handler for this custom state.
    pub const fn on_exit(mut self, handler: StateEdgeFn) -> Self {
        self.on_exit = Some(handler);
        self
    }
}

#[doc(hidden)]
pub type RawStepTrampoline = extern "C" fn(*mut Pl0000, *const c_void, *mut RawStateAction);
#[doc(hidden)]
pub type RawEdgeTrampoline = extern "C" fn(*mut Pl0000, u32, *const c_void);
#[doc(hidden)]
pub type RawTransitionTrampoline =
    extern "C" fn(*mut Pl0000, *mut StateTransition, *const c_void) -> u32;
#[doc(hidden)]
pub type RawObserverTrampoline =
    extern "C" fn(*mut Pl0000, *const AnimationStateEvent, *const c_void);

#[doc(hidden)]
#[repr(C)]
#[derive(Clone, Copy, Abi)]
pub struct PlayerStateOverrideDesc {
    pub size: u32,
    pub state: u32,
    pub priority: i32,
    pub plugin_name: *const u8,
    pub plugin_name_len: usize,
    pub pre_update_fn: *const c_void,
    pub on_enter_fn: *const c_void,
    pub update_fn: *const c_void,
    pub on_exit_fn: *const c_void,
    pub run_step: RawStepTrampoline,
    pub run_edge: RawEdgeTrampoline,
}

#[doc(hidden)]
#[repr(C)]
#[derive(Clone, Copy, Abi)]
pub struct CustomPlayerStateDesc {
    pub size: u32,
    pub name: *const u8,
    pub name_len: usize,
    pub plugin_name: *const u8,
    pub plugin_name_len: usize,
    pub pre_update_fn: *const c_void,
    pub on_enter_fn: *const c_void,
    pub update_fn: *const c_void,
    pub on_exit_fn: *const c_void,
    pub run_step: RawStepTrampoline,
    pub run_edge: RawEdgeTrampoline,
}

#[doc(hidden)]
#[repr(C)]
#[derive(Clone, Copy, Abi)]
pub struct TransitionInterceptorDesc {
    pub size: u32,
    pub priority: i32,
    pub plugin_name: *const u8,
    pub plugin_name_len: usize,
    pub handler_fn: *const c_void,
    pub run_transition: RawTransitionTrampoline,
}

#[doc(hidden)]
#[repr(C)]
#[derive(Clone, Copy, Abi)]
pub struct AnimationStateObserverDesc {
    pub size: u32,
    pub plugin_name: *const u8,
    pub plugin_name_len: usize,
    pub handler_fn: *const c_void,
    pub run_observer: RawObserverTrampoline,
}

/// Service for overriding `Pl0000` animation states, registering custom states, and observing state changes.
#[repr(C)]
#[derive(Clone, Abi)]
pub struct PlayerStatesApi {
    #[doc(hidden)]
    pub size: u32,
    #[doc(hidden)]
    pub register_override_fn: extern "C" fn(*const PlayerStateOverrideDesc) -> bool,
    #[doc(hidden)]
    pub register_custom_state_fn: extern "C" fn(*const CustomPlayerStateDesc) -> u32,
    #[doc(hidden)]
    pub register_transition_fn: extern "C" fn(*const TransitionInterceptorDesc) -> bool,
    #[doc(hidden)]
    pub register_observer_fn: extern "C" fn(*const AnimationStateObserverDesc) -> bool,
}

impl PlayerStatesApi {
    /// Registers an in-place override for a built-in `Pl0000` animation state; call during `on_init`.
    pub fn override_state(&self, entry: StateOverride) -> bool {
        let plugin = plugin_name();
        let desc = PlayerStateOverrideDesc {
            size: size_of::<PlayerStateOverrideDesc>() as u32,
            state: u32::from(entry.state),
            priority: entry.priority,
            plugin_name: plugin.as_ptr(),
            plugin_name_len: plugin.len(),
            pre_update_fn: entry.pre_update.map_or(null(), |f| f as *const c_void),
            on_enter_fn: entry.on_enter.map_or(null(), |f| f as *const c_void),
            update_fn: entry.update.map_or(null(), |f| f as *const c_void),
            on_exit_fn: entry.on_exit.map_or(null(), |f| f as *const c_void),
            run_step,
            run_edge,
        };
        (self.register_override_fn)(&desc)
    }

    /// Registers a new custom `Pl0000` state and returns its assigned [`AnimationState`] id; call during `on_init`.
    pub fn register_custom_state(&self, entry: CustomPlayerState) -> Option<AnimationState> {
        let plugin = plugin_name();
        let desc = CustomPlayerStateDesc {
            size: size_of::<CustomPlayerStateDesc>() as u32,
            name: entry.name.as_ptr(),
            name_len: entry.name.len(),
            plugin_name: plugin.as_ptr(),
            plugin_name_len: plugin.len(),
            pre_update_fn: entry.pre_update.map_or(null(), |f| f as *const c_void),
            on_enter_fn: entry.on_enter.map_or(null(), |f| f as *const c_void),
            update_fn: entry.update as *const c_void,
            on_exit_fn: entry.on_exit.map_or(null(), |f| f as *const c_void),
            run_step,
            run_edge,
        };
        let raw = (self.register_custom_state_fn)(&desc);
        // SAFETY: `AnimationState` is a transparent `u32` newtype holding built-in or custom ids.
        (raw != 0).then(|| unsafe { AnimationState::new_unchecked(raw) })
    }

    /// Registers a global transition interceptor run before `Pl0000::SetAnimationState`; call during `on_init`.
    pub fn on_transition(&self, priority: i32, handler: StateTransitionFn) -> bool {
        let plugin = plugin_name();
        let desc = TransitionInterceptorDesc {
            size: size_of::<TransitionInterceptorDesc>() as u32,
            priority,
            plugin_name: plugin.as_ptr(),
            plugin_name_len: plugin.len(),
            handler_fn: handler as *const c_void,
            run_transition,
        };
        (self.register_transition_fn)(&desc)
    }

    /// Registers an observer run right after `Pl0000::SetAnimationState` applies a state.
    pub fn on_animation_state(&self, handler: AnimationStateFn) -> bool {
        let plugin = plugin_name();
        let desc = AnimationStateObserverDesc {
            size: size_of::<AnimationStateObserverDesc>() as u32,
            plugin_name: plugin.as_ptr(),
            plugin_name_len: plugin.len(),
            handler_fn: handler as *const c_void,
            run_observer,
        };
        (self.register_observer_fn)(&desc)
    }
}

extern "C" fn run_step(pl: *mut Pl0000, handler: *const c_void, out: *mut RawStateAction) {
    if out.is_null() {
        return;
    }
    let result = catch_unwind(AssertUnwindSafe(|| {
        if handler.is_null() {
            return RawStateAction::run_original();
        }
        // SAFETY: host passes a live `Pl0000` pointer on a gameplay lane.
        let Some(pl) = (unsafe { pl.as_mut() }) else {
            return RawStateAction::run_original();
        };
        // SAFETY: `handler` was created from a `StateStepFn` in this plugin image.
        let func: StateStepFn = unsafe { transmute(handler) };
        // SAFETY: player movement hooks run inside the gameplay lane phase.
        let action = unsafe { Lane::with(|lane| func(lane, pl)) };
        RawStateAction::from_action(action)
    }))
    .unwrap_or_else(|_| RawStateAction::run_original());
    // SAFETY: `out` is a non-null writable `RawStateAction` provided by the host.
    unsafe { out.write(result) };
}

extern "C" fn run_edge(pl: *mut Pl0000, other_state: u32, handler: *const c_void) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        if handler.is_null() {
            return;
        }
        // SAFETY: host passes a live `Pl0000` pointer during `SetAnimationState`.
        let Some(pl) = (unsafe { pl.as_mut() }) else {
            return;
        };
        // SAFETY: `handler` was created from a `StateEdgeFn` in this plugin image.
        let func: StateEdgeFn = unsafe { transmute(handler) };
        // SAFETY: `AnimationState` is a transparent `u32` newtype holding built-in or custom ids.
        let other = unsafe { AnimationState::new_unchecked(other_state) };
        // SAFETY: `SetAnimationState` runs on the gameplay lane or scene thread.
        unsafe { Lane::with(|lane| func(lane, pl, other)) };
    }));
}

extern "C" fn run_transition(
    pl: *mut Pl0000,
    req: *mut StateTransition,
    handler: *const c_void,
) -> u32 {
    catch_unwind(AssertUnwindSafe(|| {
        if handler.is_null() || req.is_null() {
            return TransitionAction::Allow as u32;
        }
        // SAFETY: `req` starts with its leading `size` field.
        let reported = unsafe { read_unaligned(req.cast::<u32>()) } as usize;
        if reported < size_of::<StateTransition>() {
            return TransitionAction::Allow as u32;
        }
        // SAFETY: host passes live `Pl0000` and `StateTransition` pointers.
        let (Some(pl), Some(req)) = (unsafe { pl.as_mut() }, unsafe { req.as_mut() }) else {
            return TransitionAction::Allow as u32;
        };
        // SAFETY: `handler` was created from a `StateTransitionFn` in this plugin image.
        let func: StateTransitionFn = unsafe { transmute(handler) };
        // SAFETY: `SetAnimationState` runs on the gameplay lane or scene thread.
        unsafe { Lane::with(|lane| func(lane, pl, req) as u32) }
    }))
    .unwrap_or(TransitionAction::Allow as u32)
}

extern "C" fn run_observer(
    pl: *mut Pl0000,
    event: *const AnimationStateEvent,
    handler: *const c_void,
) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        if handler.is_null() || event.is_null() {
            return;
        }
        // SAFETY: `event` starts with its leading `size` field.
        let reported = unsafe { read_unaligned(event.cast::<u32>()) } as usize;
        if reported < size_of::<AnimationStateEvent>() {
            return;
        }
        // SAFETY: host passes live `Pl0000` and `AnimationStateEvent` pointers.
        let (Some(pl), Some(event)) = (unsafe { pl.as_mut() }, unsafe { event.as_ref() }) else {
            return;
        };
        // SAFETY: `handler` was created from an `AnimationStateFn` in this plugin image.
        let func: AnimationStateFn = unsafe { transmute(handler) };
        // SAFETY: `SetAnimationState` runs on the gameplay lane or scene thread.
        unsafe { Lane::with(|lane| func(lane, pl, event)) };
    }));
}
