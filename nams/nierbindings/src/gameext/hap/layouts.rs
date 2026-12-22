//! Entity layouts.
#![deny(unsafe_op_in_unsafe_fn)]

use std::collections::HashSet;
use std::iter::successors;
use std::marker::PhantomData;
use std::mem::{swap, zeroed};
use std::ptr::{from_ref, null_mut};

use crate::bindings::GameGlobals;
use crate::bindings::Hw::cVec3;
use crate::bindings::Math::cVec4;
use crate::bindings::app::EntityLayout;
use crate::bindings::app::Enums::eObj;
use crate::bindings::cModel::Behavior::Behavior;
use crate::bindings::cModel::Entity::EntityHandle;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    AssignMetaParamHandle, ReleaseMetaParamHandle, app_EntityLayout_GetByID,
    app_EntityLayout_GetState, app_EntityLayout_ctor, app_EntityLayout_get_by_scene_id,
    app_entity_layout_MatrixGet_get_rotation, hap_EntityLayoutAction_Allocate,
};
use crate::bindings::hap::Actions::Mixins::EntityLayout::EntityLayoutsMixin;
use crate::bindings::hap::{EnemyGenerator, EntityLayoutAction, LayoutState, MetaParamHandle};
use crate::bindings::lib::Archive;
use crate::gameext::threads::Scene;

use super::action::{ActionHandle, ActionMut, ActionRef};
use super::list::ListMut;
use super::system::HapSystem;

/// An owned parameter handle staged under an exclusive scene borrow.
pub struct LayoutParamEdit<'t> {
    pending: MetaParamHandle,
    destination: Option<&'t mut MetaParamHandle>,
    _scene: PhantomData<&'t mut Scene<'t>>,
}

impl<'t> LayoutParamEdit<'t> {
    fn empty() -> Self {
        Self { pending: MetaParamHandle { handle: 0 }, destination: None, _scene: PhantomData }
    }

    /// Starts with an empty parameter block for archive conversion.
    pub fn detached(_scene: &'t mut Scene<'_>) -> Self {
        Self::empty()
    }

    #[allow(deprecated)]
    fn for_layout(layout: &'t mut EntityLayout) -> Self {
        let mut edit = Self::empty();
        // SAFETY: both handles are live and the scene borrow keeps the placement exclusive.
        unsafe { AssignMetaParamHandle(&mut edit.pending, &mut layout.param) };
        edit.destination = Some(&mut layout.param);
        edit
    }

    /// Resolves a loaded placement by its ID and retains its current parameters.
    #[allow(deprecated)]
    pub fn loaded(_scene: &'t mut Scene<'_>, id: u32) -> Option<Self> {
        // SAFETY: the lookup returns a live placement and the scene borrow excludes competing edits.
        let layout = unsafe { app_EntityLayout_GetByID(id).as_mut() }?;
        Some(Self::for_layout(layout))
    }

    /// Resolves a placement within one exclusively borrowed list.
    pub fn in_list(list: &'t mut ListMut<'_>, id: u32) -> Option<Self> {
        // SAFETY: the list view holds the scene borrow and keeps its action array live.
        let actions = unsafe { &(*list.as_ptr()).hapActionArray };
        for &ptr in actions.as_slice() {
            // SAFETY: each populated slot owns a live action for the duration of the list borrow.
            let Some(action) = (unsafe { ptr.as_mut() }) else { continue };
            // SAFETY: the list is exclusive and each mixin is linked once on its owner.
            for section in unsafe { action.mixins.all_mut::<EntityLayoutsMixin>() } {
                if let Some(layout) = (&mut section.layouts.arr).into_iter().find(|layout| layout.id() == id) {
                    return Some(Self::for_layout(layout));
                }
            }
        }
        None
    }

    /// The content key of this block, or zero for an empty block.
    pub fn key(&self) -> u32 {
        self.pending.handle
    }

    /// Transfers the staged parameters through the archive's named param section.
    pub fn archive(&mut self, archive: &mut Archive) -> bool {
        let mut default = MetaParamHandle { handle: 0 };
        if !archive.has_data() {
            return archive.read_param_property_or(c"param", &mut self.pending, &mut default);
        }
        let mut incoming = Self::empty();
        if !archive.read_param_property_or(c"param", &mut incoming.pending, &mut default) {
            return false;
        }
        swap(&mut self.pending, &mut incoming.pending);
        true
    }

    /// Assigns the staged handle to the selected placement.
    #[allow(deprecated)]
    pub fn commit(mut self) -> bool {
        let Some(destination) = self.destination.take() else { return false };
        // SAFETY: the destination is exclusively borrowed and pending owns its reference until drop.
        unsafe { AssignMetaParamHandle(destination, &mut self.pending) };
        true
    }
}

impl Drop for LayoutParamEdit<'_> {
    #[allow(deprecated)]
    fn drop(&mut self) {
        // SAFETY: pending holds exactly one owned reference or the empty handle under the scene borrow.
        unsafe { ReleaseMetaParamHandle(&mut self.pending) };
    }
}

impl EntityLayoutAction {
    /// Builds an empty entity layout action in place over `self`: its action base, its three layout sections and its parameter block, linked to it; what `self` held is overwritten, not freed.
    #[allow(deprecated)]
    pub fn construct(&mut self) {
        unsafe { hap_EntityLayoutAction_Allocate(self) };
    }
}

impl EntityLayout {
    /// A layout that belongs to no layout section.
    pub fn new_detached() -> Self {
        unsafe {
            let mut layout = zeroed();
            app_EntityLayout_ctor(&mut layout, null_mut());
            layout
        }
    }

    /// The layout with `scene_id`.
    #[allow(deprecated)]
    pub fn from_scene_id(scene_id: u32) -> Option<&'static mut EntityLayout> {
        unsafe { app_EntityLayout_get_by_scene_id(scene_id).as_mut() }
    }

    /// The layout with `id`, the id a puid names it by.
    #[allow(deprecated)]
    pub fn from_id(id: u32) -> Option<&'static EntityLayout> {
        unsafe { app_EntityLayout_GetByID(id).as_ref() }
    }

    /// Mutable reference to the layout with `id`, the id a puid names it by.
    #[allow(deprecated)]
    pub fn from_id_mut(id: u32) -> Option<&'static mut EntityLayout> {
        // SAFETY: returns a live layout pointer or null when no layout has `id`.
        unsafe { app_EntityLayout_GetByID(id).as_mut() }
    }

    /// The id a puid names the layout by.
    pub fn id(&self) -> u32 {
        self.scene_id
    }

    /// Layout alias string when present and non-empty.
    pub fn alias_str(&self) -> Option<String> {
        (!self.alias.inner.is_null())
            .then(|| self.alias.to_string())
            .filter(|s| !s.is_empty())
    }

    /// Owning HAP action id when the layout belongs to a mixin attached to an action.
    pub fn owner_action_id(&self) -> Option<u32> {
        // SAFETY: a layout lives inside its mixin, and the mixin inside its action's list.
        let mixin = unsafe { self.mixin.as_ref() }?;
        let owner = unsafe { mixin.m_list.as_ref() }.and_then(|list| unsafe { list.owner.as_ref() })?;
        Some(owner.id)
    }

    /// How far the layout's object has got through being loaded.
    #[allow(deprecated)]
    pub fn state(&self) -> LayoutState {
        // SAFETY: the layout is live.
        unsafe { app_EntityLayout_GetState(from_ref(self).cast_mut()) }
    }

    /// Live entity position when spawned, otherwise the placement's authored world position.
    pub fn world_position(&self) -> cVec3 {
        if let Some(behavior) = self.entity_handle.get_behavior_mut::<Behavior>() {
            behavior.get_pos()
        } else {
            self.position
        }
    }

    /// Placement rotation in world space, combined with its parent matrix when one resolves.
    #[allow(deprecated)]
    pub fn world_rotation(&self) -> cVec3 {
        // SAFETY: a layout's `mixin` pointer is null or its owning `EntityLayoutsMixin`.
        let Some(mixin) = (unsafe { self.mixin.as_ref() }) else {
            return self.rotation;
        };
        let mut local_rot = cVec4::from(self.rotation);
        let mut out = cVec4::zero();
        // SAFETY: `mixin.parent` and `local_rot` are read-only inputs and `out` is a valid output local.
        unsafe {
            app_entity_layout_MatrixGet_get_rotation(
                from_ref(&mixin.parent).cast_mut(),
                &mut out,
                &mut local_rot,
            );
        }
        out.into()
    }
}

impl<'t> HapSystem<'t> {
    /// Every layout built in memory, whether its action's list is active or not, in the order of
    /// the layout chain.
    pub fn loaded_layouts(self) -> impl Iterator<Item = &'t EntityLayout> {
        // SAFETY: the token keeps the chain and its layouts unchanged for `'t`.
        let head = unsafe { (*GameGlobals::ptr()).g_EntityLayoutsMixins.as_ptr().read() };
        successors(unsafe { head.as_ref() }, |mixin| unsafe { mixin.next.as_ref() })
            .flat_map(|mixin| mixin.layouts.arr.as_slice())
    }

    /// The layout with `id`, as a puid finds it.
    pub fn layout(self, id: u32) -> Option<&'t EntityLayout> {
        EntityLayout::from_id(id)
    }

    /// The layout with `id`, falling back to a scan over loaded layouts when not indexed.
    pub fn layout_by_id(self, id: u32) -> Option<&'t EntityLayout> {
        self.layout(id)
            .or_else(|| self.loaded_layouts().find(|layout| layout.id() == id))
    }

    /// The action that sets `layout`, when that action is in an active list.
    pub fn active_owner(self, layout: &EntityLayout) -> Option<ActionRef<'t>> {
        self.action(ActionHandle::new(layout.owner_action_id()?))
    }
}

impl<'t> ActionRef<'t> {
    /// The placements the action sets, the last linked section first.
    pub fn layouts(self) -> impl Iterator<Item = &'t EntityLayout> {
        self.mixins::<EntityLayoutsMixin>()
            .flat_map(|section| section.layouts.arr.as_slice())
    }

    /// Deduplicated non-zero entity handles owned by this action's layouts and enemy generator.
    pub fn entity_handles(self) -> Vec<EntityHandle> {
        let mut seen = HashSet::new();
        let mut out = Vec::new();
        let mut push = |handle: EntityHandle| {
            if handle.handle != 0 && seen.insert(handle.handle) {
                out.push(handle);
            }
        };
        for layout in self.layouts() {
            push(layout.entity_handle);
        }
        if let Some(generator) = self.downcast::<EnemyGenerator>() {
            for enemy in generator.enemies.arr.as_slice() {
                push(enemy.em_handle.em);
            }
        }
        out
    }
}

/// A placement, writable while the `Scene` token is borrowed exclusively.
pub struct LayoutMut<'a> {
    layout: &'a mut EntityLayout,
}

impl LayoutMut<'_> {
    /// The placement for reading.
    pub fn get(&self) -> &EntityLayout {
        self.layout
    }

    /// Sets the object the placement creates.
    pub fn set_object(&mut self, object: eObj) {
        self.layout.objId = object;
    }

    /// Sets the placement's position, in the space of its layout section's parent when that parent resolves, else in world space.
    pub fn set_position(&mut self, position: cVec3) {
        self.layout.position = position;
    }

    /// Sets the rotation as euler angles.
    pub fn set_rotation(&mut self, rotation: cVec3) {
        self.layout.rotation = rotation;
    }

    /// Sets the placement's scale on x, y and z, applied with its position and rotation when its transform is built.
    pub fn set_scale(&mut self, x: f32, y: f32, z: f32) {
        self.layout.scale_x = x;
        self.layout.scale_y = y;
        self.layout.scale_z = z;
    }

    /// Sets the three values the created object is set up with.
    pub fn set_setup(&mut self, set_type: i32, set_rtn: i32, set_flag: i32) {
        self.layout.setType = set_type;
        self.layout.setRtn = set_rtn;
        self.layout.setFlag = set_flag;
    }
}

impl ActionMut<'_> {
    /// The placements the action sets, writable; they apply when the action creates its objects.
    pub fn layouts_mut(&mut self) -> impl Iterator<Item = LayoutMut<'_>> {
        // SAFETY: `LayoutMut` writes only plain values of a placement.
        unsafe { self.mixins_mut::<EntityLayoutsMixin>() }
            .flat_map(|section| (&mut section.layouts.arr).into_iter())
            .map(|layout| LayoutMut { layout })
    }
}
