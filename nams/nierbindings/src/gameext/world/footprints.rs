//! Read and write views of recorded player trail footprints.

#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

use std::marker::PhantomData;
use std::ptr::NonNull;

use crate::bindings::Hw::cVec3;
use crate::bindings::cModel::Behavior::BAB::PlayerFootPrint;
use crate::bindings::cModel::PlayerFootPrintManagerImplement;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::PlayerFootPrintManagerImplement_vClearFootprints;
use crate::game_globals;
use crate::gameext::threads::Scene;

/// Copy of one recorded player trail footprint.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FootPrintEntry {
    /// World position of the recorded trail point.
    pub position: cVec3,
    /// State code recorded at this trail point (0 normal step, 1 air start, 2 air end).
    pub state: u32,
}

impl From<&PlayerFootPrint> for FootPrintEntry {
    fn from(entry: &PlayerFootPrint) -> Self {
        Self {
            position: entry.position,
            state: entry.state,
        }
    }
}

/// Read view of the player footprint trail manager, valid while the scene token is borrowed.
#[derive(Clone, Copy)]
pub struct FootPrintsRef<'t> {
    ptr: NonNull<PlayerFootPrintManagerImplement>,
    _token: PhantomData<&'t ()>,
}

impl<'t> FootPrintsRef<'t> {
    /// Borrows the footprint manager on the scene thread; `None` before allocation or after shutdown.
    pub fn of(_scene: &'t Scene<'_>) -> Option<Self> {
        Some(Self {
            ptr: NonNull::new(*game_globals().pPlayerFootPrintManager)?,
            _token: PhantomData,
        })
    }

    fn mgr(self) -> &'t PlayerFootPrintManagerImplement {
        // SAFETY: `&Scene` excludes concurrent scene updates to the footprint manager for `'t`.
        unsafe { self.ptr.as_ref() }
    }

    /// Number of currently stored trail footprints, at most 16.
    pub fn len(self) -> usize {
        self.mgr().foot_print_arr_16.as_slice().len()
    }

    /// Whether no trail footprints are currently recorded.
    pub fn is_empty(self) -> bool {
        self.len() == 0
    }

    /// Recorded trail footprints from oldest to newest.
    pub fn entries(self) -> impl Iterator<Item = FootPrintEntry> + 't {
        self.mgr()
            .foot_print_arr_16
            .as_slice()
            .iter()
            .map(FootPrintEntry::from)
    }

    /// Recorded trail positions from oldest to newest.
    pub fn positions(self) -> impl Iterator<Item = cVec3> + 't {
        self.mgr()
            .foot_print_arr_16
            .as_slice()
            .iter()
            .map(|entry| entry.position)
    }

    /// Most recently inserted trail position, or `None` when the trail is empty.
    pub fn latest_position(self) -> Option<cVec3> {
        (!self.is_empty()).then(|| self.mgr().latest_position)
    }
}

/// Write view of the player footprint trail manager, valid while the scene token is borrowed exclusively.
pub struct FootPrintsMut<'t> {
    ptr: NonNull<PlayerFootPrintManagerImplement>,
    _token: PhantomData<&'t mut ()>,
}

impl<'t> FootPrintsMut<'t> {
    /// Borrows the footprint manager for changes on the scene thread; `None` before allocation or after shutdown.
    pub fn of(_scene: &'t mut Scene<'_>) -> Option<Self> {
        Some(Self {
            ptr: NonNull::new(*game_globals().pPlayerFootPrintManager)?,
            _token: PhantomData,
        })
    }

    /// A read view that cannot outlive this write view.
    pub fn as_ref(&self) -> FootPrintsRef<'_> {
        FootPrintsRef {
            ptr: self.ptr,
            _token: PhantomData,
        }
    }

    /// Clears all recorded trail footprints and resets the stored last trail position.
    #[allow(deprecated)]
    pub fn clear(&mut self) {
        // SAFETY: `&mut Scene` guarantees exclusive access to the footprint manager array and counters.
        unsafe { PlayerFootPrintManagerImplement_vClearFootprints(self.ptr.as_ptr()) };
    }
}
