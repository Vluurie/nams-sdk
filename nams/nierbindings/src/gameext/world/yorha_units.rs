//! Read and write views of registered YoRHa unit entities.

#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

use std::marker::PhantomData;
use std::ptr::{NonNull, null_mut};

use crate::bindings::BOOL;
use crate::bindings::Hw::cVec3;
use crate::bindings::cModel::Behavior::BAB::Pl0000::Pl0000;
use crate::bindings::cModel::Behavior::Entity;
use crate::bindings::cModel::Entity::EntityHandle;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    YorhaManagerImplement_vAlertYorhaUnitsAtPos, YorhaManagerImplement_vFindNearestUnit,
    YorhaManagerImplement_vPruneInvalidEntities,
};
use crate::bindings::hap::YorhaManagerImplement;
use crate::game_globals;
use crate::gameext::threads::Scene;

/// Read view of the YoRHa unit manager, valid while the scene token is borrowed.
#[derive(Clone, Copy)]
pub struct YorhaUnitsRef<'t> {
    ptr: NonNull<YorhaManagerImplement>,
    _token: PhantomData<&'t ()>,
}

impl<'t> YorhaUnitsRef<'t> {
    /// Borrows the YoRHa unit manager on the scene thread; `None` before allocation or after shutdown.
    pub fn of(_scene: &'t Scene<'_>) -> Option<Self> {
        Some(Self {
            ptr: NonNull::new(*game_globals().pYorhaManagerImplement)?,
            _token: PhantomData,
        })
    }

    fn mgr(self) -> &'t YorhaManagerImplement {
        // SAFETY: `&Scene` excludes concurrent scene updates to the YoRHa manager for `'t`.
        unsafe { self.ptr.as_ref() }
    }

    /// Number of entity handles registered with the YoRHa manager, at most 16.
    pub fn len(self) -> usize {
        self.mgr().entity_handles.as_slice().len()
    }

    /// Whether no YoRHa units are currently registered.
    pub fn is_empty(self) -> bool {
        self.len() == 0
    }

    /// Registered entity handles tracked by the YoRHa manager.
    pub fn handles(self) -> impl Iterator<Item = EntityHandle> + 't {
        self.mgr().entity_handles.as_slice().iter().copied()
    }

    /// Live `Pl0000` behaviors resolved from the registered YoRHa handles.
    pub fn units(self) -> impl Iterator<Item = &'t Pl0000> + 't {
        self.handles()
            .filter_map(|handle| handle.get_behavior::<Pl0000>())
    }

    /// Nearest live YoRHa unit entity to `pos` within `max_dist` (non-positive for unlimited), skipping `exclude`; set `include_unavailable` to match units in any state.
    #[allow(deprecated)]
    pub fn nearest_unit(
        self,
        mut pos: cVec3,
        max_dist: f32,
        exclude: Option<&Entity>,
        include_unavailable: bool,
    ) -> Option<&'t Entity> {
        if !(pos.is_finite() && max_dist.is_finite()) {
            return None;
        }
        let exclude = exclude.map_or(null_mut(), |entity| (&raw const *entity).cast_mut());
        // SAFETY: `&Scene` prevents concurrent entity mutation and the callee only reads registered units.
        unsafe {
            YorhaManagerImplement_vFindNearestUnit(
                self.ptr.as_ptr(),
                &mut pos,
                max_dist,
                exclude,
                BOOL::from(include_unavailable),
            )
            .as_ref()
        }
    }
}

/// Write view of the YoRHa unit manager, valid while the scene token is borrowed exclusively.
pub struct YorhaUnitsMut<'t> {
    ptr: NonNull<YorhaManagerImplement>,
    _token: PhantomData<&'t mut ()>,
}

impl<'t> YorhaUnitsMut<'t> {
    /// Borrows the YoRHa unit manager for changes on the scene thread; `None` when unallocated.
    pub fn of(_scene: &'t mut Scene<'_>) -> Option<Self> {
        Some(Self {
            ptr: NonNull::new(*game_globals().pYorhaManagerImplement)?,
            _token: PhantomData,
        })
    }

    /// A read view that cannot outlive this write view.
    pub fn as_ref(&self) -> YorhaUnitsRef<'_> {
        YorhaUnitsRef {
            ptr: self.ptr,
            _token: PhantomData,
        }
    }

    /// Alerts registered YoRHa units within 50 world units of `pos`; false when `pos` is not finite.
    #[allow(deprecated)]
    pub fn alert_units_at(&mut self, mut pos: cVec3) -> bool {
        if !pos.is_finite() {
            return false;
        }
        // SAFETY: `&mut Scene` guarantees exclusive access while resolving handles and updating unit alert state.
        unsafe { YorhaManagerImplement_vAlertYorhaUnitsAtPos(self.ptr.as_ptr(), &mut pos) };
        true
    }

    /// Removes dead or invalid entity handles from the registered YoRHa unit list.
    #[allow(deprecated)]
    pub fn prune_invalid(&mut self) {
        // SAFETY: `&mut Scene` guarantees exclusive access to the YoRHa manager handle array.
        unsafe { YorhaManagerImplement_vPruneInvalidEntities(self.ptr.as_ptr()) };
    }
}
