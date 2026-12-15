//! The flight unit manager and the flight-unit state a character holds.

#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

use std::marker::PhantomData;
use std::ptr::{NonNull, null_mut};

use crate::bindings::Hw::cVec3;
use crate::bindings::cModel::Behavior::BAB::{BehaviorFlightUnit, Pl0000::Pl0000};
use crate::bindings::cModel::FlightUnitManagerImplement;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    FlightUnitManagerImplement_vCountUnitsInRange,
    FlightUnitManagerImplement_vGetNearestFlightUnit, Pl0000_TryGetOnFlightUnit,
};
use crate::game_globals;
use crate::gameext::threads::Scene;

/// Read view of the flight unit manager, valid while the scene token is borrowed.
#[derive(Clone, Copy)]
pub struct FlightUnitManagerRef<'t> {
    ptr: NonNull<FlightUnitManagerImplement>,
    _token: PhantomData<&'t ()>,
}

impl<'t> FlightUnitManagerRef<'t> {
    /// Borrows the flight unit manager on the scene thread; `None` before the scene allocates its managers, after scene cleanup, or when its allocation failed.
    pub fn of(_scene: &'t Scene<'_>) -> Option<Self> {
        Some(Self {
            ptr: NonNull::new(*game_globals().g_FlightUnitManager)?,
            _token: PhantomData,
        })
    }

    fn mgr(self) -> &'t FlightUnitManagerImplement {
        // SAFETY: `&Scene` keeps every writer of the manager out for `'t`.
        unsafe { self.ptr.as_ref() }
    }

    /// Flight units registered in the scene; a dead unit stays registered until the next per-frame prune and is skipped here.
    pub fn flight_units(self) -> impl Iterator<Item = &'t BehaviorFlightUnit> {
        self.mgr()
            .flight_units
            .as_slice()
            .iter()
            .filter_map(|handle| handle.get_behavior::<BehaviorFlightUnit>())
    }

    /// Closest registered unit to the world position `origin`, skipping `exclude` and units without object flag bit 1, 2 or 3; `None` when none lies within about 9999 world units.
    #[allow(deprecated)]
    pub fn nearest_flight_unit(
        self,
        mut origin: cVec3,
        exclude: Option<&BehaviorFlightUnit>,
    ) -> Option<&'t BehaviorFlightUnit> {
        let exclude = exclude.map_or(null_mut(), |unit| (&raw const *unit).cast_mut());
        // SAFETY: `&Scene` keeps writers of the manager and its units out; the search only reads.
        unsafe {
            FlightUnitManagerImplement_vGetNearestFlightUnit(
                self.ptr.as_ptr(),
                &mut origin,
                exclude,
            )
            .as_ref()
        }
    }

    /// Number of live registered flight units within `radius` world units of `origin`; 0 when an input is non-finite or negative.
    #[allow(deprecated)]
    pub fn count_in_range(self, mut origin: cVec3, radius: f32) -> u32 {
        if !(origin.is_finite() && radius.is_finite() && radius >= 0.0) {
            return 0;
        }
        // SAFETY: `&Scene` prevents concurrent flight-unit list mutation and `self` proves the manager is non-null.
        let count = unsafe {
            FlightUnitManagerImplement_vCountUnitsInRange(self.ptr.as_ptr(), &mut origin, radius)
        };
        u32::try_from(count).unwrap_or(0)
    }
}

impl Pl0000 {
    /// Whether the character is in flight-unit mode, set only when a flight unit is spawned onto it and cleared when that mode ends or on continue; holding a flight unit does not imply it.
    pub fn in_flight_unit_mode(&self) -> bool {
        self.m_bFlightUnitMode.get()
    }

    /// Flight unit the character is about to board: the one in reach of the played character, or the unit assigned to a buddy to board.
    pub fn get_on_flight_unit(&self) -> Option<&BehaviorFlightUnit> {
        self.m_hGetOnFlightUnit.get_behavior::<BehaviorFlightUnit>()
    }

    /// Seconds the get-on flight unit stays in reach: refreshed to 0.2 while an active unit is within 4 world units of the played character, counted down by the time scale, and dropped at zero.
    pub fn get_on_flight_unit_remaining(&self) -> f32 {
        self.m_fGetOnFlightUnitTimer
    }

    /// Starts boarding the get-on flight unit and clears the input buffers, true on success; among other checks it needs player control, a running reach timer, the character within 2 world units of the boarding point and a buffered interact, and the flight unit tick runs the same checks for the played character.
    #[allow(deprecated)]
    pub fn try_get_on_flight_unit(&mut self) -> bool {
        // SAFETY: `self` is a live `Pl0000`.
        unsafe { Pl0000_TryGetOnFlightUnit(self) }.get()
    }

    /// Whether a script phase event started flight-unit mode; it stays set after the mode ends another way, until the phase event ends it or the character continues.
    pub fn flight_unit_from_phase_event(&self) -> bool {
        self.m_bPhaseEventFlightUnit.get()
    }

    /// Whether the scripted flight-unit damage effect plays its spark and error sound loops; cleared only once the front shooting section is over or the character continues.
    pub fn flight_unit_damage_effect_active(&self) -> bool {
        self.m_bFlightUnitDmgEffectActive.get()
    }
}
