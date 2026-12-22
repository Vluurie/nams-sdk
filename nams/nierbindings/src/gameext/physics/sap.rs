//! Hits between objects.
//!
//! Where `collision` is the solid world, this is how one object touches another: an attack meets a
//! body. Every object that can hit or be hit owns a hit body, a capsule placed on the entity, and
//! registers it with the hit manager. Once per frame the manager places every live body on a single
//! axis by its extent, and only bodies whose extents overlap on that axis are tested against each
//! other; a confirmed contact is handled right there, between the two bodies.
//!
//! ```text
//!   tracked bodies ──► extents sorted on one axis ──► overlapping pairs ──► contact handled
//! ```
//!
//! NAMS runs that sweep in two steps of its own, first collecting the pairs and then testing them
//! with the entity handles checked again, because handling a contact may destroy an object while
//! the walk is still on it.

use std::mem::zeroed;
use std::ops::ControlFlow;
use std::ptr::null_mut;

#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    cObjHit_GetBehavior, cObjHit_Init, cObjHit_IsCollisionActive, cObjHit_SetCapsuleVerticalBounds,
};
use crate::{
    bindings::{
        Hw::{SAP_CollisionManager, cVec3},
        Math::cVec4,
        cModel::{
            Behavior::{Behavior, Entity},
            Entity::EntityHandle,
            HitPrimType, SAPAxis, SAPEndpoint, SAPNode, cHitPrim, cObjHit,
        },
        funcgen::Funcs::{
            SAPAxis_InsertEndpoints, cHitPrim_RecalcWorldPositions, cObjHit_DoCollision,
            cObjHit_InitCapsule, cObjHit_ctor, cObjHit_dtor,
        },
    },
    game_globals,
};

impl cHitPrim {
    /// Geometric primitive shape kind of this hit volume.
    pub fn prim_type(&self) -> HitPrimType {
        self.type_
    }

    /// Local-space start position of this hit primitive.
    pub fn local_start(&self) -> cVec3 {
        self.start_pos.into()
    }

    /// Local-space end position of this hit primitive.
    pub fn local_end(&self) -> cVec3 {
        self.end_pos.into()
    }

    /// World-space start position of this hit primitive.
    pub fn world_start(&self) -> cVec3 {
        self.world_start.into()
    }

    /// World-space end position of this hit primitive.
    pub fn world_end(&self) -> cVec3 {
        self.world_end.into()
    }

    /// World-space current position of this hit primitive.
    pub fn world_current(&self) -> cVec3 {
        self.world_current.into()
    }

    /// World-space origin position of this hit primitive.
    pub fn world_origin(&self) -> cVec3 {
        self.world_origin.into()
    }

    /// Collision radius of this hit primitive.
    pub fn radius(&self) -> f32 {
        self.radius
    }

    /// Entity handle this hit primitive is attached to, or `None` when detached.
    pub fn attached_entity(&self) -> Option<EntityHandle> {
        self.attached_entity
            .is_some()
            .then_some(self.attached_entity)
    }

    /// Skeleton bone index this hit primitive follows, or `None` when unbound.
    pub fn bone_index(&self) -> Option<i32> {
        (self.bone_index >= 0).then_some(self.bone_index)
    }
}

impl SAPNode {
    /// The collision object this node tracks, if the node still owns one.
    pub fn owner_mut<'a>(&self) -> Option<&'a mut cObjHit> {
        unsafe { self.owner.as_mut() }
    }
}

/// Runs `callback` for every collision object currently in the SAP active pool,
/// in list order. Null nodes / owners are skipped, so the walk is safe even while
/// the list is mid-mutation.
pub fn for_each_tracked_obj(mut callback: impl FnMut(&mut cObjHit)) {
    try_for_each_tracked_obj(|obj| {
        callback(obj);
        ControlFlow::Continue(())
    });
}

/// Like [`for_each_tracked_obj`], but the callback may return
/// [`ControlFlow::Break`] to stop the walk early (e.g. when a per-tick buffer
/// is full).
pub fn try_for_each_tracked_obj(mut callback: impl FnMut(&mut cObjHit) -> ControlFlow<()>) {
    unsafe {
        let pool = &game_globals().g_SAPEntityTracked;
        let tail = pool.active_tail;
        let mut node = pool.active_head;
        while !node.is_null() && node != tail {
            let next = (*node).next;
            if let Some(obj) = (*node).owner.as_mut()
                && callback(obj).is_break()
            {
                return;
            }
            node = next;
        }
    }
}

const IGNORE_PLAYER: u32 = 1;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BodyCollision {
    All,
    NoPlayer,
    None,
}

impl EntityHandle {
    /// Applies [`cObjHit::set_body_collision`] with `mode` to every tracked hit body this handle owns and returns how many it changed.
    pub fn set_body_collision(&self, mode: BodyCollision) -> usize {
        let owner = *self;
        let mut touched = 0;
        for_each_tracked_obj(|obj| {
            if obj.owner == owner {
                obj.set_body_collision(mode);
                touched += 1;
            }
        });
        touched
    }
}

impl cObjHit {
    /// A constructed, unregistered body.
    pub fn new() -> Self {
        let mut hit: cObjHit = unsafe { zeroed() };
        unsafe { cObjHit_ctor(&mut hit) };
        hit
    }

    /// A vertical capsule body on `entity`: `center` relative to the entity, `radius` its
    /// thickness, `height` the axis length. Registers the body in the SAP.
    pub fn init_capsule(
        &mut self,
        entity: &mut Entity,
        center: cVec4,
        radius: f32,
        height: f32,
        attack_type: i32,
    ) {
        let mut center = center;
        let hit_group = entity.hit_group_id as i16;
        unsafe {
            cObjHit_InitCapsule(
                self,
                entity,
                &mut center,
                radius,
                height,
                -1,
                hit_group,
                attack_type,
                0,
            )
        }
    }

    /// Removes the body from the SAP; call before the owner is freed.
    pub fn destroy(&mut self) {
        unsafe { cObjHit_dtor(self) }
    }

    /// Puts the body into the hit sweep or takes it out; the sweep never tests a disabled body.
    pub fn set_enabled(&mut self, enabled: bool) {
        self.initing = enabled.into();
    }

    /// `None` takes the body out of the hit sweep; `All` and `NoPlayer` put it back, `NoPlayer` also skipping contact with bodies of type 1, which playable characters use, and `All` ending that skip.
    pub fn set_body_collision(&mut self, mode: BodyCollision) {
        match mode {
            BodyCollision::All => {
                self.hit_flags &= !IGNORE_PLAYER;
                self.set_enabled(true);
            }
            BodyCollision::NoPlayer => {
                self.hit_flags |= IGNORE_PLAYER;
                self.set_enabled(true);
            }
            BodyCollision::None => self.set_enabled(false),
        }
    }

    /// Recomputes the world-space positions of this hit primitive.
    pub fn recalc_world_positions(&mut self) {
        unsafe { cHitPrim_RecalcWorldPositions(&mut self.base, null_mut()) };
    }

    /// Tests and resolves a collision between this object and `other`.
    /// Returns true when a collision was handled.
    pub fn do_collision(&mut self, other: &mut cObjHit) -> bool {
        unsafe { cObjHit_DoCollision(self, other).get() }
    }

    /// Whether collision detection is currently active on this hit object.
    #[allow(deprecated)]
    pub fn is_collision_active(&self) -> bool {
        // SAFETY: `self` is a live `cObjHit` and the callee only reads its active flag.
        unsafe { cObjHit_IsCollisionActive((&raw const *self).cast_mut()) }.get()
    }

    /// Squared world-space distance from this object's `world_start` to a point.
    pub fn squared_distance_to(&mut self, point: &mut cVec3) -> f32 {
        let start: &cVec3 = self.base.world_start.as_ref();
        start.squared_distance_to(point)
    }

    /// Two-phase X-axis sweep: snapshot candidates first, then collide with entity-handle
    /// revalidation — DoCollision can kill entities whose dtor unlinks their axis nodes into
    /// the free list mid-sweep.
    pub fn sweep_x_axis_collisions(&mut self, scratch: &mut Vec<(*mut cObjHit, EntityHandle)>) {
        let self_ptr: *mut cObjHit = self;
        let end_node = self.ep_x_max.node;
        let mut walk = self.ep_x_min.node;
        scratch.clear();
        unsafe {
            while !walk.is_null() && walk != end_node {
                let endpoint = (*walk).owner.cast::<SAPEndpoint>();
                if !endpoint.is_null() {
                    let other = (*endpoint).owner;
                    if (other as usize) > 0x10000
                        && (other as usize) < 0x8000_0000_0000
                        && self_ptr != other
                    {
                        scratch.push((other, (*other).owner));
                    }
                }
                walk = (*walk).next;
            }
            for (other, handle) in scratch.iter() {
                if handle.get_entity().is_none() {
                    continue;
                }
                if cObjHit_DoCollision(self_ptr, *other).get() {
                    break;
                }
            }
        }
    }
}

impl cObjHit {
    /// Initializes a hit capsule attached to the given bone.
    #[allow(deprecated)]
    pub fn init_capsule_on_bone(
        &mut self,
        entity: &mut Entity,
        mut center: cVec4,
        radius: f32,
        height: f32,
        bone_index: i32,
        hit_group: i16,
        attack_type: i32,
        flags: i32,
    ) {
        // SAFETY: `self` and `entity` are valid mutable references and `center` is a valid local.
        unsafe {
            cObjHit_InitCapsule(
                self,
                entity,
                &mut center,
                radius,
                height,
                bone_index,
                hit_group,
                attack_type,
                flags,
            )
        };
    }

    /// Updates a vertical capsule's local start offset, radius, and height and refreshes its world bounds.
    #[allow(deprecated)]
    pub fn set_capsule_vertical_bounds(
        &mut self,
        mut start_pos: cVec4,
        radius: f32,
        height: f32,
    ) -> bool {
        unsafe { cObjHit_SetCapsuleVerticalBounds(self, &mut start_pos, radius, height) }.get()
    }

    /// Initializes a segment hit body on `entity` from `position` along `direction` with radius `radius` and registers it in the SAP.
    #[allow(deprecated)]
    #[allow(clippy::too_many_arguments)]
    pub fn init_segment(
        &mut self,
        entity: &mut Entity,
        mut position: cVec4,
        radius: f32,
        mut direction: cVec3,
        bone_idx: i32,
        hit_group: i16,
        attack_type: i32,
        hit_flags: u32,
    ) -> bool {
        unsafe {
            cObjHit_Init(
                self,
                entity,
                &mut position,
                radius,
                &mut direction,
                bone_idx,
                hit_group,
                attack_type,
                hit_flags,
            )
        }
        .get()
    }

    /// Resolves the owning behavior for this hit object's entity handle, or `None` when unloaded.
    #[allow(deprecated)]
    pub fn owner_behavior_mut(&mut self) -> Option<&mut Behavior> {
        unsafe { cObjHit_GetBehavior(self).as_mut() }
    }
}

impl Default for cObjHit {
    fn default() -> Self {
        Self::new()
    }
}

impl SAPAxis {
    /// Inserts an object's min/max endpoints into this axis.
    pub fn insert_endpoints(&mut self, obj: &mut cObjHit) {
        unsafe {
            SAPAxis_InsertEndpoints(
                game_globals().g_SAP_CollisionManager.as_ptr(),
                self,
                &mut obj.ep_x_min,
                &mut obj.ep_x_max,
            );
        }
    }
}

impl SAP_CollisionManager {
    /// The squared cull distance configured on the collision manager.
    pub fn cull_distance_squared(&self) -> f32 {
        self.cull_distance * self.cull_distance
    }
}

#[derive(Debug, Clone, Copy)]
pub struct CollisionObjSnapshot {
    /// Address of the source `cObjHit`, for stable identity across frames.
    pub id: usize,
    /// World-space center (`base.world_start`).
    pub center: [f32; 3],
    /// World-space segment end (`base.world_end`) - hit prims are capsules.
    pub end: [f32; 3],
    /// Bound radius.
    pub radius: f32,
    /// X sweep interval `[min, max]` (`ep_x_min.vaue`, `ep_x_max.vaue`).
    pub x_interval: [f32; 2],
    /// `attack_type` discriminator.
    pub attack_type: i32,
    /// `hit_flags` bitfield.
    pub hit_flags: u32,
    /// Whether the object passed culling this tick (`is_active`).
    pub is_active: bool,
    /// Whether the volume is registered as a live collidable (`is_registered`).
    /// Dormant volumes (e.g. an unspawned damage shield) are tracked but not
    /// registered.
    pub is_registered: bool,
    /// Whether it currently has a resolved collision partner (`compair_obj`).
    pub colliding: bool,
    /// Address of the collision partner, or 0 when not colliding.
    pub partner_id: usize,
    /// Whether `center` differs from `end` (capsule vs sphere shape).
    pub is_capsule: bool,
}

impl cObjHit {
    /// Read-only snapshot of this object for inspection / visualization.
    pub fn snapshot(&self) -> CollisionObjSnapshot {
        let ws = &self.world_start;
        let we = &self.world_end;
        let dx = we.x - ws.x;
        let dy = we.y - ws.y;
        let dz = we.z - ws.z;
        CollisionObjSnapshot {
            id: self as *const cObjHit as usize,
            center: [ws.x, ws.y, ws.z],
            end: [we.x, we.y, we.z],
            radius: self.radius,
            x_interval: [self.ep_x_min.vaue, self.ep_x_max.vaue],
            attack_type: self.attack_type,
            hit_flags: self.hit_flags,
            is_active: self.is_active.get(),
            is_registered: self.is_registered.get(),
            colliding: !self.compair_obj.is_null(),
            partner_id: self.compair_obj as usize,
            is_capsule: dx * dx + dy * dy + dz * dz > 0.0001,
        }
    }
}

#[derive(Debug, Clone)]
pub struct CollisionManagerSnapshot {
    pub cull_enabled: bool,
    pub cull_distance: f32,
    pub objects: Vec<CollisionObjSnapshot>,
}

impl SAP_CollisionManager {
    /// Snapshot the manager config and every tracked collision object.
    pub fn snapshot(&self) -> CollisionManagerSnapshot {
        let mut objects = Vec::new();
        for_each_tracked_obj(|obj| objects.push(obj.snapshot()));
        CollisionManagerSnapshot {
            cull_enabled: self.cull_enabled.get(),
            cull_distance: self.cull_distance,
            objects,
        }
    }
}

/// Snapshot the global SAP collision manager
pub fn collision_manager_snapshot() -> CollisionManagerSnapshot {
    game_globals().g_SAP_CollisionManager.snapshot()
}
