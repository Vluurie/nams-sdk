use std::ptr::from_ref;

use crate::bindings::Hw::cVec3;
use crate::bindings::Math::cVec4;
use crate::bindings::cModel::Behavior::Behavior;
use crate::bindings::cModel::BehaviorEx::Damage::ExDamage;
use crate::bindings::cModel::Entity::EntityHandle;
use crate::bindings::cModel::{DamageTypeFlags, DmgWkDamageType, cDmgHitWk, cDmgWk};
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    ExDamage_AppendCDmgHitWk, ExDamage_CheckForDamage, ExDamage_DmgWkCount,
    ExDamage_GetCDmgByIndex, ExDamage_Init, ExDamage_ResetHitCount, cDmgWk_BindBone,
    cDmgWk_ClearIgnoredSourceBit, cDmgWk_InitCapsule, cDmgWk_InitObbOnBone, cDmgWk_InitSphere,
    cDmgWk_SetAllowedSourceBit, cDmgWk_SetCenterAndRadius, cDmgWk_SetIgnoredSourceBit,
};
use crate::game_globals;
use crate::gameext::hit_record::{HitMut, HitRef};

const RECEIVER_DISABLED: u32 = 1;

impl ExDamage {
    /// Allocates `receiver_count` hurtbox slots and `hit_count` recorded hit slots on the scene work heap.
    #[allow(deprecated)]
    pub fn init(&mut self, receiver_count: u32, hit_count: u32) -> bool {
        // SAFETY: `self` is a valid mutable `ExDamage` and `g_SceneWorkHeap` is the scene heap.
        unsafe {
            ExDamage_Init(
                self,
                receiver_count,
                hit_count,
                game_globals().g_SceneWorkHeap.as_ptr(),
            )
        }
        .get()
    }

    /// Resets the hit count and queries the damage manager for overlapping hits against this extension.
    #[allow(deprecated)]
    pub fn check_for_damage(&mut self) -> bool {
        // SAFETY: `self` is a valid mutable `ExDamage`.
        unsafe { ExDamage_CheckForDamage(self) != 0 }
    }

    /// Appends a copy of `hit` into this extension's hit buffer when capacity permits.
    #[allow(deprecated)]
    pub fn append_hit(&mut self, hit: &cDmgHitWk) {
        // SAFETY: `self` is a valid mutable `ExDamage` and `AppendCDmgHitWk` only reads `hit`.
        unsafe { ExDamage_AppendCDmgHitWk(self, from_ref(hit).cast_mut()) };
    }

    /// Drops the hits this extension has gathered, its hit count back to 0, and clears the hit flag of each source attack body still registered.
    #[allow(deprecated)]
    pub fn reset_hits(&mut self) {
        // SAFETY: `self` is a valid mutable `ExDamage`.
        unsafe { ExDamage_ResetHitCount(self) }
    }

    /// Returns the damage receiver at `index`, or `None` when out of bounds.
    #[allow(deprecated)]
    pub fn c_dmg_by_index_mut(&mut self, index: u32) -> Option<&mut cDmgWk> {
        // SAFETY: `self` is a live `ExDamage` and `ExDamage_GetCDmgByIndex` bounds-checks `index`.
        unsafe { ExDamage_GetCDmgByIndex(self, index).as_mut() }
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

    /// Configures this receiver as a sphere hurtbox of `radius` on `owner` at `bone_idx` (`-1` for root) with local `offset`, and registers it in the damage manager.
    #[allow(deprecated)]
    pub fn init_sphere(
        &mut self,
        hurtbox_group: u32,
        owner: &mut Behavior,
        bone_idx: i32,
        mut offset: cVec4,
        radius: f32,
    ) {
        unsafe { cDmgWk_InitSphere(self, hurtbox_group, owner, bone_idx, &mut offset, radius) };
    }

    /// Configures this receiver as an oriented box hurtbox of `obb_size` on `owner` at `bone_id` (`-1` for root) with local `offset`, and registers it in the damage manager.
    #[allow(deprecated)]
    pub fn init_obb_on_bone(
        &mut self,
        hurtbox_group: u32,
        owner: &mut Behavior,
        bone_id: i32,
        mut offset: cVec4,
        mut obb_size: cVec4,
    ) {
        unsafe {
            cDmgWk_InitObbOnBone(
                self,
                hurtbox_group,
                owner,
                bone_id,
                &mut offset,
                &mut obb_size,
            );
        }
    }

    /// Configures this receiver as a capsule hurtbox of `radius` between two bone-relative endpoints on `owner`, and registers it in the damage manager.
    #[allow(deprecated)]
    #[allow(clippy::too_many_arguments)]
    pub fn init_capsule(
        &mut self,
        hurtbox_group: u32,
        owner: &mut Behavior,
        bone_idx_a: i32,
        mut offset_a: cVec4,
        radius: f32,
        bone_idx_b: i32,
        mut offset_b: cVec4,
    ) {
        unsafe {
            cDmgWk_InitCapsule(
                self,
                hurtbox_group,
                owner,
                bone_idx_a,
                &mut offset_a,
                radius,
                bone_idx_b,
                &mut offset_b,
            );
        }
    }

    /// Binds hurtbox endpoint `endpoint_index` (`0` or `1`) to `bone_idx` (`-1` for root) on `owner`, returning `false` when out of range or the bone is missing.
    #[allow(deprecated)]
    pub fn bind_bone(&mut self, bone_idx: i32, owner: &mut Behavior, endpoint_index: u8) -> bool {
        if endpoint_index >= 2 {
            return false;
        }
        // SAFETY: `endpoint_index < 2` bounds the write to the two bone-matrix pointers on `self`.
        unsafe { cDmgWk_BindBone(self, bone_idx, owner, endpoint_index) }.get()
    }

    /// Updates this receiver's local center offset and collision radius and refreshes its world bounds.
    #[allow(deprecated)]
    pub fn set_center_and_radius(&mut self, mut center: cVec4, radius: f32) {
        if !(0..=2).contains(&self.shape_type)
            || (self.shape_type == 0 && self.owner.is_null())
            || (self.shape_type == 2 && self.bone_matrix_a.is_null())
        {
            return;
        }
        // SAFETY: `shape_type` is within the bounds-update dispatch table and required owner/bone pointers are non-null.
        unsafe { cDmgWk_SetCenterAndRadius(self, &mut center, radius) };
    }

    /// Marks attack source bit `bit_index` (`0..128`) as ignored by this receiver.
    #[allow(deprecated)]
    pub fn set_ignored_source_bit(&mut self, bit_index: u32) {
        if bit_index >= 128 {
            return;
        }
        // SAFETY: `bit_index < 128` stays within the 4-word `ignored_source_mask` bitset.
        unsafe { cDmgWk_SetIgnoredSourceBit(self, bit_index) };
    }

    /// Clears attack source bit `bit_index` (`0..128`) from this receiver's ignored mask.
    #[allow(deprecated)]
    pub fn clear_ignored_source_bit(&mut self, bit_index: u32) {
        if bit_index >= 128 {
            return;
        }
        // SAFETY: `bit_index < 128` stays within the 4-word `ignored_source_mask` bitset.
        unsafe { cDmgWk_ClearIgnoredSourceBit(self, bit_index) };
    }

    /// Marks attack source bit `bit_index` (`0..128`) as allowed by this receiver.
    #[allow(deprecated)]
    pub fn set_allowed_source_bit(&mut self, bit_index: u32) {
        if bit_index >= 128 {
            return;
        }
        // SAFETY: `bit_index < 128` stays within the 4-word `allowed_source_mask` bitset.
        unsafe { cDmgWk_SetAllowedSourceBit(self, bit_index) };
    }
}
