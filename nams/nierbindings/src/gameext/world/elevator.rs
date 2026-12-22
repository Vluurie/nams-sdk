//! Loop elevator manager views and switch controls.
#![deny(unsafe_op_in_unsafe_fn)]

use std::marker::PhantomData;
use std::ptr::NonNull;

use crate::bindings::Hw::LoopElevatorManager;
use crate::bindings::cModel::Behavior::BehaviorBa::{Ba0011, Ba0210, BehaviorTowerElevator};
use crate::bindings::cModel::Entity::EntityHandle;
use crate::bindings::hap::{ElevatorAction, Puid};
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    LoopElevatorManager_Lock, LoopElevatorManager_PressInsideSwitchFloor0,
    LoopElevatorManager_PressInsideSwitchFloor1, LoopElevatorManager_PressOutsideSwitchFloor0,
    LoopElevatorManager_PressOutsideSwitchFloor1, LoopElevatorManager_StartTowerAscent,
    LoopElevatorManager_Unlock, LoopElevatorManager_WarpBuddy, hap_ElevatorAction_RequestFloor,
    hap_ElevatorAction_WarpCompanionToElevator,
};
use crate::bindings::{BOOL, GameGlobals};
use crate::gameext::threads::Scene;

const STATE_FLOOR0_OPEN: i32 = 2;
const STATE_FLOOR1_OPEN: i32 = 15;

/// Floor index on a two-floor loop elevator.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoopElevatorFloor {
    Floor0 = 0,
    Floor1 = 1,
}

impl LoopElevatorFloor {
    /// Converts a `0` or `1` floor index into a typed floor.
    pub const fn from_index(index: i32) -> Option<Self> {
        match index {
            0 => Some(Self::Floor0),
            1 => Some(Self::Floor1),
            _ => None,
        }
    }

    /// Numeric floor index (`0` or `1`).
    pub const fn index(self) -> u8 {
        self as u8
    }
}

/// Outcome of requesting a loop elevator door switch through an entity handle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoopElevatorAccessOutcome {
    Triggered(LoopElevatorFloor),
    AlreadyOpen(LoopElevatorFloor),
    Locked,
    Busy,
    NotBound,
}

/// Read view of the active loop elevator manager, valid while the `Scene` token is borrowed.
#[derive(Clone, Copy)]
pub struct LoopElevatorRef<'t> {
    ptr: NonNull<LoopElevatorManager>,
    _token: PhantomData<(&'t (), *const ())>,
}

impl<'t> LoopElevatorRef<'t> {
    /// Returns a read view when a loop elevator cage is currently bound.
    pub fn get(_scene: &'t Scene<'_>) -> Option<Self> {
        // SAFETY: `GameGlobals::ptr()` points to initialized globals and `&Scene` prevents concurrent mutation.
        let ptr = NonNull::new(unsafe { (*GameGlobals::ptr()).g_LoopElevatorManager.as_ptr() })?;
        // SAFETY: `ptr` points to the live loop elevator manager for `'t`.
        let bound = unsafe { (*ptr.as_ptr()).cageHandle.handle != 0 };
        bound.then_some(Self {
            ptr,
            _token: PhantomData,
        })
    }

    /// Raw state machine value of the active loop elevator.
    pub fn state(self) -> i32 {
        // SAFETY: the manager lives for `'t`.
        unsafe { (*self.ptr.as_ptr()).state }
    }

    /// Identifier selecting the active loop elevator route.
    pub fn elevator_id(self) -> i32 {
        // SAFETY: the manager lives for `'t`.
        unsafe { (*self.ptr.as_ptr()).elevatorId }
    }

    /// Floor currently occupied by the cage, if valid.
    pub fn current_floor(self) -> Option<LoopElevatorFloor> {
        // SAFETY: the manager lives for `'t`.
        LoopElevatorFloor::from_index(unsafe { (*self.ptr.as_ptr()).currentFloor })
    }

    /// Whether both loop elevator doors are currently locked.
    pub fn is_locked(self) -> bool {
        // SAFETY: the manager lives for `'t`.
        unsafe { (*self.ptr.as_ptr()).locked }.get()
    }

    /// Whether the active trip is carrying the player inside the cage.
    pub fn is_player_riding(self) -> bool {
        // SAFETY: the manager lives for `'t`.
        unsafe { (*self.ptr.as_ptr()).playerRiding }.get()
    }

    /// Bound cage entity handle, if present.
    pub fn cage_handle(self) -> Option<EntityHandle> {
        // SAFETY: the manager lives for `'t`.
        let handle = unsafe { (*self.ptr.as_ptr()).cageHandle };
        (handle.handle != 0).then_some(handle)
    }

    /// Bound door entity handle for `floor`, if present.
    pub fn door_handle(self, floor: LoopElevatorFloor) -> Option<EntityHandle> {
        // SAFETY: the manager lives for `'t`.
        let handle = unsafe {
            match floor {
                LoopElevatorFloor::Floor0 => (*self.ptr.as_ptr()).door0Handle,
                LoopElevatorFloor::Floor1 => (*self.ptr.as_ptr()).door1Handle,
            }
        };
        (handle.handle != 0).then_some(handle)
    }

    /// Whether the door on `floor` (or either floor when `None`) is open.
    pub fn is_door_open(self, floor: Option<LoopElevatorFloor>) -> bool {
        let state = self.state();
        match floor {
            Some(LoopElevatorFloor::Floor0) => state == STATE_FLOOR0_OPEN,
            Some(LoopElevatorFloor::Floor1) => state == STATE_FLOOR1_OPEN,
            None => state == STATE_FLOOR0_OPEN || state == STATE_FLOOR1_OPEN,
        }
    }

    /// Floor associated with `handle` when it matches one of the bound doors.
    pub fn door_floor_for(self, handle: EntityHandle) -> Option<LoopElevatorFloor> {
        if handle.handle == 0 {
            return None;
        }
        if self.door_handle(LoopElevatorFloor::Floor0).map(|h| h.handle) == Some(handle.handle) {
            return Some(LoopElevatorFloor::Floor0);
        }
        if self.door_handle(LoopElevatorFloor::Floor1).map(|h| h.handle) == Some(handle.handle) {
            return Some(LoopElevatorFloor::Floor1);
        }
        None
    }
}

/// Write view of the active loop elevator manager, valid while the `Scene` token is borrowed exclusively.
pub struct LoopElevatorMut<'t> {
    inner: LoopElevatorRef<'t>,
}

impl<'t> LoopElevatorMut<'t> {
    /// Returns a write view when a loop elevator cage is currently bound.
    pub fn get(scene: &'t mut Scene<'_>) -> Option<Self> {
        LoopElevatorRef::get(&*scene).map(|inner| Self { inner })
    }

    /// A read view that cannot outlive this write view.
    pub fn as_ref(&self) -> LoopElevatorRef<'_> {
        self.inner
    }

    /// Triggers the outside call switch for `floor` when the elevator is unlocked and ready.
    #[allow(deprecated)]
    pub fn press_outside_switch(&mut self, floor: LoopElevatorFloor) -> bool {
        if self.inner.is_locked() {
            return false;
        }
        let before = self.inner.state();
        let ptr = self.inner.ptr.as_ptr();
        // SAFETY: `&mut Scene` guarantees exclusive scene-task access to the live manager.
        unsafe {
            match floor {
                LoopElevatorFloor::Floor0 => {
                    LoopElevatorManager_PressOutsideSwitchFloor0(ptr, BOOL::FALSE);
                }
                LoopElevatorFloor::Floor1 => {
                    LoopElevatorManager_PressOutsideSwitchFloor1(ptr, BOOL::FALSE);
                }
            }
        }
        if self.inner.state() == before {
            return false;
        }
        // SAFETY: `&mut Scene` guarantees exclusive scene-task access to the live manager.
        unsafe {
            (*ptr).buddyWarpTimer = 0.0;
            LoopElevatorManager_WarpBuddy(ptr, 0);
        }
        true
    }

    /// Triggers the inside departure switch for `floor` when the door is open there.
    #[allow(deprecated)]
    pub fn press_inside_switch(&mut self, floor: LoopElevatorFloor) -> bool {
        let before = self.inner.state();
        let ptr = self.inner.ptr.as_ptr();
        // SAFETY: `&mut Scene` guarantees exclusive scene-task access to the live manager.
        unsafe {
            match floor {
                LoopElevatorFloor::Floor0 => {
                    LoopElevatorManager_PressInsideSwitchFloor0(ptr, BOOL::FALSE);
                }
                LoopElevatorFloor::Floor1 => {
                    LoopElevatorManager_PressInsideSwitchFloor1(ptr, BOOL::FALSE);
                }
            }
        }
        self.inner.state() != before
    }

    /// Triggers the outside switch matching bound door `handle`.
    pub fn access_door(&mut self, handle: EntityHandle) -> LoopElevatorAccessOutcome {
        let Some(floor) = self.inner.door_floor_for(handle) else {
            return LoopElevatorAccessOutcome::NotBound;
        };
        if self.inner.is_locked() {
            return LoopElevatorAccessOutcome::Locked;
        }
        let open_state = match floor {
            LoopElevatorFloor::Floor0 => STATE_FLOOR0_OPEN,
            LoopElevatorFloor::Floor1 => STATE_FLOOR1_OPEN,
        };
        if self.inner.state() == open_state {
            return LoopElevatorAccessOutcome::AlreadyOpen(floor);
        }
        if self.press_outside_switch(floor) {
            LoopElevatorAccessOutcome::Triggered(floor)
        } else {
            LoopElevatorAccessOutcome::Busy
        }
    }

    /// Locks both bound doors of the active loop elevator.
    #[allow(deprecated)]
    pub fn lock(&mut self) {
        let ptr = self.inner.ptr.as_ptr();
        // SAFETY: `&mut Scene` guarantees exclusive scene-task access to the live manager.
        unsafe {
            let mut door0 = (*ptr).door0Handle;
            let mut door1 = (*ptr).door1Handle;
            LoopElevatorManager_Lock(ptr, &mut door0, &mut door1);
        }
    }

    /// Unlocks both bound doors of the active loop elevator.
    #[allow(deprecated)]
    pub fn unlock(&mut self) {
        let ptr = self.inner.ptr.as_ptr();
        // SAFETY: `&mut Scene` guarantees exclusive scene-task access to the live manager.
        unsafe {
            let mut door0 = (*ptr).door0Handle;
            let mut door1 = (*ptr).door1Handle;
            LoopElevatorManager_Unlock(ptr, &mut door0, &mut door1);
        }
    }

    /// Starts the tower ascent transition on the active loop elevator.
    #[allow(deprecated)]
    pub fn start_tower_ascent(&mut self) {
        // SAFETY: `&mut Scene` guarantees exclusive scene-task access to the live manager.
        unsafe { LoopElevatorManager_StartTowerAscent(self.inner.ptr.as_ptr()) };
    }
}

impl BehaviorTowerElevator {
    /// Persistent route identifier followed by this tower elevator.
    pub fn route_puid(&self) -> &Puid {
        &self.route_puid
    }

    /// Whether the elevator visual effect is enabled.
    pub fn is_effect_enabled(&self) -> bool {
        self.effect_enabled.get()
    }
}

impl Ba0011 {
    /// Current route traversal state index of this roller coaster.
    pub fn route_state(&self) -> i32 {
        self.route_state
    }

    /// Whether this roller coaster is currently in motion.
    pub fn is_moving(&self) -> bool {
        self.is_moving.get()
    }

    /// Travel speed of this roller coaster along its track route.
    pub fn move_speed(&self) -> f32 {
        self.move_speed
    }

    /// Persistent route identifier followed by this roller coaster.
    pub fn route_puid(&self) -> &Puid {
        &self.route_puid
    }

    /// Whether this roller coaster has been started.
    pub fn is_started(&self) -> bool {
        self.is_started.get()
    }

    /// Whether this roller coaster is currently in stop mode.
    pub fn is_stop_mode(&self) -> bool {
        self.is_stop_mode.get()
    }
}

impl Ba0210 {
    /// Whether this elevator is locked against activation.
    pub fn is_locked(&self) -> bool {
        self.is_locked.get() || self.locked.get()
    }

    /// Floor index currently occupied by this elevator cab.
    pub fn current_floor(&self) -> i32 {
        self.current_floor
    }

    /// Target floor index selected for this elevator cab.
    pub fn target_floor(&self) -> i32 {
        self.target_floor
    }

    /// Whether the player is currently standing inside this elevator cab.
    pub fn is_player_inside_cab(&self) -> bool {
        self.player_inside_cab.get()
    }

    /// Whether this elevator's unlocked state has been saved.
    pub fn is_opened_saved(&self) -> bool {
        self.is_opened_saved.get()
    }

    /// Configured delay duration before this elevator begins moving.
    pub fn move_delay_duration(&self) -> f32 {
        self.move_delay_duration
    }

    /// Remaining delay timer before this elevator begins moving.
    pub fn move_delay_timer(&self) -> f32 {
        self.move_delay_timer
    }
}

impl ElevatorAction {
    /// Requests this elevator action to move to `floor` over `arrive_time` seconds, with `is_ride` indicating an active passenger ride.
    #[allow(deprecated)]
    pub fn request_floor(&mut self, floor: i32, arrive_time: f32, is_ride: bool) {
        if !arrive_time.is_finite() {
            return;
        }
        // SAFETY: `self` is a live `ElevatorAction`, exclusively borrowed for the call.
        unsafe { hap_ElevatorAction_RequestFloor(self, floor, arrive_time.max(0.0), is_ride) };
    }

    /// Warps the active companion entity into this elevator action's cab.
    #[allow(deprecated)]
    pub fn warp_companion(&mut self) {
        // SAFETY: `self` is a live `ElevatorAction`, exclusively borrowed for the call.
        unsafe { hap_ElevatorAction_WarpCompanionToElevator(self) };
    }
}
