use crate::bindings::Hw::cVec3;
use crate::bindings::cModel::BehaviorEx::Damage::ExDamage;
use crate::bindings::cModel::Entity::EntityHandle;
use crate::bindings::cModel::{DamageTypeFlags, DmgWkDamageType, cDmgHitWk, cDmgWk};
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    ExDamage_407380_reset_hit_count, ExDamage_DmgWkCount, ExDamage_GetCDmgByIndex,
};
use crate::gameext::hit_record::{HitMut, HitRef};

const RECEIVER_DISABLED: u32 = 1;

impl ExDamage {
    /// Drops the hits this extension has gathered, its hit count back to 0, and clears the hit flag of each source attack body still registered.
    #[allow(deprecated)]
    pub fn reset_hits(&mut self) {
        unsafe { ExDamage_407380_reset_hit_count(self) }
    }

    /// Lets every damage receiver of this extension take hits again, or makes the damage check skip all of them.
    #[allow(deprecated)]
    pub fn set_receives_hits(&mut self, enabled: bool) {
        let count = unsafe { ExDamage_DmgWkCount(self) };
        let mut index: u32 = 0;
        while u64::from(index) < count {
            if let Some(receiver) = unsafe { ExDamage_GetCDmgByIndex(self, index).as_mut() } {
                receiver.set_receives_hits(enabled);
            }
            index += 1;
        }
    }

    /// Number of hits currently recorded since the last reset.
    pub fn hit_count(&self) -> usize {
        let count = usize::try_from(self.hit_count).unwrap_or(0);
        count.min(self.cDmgHitWk.as_slice().len())
    }

    /// Recorded hit entries accumulated since the last reset.
    pub fn hits(&self) -> &[cDmgHitWk] {
        let len = self.hit_count();
        &self.cDmgHitWk.as_slice()[..len]
    }

    /// Mutable recorded hit entries accumulated since the last reset.
    pub fn hits_mut(&mut self) -> &mut [cDmgHitWk] {
        let len = self.hit_count();
        &mut self.cDmgHitWk.as_mut_slice()[..len]
    }

    /// Read view of recorded hit `index`, or `None` when out of range.
    pub fn hit(&self, index: usize) -> Option<HitRef<'_>> {
        self.hits().get(index).map(HitRef::new)
    }

    /// Write view of recorded hit `index`, or `None` when out of range.
    pub fn hit_mut(&mut self, index: usize) -> Option<HitMut<'_>> {
        self.hits_mut().get_mut(index).map(HitMut::new)
    }

    /// All damage receiver hurtboxes owned by this extension.
    pub fn receivers(&self) -> &[cDmgWk] {
        self.cDmgWk_arr.as_slice()
    }

    /// Mutable access to all damage receiver hurtboxes owned by this extension.
    pub fn receivers_mut(&mut self) -> &mut [cDmgWk] {
        self.cDmgWk_arr.as_mut_slice()
    }
}

impl cDmgWk {
    /// Whether this damage receiver accepts hits.
    pub fn receives_hits(&self) -> bool {
        (self.hurtbox_flags & RECEIVER_DISABLED) == 0
    }

    /// Lets this damage receiver take hits again, or makes the damage check skip it.
    pub fn set_receives_hits(&mut self, enabled: bool) {
        if enabled {
            self.hurtbox_flags &= !RECEIVER_DISABLED;
        } else {
            self.hurtbox_flags |= RECEIVER_DISABLED;
        }
    }

    /// Whether this receiver recorded a contact.
    pub fn has_hit(&self) -> bool {
        self.has_hit.get()
    }

    /// Hurtbox group identifier of this receiver.
    pub fn hurtbox_group(&self) -> u32 {
        self.hurtbox_group
    }

    /// Raw hurtbox status flags of this receiver.
    pub fn hurtbox_flags(&self) -> u32 {
        self.hurtbox_flags
    }

    /// Collision shape identifier of this receiver.
    pub fn shape_type(&self) -> i32 {
        self.shape_type
    }

    /// Whether this receiver is registered in the damage manager.
    pub fn is_registered(&self) -> bool {
        self.registered_in_manager.get()
    }

    /// Active collision radius in world units.
    pub fn collision_radius(&self) -> f32 {
        self.collision_radius
    }

    /// Sets the active collision radius in world units, clamped at zero.
    pub fn set_collision_radius(&mut self, radius: f32) {
        self.collision_radius = radius.max(0.0);
    }

    /// Unscaled base collision radius in world units.
    pub fn base_collision_radius(&self) -> f32 {
        self.base_collision_radius
    }

    /// Active pushback separation distance in world units.
    pub fn push_distance(&self) -> f32 {
        self.push_distance
    }

    /// Capsule height in world units.
    pub fn capsule_height(&self) -> f32 {
        self.capsule_height
    }

    /// Damage reaction category of the last contact on this receiver.
    pub fn damage_type(&self) -> DmgWkDamageType {
        self.damage_type
    }

    /// Damage trait bitmask of the last contact on this receiver.
    pub fn damage_flags(&self) -> DamageTypeFlags {
        self.damage_flags
    }

    /// Damage value of the last contact on this receiver.
    pub fn damage(&self) -> i32 {
        self.damage
    }

    /// Stun gauge damage of the last contact on this receiver.
    pub fn stun_damage(&self) -> i32 {
        self.stun_damage
    }

    /// Damage multiplier of the last contact on this receiver.
    pub fn damage_scale(&self) -> f32 {
        self.scale
    }

    /// Critical hit rate of the last contact on this receiver.
    pub fn critical_rate(&self) -> f32 {
        self.critical_rate
    }

    /// Hitstop duration in frames of the last contact on this receiver.
    pub fn hitstop_frames(&self) -> i32 {
        self.hitstop_frames
    }

    /// World position of the last contact on this receiver.
    pub fn contact_point(&self) -> cVec3 {
        self.contact_point
    }

    /// World direction of the last contact on this receiver.
    pub fn direction(&self) -> cVec3 {
        self.dir
    }

    /// Whether the last contact on this receiver ignores reaction damage thresholds.
    pub fn ignores_reaction_thresholds(&self) -> bool {
        self.ignore_reaction_thresholds.get()
    }

    /// Source entity handle of the last contact on this receiver.
    pub fn source_entity(&self) -> EntityHandle {
        self.source_entity
    }

    /// Damage dealer entity handle of the last contact on this receiver.
    pub fn damage_dealer(&self) -> EntityHandle {
        self.damage_dealer
    }

    /// Weapon identifier of the last contact on this receiver.
    pub fn weapon_id(&self) -> i32 {
        self.weapon_id
    }
}
