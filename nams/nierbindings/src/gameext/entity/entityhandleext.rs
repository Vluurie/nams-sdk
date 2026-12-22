//! `EntityHandle`: how a reference to an object survives across frames.
//!
//! Objects are created and deleted at any time, so a pointer to one cannot be kept. A handle names
//! an entity by its slot in the entity manager's table together with a check that the slot still
//! holds the same entity; a handle to an entity that is gone, or whose assets are not loaded yet,
//! resolves to nothing instead of dangling. Wherever one object refers to another, the engine
//! stores a handle, and so should a plugin.

use std::mem::transmute;
use std::ptr::NonNull;

use bindings_enums::enums::cModel::Behavior::EntityFlags;
use nams_sdk_derive::with_unchecked;

use crate::{
    VTClass,
    bindings::{
        BOOL,
        Hw::cVec3,
        Math::cVec4,
        cModel::{
            Behavior::{Behavior, Entity, cObj},
            BehaviorEx::{ExLockOn, ExWeaponInfo},
            Entity::{BoneLookAtController, EntityHandle, EntityManagerEntry},
        },
        funcgen::Funcs::{
            EntityHandle_GetExLockOn, EntityHandle_GetHandlePtr, EntityHandle_RequestHpGauge,
            EntityHandle_copy,
        },
    },
    entity_list_ptr, game_globals,
};
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    BoneLookAtController_ClearLookAt, BoneLookAtController_InitBones,
    BoneLookAtController_SetLookLimits, BoneLookAtController_SetLookLimitsAsymmetric,
    EntityHandleRelated_UpdateHeadLookAt, EntityHandle_ClearHpGaugeTimer,
    EntityHandle_GetExWeaponInfo,
};

use crate::gameext::cobjext::IscObjChild;
use crate::gameext::threads::{CanTouchEntities, Scene};

///Makes a empty [EntityHandle]
pub const fn new() -> EntityHandle {
    unsafe { transmute(0) }
}

impl EntityHandle {
    /// The lock-on extension of the entity this handle points to, `None` when the handle resolves to nothing, the entity has no behavior or the behavior carries no lock-on extension.
    #[inline]
    pub fn get_ex_lockon<'a>(mut self) -> Option<&'a mut ExLockOn> {
        unsafe { EntityHandle_GetExLockOn(&mut self).as_mut() }
    }

    /// World position of the entity's lock-on point, falling back to its model matrix translation, or `None` when no behavior resolves.
    #[inline]
    pub fn lockon_world_position(self) -> Option<cVec3> {
        let behavior = self.get_behavior::<Behavior>()?;
        let pos = self.get_ex_lockon().map_or_else(
            || behavior.model_transform_0x10.m_Matrix.translation(),
            |lockon| lockon.get_lockon_location(),
        );
        Some(pos)
    }

    /// Weapon info extension of the entity this handle points to, or `None` when absent.
    #[allow(deprecated)]
    #[inline]
    pub fn get_ex_weapon_info<'a>(mut self) -> Option<&'a mut ExWeaponInfo> {
        // SAFETY: `EntityHandle_GetExWeaponInfo` validates the handle, behavior, and extension type id before returning a pointer.
        unsafe { EntityHandle_GetExWeaponInfo(&mut self).as_mut() }
    }

    /// Resolves this handle to a shared reference to its `T` behavior, if alive and matching RTTI.
    ///
    /// # Safety notes
    /// The returned reference is valid only on the current active tick while the entity stays alive.
    /// Do not hold it across frames or alias it with a mutable borrow of the same entity; keep the
    /// [`EntityHandle`] across frames and prefer [`Self::behavior`] with a thread token when available.
    #[inline]
    pub fn get_behavior<'a, T: IscObjChild>(self) -> Option<&'a T> {
        self.get_entity().and_then(|ei| ei.get_behavior::<T>())
    }

    /// Resolves this handle to a mutable reference to its `T` behavior, if alive and matching RTTI.
    ///
    /// # Safety notes
    /// The returned reference is valid only on the current active tick while the entity stays alive.
    /// Do not hold it across frames or create overlapping `&mut` borrows to the same entity; keep
    /// the [`EntityHandle`] across frames and prefer [`Self::with_behavior_mut`] with a thread token
    /// when available.
    #[inline]
    pub fn get_behavior_mut<'a, T: VTClass + IscObjChild + 'static>(self) -> Option<&'a mut T> {
        self.get_entity_mut()
            .and_then(|ei| ei.get_behavior_mut::<T>())
    }

    /// The [Behavior] this handle identifies, for as long as `token` is borrowed: several can be
    /// read side by side, and none outlives the callback that handed out the token.
    #[inline]
    pub fn behavior<T: IscObjChild>(self, _token: &impl CanTouchEntities) -> Option<&T> {
        self.get_behavior::<T>()
    }

    /// Changes the [Behavior] this handle identifies inside `change`; `None` when the handle
    /// points to no `T`. The token is borrowed mutably, so only one such change runs at a time.
    #[inline]
    pub fn with_behavior_mut<T: VTClass + IscObjChild + 'static, R>(
        self,
        _token: &mut impl CanTouchEntities,
        change: impl FnOnce(&mut T) -> R,
    ) -> Option<R> {
        self.get_behavior_mut::<T>().map(change)
    }

    /// A handle holding the raw value `handle` as it is, without any check.
    ///
    /// # Safety
    /// `handle` must be `0` or a valid entity-table handle value.
    #[inline]
    pub unsafe fn new(handle: u32) -> Self {
        unsafe { transmute(handle) }
    }

    /// Destroys the entity this handle points to and resets the handle to zero.
    pub fn destroy_entity(&mut self) {
        if let Some(ent) = self.get_entity_mut() {
            unsafe {
                crate::bindings::funcgen::Funcs::EntityHandle_Destroy(ent);
            }
        }
        unsafe {
            crate::bindings::funcgen::Funcs::EntityHandle_Reset(self);
        }
    }

    /// Clears this handle slot to zero without destroying the entity it
    /// points to. The entity keeps living; only this reference is dropped.
    #[inline]
    pub const fn reset(&mut self) {
        self.handle = 0;
    }

    /// Copies the handle value from another [EntityHandle].
    #[deprecated = "unclean, use normal assignment"]
    #[inline]
    pub fn copy_from(&mut self, src: &mut EntityHandle) {
        *self = *src;
    }

    /// Copies the handle from an [Entity]'s internal handle pointer.
    #[deprecated = "unclean, just assign to *self = entity.get_handle()"]
    #[inline]
    pub fn copy_from_entity(&mut self, entity: &mut Entity) {
        // SAFETY: `entity` and `self` are valid mutable references.
        unsafe {
            let handle_ptr = EntityHandle_GetHandlePtr(entity);
            if let Some(src) = handle_ptr.as_mut() {
                EntityHandle_copy(self, src);
            }
        }
    }

    /// The slot this handle indexes in the entity table, whatever the slot holds now: the
    /// handle's entity, a later one, or none. `None` for an empty handle and for an index
    /// outside the table.
    #[inline]
    pub fn table_slot(&self) -> Option<NonNull<EntityManagerEntry>> {
        let handle = self.handle;
        if handle == 0 {
            return None;
        }
        // table index lives in bits 8..24 of the handle
        let index = (handle >> 8) & 0xffff;
        if index >= *game_globals().MAX_ENTITY_COUNT {
            return None;
        }
        let list = entity_list_ptr();
        if list.is_null() {
            return None;
        }
        unsafe {
            // `entity_handle_map` is a flexible array (modeled as `[_; 2]`) of `MAX_ENTITY_COUNT`
            // slots; index it through the raw table pointer, which reaches all of them.
            NonNull::new(
                (&raw mut (*list).entity_handle_map)
                    .cast::<EntityManagerEntry>()
                    .add(index as usize),
            )
        }
    }

    #[inline]
    fn table_entity(&self) -> Option<NonNull<Entity>> {
        let entry = self.table_slot()?.as_ptr();
        unsafe {
            // stale-handle / wrong-slot check: everything but the low byte must match
            if ((*entry).handle.handle ^ self.handle) & 0xffffff00 != 0 {
                return None;
            }
            // read once: the engine clears slots concurrently, and an empty slot holds no entity
            NonNull::new((*entry).entity)
        }
    }

    ///Gets the [EntityInfo] of the entity that the [EntityHandle] is identifying, const version
    #[inline]
    pub fn get_entity<'a>(&self) -> Option<&'a Entity> {
        let entity = self.table_entity()?;
        unsafe {
            let entity = entity.as_ref();
            if entity
                .flags
                .intersects(EntityFlags::CLEAR.union(EntityFlags::WAIT_ASSETS_REFERENCED))
            {
                return None;
            }
            Some(entity)
        }
    }

    ///Gets the [EntityInfo] of the entity that the [EntityHandle] is identifying, mutable version
    #[inline]
    pub fn get_entity_mut<'a>(&self) -> Option<&'a mut Entity> {
        let mut entity = self.table_entity()?;
        unsafe {
            let entity = entity.as_mut();
            if entity
                .flags
                .intersects(EntityFlags::CLEAR.union(EntityFlags::WAIT_ASSETS_REFERENCED))
            {
                return None;
            }

            Some(entity)
        }
    }

    /// Whether the entity table still holds this handle's entity, one being torn down included.
    /// False once the entity is freed, together with its behavior and model.
    #[inline]
    pub fn is_allocated(&self) -> bool {
        self.table_entity().is_some()
    }

    /// Sets or clears the transparency flags and updates model visibility
    pub fn set_transparent(&self, transparent: bool) {
        if let Some(behavior) = self.get_behavior_mut::<cObj>() {
            behavior.flag_0x5c0.set_bitn(0, transparent);
            if behavior.cModel.modelInfoExt.m_bVisible.get() {
                behavior.cModel.cMesh2Info.m_Flags.set_bitn(2, transparent);
                behavior.modelInfoExt.set_visibility(transparent);
            }
        }
    }

    /// Sets or clears `IS_HIDDEN` on the entity behind this handle.
    pub fn set_hidden(&self, hidden: bool) {
        if let Some(behavior) = self.get_behavior_mut::<cObj>() {
            behavior.set_hidden(hidden);
        }
    }

    /// Assigns this entity as a particle target
    pub fn assign_particle_target(
        &self,
        pti: &mut crate::bindings::cModel::Behavior::ParticleTargetInfo,
        slot: u8,
    ) {
        if let Some(entity) = self.get_entity_mut() {
            unsafe {
                crate::bindings::funcgen::Funcs::ParticleTargetInfo_AssignTarget(pti, entity, slot);
            }
        }
    }

    /// Emits a particle effect on this entity handle
    pub fn emit_particle(&self, model_index: crate::bindings::app::Enums::eObj, particle: i32) {
        if self.get_entity_mut().is_none() {
            return;
        }
        unsafe {
            let mut pti: crate::bindings::cModel::Behavior::ParticleTargetInfo = std::mem::zeroed();
            crate::bindings::funcgen::Funcs::ParticleTargetInfo_ctor(&mut pti);
            self.assign_particle_target(&mut pti, 0xff);
            crate::bindings::funcgen::Funcs::ModelIndex_EmitParticle(
                model_index,
                particle,
                &mut pti,
            );
        }
    }

    /// Emits a particle effect on this entity handle via ParticleTargetInfo::Emit
    pub fn emit_particle_targeted(
        &self,
        target: &mut crate::bindings::Effect::EffectContainerId,
        particle: i32,
    ) {
        if self.get_entity_mut().is_none() {
            return;
        }
        unsafe {
            let mut pti: crate::bindings::cModel::Behavior::ParticleTargetInfo = std::mem::zeroed();
            crate::bindings::funcgen::Funcs::ParticleTargetInfo_ctor(&mut pti);
            self.assign_particle_target(&mut pti, 0xff);
            crate::bindings::funcgen::Funcs::ParticleTargetInfo_Emit(target, particle, &mut pti);
        }
    }

    /// Shows the HP gauge above this entity. It hides once no request came for a while, so call
    /// it every frame it should stay. `with_warning` only matters for entities with a boss gauge.
    pub fn request_hp_gauge(mut self, with_warning: bool) {
        unsafe { EntityHandle_RequestHpGauge(&mut self, BOOL::from(with_warning)) }
    }

    /// Clears the active HP gauge display timer for this entity.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn clear_hp_gauge_timer(mut self, _scene: &mut Scene<'_>) {
        // SAFETY: `self` is a valid local handle and `&mut Scene` or caller guarantees safe HUD access.
        unsafe { EntityHandle_ClearHpGaugeTimer(&mut self) };
    }

    /// Whether the handle is empty, its raw value 0.
    #[inline]
    pub const fn is_none(self) -> bool {
        self.handle == 0
    }

    /// Whether the handle is not empty; its entity can still be gone, which [`Self::get_entity`] tells.
    #[inline]
    pub const fn is_some(self) -> bool {
        self.handle != 0
    }
}

impl Default for EntityHandle {
    #[inline]
    fn default() -> Self {
        new()
    }
}

impl BoneLookAtController {
    /// Owner entity handle driven by this look-at controller, or `None` when unset.
    pub fn owner_handle(&self) -> Option<EntityHandle> {
        self.entHandle.is_some().then_some(self.entHandle)
    }

    /// Primary head bone index driven by this controller.
    pub fn head_bone_id(&self) -> i32 {
        self.head_bone_id
    }

    /// Secondary neck bone index driven by this controller.
    pub fn neck_bone_id(&self) -> i32 {
        self.neck_bone_id
    }

    /// Base euler angle offset applied by this look-at controller.
    pub fn base_euler_offset(&self) -> cVec3 {
        self.base_euler_offset
    }

    /// Current interpolated look angles of this controller in radians.
    pub fn current_look_angles(&self) -> cVec3 {
        self.current_look_angles
    }

    /// Configured minimum and maximum pitch limits in radians.
    pub fn pitch_limits(&self) -> (f32, f32) {
        (self.min_pitch_rad, self.max_pitch_rad)
    }

    /// Configured minimum and maximum yaw limits in radians.
    pub fn yaw_limits(&self) -> (f32, f32) {
        (self.min_yaw_rad, self.max_yaw_rad)
    }

    /// Angular interpolation rate used when steering toward a look target.
    pub fn lerp_rate(&self) -> f32 {
        self.lerp_rate
    }

    /// Maximum angular speed per tick in radians.
    pub fn max_angular_speed(&self) -> f32 {
        self.max_angular_speed
    }

    /// Binds this look-at controller to `entity` with primary head `bone_a` and secondary neck `bone_b`.
    #[allow(deprecated)]
    pub fn init_bones(&mut self, entity: &mut Entity, bone_a: i32, bone_b: i32) {
        // SAFETY: `self` and `entity` are live mutable instances for the call.
        unsafe { BoneLookAtController_InitBones(self, entity, bone_a, bone_b) };
    }

    /// Resets look-at angles to zero and clears the active bone rotation override on the owning skeleton.
    #[allow(deprecated)]
    pub fn clear_look_at(&mut self) {
        // SAFETY: `self` is a live `BoneLookAtController` and the callee null-checks the resolved owner behavior.
        unsafe { BoneLookAtController_ClearLookAt(self) };
    }

    /// Sets symmetric yaw and pitch look limits in radians around `base_euler_offset`, ignoring non-finite inputs.
    #[allow(deprecated)]
    pub fn set_look_limits(
        &mut self,
        base_euler_offset: cVec3,
        max_yaw_rad: f32,
        max_pitch_rad: f32,
        reset_current: bool,
    ) {
        if !(base_euler_offset.is_finite() && max_yaw_rad.is_finite() && max_pitch_rad.is_finite())
        {
            return;
        }
        let mut offset = cVec4::new(
            base_euler_offset.x,
            base_euler_offset.y,
            base_euler_offset.z,
            1.0,
        );
        // SAFETY: `self` is a live `BoneLookAtController` and `offset` is a valid local vector copied by the callee.
        unsafe {
            BoneLookAtController_SetLookLimits(
                self,
                &mut offset,
                max_yaw_rad,
                max_pitch_rad,
                BOOL::from(reset_current),
            )
        };
    }

    /// Sets independent min/max yaw and pitch look limits in radians around `base_euler_offset`, ignoring non-finite inputs.
    #[allow(deprecated)]
    pub fn set_look_limits_asymmetric(
        &mut self,
        base_euler_offset: cVec3,
        max_yaw_rad: f32,
        max_pitch_rad: f32,
        min_yaw_rad: f32,
        min_pitch_rad: f32,
        reset_current: bool,
    ) {
        if !(base_euler_offset.is_finite()
            && max_yaw_rad.is_finite()
            && max_pitch_rad.is_finite()
            && min_yaw_rad.is_finite()
            && min_pitch_rad.is_finite())
        {
            return;
        }
        let mut offset = cVec4::new(
            base_euler_offset.x,
            base_euler_offset.y,
            base_euler_offset.z,
            1.0,
        );
        // SAFETY: `self` is a live `BoneLookAtController` and `offset` is a valid local vector copied by the callee.
        unsafe {
            BoneLookAtController_SetLookLimitsAsymmetric(
                self,
                &mut offset,
                max_yaw_rad,
                max_pitch_rad,
                min_yaw_rad,
                min_pitch_rad,
                BOOL::from(reset_current),
            )
        };
    }

    /// Steps head and neck bone rotation toward `target_pos`, or returns smoothly to neutral when `None`.
    #[allow(deprecated)]
    pub fn update_head_look_at(&mut self, target_pos: Option<cVec3>) {
        let (mut pos, enabled) = match target_pos {
            Some(pos) if pos.is_finite() => (pos, 1),
            _ => (cVec3::ZERO, 0),
        };
        // SAFETY: `self` is a live `BoneLookAtController`, `pos` is a valid local vector, and owner resolution is null-checked.
        unsafe { EntityHandleRelated_UpdateHeadLookAt(self, &mut pos, enabled) };
    }
}
