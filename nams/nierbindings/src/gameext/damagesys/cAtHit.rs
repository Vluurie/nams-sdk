use crate::ToPtr;
use crate::bindings::BOOL;
use crate::bindings::Hw::cVec3;
use crate::bindings::cModel::Behavior::cObj;
use crate::bindings::cModel::Entity::EntityHandle;
use crate::bindings::cModel::{DamageTypeFlags, DmgWkDamageType, cAtHit};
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
