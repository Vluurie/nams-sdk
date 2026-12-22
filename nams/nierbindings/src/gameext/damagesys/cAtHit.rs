use crate::ToPtr;
use crate::bindings::BOOL;
use crate::bindings::Hw::cVec3;
use crate::bindings::Math::{Matrix4x4f, cVec4};
use crate::bindings::cModel::Behavior::cObj;
use crate::bindings::cModel::Entity::EntityHandle;
use crate::bindings::cModel::{DamageTypeFlags, DmgWkDamageType, cAtHit};
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    cAtHit_InsertInAtHitsInWorldMaybe, cAtHit_InsertInWorldExt, cAtHit_RegisterCapsule,
    cAtHit_RegisterOBB, cAtHit_RegisterOBBWithDir, cAtHit_RemoveFromList,
    cAtHit_SetDamageModeAndMaxHpRatio, cAtHit_SetHitEffect, cAtHit_setOther2Flags,
    cAtHit_setParams,
};
use std::mem::transmute_copy;
use std::ptr::from_ref;

impl cAtHit {
    /// Places this hit as a sphere of `radius` at `pos`, dealt by `owner`, and activates it
    /// for the current frame.
    pub fn insert_sphere(&mut self, types: i32, owner: &mut cObj, pos: cVec3, radius: f32) {
        let mut pos = pos;
        unsafe { cAtHit_InsertInAtHitsInWorldMaybe(self, types as u32, owner, &mut pos, radius) }
    }

    /// Places this hit as a directional sphere of `radius` at `pos` with knockback direction `dir`, dealt by `owner`, and registers it in the damage manager.
    #[allow(deprecated)]
    pub fn insert_directional_sphere(
        &mut self,
        types: i32,
        owner: &mut cObj,
        mut pos: cVec3,
        radius: f32,
        mut dir: cVec4,
    ) {
        // SAFETY: `self` and `owner` are live exclusive references and `pos`/`dir` are valid locals.
        unsafe { cAtHit_InsertInWorldExt(self, types, owner, &mut pos, radius, &mut dir) };
    }

    /// Places this hit as an oriented box of `size` at `transform`, dealt by `owner`, and registers it in the damage manager.
    #[allow(deprecated)]
    pub fn insert_obb(
        &mut self,
        types: i32,
        owner: &mut cObj,
        transform: &Matrix4x4f,
        mut size: cVec4,
    ) {
        if owner.entity_info.is_null() {
            return;
        }
        // SAFETY: `owner.entity_info` is non-null and `RegisterOBB` only reads `transform`.
        unsafe {
            cAtHit_RegisterOBB(
                self,
                types,
                owner,
                from_ref(transform).cast_mut(),
                &mut size,
            );
        }
    }

    /// Places this hit as an oriented box of `size` at `transform` with knockback direction `dir`, dealt by `owner`, and registers it in the damage manager.
    #[allow(deprecated)]
    pub fn insert_obb_with_dir(
        &mut self,
        types: i32,
        owner: &mut cObj,
        transform: &Matrix4x4f,
        mut size: cVec4,
        mut dir: cVec4,
    ) {
        if owner.entity_info.is_null() {
            return;
        }
        // SAFETY: `owner.entity_info` is non-null and `RegisterOBBWithDir` only reads `transform`.
        unsafe {
            cAtHit_RegisterOBBWithDir(
                self,
                types,
                owner,
                from_ref(transform).cast_mut(),
                &mut size,
                &mut dir,
            );
        }
    }

    /// Places this hit as a capsule of `radius` from `start` to `end`, dealt by `owner`, and registers it in the damage manager.
    #[allow(deprecated)]
    pub fn insert_capsule(
        &mut self,
        types: i32,
        owner: &mut cObj,
        mut start: cVec4,
        mut end: cVec4,
        radius: f32,
    ) {
        if owner.entity_info.is_null() {
            return;
        }
        // SAFETY: `owner.entity_info` is non-null for entity-handle extraction in `RegisterCapsule`.
        unsafe { cAtHit_RegisterCapsule(self, types, owner, &mut start, &mut end, radius) };
    }

    /// Unregisters this attack body from the active attack list if present.
    #[allow(deprecated)]
    pub fn remove_from_list(&mut self) {
        unsafe { cAtHit_RemoveFromList(self) };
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
                param2 as u32,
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
                DmgWkDamageType::new_unchecked(param2),
                param3,
                param4,
                param5,
                param6,
            );
        }
    }

    /// Whether this attack body is active for collision checks.
    pub fn is_active(&self) -> bool {
        self.active.get()
    }

    /// Whether this attack body has registered a contact.
    pub fn has_hit(&self) -> bool {
        self.hit_flag != 0
    }

    /// Number of contacts registered by this attack body.
    pub fn hit_count(&self) -> i32 {
        self.hitCount
    }

    /// Target hurtbox group filter mode for this attack body.
    pub fn hit_group_mode(&self) -> i32 {
        self.hit_group_mode
    }

    /// Geometry shape identifier of this attack body.
    pub fn shape_kind(&self) -> i32 {
        self.shape
    }

    /// Attack source category bitmask.
    pub fn attack_source_flags(&self) -> u32 {
        self.attack_source_flags
    }

    /// Damage reaction category of this attack body.
    pub fn damage_type(&self) -> DmgWkDamageType {
        self.damage_type
    }

    /// Sets the damage reaction category of this attack body.
    pub fn set_damage_type(&mut self, damage_type: DmgWkDamageType) {
        self.damage_type = damage_type;
    }

    /// Damage trait bitmask of this attack body.
    pub fn damage_flags(&self) -> DamageTypeFlags {
        self.damage_flags
    }

    /// Sets the damage trait bitmask of this attack body.
    pub fn set_damage_flags(&mut self, flags: DamageTypeFlags) {
        self.damage_flags = flags;
    }

    /// Base damage in hit points dealt by this attack body.
    pub fn damage(&self) -> i32 {
        self.damage
    }

    /// Sets the base damage in hit points dealt by this attack body.
    pub fn set_damage(&mut self, damage: i32) {
        self.damage = damage;
    }

    /// Stun gauge damage dealt by this attack body.
    pub fn stun_damage(&self) -> i32 {
        self.stun_damage
    }

    /// Sets the stun gauge damage dealt by this attack body.
    pub fn set_stun_damage(&mut self, stun: i32) {
        self.stun_damage = stun;
    }

    /// Damage multiplier configured on this attack body.
    pub fn damage_scale(&self) -> f32 {
        self.scale
    }

    /// Sets the damage multiplier configured on this attack body.
    pub fn set_damage_scale(&mut self, scale: f32) {
        self.scale = scale;
    }

    /// Critical hit rate from 0 to 1 configured on this attack body.
    pub fn critical_rate(&self) -> f32 {
        self.critical_rate
    }

    /// Sets the critical hit rate, clamped at zero.
    pub fn set_critical_rate(&mut self, rate: f32) {
        self.critical_rate = rate.max(0.0);
    }

    /// Hitstop duration in frames configured on this attack body.
    pub fn hitstop_frames(&self) -> i32 {
        self.hitstop_frames
    }

    /// Sets the hitstop duration in frames, clamped at zero.
    pub fn set_hitstop_frames(&mut self, frames: i32) {
        self.hitstop_frames = frames.max(0);
    }

    /// Weapon identifier associated with this attack body.
    pub fn weapon_id(&self) -> i32 {
        self.weapon_id
    }

    /// Knockback angle in radians configured on this attack body.
    pub fn knockback_angle(&self) -> f32 {
        self.knockback_angle
    }

    /// World position of the last contact recorded by this attack body.
    pub fn contact_point(&self) -> cVec3 {
        self.contact_point
    }

    /// Knockback direction vector of this attack body.
    pub fn direction(&self) -> cVec3 {
        self.dir
    }

    /// World origin position of this attack body.
    pub fn world_pos(&self) -> cVec3 {
        self.world_pos
    }

    /// Secondary capsule endpoint position in world space.
    pub fn capsule_end(&self) -> cVec3 {
        self.capsule_end
    }

    /// Entity handle of the damage receiver targeted by this attack body.
    pub fn damage_receiver(&self) -> EntityHandle {
        self.damage_receiver
    }

    /// Entity handle of the damage dealer for this attack body.
    pub fn damage_dealer(&self) -> EntityHandle {
        self.damage_dealer
    }

    /// Priority used when resolving simultaneous hits.
    pub fn hit_priority(&self) -> i32 {
        self.hit_priority
    }

    /// Sets the priority used when resolving simultaneous hits.
    pub fn set_hit_priority(&mut self, priority: i32) {
        self.hit_priority = priority;
    }

    /// Configured damage calculation mode of this attack body.
    pub fn damage_mode(&self) -> i32 {
        self.damage_mode
    }

    /// Configured fraction of target maximum health dealt when using max-health damage mode.
    pub fn max_health_damage_ratio(&self) -> f32 {
        self.max_health_damage_ratio
    }

    /// Sets the damage calculation mode and target maximum health ratio of this attack body.
    #[allow(deprecated)]
    pub fn set_damage_mode(&mut self, damage_mode: i32, max_health_damage_ratio: f32) {
        // SAFETY: `self` is a live `cAtHit`, exclusively borrowed for the write.
        unsafe { cAtHit_SetDamageModeAndMaxHpRatio(self, damage_mode, max_health_damage_ratio) };
    }

    /// Sets the damage calculation mode and fixed damage value of this attack body.
    #[allow(deprecated)]
    pub fn set_fixed_damage_mode(&mut self, damage_mode: i32, fixed_damage: i32) {
        unsafe { cAtHit_setOther2Flags(self, damage_mode, fixed_damage) };
    }

    /// Sets the visual effect bank object id and effect id played when this attack hits.
    #[allow(deprecated)]
    pub fn set_hit_effect(&mut self, effect_obj_id: i32, effect_id: i32) {
        unsafe { cAtHit_SetHitEffect(self, effect_obj_id, effect_id) };
    }

    /// Whether this attack ignores reaction damage thresholds on the receiver.
    pub fn ignores_reaction_thresholds(&self) -> bool {
        self.ignore_reaction_thresholds.get()
    }

    /// Enables or disables ignoring reaction damage thresholds on the receiver.
    pub fn set_ignores_reaction_thresholds(&mut self, ignore: bool) {
        self.ignore_reaction_thresholds = BOOL::from(ignore);
    }

    /// Whether this attack skips hurtbox groups 3 and 4.
    pub fn ignores_hurtbox_groups_3_4(&self) -> bool {
        self.ignore_hurtbox_groups_3_4.get()
    }

    /// Enables or disables skipping hurtbox groups 3 and 4.
    pub fn set_ignores_hurtbox_groups_3_4(&mut self, ignore: bool) {
        self.ignore_hurtbox_groups_3_4 = BOOL::from(ignore);
    }
}
