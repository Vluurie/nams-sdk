//! The objects that exist right now.
//!
//! Every object alive is an entity with a behavior behind it, the instance of its class that
//! holds its state and runs its update. Two structures know about them: the entity manager's
//! table, fixed in size, one slot per entity with free slots left empty, and the scene entity
//! system's list of the active entities, which the per-frame update passes run over and which is
//! guarded by its own critical section. Class descriptors chain to their parent class, so a
//! behavior can be asked whether it is an enemy, an item, a player, or any class built on those,
//! and the player is found through the camera, which keeps a handle to the actor it follows.

use std::marker::PhantomData;
use std::ptr::NonNull;
use std::slice::from_raw_parts_mut;

use crate::bindings::GameGlobals;
use crate::bindings::Hw::cVec3;
use crate::bindings::cModel::Behavior::BAB::Pl0000::Pl0000;
use crate::bindings::cModel::Behavior::EmBase::EmBase;
use crate::bindings::cModel::Behavior::{Behavior, cObj};
use crate::bindings::cModel::Entity::{EntityHandle, EntityManagerEntry};
use crate::bindings::lib::Game::GAME_FLAGS_BITS_1;
use crate::bindings::sys::ResourceMutex;
use crate::game_globals;
use crate::gameext::cobjext::IscObjChild;
use crate::gameext::threads::CanTouchEntities;

///Gets a mutable reference to all entries in the entitymanager. Free slots have a null `entity`.
#[inline(always)]
pub fn get_all_entities<'a>() -> &'a mut [EntityManagerEntry] {
    if let Some(el) = unsafe { game_globals().pEntityList.as_mut() } {
        let pointer = el.entity_handle_map.as_mut_ptr();

        if pointer.is_null() {
            return &mut [];
        }

        let count = *game_globals().MAX_ENTITY_COUNT as usize;

        unsafe { from_raw_parts_mut(pointer, count) }
    } else {
        &mut []
    }
}

/// Collects mutable references to all live behaviors matching `T` from the active entity list.
///
/// # Safety notes
/// Each returned `&'static mut T` is valid only on the current active tick while its entity remains
/// alive. Do not hold references across frames, and do not call this while another borrow to any
/// matching behavior is live (which would create overlapping `&mut` references). Keep
/// [`EntityHandle`] values across frames instead.
pub fn get_all_behaviors_mut<T: IscObjChild + Send + Sync>() -> Vec<&'static mut T> {
    let system = &mut game_globals().g_SceneEntitySystem;
    let lock = &raw mut system.list_lock;
    let collect = || {
        let end = system.end;
        let mut node = system.head;
        let mut out = Vec::with_capacity(system.count.max(0) as usize);
        while !node.is_null() && node != end {
            let entry = unsafe { &*node };
            if let Some(entity) = unsafe { entry.entity.as_mut() }
                && let Some(cobj) = unsafe { entity.behavior_0x60.as_mut() }
                && (!T::needs_downcast() || cobj.is_a::<T>())
            {
                out.push(unsafe { &mut *(cobj as *mut cObj).cast::<T>() });
            }
            node = entry.next;
        }
        out
    };
    // SAFETY: the list lock belongs to a global that outlives the call.
    unsafe { ResourceMutex::with_raw(lock, collect) }
}

/// The `Pl0000` behind the camera's cached entity handle (`cCameraGame.cache.handle`), or
/// `None` when that handle points to no `Pl0000`.
#[inline]
pub fn get_player() -> Option<&'static mut Pl0000> {
    game_globals()
        .cCameraGame
        .base
        .cache
        .handle
        .get_behavior_mut::<Pl0000>()
}

/// Read view of the currently controlled `Behavior`, valid while the entity token is borrowed.
#[derive(Clone, Copy)]
pub struct ControlledBehaviorRef<'t> {
    ptr: NonNull<Behavior>,
    _token: PhantomData<(&'t (), *const ())>,
}

impl<'t> ControlledBehaviorRef<'t> {
    /// Returns a read view of the controlled actor, covering `Pl0000`, remote-controlled machines, and hacking.
    pub fn get(token: &'t impl CanTouchEntities) -> Option<Self> {
        // SAFETY: `GameGlobals::ptr()` points to initialized globals and `token` prevents concurrent scene writes.
        let in_hacking = unsafe {
            (*(*GameGlobals::ptr()).g_GameFlagSets.as_ptr())
                .GAME_FLAGS_1
                .contains(GAME_FLAGS_BITS_1::GAME_HACKING)
        };
        if in_hacking {
            // SAFETY: as above.
            let handle = unsafe { *(*GameGlobals::ptr()).DAT_handle_controlled_player.as_ptr() };
            let pl = handle.behavior::<Pl0000>(token)?;
            return Some(Self {
                ptr: NonNull::from(&pl.BehaviorAppBase.Behavior),
                _token: PhantomData,
            });
        }
        // SAFETY: as above.
        let cam_handle = unsafe { (*(*GameGlobals::ptr()).cCameraGame.as_ptr()).base.cache.handle };
        if let Some(behav) = cam_handle.behavior::<Behavior>(token) {
            return Some(Self {
                ptr: NonNull::from(behav),
                _token: PhantomData,
            });
        }
        // SAFETY: as above.
        let pl_handle = unsafe { *(*GameGlobals::ptr()).DAT_handle_controlled_player.as_ptr() };
        let pl = pl_handle.behavior::<Pl0000>(token)?;
        Some(Self {
            ptr: NonNull::from(&pl.BehaviorAppBase.Behavior),
            _token: PhantomData,
        })
    }

    /// Borrows the underlying `Behavior` for the token lifetime.
    pub fn as_behavior(self) -> &'t Behavior {
        // SAFETY: `self.ptr` points to a live `Behavior` for `'t`.
        unsafe { self.ptr.as_ref() }
    }

    /// World position of the controlled actor.
    pub fn position(self) -> cVec3 {
        self.as_behavior().get_pos()
    }

    /// World rotation of the controlled actor.
    pub fn rotation(self) -> cVec3 {
        self.as_behavior().get_rot_full()
    }

    /// Scale of the controlled actor.
    pub fn scale(self) -> cVec3 {
        self.as_behavior().get_scale()
    }

    /// Live entity handle of the controlled actor, if bound to an entity record.
    pub fn handle(self) -> Option<EntityHandle> {
        let entity = self.as_behavior().entity_info;
        if entity.is_null() {
            return None;
        }
        // SAFETY: `entity` is non-null and lives while the behavior is alive for `'t`.
        let handle = unsafe { (*entity).handle };
        (handle.handle != 0).then_some(handle)
    }
}

/// Write view of the currently controlled `Behavior`, valid while the entity token is borrowed exclusively.
pub struct ControlledBehaviorMut<'t> {
    ptr: NonNull<Behavior>,
    _token: PhantomData<&'t mut ()>,
}

impl<'t> ControlledBehaviorMut<'t> {
    /// Returns a write view of the controlled actor, covering `Pl0000`, remote-controlled machines, and hacking.
    pub fn get(token: &'t mut impl CanTouchEntities) -> Option<Self> {
        // SAFETY: `GameGlobals::ptr()` points to initialized globals and `token` grants exclusive entity access.
        let in_hacking = unsafe {
            (*(*GameGlobals::ptr()).g_GameFlagSets.as_ptr())
                .GAME_FLAGS_1
                .contains(GAME_FLAGS_BITS_1::GAME_HACKING)
        };
        if in_hacking {
            // SAFETY: as above.
            let handle = unsafe { *(*GameGlobals::ptr()).DAT_handle_controlled_player.as_ptr() };
            let ptr = handle.with_behavior_mut::<Pl0000, _>(token, |pl| {
                NonNull::from(&mut pl.BehaviorAppBase.Behavior)
            })?;
            return Some(Self {
                ptr,
                _token: PhantomData,
            });
        }
        // SAFETY: as above.
        let cam_handle = unsafe { (*(*GameGlobals::ptr()).cCameraGame.as_ptr()).base.cache.handle };
        if let Some(ptr) =
            cam_handle.with_behavior_mut::<Behavior, _>(token, |behav| NonNull::from(behav))
        {
            return Some(Self {
                ptr,
                _token: PhantomData,
            });
        }
        // SAFETY: as above.
        let pl_handle = unsafe { *(*GameGlobals::ptr()).DAT_handle_controlled_player.as_ptr() };
        let ptr = pl_handle.with_behavior_mut::<Pl0000, _>(token, |pl| {
            NonNull::from(&mut pl.BehaviorAppBase.Behavior)
        })?;
        Some(Self {
            ptr,
            _token: PhantomData,
        })
    }

    /// A read view that cannot outlive this write view.
    pub fn as_ref(&self) -> ControlledBehaviorRef<'_> {
        ControlledBehaviorRef {
            ptr: self.ptr,
            _token: PhantomData,
        }
    }

    /// Moves the controlled actor to `dest`, returning `(before, after, rotation)`.
    pub fn teleport(&mut self, dest: &cVec3, rotation: Option<&cVec3>) -> (cVec3, cVec3, cVec3) {
        // SAFETY: `GameGlobals::ptr()` points to initialized globals and `self` holds exclusive token access.
        let in_hacking = unsafe {
            (*(*GameGlobals::ptr()).g_GameFlagSets.as_ptr())
                .GAME_FLAGS_1
                .contains(GAME_FLAGS_BITS_1::GAME_HACKING)
        };
        let (before, after, rot, actor_is_pl) = {
            // SAFETY: `self.ptr` is live for `'t` and `&mut self` guarantees exclusive access.
            let actor = unsafe { self.ptr.as_mut() };
            let before = actor.get_pos();
            let rot = rotation.copied().unwrap_or_else(|| actor.get_rot_full());
            if !in_hacking
                && let Some(pl) = actor.downcast_mut::<Pl0000>()
                && pl.handleEmHackLoop.handle == 0
            {
                pl.teleport(dest, &rot);
                return (before, pl.get_pos(), rot);
            }
            let actor_is_pl = actor.downcast::<Pl0000>().is_some();
            actor.set_pos(*dest);
            actor.set_rot_full(rot);
            actor.update_physics();
            if let Some(em) = actor.downcast_mut::<EmBase>() {
                em.update_bounds();
            } else if let Some(pl) = actor.downcast_mut::<Pl0000>() {
                pl.ex_horizontal_collision.update_bounds();
                pl.ex_vertical_collision.update_bounds();
            }
            (before, actor.get_pos(), rot, actor_is_pl)
        };
        if !in_hacking && !actor_is_pl {
            // SAFETY: `GameGlobals::ptr()` points to initialized globals; `actor` is not `Pl0000` and its borrow ended above.
            let pl_handle = unsafe { *(*GameGlobals::ptr()).DAT_handle_controlled_player.as_ptr() };
            if let Some(pl) = pl_handle.get_behavior_mut::<Pl0000>() {
                pl.set_pos(*dest);
            }
        }
        (before, after, rot)
    }
}
