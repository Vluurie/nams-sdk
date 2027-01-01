//! Mixins: the parts of an action's XML that action kinds share.
//!
//! A mixin is what it is in Dart: behavior a class takes on without inheriting it. Here it is also a
//! piece of the HAP XML. Every action node starts with what all actions have, code, name, id and
//! attribute. What follows depends on the kind, and the recurring elements are each parsed by a
//! mixin: `<location>` by a location mixin, `<area>` by an action-area mixin, `<layouts>` by an
//! entity-layouts mixin. The action's parser calls them one after the other. A parsed mixin is
//! linked into the action's mixin list, and whoever needs it later walks that list and asks for the
//! mixin of the right type.
//!
//! ```text
//!   <action>
//!     <code str="CameraTargetAction">…</code> · name · id · attribute    the action itself
//!     <location>                                  ──► LocationMixin      a position and rotation,
//!       <position>322.17 -39.93 958.19</position>                        or a parent by puid
//!     </location>
//!     <area>                                      ──► ActionAreaMixin    the regions the player is
//!       <value><code str="app::area::BoxArea"/>                          tested against, any one
//!         <position/><rotation/><scale/></value>                        counts
//!     </area>
//!   </action>
//! ```
//!
//! A puid, which one action points at another object with, is itself built on this: the mixin that owns
//! ids of that kind, plus the id, and that mixin resolves it to the object.

use std::ffi::CStr;
use std::iter::successors;
use std::mem::{transmute, zeroed};
use std::ptr::{from_ref, null_mut};

use crate::HasVTable;
use crate::bindings::Math::Matrix4x4f;
use crate::bindings::app::Enums::eObj;
use crate::bindings::app::Location;
use crate::bindings::app::area::Area;
use crate::bindings::datagen::{HAP_ACTION_AREA_MIXIN_VT, HAP_ACTION_MIXIN_VT};
use crate::bindings::funcgen::Funcs::{
    GetTypeID_CommandsMixin, GetTypeID_LocationMixin, GetTypeID_MultiConditionMixin,
    hap_ActionAreaMixin_GetTypeID_ActionAreaMixin, hap_ActionAreas_Default,
    hap_CommandsMixin_reset, hap_CommandsMixin_send, hap_EntityLayoutsMixin_vGetTypeID,
};
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    LinkMixinToAction_lt_TE_gt_, app_entity_layout_MatrixGet_get_rotation, hap_ActionAreas_IsHit,
    hap_ActionAreas_IsPlayerHit, hap_BezierCurveMixinT_AdvanceAlongCurve,
    hap_BezierCurveMixinT_IsProgressPastLastSegment,
};
use crate::bindings::hap::Actions::Mixins::ActionAreaMixin;
use crate::bindings::hap::Actions::Mixins::EntityLayout::{
    EntityLayoutsMixin, EntityLayoutsMixins,
};
use crate::bindings::hap::CommandsMixin::CommandsMixin;
use crate::bindings::hap::ConditionMixins::MultiConditionMixin;
use crate::bindings::hap::{
    Action, ActionAreas, ActionMixinList, BezierCurveMixinT_BezierCurveAction_MyNode,
    LocationMixin, Mixin_Action, Mixin_ClassClass, Puid, VT_Mixin_Action,
};
use crate::bindings::lib::TypeId;
use crate::gameext::HashedStr;
use crate::gameext::threads::Scene;
use crate::{
    CStrPtr,
    bindings::{Hw::cVec3, Math::cVec4, funcgen::Funcs::hap_LocationMixin_Default},
};

/// A mixin class an action's mixin list can be searched for.
///
/// # Safety
/// `Self` is `repr(C)` and starts with `Mixin_Action`, and every mixin whose type check accepts
/// [`ActionMixinClass::type_id`] is a `Self`.
pub unsafe trait ActionMixinClass {
    /// The class's type id: its mixins, and the mixins of classes built on it, accept it.
    fn type_id() -> TypeId;
}

// SAFETY: `ActionAreaMixin` starts with `ActionMixin`, which starts with `Mixin_Action`; only area
// mixins accept the area mixin's type id.
unsafe impl ActionMixinClass for ActionAreaMixin {
    fn type_id() -> TypeId {
        unsafe { hap_ActionAreaMixin_GetTypeID_ActionAreaMixin() }
    }
}

// SAFETY: as for `ActionAreaMixin`, with the location mixin's type id.
unsafe impl ActionMixinClass for LocationMixin {
    fn type_id() -> TypeId {
        unsafe { GetTypeID_LocationMixin() }
    }
}

// SAFETY: as for `ActionAreaMixin`, with the layout section mixin's type id.
unsafe impl ActionMixinClass for EntityLayoutsMixin {
    fn type_id() -> TypeId {
        unsafe { hap_EntityLayoutsMixin_vGetTypeID() }
    }
}

// SAFETY: `CommandsMixin` starts with `ActionMixin` and checks `GetTypeID_CommandsMixin`.
unsafe impl ActionMixinClass for CommandsMixin {
    #[allow(deprecated)]
    fn type_id() -> TypeId {
        unsafe { GetTypeID_CommandsMixin() }
    }
}

// SAFETY: `MultiConditionMixin` starts with `ActionMixin` and checks `GetTypeID_MultiConditionMixin`.
unsafe impl ActionMixinClass for MultiConditionMixin {
    #[allow(deprecated)]
    fn type_id() -> TypeId {
        unsafe { GetTypeID_MultiConditionMixin() }
    }
}

impl CommandsMixin {
    /// Dispatches all commands owned by this mixin.
    #[allow(deprecated)]
    pub fn send(&mut self) -> i32 {
        unsafe { hap_CommandsMixin_send(self) }
    }

    /// Resets the dispatch state of all commands owned by this mixin.
    #[allow(deprecated)]
    pub fn reset(&mut self) {
        unsafe { hap_CommandsMixin_reset(self) };
    }
}

/// The mixin a list link points at: `None` at the end of the list (-1) and for an unlinked slot
/// (null).
fn linked(link: *mut Mixin_Action) -> Option<*mut Mixin_Action> {
    (!link.is_null() && link as usize != usize::MAX).then_some(link)
}

/// The mixins a list links, the last linked first.
fn links(head: *mut Mixin_Action) -> impl Iterator<Item = *mut Mixin_Action> {
    // SAFETY: every link of a list is a live mixin of the list's action.
    successors(linked(head), |&mixin| linked(unsafe { (*mixin).m_next }))
}

impl Mixin_ClassClass {
    /// Whether the mixin is of the class with `type_id` or built on it, by its own type check;
    /// `false` for a mixin without a vtable.
    pub fn is(&self, type_id: TypeId) -> bool {
        let Some(vt) = (unsafe { self.vt.as_ref() }) else {
            return false;
        };
        // SAFETY: slot 1 takes the mixin and the id and only reads.
        unsafe { (vt.ValidateTypeID)((&raw const *self).cast_mut(), type_id) }
    }
}

impl Mixin_Action {
    /// Whether the mixin is of the class with `type_id` or built on it, by its own type check;
    /// `false` for a mixin without a vtable.
    pub fn is(&self, type_id: TypeId) -> bool {
        let Some(vt) = (unsafe { self.vt.as_ref() }) else {
            return false;
        };
        // SAFETY: slot 1 takes the mixin and the id and only reads.
        unsafe { (vt.ValidateTypeID)((&raw const *self).cast_mut(), type_id) }
    }

    /// Links the mixin into `action`'s mixin list.
    ///
    /// # Safety
    /// The mixin is part of `action`, has its class's vtable, and is neither moved nor freed while
    /// the action lives.
    #[allow(deprecated)]
    pub unsafe fn link_to(&mut self, action: &mut Action) {
        unsafe { LinkMixinToAction_lt_TE_gt_(self, action) };
    }
}

impl ActionMixinList {
    /// Every mixin of class `T` or of a class built on it, the last linked first, as pointers into
    /// the action; the first is the one the game's own lookup returns.
    pub fn all_ptr<T: ActionMixinClass>(&self) -> impl Iterator<Item = *mut T> {
        let type_id = T::type_id();
        links(self.head)
            // SAFETY: as for `links`.
            .filter(move |&mixin| unsafe { (*mixin).is(type_id) })
            .map(|mixin| mixin.cast::<T>())
    }

    /// [`ActionMixinList::all_ptr`] as references.
    ///
    /// # Safety
    /// No `&mut` into the action's mixins exists while the references live.
    pub unsafe fn all<'a, T: ActionMixinClass + 'a>(&'a self) -> impl Iterator<Item = &'a T> {
        self.all_ptr::<T>().map(|mixin| unsafe { &*mixin })
    }

    /// [`ActionMixinList::all_ptr`] as writable references.
    ///
    /// # Safety
    /// No other reference into the action's mixins exists while the references live, and no
    /// mixin is linked twice.
    pub unsafe fn all_mut<'a, T: ActionMixinClass + 'a>(
        &'a mut self,
    ) -> impl Iterator<Item = &'a mut T> {
        self.all_ptr::<T>().map(|mixin| unsafe { &mut *mixin })
    }
}

impl LocationMixin {
    /// * `pos`: The new position
    /// * `rot`: The new rotation
    /// * `code`: The CRC32 code of the parent object, this will be for app::EntityLayout or for hap::SceneEntities.
    /// * `id`: The ID of the parent object it should reference to.
    /// * `n_parts`: The index used to get the matrix of the target ref.
    pub fn update(&mut self, pos: cVec4, rot: cVec4, code: u32, id: u32, n_parts: u32) {
        self.location.position = pos;
        self.location.rotation = rot;
        if id != 0 && code != 0 {
            self.with_parent(code, id, n_parts);
        }
    }

    /// Makes the location relative to the object with `id` among the objects of the class whose
    /// name has crc `code`; unchanged when that class owns no ids.
    pub fn with_parent(&mut self, code: u32, id: u32, n_parts: u32) -> &mut Self {
        if let Some(puid) = Puid::of(code, id) {
            self.location
                .parent
                .set(&puid, n_parts.try_into().unwrap_or(-1));
        }
        self
    }

    /// The `code` of the class of the object the location is relative to; 0 when it has none.
    pub fn get_parent_code(&self) -> u32 {
        self.location.parent.puid.code()
    }
}

impl Location {
    /// The world matrix of the object this location is given relative to, `None` when it names
    /// no parent or the parent does not resolve.
    pub fn parent_matrix(&self) -> Option<Matrix4x4f> {
        self.parent.world_matrix()
    }

    /// The location's position in world space, transformed by its parent matrix when one resolves.
    pub fn world_position(&self) -> cVec4 {
        self.parent_matrix()
            .map_or(self.position, |matrix| self.position.transform_coord(&matrix))
    }

    /// The location's rotation in world space, combined with its parent matrix when one resolves.
    #[allow(deprecated)]
    pub fn world_rotation(&self) -> cVec4 {
        let mut out = cVec4::zero();
        // SAFETY: `self.parent` and `self.rotation` are read-only inputs and `out` is a valid output local.
        unsafe {
            app_entity_layout_MatrixGet_get_rotation(
                from_ref(&self.parent).cast_mut(),
                &mut out,
                from_ref(&self.rotation).cast_mut(),
            );
        }
        out
    }
}

impl Default for LocationMixin {
    fn default() -> Self {
        unsafe {
            let mut location: LocationMixin = zeroed();

            hap_LocationMixin_Default(&mut location, c"NAMS_Location".as_cptr());

            location
        }
    }
}

impl Default for ActionAreaMixin {
    fn default() -> Self {
        unsafe {
            let mut area: ActionAreaMixin = zeroed();

            hap_ActionAreas_Default(&mut area.areas);

            area
        }
    }
}

impl ActionAreaMixin {
    /// Builds the mixin in place, named `label`, and links it into `action`.
    ///
    /// # Safety
    /// As for [`Mixin_Action::link_to`].
    pub unsafe fn init(&mut self, label: &'static CStr, action: &mut Action) {
        self.base.base.m_next = null_mut();
        self.base.base.m_list = null_mut();
        self.base.base.vt = HAP_ACTION_MIXIN_VT.as_ptr::<VT_Mixin_Action>();
        self.base.name = label.as_cptr();
        unsafe { hap_ActionAreas_Default(&mut self.areas) };
        self.base.base.vt = HAP_ACTION_AREA_MIXIN_VT.as_ptr::<VT_Mixin_Action>();
        unsafe { self.base.base.link_to(action) };
    }

    /// Whether `point` lies inside any of the mixin's areas.
    pub fn contains_point(&self, point: [f32; 3]) -> bool {
        self.areas.contains_point(point)
    }

    /// The XML element name of this area mixin, when set.
    pub fn label(&self) -> Option<String> {
        // SAFETY: `name` is null or a static NUL-terminated label string.
        unsafe { self.base.name.as_ref() }.and_then(|s| s.to_string().ok())
    }
}

impl ActionAreas {
    /// Whether `pos` lies inside any of the areas: the game's own hit test. A hit on areas with a
    /// layer claims that layer's trigger slot, as the game's own test does.
    #[allow(deprecated)]
    pub fn is_hit(&self, mut pos: cVec4) -> bool {
        // SAFETY: the hit test does not write the areas; it only enters them in the trigger slots.
        unsafe { hap_ActionAreas_IsHit((&raw const *self).cast_mut(), &mut pos) }
    }

    /// True if `point` lies inside this area set.
    pub fn contains_point(&self, point: [f32; 3]) -> bool {
        self.is_hit(cVec4::new(point[0], point[1], point[2], 1.0))
    }

    /// Whether the controlled player currently lies inside any of these areas.
    #[allow(deprecated)]
    pub fn is_player_hit(&self, _scene: &mut Scene<'_>) -> bool {
        // SAFETY: `IsPlayerHit` queries the active player against this area set on the scene thread.
        unsafe { hap_ActionAreas_IsPlayerHit(from_ref(self).cast_mut()) }
    }

    /// Each geometric shape owned directly by this area set.
    pub fn shapes(&self) -> impl Iterator<Item = &Area> {
        self.arr_action_areas
            .as_slice()
            .iter()
            // SAFETY: each entry holds null or a live `Area`.
            .filter_map(|entry| unsafe { entry.shape.as_ref() })
    }

    /// Whether `pos` lies inside any owned shape without mutating trigger slots.
    pub fn contains_point_readonly(&self, pos: cVec4) -> bool {
        self.shapes().any(|shape| shape.contains_point(pos))
    }

    /// The type id of the mixin the areas' link names; 0 when they link nothing.
    pub fn get_link_code(&self) -> u32 {
        if self.link.puid.id == 0 {
            return 0;
        }
        // SAFETY: a puid's mixin is null or one of the static puid mixins.
        unsafe { self.link.puid.mixin.as_ref() }
            .map_or(0, |mixin| u32::from(unsafe { (mixin.vt().get_type_id)() }))
    }
}

/// Difficulty enum for entity layouts
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayoutDifficulty {
    Normal = 0,
    Hard = 1,
    Extreme = 2,
}

impl EntityLayoutsMixins {
    /// Overwrites the placement at `layout_index` of the difficulty set `difficulty` (0 `normal`, 1 `hard`, 2 `extream`) with the given object, position, rotation, scale, alias, delay, setup values and flags; an empty `alias` keeps the old one, and another difficulty or an index out of range does nothing.
    #[allow(clippy::too_many_arguments)]
    pub fn update_layout(
        &mut self,
        difficulty: i32,
        layout_index: usize,
        obj_id: i32,
        pos: cVec3,
        rot: cVec3,
        scale: [f32; 3],
        alias: &str,
        delay: f32,
        set_type: i32,
        set_rtn: i32,
        set_flag: i32,
        flags: u32,
    ) {
        let layouts_mixin = match difficulty {
            0 => &mut self.normal,
            1 => &mut self.hard,
            2 => &mut self.extreme,
            _ => return,
        };

        if layout_index >= layouts_mixin.layouts.arr.len() {
            return;
        }

        let layout = &mut layouts_mixin.layouts.arr[layout_index];

        layout.objId = unsafe { transmute::<i32, eObj>(obj_id) };
        layout.position = pos;
        layout.rotation = rot;
        layout.scale_x = scale[0];
        layout.scale_y = scale[1];
        layout.scale_z = scale[2];

        if !alias.is_empty()
            && let Some(hashed) = HashedStr::new(alias)
        {
            layout.alias = hashed.into_handle();
        }

        layout.spawn_delay = delay;
        layout.setType = set_type;
        layout.setRtn = set_rtn;
        layout.setFlag = set_flag;
        layout.flags = flags;
    }

    /// How many placements the `normal`, `hard` and `extream` sets hold together.
    pub fn total_layout_count(&self) -> usize {
        self.normal.layouts.arr.len() + self.hard.layouts.arr.len() + self.extreme.layouts.arr.len()
    }
}

impl BezierCurveMixinT_BezierCurveAction_MyNode {
    /// Advances along this curve by `distance` from `progress`, returning the new progress and sampled position.
    #[allow(deprecated)]
    pub fn advance_along_curve(&self, distance: f32, progress: f32) -> (f32, cVec4) {
        if !(distance.is_finite() && progress.is_finite()) {
            return (progress, cVec4::zero());
        }
        let mut out_pos = cVec4::zero();
        // SAFETY: `self` is a live bezier curve mixin, `out_pos` is a valid local, and the callee only reads `self`.
        let next_progress = unsafe {
            hap_BezierCurveMixinT_AdvanceAlongCurve(
                from_ref(self).cast_mut(),
                &mut out_pos,
                distance,
                progress,
            )
        };
        (next_progress, out_pos)
    }

    /// Whether `progress` has passed the final segment of this curve.
    #[allow(deprecated)]
    pub fn is_past_last_segment(&self, progress: f32) -> bool {
        if !progress.is_finite() {
            return false;
        }
        // SAFETY: `self` is a live bezier curve mixin and the callee only reads its segment count.
        unsafe {
            hap_BezierCurveMixinT_IsProgressPastLastSegment(from_ref(self).cast_mut(), progress)
        }
    }
}
