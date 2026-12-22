use std::mem::{align_of, zeroed};
use std::ptr::from_ref;

use crate::bindings::Hw::cVec3;
use crate::bindings::{
    cModel::{
        Behavior::{Behavior, Entity, cObj},
        BehaviorEx::ExAttack,
        cAtHit,
    },
    funcgen::Funcs::{
        ExAttack_GetFirstHitEntity, ExAttack_GetHitByIndex, ExAttack_Init, ExAttack_ResetHits,
        ExAttack_ctor, ExAttack_dtor,
    },
};
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::ExAttack_HasHitConnected;
use crate::game_globals;

/// What a hit does on contact: `flags` is the reaction set (`0x65` = the plain enemy melee
/// hit), `damage` the HP taken.
#[derive(Clone, Copy)]
pub struct HitParams {
    pub flags: u32,
    pub damage: i32,
}

impl ExAttack {
    /// A constructed extension without hits; call `attach` once the owner is spawned.
    pub fn new() -> Self {
        let mut ex: ExAttack = unsafe { zeroed() };
        unsafe { ExAttack_ctor(&mut ex) };
        ex
    }

    /// Allocates `hits` attack bodies on the scene work heap, returning `false` when allocation fails.
    #[allow(deprecated)]
    pub fn try_init(&mut self, hits: u32) -> bool {
        // SAFETY: `self` is a valid mutable `ExAttack` and `g_SceneWorkHeap` is the scene work heap.
        unsafe { ExAttack_Init(self, hits, game_globals().g_SceneWorkHeap.as_ptr()) }.get()
    }

    /// Enters the extension into `owner`'s extension map and allocates `hits` attack bodies.
    pub fn attach(&mut self, owner: &mut Behavior, hits: u32) {
        self.base.attach(owner);
        unsafe { ExAttack_Init(self, hits, game_globals().g_SceneWorkHeap.as_ptr()) };
    }

    /// Clears every hit body; call at the start of each frame before inserting again.
    #[allow(deprecated)]
    pub fn reset_hits(&mut self) {
        // SAFETY: `self` is a valid mutable `ExAttack`.
        unsafe { ExAttack_ResetHits(self) }
    }

    /// Frees the hit bodies and turns this into a plain extension; it is not taken out of its owner's extension map.
    pub fn destroy(&mut self) {
        unsafe { ExAttack_dtor(self) }
    }

    /// How often hit `index` connected since it was last inserted.
    pub fn hit_count(&self, index: u32) -> i32 {
        self.get_hit_by_index(index).map_or(0, |hit| hit.hitCount)
    }

    /// Whether any attack body on this extension has connected with a target.
    #[allow(deprecated)]
    pub fn has_hit_connected(&self) -> bool {
        // SAFETY: `self` is a live `ExAttack` and the callee only reads its hit array.
        unsafe { ExAttack_HasHitConnected(from_ref(self).cast_mut()) }.get()
    }

    /// Owner entity of the first hit body that recorded contact, or `None` when none connected.
    #[allow(deprecated)]
    pub fn first_hit_entity(&self) -> Option<&Entity> {
        // SAFETY: `self` is a live `ExAttack` and the returned pointer is checked for null.
        unsafe { ExAttack_GetFirstHitEntity(from_ref(self).cast_mut()).as_ref() }
    }

    /// Mutable owner entity of the first hit body that recorded contact, or `None` when none connected.
    #[allow(deprecated)]
    pub fn first_hit_entity_mut(&mut self) -> Option<&mut Entity> {
        // SAFETY: `self` is a live mutable `ExAttack` and the returned pointer is checked for null.
        unsafe { ExAttack_GetFirstHitEntity(self).as_mut() }
    }

    /// Places hit `index` as a sphere of `radius` at `pos`, dealt by `owner`, with the
    /// damage `params`; `false` when there is no such hit.
    pub fn insert_sphere(
        &mut self,
        index: u32,
        types: i32,
        owner: &mut cObj,
        pos: cVec3,
        radius: f32,
        params: HitParams,
    ) -> bool {
        let Some(hit) = self.get_hit_by_index_mut(index) else {
            return false;
        };
        hit.insert_sphere(types, owner, pos, radius);
        hit.set_params(params.flags, 0, params.damage, 0.0, 0, 0);
        true
    }

    /// Hit body `index` of this extension, `None` when `index` is not below the number of hit bodies.
    pub fn get_hit_by_index(&self, index: u32) -> Option<&cAtHit> {
        // SAFETY: `self` is a live `ExAttack` and the returned pointer is validated before dereferencing.
        unsafe {
            let ptr: *const cAtHit = ExAttack_GetHitByIndex(from_ref(self).cast_mut(), index);
            let addr = ptr as usize;
            let align = align_of::<cAtHit>();
            if ptr.is_null() || addr < 0x10000 || !addr.is_multiple_of(align) {
                return None;
            }
            Some(&*ptr)
        }
    }
    /// Hit body `index` of this extension for changes, `None` when `index` is not below the number of hit bodies.
    pub fn get_hit_by_index_mut(&mut self, index: u32) -> Option<&mut cAtHit> {
        // SAFETY: `self` is a live `ExAttack` and the returned pointer is validated before dereferencing.
        unsafe {
            let ptr: *mut cAtHit = ExAttack_GetHitByIndex(self, index);
            let addr = ptr as usize;
            let align = align_of::<cAtHit>();
            if ptr.is_null() || addr < 0x10000 || !addr.is_multiple_of(align) {
                return None;
            }
            Some(&mut *ptr)
        }
    }
}

impl Default for ExAttack {
    fn default() -> Self {
        Self::new()
    }
}
