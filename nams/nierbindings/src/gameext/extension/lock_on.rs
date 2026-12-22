use std::ptr::from_ref;

use nams_sdk_derive::with_unchecked;

#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    ExLockOn_AddToLockonList, ExLockOn_GetLockonLocation, ExLockOn_GetLookAtLocation,
    ExLockOn_GetSecondaryWorldPosition, ExLockOn_GetWorldPosition, ExLockOn_IsOnScreen,
    ExLockOn_SetBoneAndOffset0x38, ExLockOn_SetLockonPoint, ExLockOn_SetLookAtPoint,
    ExLockOn_SetMode, ExLockOn_SetSecondaryBoneAndOffset, ExLockOn_vOnDetach,
};
use crate::bindings::{
    BOOL,
    Hw::cVec3,
    Math::cVec4,
    cModel::BehaviorEx::{ExLockOn, ExLockOnMode},
};
use crate::gameext::threads::Scene;

impl ExLockOn {
    /// Takes the owner's entity out of the lock-on list and adds it again under `mode`; the extension must have an owner, which is not checked.
    #[allow(deprecated)]
    pub fn set_mode(&mut self, mode: ExLockOnMode) {
        unsafe { ExLockOn_SetMode(self, mode) };
    }

    /// World position of the lock-on point: the custom lock-on point when one is set, else the lock-on offset placed on the lock-on bone or the model transform; the world origin without an owner or when the bone does not resolve.
    pub fn get_lockon_location(&self) -> cVec3 {
        let mut out = cVec3::ZERO;
        unsafe {
            ExLockOn_GetLockonLocation(from_ref(self).cast_mut(), &mut out);
        }
        out
    }

    /// Whether lock-on searches, enemy aggro, camera focus, hacking and the player's head turn may pick this entity; it stays in the lock-on list either way, interaction prompts ignore it, and a player character has a second flag some paths set with it.
    pub fn is_targetable(&self) -> bool {
        self.is_targetable.get()
    }

    /// Lets lock-on searches, enemy aggro, camera focus, hacking and the player's head turn pick this entity, or hides it from them; it stays in the lock-on list and interaction prompts ignore the flag.
    pub fn set_targetable(&mut self, on: bool) {
        self.is_targetable = BOOL::from(on);
    }

    /// Model bone id the lock-on point sits on, `None` for the model's own transform; only the low 16 bits count, an id the model lacks puts the point at the world origin, and a custom lock-on point overrides it.
    pub fn lockon_bone_id(&self) -> Option<u16> {
        (self.lockon_bone_id != -1).then_some(self.lockon_bone_id as u16)
    }

    /// Offset of the lock-on point from its bone, in metres in the bone's space; the fourth lane is copied but never read.
    pub fn lockon_offset(&self) -> cVec3 {
        self.lockon_offset
    }

    /// Body radius in metres that proximity searches and AI follow take off the distance to the lock-on point and that the talk distance starts from; the main lock-on target search does not take it off.
    pub fn radius(&self) -> f32 {
        self.lockon_radius
    }

    /// Sets the body radius in metres that proximity searches and AI follow take off the distance to the lock-on point and that the talk distance starts from; the main lock-on target search does not take it off.
    pub fn set_radius(&mut self, metres: f32) {
        self.lockon_radius = metres;
    }

    /// Farthest distance in metres this entity can be locked on from, `None` for no limit; only lock-on list searches read it, the main target search against the plain distance and the proximity search against the distance minus the body radius.
    pub fn max_distance(&self) -> Option<f32> {
        (self.max_lockon_distance > 0.0).then_some(self.max_lockon_distance)
    }

    /// Sets the farthest distance in metres this entity can be locked on from, `None` or 0 and below for no limit; only lock-on list searches read it, the proximity search against the distance minus the body radius.
    pub fn set_max_distance(&mut self, metres: Option<f32>) {
        self.max_lockon_distance = metres.unwrap_or(0.0);
    }

    /// Whether lock-on and interaction need a clear view of this entity; when off both work through walls, and a lock-on search run without the wall test ignores it.
    pub fn checks_line_of_sight(&self) -> bool {
        self.check_line_of_sight.get()
    }

    /// Makes lock-on and interaction need a clear view of this entity, or lets both work through walls; a lock-on search run without the wall test ignores it.
    pub fn set_check_line_of_sight(&mut self, on: bool) {
        self.check_line_of_sight = BOOL::from(on);
    }

    /// Model bone id the player's head turns toward on this entity, `None` for the model's own transform; only the player's head turn reads it, not during events, and setting the lock-on point resets it to the lock-on bone.
    pub fn look_at_bone_id(&self) -> Option<u16> {
        (self.look_at_bone_id != -1).then_some(self.look_at_bone_id as u16)
    }

    /// Offset of the look-at point from its bone, in metres in the bone's space; the fourth lane is never read, and setting the lock-on point resets it to the lock-on offset.
    pub fn look_at_offset(&self) -> cVec3 {
        self.look_at_offset
    }

    /// Puts the lock-on point on bone `bone_id` (`None` for the model's own transform) at `offset` metres in the bone's space and sets the body radius and the farthest lock-on distance in metres (`None` for no limit); an unread value is zeroed and the look-at point is reset to the same bone and offset.
    #[allow(deprecated)]
    pub fn set_lockon_point(
        &mut self,
        bone_id: Option<u16>,
        mut offset: cVec3,
        radius: f32,
        max_distance: Option<f32>,
    ) {
        // SAFETY: `self` is a live `ExLockOn` and `offset` is a local the call only reads.
        unsafe {
            ExLockOn_SetLockonPoint(
                self,
                bone_id.map_or(-1, i32::from),
                &mut offset,
                radius,
                0.0,
                max_distance.unwrap_or(0.0),
            )
        }
    }

    /// Adds the owner's entity to the lock-on list under `mode` and stores the serial number it gets, without taking it out of the other mode lists, which only detaching does; does nothing while no behavior owns this extension.
    #[allow(deprecated)]
    pub fn add_to_lockon_list(&mut self, mode: ExLockOnMode) {
        if self.owner().is_none() {
            return;
        }
        // SAFETY: `self` is a live `ExLockOn` whose owner slot and behavior were checked above.
        unsafe { ExLockOn_AddToLockonList(self, mode) }
    }

    /// Puts the point the player's head turns toward on bone `bone_id` (`None` for the model's own transform) at `offset` metres in the bone's space; setting the lock-on point afterwards overwrites both.
    #[allow(deprecated)]
    pub fn set_look_at_point(&mut self, bone_id: Option<u16>, mut offset: cVec3) {
        // SAFETY: `self` is a live `ExLockOn` and `offset` is a local the call only reads.
        unsafe { ExLockOn_SetLookAtPoint(self, bone_id.map_or(-1, i32::from), &mut offset) }
    }

    /// World position in metres the player's head turns toward on this entity, ignoring a custom lock-on point; the world origin without an owner or when the bone id does not resolve.
    #[allow(deprecated)]
    pub fn look_at_location(&self) -> cVec3 {
        let mut out = cVec3::ZERO;
        if self.owner().is_none() {
            return out;
        }
        // SAFETY: `self` is a live `ExLockOn` with an owner the call only reads; `out` is a local.
        unsafe { ExLockOn_GetLookAtLocation((&raw const *self).cast_mut(), &mut out) };
        out
    }

    /// World position of the screen-visibility check point on this extension, or zero without an owner.
    #[allow(deprecated)]
    pub fn screen_check_world_position(&self) -> cVec4 {
        let mut out = cVec4::zero();
        if self.owner().is_none() {
            return out;
        }
        // SAFETY: `owner()` verified a live owning behavior and `out` is a local written by the callee.
        unsafe { ExLockOn_GetWorldPosition(from_ref(self).cast_mut(), &mut out) };
        out
    }

    /// World position of the secondary target point on this extension, or zero without an owner.
    #[allow(deprecated)]
    pub fn secondary_world_position(&self) -> cVec4 {
        let mut out = cVec4::zero();
        if self.owner().is_none() {
            return out;
        }
        // SAFETY: `owner()` verified a live owning behavior and `out` is a local written by the callee.
        unsafe { ExLockOn_GetSecondaryWorldPosition(from_ref(self).cast_mut(), &mut out) };
        out
    }

    /// Whether the screen-visibility check point projects within the active viewport bounds.
    #[allow(deprecated)]
    pub fn is_on_screen(&self) -> bool {
        if self.owner().is_none() {
            return false;
        }
        // SAFETY: `owner()` verified a live owning behavior and the callee only reads camera and bone transforms.
        unsafe { ExLockOn_IsOnScreen(from_ref(self).cast_mut()) }.get()
    }

    /// Sets the bone (`None` for model root) and local offset for the secondary target point.
    #[allow(deprecated)]
    pub fn set_secondary_point(&mut self, bone_id: Option<u16>, mut offset: cVec4) {
        // SAFETY: `self` is a valid mutable `ExLockOn` and `offset` is a local read during the call.
        unsafe {
            ExLockOn_SetSecondaryBoneAndOffset(self, bone_id.map_or(-1, i32::from), &mut offset);
        }
    }

    /// Removes the owning entity from the active lock-on list; does nothing while no behavior owns this extension.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn detach(&mut self, _scene: &mut Scene<'_>) {
        let Some(owner) = self.owner() else {
            return;
        };
        if owner.entity_info.is_null() {
            return;
        }
        // SAFETY: `owner()` and `entity_info` were verified non-null and `&mut Scene` guards the lock-on list.
        unsafe { ExLockOn_vOnDetach(self) };
    }

    /// Sets the alternate bone id (`-1` for model root) and local offset vector stored on this lock-on extension.
    #[allow(deprecated)]
    pub fn set_bone_and_offset(&mut self, bone_id: i32, mut offset: cVec4) {
        unsafe { ExLockOn_SetBoneAndOffset0x38(self, bone_id, &mut offset) };
    }
}
