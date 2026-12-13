//! Animals, riding them, and the manager that brings gone animals back.

#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

use std::marker::PhantomData;
use std::ptr::{NonNull, from_ref};

use crate::bindings::BOOL;
use crate::bindings::Hw::Graphics::AnimalRespawnManager;
use crate::bindings::Hw::{ActEventManager, ActEventType, cVec3};
use crate::bindings::cModel::Behavior::BAB::BaAnimal::{BaAnimal, Baa000, Baa010};
use crate::bindings::cModel::Behavior::BAB::BehaviorAppBase;
use crate::bindings::cModel::Behavior::BAB::Pl0000::Pl0000;
use crate::bindings::cModel::Entity::EntityHandle;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    AnimalRespawnManager_ClearLists, AnimalRespawnManager_CountBySource, Pl0000_CanJumpOnAnimal,
    Pl0000_IsInDieMoveOrStaggerState, Pl0000_ProcessForceBreakFree, Pl0000_StartRiding,
};
use crate::bindings::hap::Puid;
use crate::game_globals;
use crate::gameext::act_event::act_event_manager;
use crate::gameext::cobjext::IscObjChild;
use crate::gameext::threads::Scene;

const PROMPT_REACH_SQ: f32 = 5.29;

impl BaAnimal {
    /// Whether a player rides this animal.
    pub fn is_ridden(&self) -> bool {
        self.has_rider.get()
    }

    /// The player riding this animal; `None` when nobody rides it or the rider is gone.
    pub fn rider(&self) -> Option<&Pl0000> {
        if !self.has_rider.get() {
            return None;
        }
        let handle = match self.downcast::<Baa000>() {
            Some(animal) => animal.rider_catch.controlled_entity_maybe,
            None => self.downcast::<Baa010>()?.rider_handle,
        };
        handle.get_behavior::<Pl0000>()
    }

    /// Whether this kind of animal can be ridden: `Baa000` and `Baa010` can, `Baa020` cannot.
    pub fn can_be_ridden(&self) -> bool {
        self.downcast::<Baa000>().is_some() || self.downcast::<Baa010>().is_some()
    }
}

impl Pl0000 {
    /// Whether this player rides an animal or another mount.
    pub fn is_riding(&self) -> bool {
        self.riding.get()
    }

    /// The object this player rides, an animal or an enemy; `None` when not riding or once the mount is gone.
    pub fn mount(&self) -> Option<&BehaviorAppBase> {
        if !self.riding.get() {
            return None;
        }
        self.ex_catch.controlled_entity_maybe.get_behavior::<BehaviorAppBase>()
    }

    /// The animal this player rides; `None` when not riding, when the mount is not an animal or once it is gone.
    pub fn ridden_animal(&self) -> Option<&BaAnimal> {
        if !self.riding.get() {
            return None;
        }
        self.ex_catch.controlled_entity_maybe.get_behavior::<BaAnimal>()
    }

    /// Whether this is the player the user controls, the only one ride prompts and act events act on.
    pub fn is_controlled_player(&self) -> bool {
        game_globals()
            .DAT_handle_controlled_player
            .get_entity()
            .is_some_and(|entity| from_ref(entity) == self.entity_info.cast_const())
    }

    /// Puts this player on the animal `animal` names at once, skipping the jump, when its ride prompt could be taken now: the controlled player, alive, on the ground, free to interact, not staggering or dying, not riding, within 2.3 m across the ground of the animal's root bone (times a `Baa000`'s height scale), act events running; the animal alive, unridden and rideable, whatever it is doing; false and nothing happens otherwise; can step the main RNG.
    #[allow(deprecated)]
    pub fn ride(&mut self, animal: EntityHandle) -> bool {
        let Some(animal) = animal.get_behavior::<BaAnimal>() else {
            return false;
        };
        if self.riding.get()
            || animal.has_rider.get()
            || !animal.can_be_ridden()
            || !animal.is_alive()
            || !self.is_controlled_player()
            || ActEventManager::blocked()
            || !act_event_manager().considers(ActEventType::JumpOnAnimal)
        {
            return false;
        }
        let Some(root) = animal.modelInfoExt.get_bone(0).map(|bone| bone.get_pos()) else {
            return false;
        };
        let reach = if animal.downcast::<Baa000>().is_some() {
            let scale = animal.model_transform_0x10.scale.y;
            scale * scale * PROMPT_REACH_SQ
        } else {
            PROMPT_REACH_SQ
        };
        let pos = self.model_transform_0x10.position;
        let ground_root = cVec3::new(root.x, 0.0, root.z);
        if ground_root.squared_distance_to(&cVec3::new(pos.x, 0.0, pos.z)) > reach {
            return false;
        }
        let mount = animal.entity_info;
        if mount.is_null() {
            return false;
        }
        // SAFETY: `self` is a live player and `mount` the entity of the live `animal`; the callee only reads both.
        if !unsafe { Pl0000_CanJumpOnAnimal(self, mount) }.get() {
            return false;
        }
        // SAFETY: `self` is a live player; the callee only reads its state.
        if unsafe { Pl0000_IsInDieMoveOrStaggerState(self) }.get() {
            return false;
        }
        // SAFETY: `self` is live and exclusively borrowed, `mount` is the entity of a live animal whose reference is not used past this point, and the checks above are the ones the ride prompt makes before the player jumps on.
        unsafe { Pl0000_StartRiding(self, mount) };
        self.riding.get()
    }

    /// Gets off the mount as the interact button does: the player jumps off at the mount's back and the mount is released, an enemy mount waiting out its ride cooldown; false and nothing happens when not riding; can step the main RNG.
    #[allow(deprecated)]
    pub fn dismount(&mut self) -> bool {
        if !self.riding.get() {
            return false;
        }
        // SAFETY: `self` is a live player, exclusively borrowed; the callee resolves the mount through its handle and skips it once it is gone.
        unsafe { Pl0000_ProcessForceBreakFree(self, BOOL::TRUE) };
        true
    }
}

/// Read view of the animal respawn manager, valid while the scene token is borrowed.
#[derive(Clone, Copy)]
pub struct AnimalRespawnRef<'t> {
    ptr: NonNull<AnimalRespawnManager>,
    _token: PhantomData<&'t ()>,
}

impl<'t> AnimalRespawnRef<'t> {
    /// Borrows the animal respawn manager for reading on the scene thread.
    pub fn of(_scene: &'t Scene<'_>) -> Self {
        Self {
            ptr: NonNull::from(&*game_globals().g_AnimalRespawn),
            _token: PhantomData,
        }
    }

    /// How many animals spawned by `source`, a layout entry or a spawner action, the manager watches alive or waits to bring back; 0 before it starts or for an unset puid.
    #[allow(deprecated)]
    pub fn count_from(self, source: &Puid) -> u32 {
        let mut key = source.clone();
        // SAFETY: the callee takes the manager's own lock and only reads `key`.
        let count = unsafe { AnimalRespawnManager_CountBySource(self.ptr.as_ptr(), &mut key) };
        u32::try_from(count).unwrap_or(0)
    }
}

/// Write view of the animal respawn manager, valid while the scene token is borrowed exclusively.
pub struct AnimalRespawnMut<'t> {
    ptr: NonNull<AnimalRespawnManager>,
    _token: PhantomData<&'t mut ()>,
}

impl<'t> AnimalRespawnMut<'t> {
    /// Borrows the animal respawn manager for changes on the scene thread.
    pub fn of(_scene: &'t mut Scene<'_>) -> Self {
        Self {
            ptr: NonNull::from(&mut *game_globals().g_AnimalRespawn),
            _token: PhantomData,
        }
    }

    /// A read view that cannot outlive this write view.
    pub fn as_ref(&self) -> AnimalRespawnRef<'_> {
        AnimalRespawnRef {
            ptr: self.ptr,
            _token: PhantomData,
        }
    }

    /// Forgets every watched animal and every pending respawn: animals already gone stay gone, and living ones are not brought back once they are gone.
    #[allow(deprecated)]
    pub fn forget_all(&mut self) {
        // SAFETY: `&mut Scene` keeps the other tasks and the lanes, the manager's only other users, from running; the callee skips lists that were never set up.
        unsafe { AnimalRespawnManager_ClearLists(self.ptr.as_ptr()) };
    }
}
