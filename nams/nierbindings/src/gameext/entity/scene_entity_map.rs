//! Named parts of the scene.
//!
//! A command or a script can point at `player` without knowing which object that is right now.
//! One map for the whole scene pairs such a name with an entity handle. The main character is
//! written in as `player` when it spawns and again whenever control changes hands, the partner as
//! `buddy` when it joins. A script's `player()` is resolved here, and a state the object signals is
//! queued under every name it has in the map, so a script waiting on `player()` hears it.
//!
//! ```text
//!   "player" ──► handle of the main character      mess_ex([ :LINE ], nil, player())
//!   "buddy"  ──► handle of the partner             wait_signal("DONE", buddy())
//! ```

use std::mem::transmute_copy;
use std::ptr::{from_mut, null_mut};

use crate::bindings::cModel::Behavior::Entity;
use crate::bindings::cModel::Entity::EntityHandle;
use crate::bindings::funcgen::Funcs::{
    SceneEntityMap_bindEntity, SceneEntityMap_contains, SceneEntityMap_puidFromState,
    SceneEntityMap_signalGlobalStateExcept, SceneEntityMap_signalStateExcept,
    SceneEntityMap_signalStateForAlias, SceneEntityMap_upsert,
};
use crate::bindings::hap::{HashedString, Puid, SceneState, State};
use crate::gameext::HashedStr;
use crate::gameext::scenestate::crc32;
use crate::generics::{Array, pair};

impl Array<pair<HashedString, EntityHandle>> {
    /// The handle of the first entry whose name hash equals the CRC-32 of `name`, `None` when no entry has it.
    pub fn lookup_handle(&self, name: &str) -> Option<EntityHandle> {
        let target_crc: u32 = unsafe { transmute_copy(&crc32(name)) };
        for entry in self {
            let entry_crc: u32 = unsafe { transmute_copy(&entry.a.get_crc()) };
            if entry_crc == target_crc {
                return Some(unsafe { transmute_copy(&entry.b) });
            }
        }
        None
    }

    /// Whether an entry is stored under `name`.
    pub fn contains_name(&mut self, name: &str) -> bool {
        let Some(mut hashed) = HashedStr::new(name).map(HashedStr::into_handle) else {
            return false;
        };
        // SAFETY: `self` and `hashed` are valid mutable references.
        unsafe { SceneEntityMap_contains(from_mut(self), &mut hashed) }
    }

    /// Stores the handle of `entity` under `identifier` as [`Self::upsert`] does; false when no entry was stored.
    pub fn bind_entity(&mut self, identifier: &str, entity: &mut Entity) -> bool {
        let Some(mut hashed) = HashedStr::new(identifier).map(HashedStr::into_handle) else {
            return false;
        };
        // SAFETY: `self`, `hashed`, and `entity` are valid mutable references.
        unsafe { SceneEntityMap_bindEntity(from_mut(self), &mut hashed, entity) }
    }

    /// Stores `handle` under `identity`: the entry whose name has the same hash gets the new name and handle, else a new entry goes in at its place in hash order; returns that entry.
    pub fn upsert(&mut self, identity: &str, handle: &mut EntityHandle) -> *mut HashedString {
        let Some(mut hashed) = HashedStr::new(identity).map(HashedStr::into_handle) else {
            return null_mut();
        };
        // SAFETY: `self`, `hashed`, and `handle` are valid mutable references.
        unsafe { SceneEntityMap_upsert(from_mut(self), &mut hashed, handle) }
    }

    pub fn puid_from_state(&mut self, puid: &mut Puid, state: &mut SceneState) -> *mut Puid {
        // SAFETY: `self`, `puid`, and `state` are valid mutable references.
        unsafe { SceneEntityMap_puidFromState(from_mut(self), puid, state) }
    }

    /// Queues `state` as a signal under every name this map holds for `entity`, skipping a signal already pending; true when the map holds at least one name for it.
    pub fn signal_state_except(&mut self, entity: &mut Entity, state: &mut State) -> bool {
        // SAFETY: `self`, `entity`, and `state` are valid mutable references.
        unsafe { SceneEntityMap_signalStateExcept(from_mut(self), entity, state) }
    }

    /// Whether an entry is stored under the Shift-JIS `HashedString`.
    pub fn contains_hashed(&mut self, name: &mut HashedString) -> bool {
        unsafe { SceneEntityMap_contains(from_mut(self), name) }
    }

    /// Stores the handle of `entity` under the Shift-JIS `HashedString`.
    pub fn bind_entity_hashed(&mut self, identifier: &mut HashedString, entity: &mut Entity) -> bool {
        unsafe { SceneEntityMap_bindEntity(from_mut(self), identifier, entity) }
    }

    /// Resolves a `Puid` from a `SceneState` key.
    pub fn puid_from_state_key(&mut self, puid: &mut Puid, state: &mut SceneState) -> bool {
        !unsafe { SceneEntityMap_puidFromState(from_mut(self), puid, state) }.is_null()
    }
}

/// [`Array::signal_state_except`] on the scene's own name map.
pub fn signal_global_state_except(entity: &mut Entity, state: &mut State) -> bool {
    unsafe { SceneEntityMap_signalGlobalStateExcept(entity, state) }
}

/// When the scene's name map holds `alias`, does [`signal_global_state_except`], signalling under every name of `entity`, not only `alias`; false when it does not hold `alias`.
pub fn signal_state_for_alias(alias: &str, entity: &mut Entity, state: &mut State) -> bool {
    let Some(mut hashed) = HashedStr::new(alias).map(HashedStr::into_handle) else {
        return false;
    };
    unsafe { SceneEntityMap_signalStateForAlias(&mut hashed, entity, state) }
}
