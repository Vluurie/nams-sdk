//! Signals: the events a script waits for with `event_trigger`, and a `ConditionBlock` with a
//! signal condition. A signal is a name (hashed like `makeKey`) sent to a puid: an entity
//! layout, an action, or the global group. It lasts one frame: whatever is sent during a frame can
//! be picked up in the next one and is gone after that, where a scene state stays until it is
//! removed.

use std::mem::{swap, zeroed};

use windows::Win32::System::Threading::{EnterCriticalSection, LeaveCriticalSection};

use crate::bindings::funcgen::Funcs::{
    hap_Signal_arr_free, hap_SignalManager_has_signal, hap_SignalManager_signal,
};
use crate::bindings::hap::{Puid, Signal, SignalManager, State};
use crate::game_globals;
use crate::gameext::scenestate::crc32;

/// The HAP system's signal manager, which holds the queue sent signals go into and the current list a flush moves them to.
pub fn signal_manager() -> &'static mut SignalManager {
    &mut game_globals().g_HAP_SYSTEM.signal_manager
}

/// A signal's name, hashed once; a `const` of it hashes at compile time.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SignalName(pub(crate) u32);

impl SignalName {
    /// The signal name `name` as its crc32, the key a signal is sent and matched by; in a `const` it is computed at compile time.
    pub const fn new(name: &str) -> Self {
        Self(crc32(name))
    }
}

impl From<&str> for SignalName {
    fn from(name: &str) -> Self {
        Self::new(name)
    }
}

impl Signal {
    /// The signal called `name` for `target`, with value 0.
    pub fn new(target: &Puid, name: impl Into<SignalName>) -> Self {
        let mut signal: Signal = unsafe { zeroed() };
        signal.puid.mixin = target.mixin;
        signal.puid.id = target.id;
        signal.puid.parent_id = target.parent_id;
        signal.state = State::from_crc(name.into().0);
        signal.state.state_value = 0;
        signal
    }

    /// This signal with `value` as its value instead of 0.
    pub fn with_value(mut self, value: i32) -> Self {
        self.state.state_value = value;
        self
    }

    /// Queues the signal unless an identical one is already pending; `true` when it was added.
    pub fn send(&mut self) -> bool {
        signal_manager().try_add_signal(self)
    }

    /// Whether an identical signal is pending right now.
    pub fn is_pending(&mut self) -> bool {
        signal_manager().has_signal(self)
    }
}

impl SignalManager {
    /// Whether the current signals, the list `current` returns, hold one with the same target, name and value as `signal`; a signal just sent is found only after a flush moved it there.
    pub fn has_signal(&mut self, signal: &mut Signal) -> bool {
        unsafe { hap_SignalManager_has_signal(self, signal) }
    }

    /// Raises `state` for `puid` right away.
    pub fn signal(&mut self, puid: &mut Puid, state: &mut State) -> bool {
        unsafe { hap_SignalManager_signal(self, puid, state) }
    }

    /// The signals of this frame, the list `has_signal` searches: the ones sent before the last
    /// flush.
    pub fn current(&self) -> &[Signal] {
        // SAFETY: `signals_pending` points at one of the manager's two signal arrays.
        unsafe { self.signals_pending.as_ref() }.map_or(&[], |signals| signals.as_slice())
    }

    /// Makes the pending signals current and frees the ones that were current last frame.
    pub fn flush_pending(&mut self) {
        unsafe {
            EnterCriticalSection(&mut self.crit);
            swap(&mut self.signals, &mut self.signals_pending);
            hap_Signal_arr_free(&mut **self.signals);
            LeaveCriticalSection(&mut self.crit);
            hap_Signal_arr_free(&mut *self.signals_dyn);
        }
    }
}

impl Puid {
    /// Sends the named signal to this puid.
    pub fn signal(&self, name: impl Into<SignalName>) -> bool {
        Signal::new(self, name).send()
    }

    /// Raises the named signal for this puid right away instead of queuing it for the next frame.
    pub fn signal_now(&self, name: impl Into<SignalName>) -> bool {
        let mut puid = self.clone();
        let mut state = State::from_crc(name.into().0);
        state.state_value = 0;
        signal_manager().signal(&mut puid, &mut state)
    }
}
