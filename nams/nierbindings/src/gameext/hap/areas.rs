//! Areas.

use std::collections::HashSet;
use std::mem::zeroed;

use crate::VTClass;
use crate::bindings::Hw::cVec3;
use crate::bindings::Math::cVec4;
use crate::bindings::app::area::{Area, BoxArea, CylinderArea, IsAreaChildClass, SphereArea};
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    app_area_BoxArea_ctor, lib_tr_SerializeClassMixin_lt_app_area_Area_gt__SerializePtr,
};
use crate::bindings::hap::Actions::Mixins::ActionAreaMixin;
use crate::bindings::lib::Archive;
use crate::rtti::Class;

use super::action::{ActionHandle, ActionRef};
use super::system::HapSystem;

impl BoxArea {
    /// A new box area at the origin, unrotated, with a scale of 0.5 on every axis and, in its own space, a square footprint with corners at ±1 and a height of 1; its matrices are already computed.
    #[allow(deprecated)]
    pub fn new() -> Self {
        unsafe {
            let mut box_area = zeroed();
            app_area_BoxArea_ctor(&mut box_area);
            box_area
        }
    }
}

impl Default for BoxArea {
    fn default() -> Self {
        Self::new()
    }
}

impl Area {
    /// The area as its class `T`, when it is one.
    pub fn downcast_ref<T: IsAreaChildClass + VTClass>(&self) -> Option<&T> {
        let is = Class::of_vtable(self.vt as usize).is_some_and(Class::is::<T>);
        // SAFETY: the vtable is `T`'s or a subclass's.
        is.then(|| unsafe { &*(self as *const Area).cast::<T>() })
    }

    /// The area as its class `T`, when it is one.
    pub fn downcast_mut<T: IsAreaChildClass + VTClass>(&mut self) -> Option<&mut T> {
        let is = Class::of_vtable(self.vt as usize).is_some_and(Class::is::<T>);
        // SAFETY: as above.
        is.then(|| unsafe { &mut *(self as *mut Area).cast::<T>() })
    }

    /// Whether `pos` lies inside this shape without updating global trigger slots.
    pub fn contains_point(&self, mut pos: cVec4) -> bool {
        // SAFETY: `self` is a live `Area` with its class vtable; `is_hit` only reads geometry.
        unsafe { ((*self.vt).is_hit)((&raw const *self).cast_mut(), &mut pos) }
    }

    /// World center of this shape, when it is a box, cylinder, or sphere.
    pub fn center(&self) -> Option<cVec3> {
        if let Some(b) = self.downcast_ref::<BoxArea>() {
            Some(cVec3::new(
                b.world_center.x,
                b.world_center.y,
                b.world_center.z,
            ))
        } else if let Some(c) = self.downcast_ref::<CylinderArea>() {
            Some(cVec3::new(c.position.x, c.position.y, c.position.z))
        } else {
            self.downcast_ref::<SphereArea>()
                .map(|s| cVec3::new(s.position.x, s.position.y, s.position.z))
        }
    }

    /// Writes the area in `slot` into `archive`, or reads a new one from it into `slot`.
    ///
    /// # Safety
    /// `archive` stays in place during the call, and `slot` is null or a live area.
    #[allow(deprecated)]
    pub unsafe fn serialize(slot: &mut *mut Area, archive: *mut Archive) -> bool {
        unsafe { lib_tr_SerializeClassMixin_lt_app_area_Area_gt__SerializePtr(archive, slot) }
    }
}

fn first_area_center(
    system: HapSystem<'_>,
    action: ActionRef<'_>,
    visited: &mut HashSet<u32>,
) -> Option<cVec3> {
    if !visited.insert(action.id()) {
        return None;
    }
    for mixin in action.mixins::<ActionAreaMixin>() {
        for shape in mixin.areas.shapes() {
            if let Some(center) = shape.center() {
                return Some(center);
            }
        }
        let link_id = mixin.areas.link.puid.id;
        if link_id != 0
            && let Some(target) = system.action(ActionHandle::new(link_id))
            && let Some(center) = first_area_center(system, target, visited)
        {
            return Some(center);
        }
    }
    None
}

impl HapSystem<'_> {
    /// World center of the first shape on `action_id` or its linked area actions.
    pub fn action_area_center(self, action_id: u32) -> Option<cVec3> {
        let action = self.action(ActionHandle::new(action_id))?;
        let mut visited = HashSet::new();
        first_area_center(self, action, &mut visited)
    }
}
