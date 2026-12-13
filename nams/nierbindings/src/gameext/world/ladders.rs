//! The ladder manager and the ladders it knows.

#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

use std::marker::PhantomData;
use std::ptr::NonNull;

use crate::bindings::cModel::Behavior::BehaviorBg::BehaviorLadder;
use crate::bindings::cModel::Entity::EntityHandle;
use crate::bindings::cModel::LadderManagerImplement;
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
}
