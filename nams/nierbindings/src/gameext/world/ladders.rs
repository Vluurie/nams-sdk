//! The ladder manager and the ladders it knows.

#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

use std::marker::PhantomData;
use std::ptr::NonNull;

use crate::bindings::Hw::cVec3;
use crate::bindings::cModel::Behavior::BehaviorBg::{BehaviorLadder, ConnectPoint};
use crate::bindings::cModel::Entity::EntityHandle;
use crate::bindings::cModel::LadderManagerImplement;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::LadderManagerImplement_vHasNearbyLadder;
use crate::game_globals;
use crate::gameext::threads::Scene;

/// Read view of the ladder manager, valid while the scene token is borrowed.
#[derive(Clone, Copy)]
pub struct LaddersRef<'t> {
    ptr: NonNull<LadderManagerImplement>,
    _token: PhantomData<&'t ()>,
}

impl<'t> LaddersRef<'t> {
    /// Borrows the ladder manager on the scene thread; `None` before the scene allocates it or after the scene frees it.
    pub fn of(_scene: &'t Scene<'_>) -> Option<Self> {
        Some(Self {
            ptr: NonNull::new(*game_globals().g_LadderManager)?,
            _token: PhantomData,
        })
    }

    fn mgr(self) -> &'t LadderManagerImplement {
        // SAFETY: `&Scene` keeps every writer of the manager out for `'t`.
        unsafe { self.ptr.as_ref() }
    }

    /// Handles of the ladders that registered when they spawned, at most 256; a destroyed ladder stays listed until the next climb check drops it.
    pub fn handles(self) -> impl Iterator<Item = EntityHandle> {
        self.mgr().ladders.as_slice().iter().copied()
    }

    /// Registered ladders that are still alive.
    pub fn ladders(self) -> impl Iterator<Item = &'t BehaviorLadder> {
        self.handles()
            .filter_map(|handle| handle.get_behavior::<BehaviorLadder>())
    }

    /// Whether a climbable registered ladder lies within horizontal reach (2.5 world units) and vertical span (3.0 world units margin) of `pos`; false when `pos` is not finite.
    #[allow(deprecated)]
    pub fn has_nearby_ladder(self, mut pos: cVec3) -> bool {
        if !pos.is_finite() {
            return false;
        }
        // SAFETY: `&Scene` prevents concurrent ladder mutations and the callee only reads registered ladders and `pos`.
        unsafe { LadderManagerImplement_vHasNearbyLadder(self.ptr.as_ptr(), &mut pos) }.get()
    }
}

/// Owned copy of one ladder top/bottom entry connection point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LadderConnectPoint {
    /// Whether a climber currently occupies this ladder connection point.
    pub is_occupied: bool,
    /// Local-space offset of this entry/exit point relative to the ladder transform.
    pub local_offset: cVec3,
    /// Handle of the occupying climber, or `None` when unset.
    pub climber_handle: Option<EntityHandle>,
}

impl From<&ConnectPoint> for LadderConnectPoint {
    fn from(point: &ConnectPoint) -> Self {
        Self {
            is_occupied: point.is_occupied.get(),
            local_offset: point.local_offset,
            climber_handle: point
                .climber_handle
                .is_some()
                .then_some(point.climber_handle),
        }
    }
}

impl BehaviorLadder {
    /// Registered top/bottom connection points configured on this ladder, at most 2.
    pub fn connect_points(&self) -> impl Iterator<Item = LadderConnectPoint> + '_ {
        self.connect_points
            .as_slice()
            .iter()
            .map(LadderConnectPoint::from)
    }

    /// Whether any connection point on this ladder is currently occupied by a climber.
    pub fn is_any_connect_point_occupied(&self) -> bool {
        self.connect_points
            .as_slice()
            .iter()
            .any(|point| point.is_occupied.get())
    }
}
