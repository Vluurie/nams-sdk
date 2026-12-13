use crate::ToPtr;
use crate::bindings::cModel::Entity::EntityHandle;
use crate::bindings::cModel::cAtHit;
use crate::bindings::Hw::cVec3;
use crate::bindings::cModel::Behavior::cObj;
use crate::bindings::funcgen::Funcs::{cAtHit_InsertInAtHitsInWorldMaybe, cAtHit_setParams};
use std::mem::transmute_copy;
use std::ptr::from_ref;

impl cAtHit {
    /// Places this hit as a sphere of `radius` at `pos`, dealt by `owner`, and activates it
    /// for the current frame.
    pub fn insert_sphere(&mut self, types: i32, owner: &mut cObj, pos: cVec3, radius: f32) {
        let mut pos = pos;
        unsafe { cAtHit_InsertInAtHitsInWorldMaybe(self, types, owner, &mut pos, radius) }
    }

    /// [`Self::insert_sphere`] with the dealer given by handle, `param2` as `types` and `param5` as the radius; a handle that resolves to no object makes the call read through a null pointer.
    #[inline]
    pub fn insert_in_world(
        &mut self,
        param2: i32,
        dealer_maybe: EntityHandle,
        location: &cVec3,
        param5: f32,
    ) {
        unsafe {
            cAtHit_InsertInAtHitsInWorldMaybe(
                self,
                param2,
                dealer_maybe.get_behavior_mut::<cObj>().to_ptr(),
                from_ref(location).cast_mut(),
                param5,
            );
        }
    }

    #[inline]
    pub fn set_params(
        &mut self,
        param1: u32,
        param2: i32,
        param3: i32,
        param4: f32,
        param5: i32,
        param6: i32,
    ) {
        unsafe {
            cAtHit_setParams(
                transmute_copy(&self),
                param1,
                param2,
                param3,
                param4,
                param5,
                param6,
            );
        }
    }
}
