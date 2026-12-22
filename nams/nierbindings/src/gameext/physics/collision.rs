//! Collision: the solid shape of the world.
//!
//! A model that can be stood on or bumped into carries a collision object next to its visible mesh,
//! built from the `col` file in the object's own archive. The collision manager owns every such
//! object that is registered, and every question put to the world goes through the manager. An
//! object and each part of it carry a layer, so a question can be about one kind of surface only.
//!
//! ```text
//!   collision manager ── registered objects ── named parts, each with a layer ── shapes
//!   a ray or a sweep ──► the manager ──► the matching parts ──► the nearest surface
//! ```
//!
//! Only the nearest surface counts, and a surface the question starts behind does not exist for it.
//! That is why a player can slip through a wall. The ray in `raycast` is the simplest question.

use std::marker::PhantomData;
use std::ptr::{NonNull, from_ref};
use std::slice;

use nams_sdk_derive::with_unchecked;

use crate::bindings::BOOL;
use crate::bindings::Fw::{
    CollisionCapsule, CollisionChannel, CollisionHitInfo, CollisionShapeType, CollisionSphere,
    RayTraceQuery, RayTraceStruct2, RaytraceParam, cBoundingBox, cCollisionDataObjectImpl,
    cCollisionDataSegment, cCollisionObjectName,
};
use crate::bindings::Hw::cVec3;
use crate::bindings::Math::{Matrix4x4f, cVec4};
use crate::bindings::cModel::Behavior::{Entity, GravityZone};
use crate::bindings::cModel::BehaviorEx::ExCollision;
use crate::bindings::cModel::Collision::{
    CPolygonComponent, MeshMap, cCollisionDataEntry, cCollisionDataObjectManager,
    cCollisionTreeNode,
};
use crate::bindings::cModel::Entity::{CollisionHitResult, EntityHandle};
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    Collision_SweepCapsuleByChannelPreset, ExCollision_ClearFlags, ExCollision_CommitFramePos,
    ExCollision_GetOOBMax, ExCollision_ResetHitResult, ExCollision_ResetIfDisabled,
    ExCollision_ResolvePenetrationDisplacement, ExCollision_SetFlags, ExCollision_SetLayerMasks,
    ExCollision_SetPositions, ExCollision_SetScenePropIndex, ExCollision_SetupRayCheck,
    ExCollision_SetupSphereCheck, ExCollision_SyncMinFromOOBMax, ExCollision_TransformPrevPos,
    ExCollision_UpdateCapsuleSweep, ExCollision_UpdateRayCollision,
    ExCollision_update_bounds_from_OOB_check, GravityZone_InitBox_Fixed_A,
    GravityZone_InitCylinder_Pull, GravityZone_InitCylinder_Push, GravityZone_InitSphere_Pull,
    cCollisionDataObjectImpl_GetScenePropIndex, cCollisionDataObjectImpl_RegisterCollision,
    cCollisionDataObjectImpl_SetCollisionEnabled,
};
use crate::game_globals;
use crate::gameext::threads::Scene;
use crate::zeroed_unchecked;

/// Sweeps a capsule of `radius` from `start` to `end` against world geometry on `channel`, returning the hit info when blocked.
#[with_unchecked]
#[allow(deprecated)]
pub fn sweep_capsule(
    _scene: &Scene<'_>,
    mut start: cVec4,
    mut end: cVec4,
    radius: f32,
    channel: CollisionChannel,
) -> Option<CollisionHitInfo> {
    if !(start.is_finite() && end.is_finite() && radius.is_finite() && radius >= 0.0) {
        return None;
    }
    // SAFETY: `CollisionHitInfo` is a plain POD struct filled by the sweep on hit.
    let mut hit: CollisionHitInfo = unsafe { zeroed_unchecked() };
    // SAFETY: `&Scene` protects the collision manager and all local pointers are valid for the call.
    let ok = unsafe {
        Collision_SweepCapsuleByChannelPreset(&mut hit, &mut start, &mut end, radius, channel)
    };
    ok.then_some(hit)
}

impl ExCollision {
    /// Resets swept collision bounds on this extension after a direct position change.
    #[allow(deprecated)]
    pub fn update_bounds(&mut self) {
        // SAFETY: `self` is a valid mutable `ExCollision`.
        unsafe { ExCollision_update_bounds_from_OOB_check(self) };
    }

    /// Configures a ray collision probe on this extension when not yet configured and `radius` is positive.
    #[allow(deprecated)]
    pub fn setup_ray_check(
        &mut self,
        radius: f32,
        mut direction: cVec4,
        bone_id: Option<u16>,
        mut offset: cVec4,
        segment_mask: u32,
        object_mask: u32,
    ) {
        // SAFETY: `self` is a valid mutable `ExCollision` and local vectors are read during the call.
        unsafe {
            ExCollision_SetupRayCheck(
                self,
                radius,
                &mut direction,
                bone_id.map_or(-1, i32::from),
                &mut offset,
                segment_mask as i32,
                object_mask as i32,
            );
        }
    }

    /// Configures a sphere overlap collision probe on this extension when not yet configured and `radius` is positive.
    #[allow(deprecated)]
    pub fn setup_sphere_check(
        &mut self,
        radius: f32,
        bone_id: Option<u16>,
        mut offset: cVec4,
        segment_mask: u32,
        object_mask: u32,
    ) {
        // SAFETY: `self` is a valid mutable `ExCollision` and `offset` is a local read during the call.
        unsafe {
            ExCollision_SetupSphereCheck(
                self,
                radius,
                bone_id.map_or(-1, i32::from),
                &mut offset,
                segment_mask as i32,
                object_mask as i32,
            );
        }
    }

    /// Sets the collision segment and object layer bitmasks used by subsequent probes.
    #[allow(deprecated)]
    pub fn set_layer_masks(&mut self, segment_mask: u32, object_mask: u32) {
        // SAFETY: `self` is a valid mutable `ExCollision`.
        unsafe { ExCollision_SetLayerMasks(self, segment_mask, object_mask) };
    }

    /// Sets the scene prop index used by this extension's collision raytrace queries.
    #[allow(deprecated)]
    pub fn set_scene_prop_index(&mut self, scene_prop_index: i32) {
        unsafe { ExCollision_SetScenePropIndex(self, scene_prop_index) };
    }

    /// Sets bits in the segment-layer exclude mask applied to collision raycasts.
    #[allow(deprecated)]
    pub fn set_exclude_flags(&mut self, flags: u32) {
        // SAFETY: `self` is a valid mutable `ExCollision`.
        unsafe { ExCollision_SetFlags(self, flags) };
    }

    /// Clears bits in the segment-layer exclude mask applied to collision raycasts.
    #[allow(deprecated)]
    pub fn clear_exclude_flags(&mut self, flags: u32) {
        // SAFETY: `self` is a valid mutable `ExCollision`.
        unsafe { ExCollision_ClearFlags(self, flags) };
    }

    /// Sets both previous and current probe anchor positions to `pos`.
    #[allow(deprecated)]
    pub fn set_positions(&mut self, mut pos: cVec4) {
        // SAFETY: `self` is a valid mutable `ExCollision` and `pos` is a local read during the call.
        unsafe { ExCollision_SetPositions(self, &mut pos) };
    }

    /// Transforms the stored previous-frame anchor position by `matrix`.
    #[allow(deprecated)]
    pub fn transform_prev_pos(&mut self, matrix: &Matrix4x4f) {
        // SAFETY: `self` is a valid mutable `ExCollision` and `TransformPrevPos` only reads `matrix`.
        unsafe { ExCollision_TransformPrevPos(self, from_ref(matrix).cast_mut()) };
    }

    /// Computes the current world-space probe anchor from the owner bone and local offset.
    #[allow(deprecated)]
    pub fn current_anchor_pos(&self) -> cVec4 {
        let mut out = cVec4::zero();
        // SAFETY: `self` is a live `ExCollision`, `GetOOBMax` only reads it, and `out` is a local.
        unsafe { ExCollision_GetOOBMax(from_ref(self).cast_mut(), &mut out) };
        out
    }

    /// Recomputes and stores the current probe anchor position when non-zero and finite.
    #[allow(deprecated)]
    pub fn sync_current_pos(&mut self) {
        // SAFETY: `self` is a valid mutable `ExCollision`.
        unsafe { ExCollision_SyncMinFromOOBMax(self) };
    }

    /// Executes the configured ray, sphere, or capsule probe against world geometry and returns whether it hit.
    #[allow(deprecated)]
    pub fn update_ray_collision(&mut self) -> bool {
        // SAFETY: `self` is a valid mutable `ExCollision`.
        unsafe { ExCollision_UpdateRayCollision(self) }.get()
    }

    /// Sweeps between the previous and current anchor positions and pushes the owner out of blocking geometry.
    #[allow(deprecated)]
    pub fn update_capsule_sweep(&mut self) {
        // SAFETY: `self` is a valid mutable `ExCollision`.
        unsafe { ExCollision_UpdateCapsuleSweep(self) };
    }

    /// Applies penetration push-out to the owner skeleton along the last recorded collision contact.
    #[allow(deprecated)]
    pub fn resolve_penetration(&mut self) {
        // SAFETY: `self` is a valid mutable `ExCollision`.
        unsafe { ExCollision_ResolvePenetrationDisplacement(self) };
    }

    /// Copies the current clip-enabled state and anchor position into the previous-frame slots.
    #[allow(deprecated)]
    pub fn commit_frame_pos(&mut self) {
        // SAFETY: `self` is a valid mutable `ExCollision`.
        unsafe { ExCollision_CommitFramePos(self) };
    }

    /// Clears the stored hit position, bounding box, and surface metadata.
    #[allow(deprecated)]
    pub fn reset_hit_result(&mut self) {
        // SAFETY: `self` is a valid mutable `ExCollision`.
        unsafe { ExCollision_ResetHitResult(self) };
    }

    /// Clears hit state and raytrace masks when clipping is currently disabled.
    #[allow(deprecated)]
    pub fn reset_if_disabled(&mut self) {
        // SAFETY: `self` is a valid mutable `ExCollision`.
        unsafe { ExCollision_ResetIfDisabled(self) };
    }

    /// Whether collision clipping is enabled on this extension for the current frame.
    pub fn is_clip_enabled(&self) -> bool {
        self.clip_enabled_one != 0
    }

    /// Enables or disables collision clipping for the current frame.
    pub fn set_clip_enabled(&mut self, enabled: bool) {
        self.clip_enabled_one = i32::from(enabled);
    }

    /// Whether the most recent probe recorded a collision hit.
    pub fn has_hit(&self) -> bool {
        self.m_bCollison != 0
    }

    /// World-space contact position of the most recent collision hit.
    pub fn hit_position(&self) -> cVec4 {
        self.hit_result.hit_position
    }

    /// Collision layer mask recorded from the struck surface.
    pub fn hit_layer_mask(&self) -> i32 {
        self.hit_result.hit_collision_layer_mask
    }

    /// Whether a probe shape has been configured on this extension.
    pub fn is_configured(&self) -> bool {
        self.is_configured.get()
    }
}

impl GravityZone {
    /// Configures this gravity zone as a fixed-direction box on `entity` at `bone_index` (`u32::MAX` for root) and registers it with the gravity manager.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn init_box_fixed(
        &mut self,
        _scene: &mut Scene<'_>,
        entity: &mut Entity,
        bone_index: u32,
        mut pos: cVec4,
        mut half_extents: cVec4,
        mut gravity_dir: cVec4,
    ) {
        // SAFETY: `&mut Scene` guards the gravity zone manager and all references/locals are valid for the call.
        unsafe {
            GravityZone_InitBox_Fixed_A(
                self,
                entity,
                bone_index,
                &mut pos,
                &mut half_extents,
                &mut gravity_dir,
            );
        }
    }

    /// Configures this gravity zone as an inward-pulling sphere of `radius` on `entity` at `bone_index` (`u32::MAX` for root) and registers it with the gravity manager.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn init_sphere_pull(
        &mut self,
        _scene: &mut Scene<'_>,
        entity: &mut Entity,
        bone_index: u32,
        mut pos: cVec4,
        radius: f32,
    ) {
        // SAFETY: `&mut Scene` guards the gravity zone manager and all references/locals are valid for the call.
        unsafe { GravityZone_InitSphere_Pull(self, entity, bone_index, &mut pos, radius) };
    }

    /// Configures this gravity zone as an inward-pulling cylinder of `radius` between two bone-relative endpoints on `entity` and registers it with the gravity manager.
    #[with_unchecked]
    #[allow(deprecated)]
    #[allow(clippy::too_many_arguments)]
    pub fn init_cylinder_pull(
        &mut self,
        _scene: &mut Scene<'_>,
        entity: &mut Entity,
        upper_bone_index: u32,
        mut upper_pos: cVec4,
        lower_bone_index: u32,
        mut lower_pos: cVec4,
        radius: f32,
    ) {
        // SAFETY: `&mut Scene` guards the gravity zone manager and all references/locals are valid for the call.
        unsafe {
            GravityZone_InitCylinder_Pull(
                self,
                entity,
                upper_bone_index,
                &mut upper_pos,
                lower_bone_index,
                &mut lower_pos,
                radius,
            );
        }
    }

    /// Configures this gravity zone as an outward-pushing cylinder of `radius` between two bone-relative endpoints on `entity` and registers it with the gravity manager.
    #[with_unchecked]
    #[allow(deprecated)]
    #[allow(clippy::too_many_arguments)]
    pub fn init_cylinder_push(
        &mut self,
        _scene: &mut Scene<'_>,
        entity: &mut Entity,
        upper_bone_index: u32,
        mut upper_pos: cVec4,
        lower_bone_index: u32,
        mut lower_pos: cVec4,
        radius: f32,
    ) {
        // SAFETY: `&mut Scene` guards the gravity zone manager and all references/locals are valid for the call.
        unsafe {
            GravityZone_InitCylinder_Push(
                self,
                entity,
                upper_bone_index,
                &mut upper_pos,
                lower_bone_index,
                &mut lower_pos,
                radius,
            );
        }
    }
}

impl CollisionHitResult {
    /// Whether this swept or raycast collision query recorded a hit.
    pub fn has_hit(&self) -> bool {
        self.has_hit.get()
    }

    /// World-space contact position of the collision hit.
    pub fn hit_pos(&self) -> cVec3 {
        self.hit_pos
    }

    /// World-space contact normal of the collision hit.
    pub fn hit_normal(&self) -> cVec3 {
        self.hit_normal
    }

    /// Resolved actor position after applying penetration push-out.
    pub fn resolved_pos(&self) -> cVec3 {
        self.resolved_pos
    }

    /// Surface normal of the struck collision triangle.
    pub fn tri_normal(&self) -> cVec3 {
        self.tri_normal
    }

    /// Entity handle associated with the struck collision surface, or `None` when static world geometry.
    pub fn hit_entity(&self) -> Option<EntityHandle> {
        self.hit_entity.is_some().then_some(self.hit_entity)
    }

    /// Scripted collision object identifier for the struck surface.
    pub fn hit_scr_id(&self) -> i32 {
        self.hit_scr_id
    }

    /// Collision chunk index for the struck triangle.
    pub fn chunk_index(&self) -> u32 {
        self.chunk_index
    }

    /// Raw surface flag bitmask of the struck collision material.
    pub fn surface_flags(&self) -> u32 {
        self.surface_flags
    }

    /// Surface type code of the struck collision material.
    pub fn surface_type(&self) -> u32 {
        self.surface_type
    }

    /// Auxiliary surface parameter of the struck collision material.
    pub fn surface_param(&self) -> u32 {
        self.surface_param
    }

    /// Collision surface group identifier.
    pub fn surface_group(&self) -> u32 {
        self.surface_group
    }
}

/// The shape array a segment carries, resolved from its shape type.
///
/// `pP_shapes` is untyped because the element type depends on `shape_type`; this
/// is the only safe way to read it.
pub enum CollisionShapes<'a> {
    Sphere(&'a [CollisionSphere]),
    Capsule(&'a [CollisionCapsule]),
    /// Triangles, either batched or flat — both store [`CPolygonComponent`].
    Triangle(&'a [CPolygonComponent]),
}

impl cCollisionDataSegment {
    /// Borrows the shape array as the type `shape_type` selects.
    ///
    /// `None` when the segment has no shapes or reports a type outside the four
    /// known ones.
    pub fn shapes(&self) -> Option<CollisionShapes<'_>> {
        let count = self.nN_polycount_normal;
        if count <= 0 || self.pP_shapes.is_null() {
            return None;
        }
        let count = count as usize;
        unsafe {
            match self.shape_type {
                CollisionShapeType::COLLISION_SHAPE_SPHERE => Some(CollisionShapes::Sphere(
                    slice::from_raw_parts(self.pP_shapes as *const CollisionSphere, count),
                )),
                CollisionShapeType::COLLISION_SHAPE_CAPSULE => Some(CollisionShapes::Capsule(
                    slice::from_raw_parts(self.pP_shapes as *const CollisionCapsule, count),
                )),
                CollisionShapeType::COLLISION_SHAPE_TRIANGLE_BATCHED
                | CollisionShapeType::COLLISION_SHAPE_TRIANGLE_FLAT => {
                    Some(CollisionShapes::Triangle(slice::from_raw_parts(
                        self.pP_shapes as *const CPolygonComponent,
                        count,
                    )))
                }
                _ => None,
            }
        }
    }

    /// Shorthand for [`Self::shapes`] when only triangles are of interest.
    pub fn triangles(&self) -> Option<&[CPolygonComponent]> {
        match self.shapes()? {
            CollisionShapes::Triangle(t) => Some(t),
            _ => None,
        }
    }
}

///Runs a callback for all collision within 'max_dist'
pub fn run_for_each_segment(
    mut callback: impl FnMut(&mut cCollisionObjectName, &mut cCollisionDataSegment),
    max_dist: (cVec3, f32),
) {
    unsafe {
        let mut next_entry = game_globals()
            .pcCollisionDataObjectManager
            .as_mut()
            .and_then(|cmgr| cmgr.m_Data.m_pEntries2.as_mut());
        while let Some(entry) = next_entry.as_mut() {
            if let Some(cdo) = entry.cdo.as_mut()
                && ((cdo.m_boundingBox.m_vMax + cdo.m_boundingBox.m_vMin) / 2.0)
                    .distance(&max_dist.0)
                    < max_dist.1
            {
                if cdo.uMeshCount > 0 {
                    fix_single_col_group(cdo, cdo.p_meshMaps, cdo.uMeshCount, &mut callback);
                }
                if !cdo.col_node.pP_node_bounds.is_null() {
                    recursive_col_group_fix(&raw mut cdo.col_node, 0, cdo, &mut callback);
                }
            }
            next_entry = entry.next.as_mut();
        }
    }
}

///Runs a callback for all collisions
pub fn run_for_each_cdo(mut callback: impl FnMut(&mut cCollisionDataObjectImpl)) {
    unsafe {
        let Some(cdmo) = game_globals().pcCollisionDataObjectManager.as_mut() else {
            return;
        };
        let mut next_entry = cdmo.m_Data.m_pEntries2.as_mut();
        while let Some(entry) = next_entry {
            if let Some(cdo) = entry.cdo.as_mut() {
                callback(cdo);
            }

            next_entry = entry.next.as_mut();
        }
    }
}

fn fix_single_col_group(
    cdo: *mut cCollisionDataObjectImpl,
    maps: *mut MeshMap,
    count: i32,
    callback: &mut impl FnMut(&mut cCollisionObjectName, &mut cCollisionDataSegment),
) {
    unsafe {
        if count > 0 {
            let segment_indexes = slice::from_raw_parts_mut(maps, count as usize);
            for meshmap in segment_indexes {
                let segment_index = meshmap.segment_index;
                let segments = {
                    std::slice::from_raw_parts_mut((*cdo).pM_pSegments, (*cdo).m_nSegments as usize)
                };

                if let Some(segment) = &mut segments.get_mut(segment_index as usize) {
                    let names = {
                        std::slice::from_raw_parts_mut((*cdo).m_pNames, (*cdo).m_nNames as usize)
                    };

                    let name: &mut crate::bindings::Fw::cCollisionObjectName =
                        &mut names[segment.nName_index as usize];

                    callback(name, segment);
                }
            }
        }
    }
}

fn recursive_col_group_fix(
    col_node: *mut cCollisionTreeNode,
    mut param_3: i32,
    cdo: *mut cCollisionDataObjectImpl,
    callback: &mut impl FnMut(&mut cCollisionObjectName, &mut cCollisionDataSegment),
) {
    unsafe {
        if param_3 > -1 {
            while param_3 < (*col_node).nN_nodes {
                let Some(rights) = (*col_node).pP_nodes.add(param_3 as usize).as_mut() else {
                    return;
                };

                fix_single_col_group(
                    cdo,
                    rights.mesh_indices,
                    rights.mesh_indices_count,
                    callback,
                );
                recursive_col_group_fix(col_node, rights.iLeft, cdo, callback);
                param_3 = rights.iRight;
                if param_3 < 0 {
                    return;
                }
            }
        }
    }
}

impl cCollisionDataObjectImpl {
    /// Registers this collision data object with the collision manager.
    pub fn init(&mut self) {
        // SAFETY: `self` is a valid collision data object.
        unsafe { cCollisionDataObjectImpl_RegisterCollision(&mut &raw mut *self) }
    }

    /// Enables collision on this object.
    pub fn enable(&mut self) {
        // SAFETY: `self` is a valid collision data object.
        unsafe {
            cCollisionDataObjectImpl_SetCollisionEnabled(&mut &raw mut *self, BOOL::TRUE);
        }
    }

    /// Disables collision on this object.
    pub fn disable(&mut self) {
        // SAFETY: `self` is a valid collision data object.
        unsafe {
            cCollisionDataObjectImpl_SetCollisionEnabled(&mut &raw mut *self, BOOL::FALSE);
        }
    }

    /// Scene prop index associated with this collision object.
    #[allow(deprecated)]
    pub fn scene_prop_index(&self) -> u32 {
        let mut ptr = from_ref(self).cast_mut();
        // SAFETY: `ptr` points to a live `cCollisionDataObjectImpl` and the callee only reads it.
        unsafe { cCollisionDataObjectImpl_GetScenePropIndex(&mut ptr) }
    }

    /// Invokes the object's virtual raytrace slot.
    ///
    /// # Safety
    /// All pointers must remain valid for the duration of the call.
    pub unsafe fn raytrace_0x20(
        &self,
        rts: *mut RayTraceStruct2,
        raytrace_params: *const RaytraceParam,
        query: *const RayTraceQuery,
    ) {
        // SAFETY: caller guarantees `self` has a valid vtable pointer.
        let Some(table) = (unsafe { self.vt.as_ref() }) else {
            return;
        };
        // SAFETY: `table.raytrace` is typed to the collision raytrace virtual slot and all pointers are valid.
        unsafe {
            (table.raytrace)(
                from_ref(self).cast_mut(),
                rts,
                raytrace_params.cast_mut(),
                query.cast_mut(),
            );
        }
    }
}

/// Read view of a registered collision object, valid while the scene token is borrowed.
#[derive(Clone, Copy)]
pub struct CollisionObjectRef<'t> {
    ptr: NonNull<cCollisionDataObjectImpl>,
    _token: PhantomData<&'t ()>,
}

impl<'t> CollisionObjectRef<'t> {
    fn cdo(self) -> &'t cCollisionDataObjectImpl {
        // SAFETY: `&Scene` keeps registered collision objects alive without concurrent mutation for `'t`.
        unsafe { self.ptr.as_ref() }
    }

    /// Whether collision queries consider this object enabled.
    pub fn is_enabled(self) -> bool {
        self.cdo().enabled.get()
    }

    /// Whether this object is queued for removal from the collision manager.
    pub fn is_ready_to_clear(self) -> bool {
        self.cdo().ready_to_clear.get()
    }

    /// Axis-aligned bounding box of this collision object.
    pub fn bounding_box(self) -> &'t cBoundingBox {
        &self.cdo().m_boundingBox
    }

    /// Midpoint of this collision object's axis-aligned bounding box.
    pub fn aabb_center(self) -> cVec3 {
        let bb = &self.cdo().m_boundingBox;
        (bb.m_vMax + bb.m_vMin) / 2.0
    }

    /// Object collision layer bitmask.
    pub fn object_layer_mask(self) -> u32 {
        self.cdo().dwObject_layer_mask
    }

    /// Segment collision layer bitmask.
    pub fn segment_layer_mask(self) -> u32 {
        self.cdo().dwSegment_layer_mask
    }

    /// Scene prop index owning this collision object.
    pub fn scene_prop_index(self) -> u32 {
        self.cdo().m_uScenePropIndex
    }

    /// Number of collision segments attached to this object.
    pub fn segment_count(self) -> usize {
        usize::try_from(self.cdo().m_nSegments).unwrap_or(0)
    }
}

/// Write view of a registered collision object, valid while the scene token is borrowed exclusively.
pub struct CollisionObjectMut<'t> {
    ptr: NonNull<cCollisionDataObjectImpl>,
    _token: PhantomData<&'t mut ()>,
}

impl<'t> CollisionObjectMut<'t> {
    fn cdo_mut(&mut self) -> &mut cCollisionDataObjectImpl {
        // SAFETY: `&mut Scene` guarantees exclusive scene-thread access for `'t`.
        unsafe { self.ptr.as_mut() }
    }

    /// A read view that cannot outlive this write view.
    pub fn as_ref(&self) -> CollisionObjectRef<'_> {
        CollisionObjectRef {
            ptr: self.ptr,
            _token: PhantomData,
        }
    }

    /// Registers this collision object with the collision manager.
    pub fn register(&mut self) {
        self.cdo_mut().init();
    }

    /// Enables or disables collision on this object.
    pub fn set_enabled(&mut self, enabled: bool) {
        if enabled {
            self.cdo_mut().enable();
        } else {
            self.cdo_mut().disable();
        }
    }
}

/// Iterator over registered collision objects in the collision manager.
pub struct CollisionObjectsIter<'t> {
    next: *const cCollisionDataEntry,
    _token: PhantomData<&'t ()>,
}

impl<'t> Iterator for CollisionObjectsIter<'t> {
    type Item = CollisionObjectRef<'t>;

    fn next(&mut self) -> Option<Self::Item> {
        // SAFETY: each entry node in `m_pEntries2` stays valid while `&Scene` is borrowed for `'t`.
        while let Some(entry) = unsafe { self.next.as_ref() } {
            self.next = entry.next;
            if let Some(ptr) = NonNull::new(entry.cdo) {
                return Some(CollisionObjectRef {
                    ptr,
                    _token: PhantomData,
                });
            }
        }
        None
    }
}

/// Read view of the collision data object manager, valid while the scene token is borrowed.
#[derive(Clone, Copy)]
pub struct CollisionManagerRef<'t> {
    ptr: NonNull<cCollisionDataObjectManager>,
    _token: PhantomData<&'t ()>,
}

impl<'t> CollisionManagerRef<'t> {
    /// Borrows the collision data object manager when allocated.
    pub fn of(_scene: &'t Scene<'_>) -> Option<Self> {
        let ptr = NonNull::new(*game_globals().pcCollisionDataObjectManager)?;
        Some(Self {
            ptr,
            _token: PhantomData,
        })
    }

    fn mgr(self) -> &'t cCollisionDataObjectManager {
        // SAFETY: `&Scene` keeps the collision manager valid without concurrent mutation for `'t`.
        unsafe { self.ptr.as_ref() }
    }

    /// Iterates read views of every registered collision object.
    pub fn objects(self) -> CollisionObjectsIter<'t> {
        CollisionObjectsIter {
            next: self.mgr().m_Data.m_pEntries2,
            _token: PhantomData,
        }
    }
}

/// Write view of the collision data object manager, valid while the scene token is borrowed exclusively.
pub struct CollisionManagerMut<'t> {
    ptr: NonNull<cCollisionDataObjectManager>,
    _token: PhantomData<&'t mut ()>,
}

impl<'t> CollisionManagerMut<'t> {
    /// Borrows the collision data object manager for changes when allocated.
    pub fn of(_scene: &'t mut Scene<'_>) -> Option<Self> {
        let ptr = NonNull::new(*game_globals().pcCollisionDataObjectManager)?;
        Some(Self {
            ptr,
            _token: PhantomData,
        })
    }

    /// A read view that cannot outlive this write view.
    pub fn as_ref(&self) -> CollisionManagerRef<'_> {
        CollisionManagerRef {
            ptr: self.ptr,
            _token: PhantomData,
        }
    }

    /// Visits every registered collision object mutably in manager list order.
    pub fn for_each_mut(&mut self, mut visit: impl FnMut(CollisionObjectMut<'_>)) {
        // SAFETY: `&mut Scene` guarantees exclusive scene-thread access to the manager list.
        let mut next = unsafe { self.ptr.as_ref().m_Data.m_pEntries2 };
        // SAFETY: each entry node in `m_pEntries2` is valid while `&mut Scene` is held.
        while let Some(entry) = unsafe { next.as_ref() } {
            next = entry.next;
            if let Some(ptr) = NonNull::new(entry.cdo) {
                visit(CollisionObjectMut {
                    ptr,
                    _token: PhantomData,
                });
            }
        }
    }
}
