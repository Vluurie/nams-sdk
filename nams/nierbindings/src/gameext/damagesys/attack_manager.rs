//! Active attack hitbox pool inspection and registration.
#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

use std::marker::PhantomData;
use std::ptr::{NonNull, null_mut};

use nams_sdk_derive::with_unchecked;

use crate::HasVTable;
use crate::bindings::BOOL;
use crate::bindings::Hw::cVec3;
use crate::bindings::cModel::Behavior::{Behavior, cObj};
use crate::bindings::cModel::Entity::EntityHandle;
use crate::bindings::cModel::{AttackParameter, AttackShapeType};
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::GetAttackManager;
use crate::bindings::sys::AttackManagerImplement;
use crate::gameext::threads::Scene;

/// Total number of slots in the attack hitbox pool.
pub const ATTACK_SLOT_COUNT: usize = 128;

/// Geometry of an active attack hitbox slot.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum AttackShape {
    /// Spherical hitbox centered at `center` with `radius`.
    Sphere { center: cVec3, radius: f32 },
    /// Capsule hitbox spanning `start` to `end` with `radius`.
    Capsule {
        start: cVec3,
        end: cVec3,
        radius: f32,
    },
    /// Oriented box hitbox centered at `center` with euler angles `rotation_euler` and extents `size`.
    Box {
        center: cVec3,
        rotation_euler: cVec3,
        size: cVec3,
    },
}

/// Damage and timing parameters for registering an attack hitbox.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AttackDamageSpec {
    /// Base damage value applied on contact.
    pub damage: i32,
    /// Target hit-type mask.
    pub hit_types: i32,
    /// Hit reaction flag bitmask.
    pub hit_flags: u32,
    /// Damage category parameter passed to the hit record.
    pub dmg_param: i32,
    /// Startup delay in seconds before collision activates.
    pub delay: f32,
    /// Damage multiplier applied to the hit record.
    pub damage_scale: f32,
}

/// Owned snapshot of an active attack hitbox slot.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AttackSlotSnapshot {
    /// Pool index of this slot.
    pub index: u8,
    /// Owner entity handle, if present.
    pub owner: Option<EntityHandle>,
    /// Configured hitbox geometry, if recognized.
    pub shape: Option<AttackShape>,
    /// Base damage value.
    pub damage: i32,
    /// Damage multiplier.
    pub damage_scale: f32,
    /// Target hit-type mask.
    pub hit_types: i32,
    /// Hit reaction flag bitmask.
    pub hit_flags: u32,
    /// Configured knockback direction vector.
    pub knockback_dir: cVec3,
    /// Whether duration expiry is enabled.
    pub use_timer: bool,
    /// Remaining lifetime in seconds.
    pub timer: f32,
    /// Whether hit-count expiry is enabled.
    pub use_hit_count: bool,
    /// Remaining hit allowance before hit-count expiry.
    pub remaining_hits: i32,
    /// Remaining startup delay in seconds.
    pub delay: f32,
    /// Multi-hit reset interval in seconds.
    pub hit_interval: f32,
    /// Remaining time until ignored targets reset.
    pub hit_interval_timer: f32,
    /// Whether the hitbox recorded a contact.
    pub has_hit: bool,
    /// Number of contacts recorded on the current frame.
    pub hit_count: i32,
    /// Last recorded contact position.
    pub contact_point: cVec3,
    /// Whether the primary endpoint is attached to an object.
    pub start_attached: bool,
    /// Whether the capsule end endpoint is attached to an object.
    pub end_attached: bool,
}

/// Read view of an active attack hitbox slot, valid while the `Scene` token is borrowed.
#[derive(Clone, Copy)]
pub struct AttackSlotRef<'t> {
    ptr: NonNull<AttackParameter>,
    index: u8,
    _token: PhantomData<(&'t (), *const ())>,
}

impl<'t> AttackSlotRef<'t> {
    fn entry(self) -> &'t AttackParameter {
        // SAFETY: `self.ptr` points to an active pool entry kept valid for `'t`.
        unsafe { self.ptr.as_ref() }
    }

    /// Pool index of this attack slot.
    pub fn index(self) -> usize {
        self.index as usize
    }

    /// Owner entity handle of this attack slot, if non-zero.
    pub fn owner(self) -> Option<EntityHandle> {
        let handle = self.entry().owner;
        (handle.handle != 0).then_some(handle)
    }

    /// Geometry of this attack slot, if the shape kind is valid.
    pub fn shape(self) -> Option<AttackShape> {
        let entry = self.entry();
        if entry.shape_type == AttackShapeType::SPHERE {
            Some(AttackShape::Sphere {
                center: entry.pos,
                radius: entry.radius,
            })
        } else if entry.shape_type == AttackShapeType::CAPSULE {
            Some(AttackShape::Capsule {
                start: entry.pos,
                end: entry.capsule_end,
                radius: entry.radius,
            })
        } else if entry.shape_type == AttackShapeType::BOX {
            Some(AttackShape::Box {
                center: entry.pos,
                rotation_euler: entry.box_rot,
                size: entry.box_size,
            })
        } else {
            None
        }
    }

    /// Base damage configured on this attack slot.
    pub fn damage(self) -> i32 {
        self.entry().damage
    }

    /// Damage scale multiplier configured on this attack slot.
    pub fn damage_scale(self) -> f32 {
        self.entry().damage_scale
    }

    /// Target hit-type mask configured on this attack slot.
    pub fn hit_types(self) -> i32 {
        self.entry().hit_types
    }

    /// Hit reaction flag bitmask configured on this attack slot.
    pub fn hit_flags(self) -> u32 {
        self.entry().hit_flags
    }

    /// Knockback direction vector configured on this attack slot.
    pub fn knockback_dir(self) -> cVec3 {
        self.entry().knockback_dir
    }

    /// Whether duration expiry is enabled.
    pub fn use_timer(self) -> bool {
        self.entry().use_timer.get()
    }

    /// Remaining lifetime in seconds.
    pub fn timer(self) -> f32 {
        self.entry().timer
    }

    /// Whether hit-count expiry is enabled.
    pub fn use_hit_count(self) -> bool {
        self.entry().use_hit_count.get()
    }

    /// Remaining hit allowance before hit-count expiry.
    pub fn remaining_hits(self) -> i32 {
        self.entry().remaining_hits
    }

    /// Remaining startup delay in seconds.
    pub fn delay(self) -> f32 {
        self.entry().delay
    }

    /// Multi-hit reset interval in seconds.
    pub fn hit_interval(self) -> f32 {
        self.entry().hit_interval
    }

    /// Remaining time in seconds until ignored hit targets reset.
    pub fn hit_interval_timer(self) -> f32 {
        self.entry().hit_interval_timer
    }

    /// Whether the embedded hit record registered a contact.
    pub fn has_hit(self) -> bool {
        self.entry().at_hit.hit_flag != 0
    }

    /// Number of contacts recorded on the embedded hit record.
    pub fn hit_count(self) -> i32 {
        self.entry().at_hit.hitCount
    }

    /// Last contact world position recorded on the embedded hit record.
    pub fn contact_point(self) -> cVec3 {
        let cp = self.entry().at_hit.contact_point;
        cVec3::new(cp.x, cp.y, cp.z)
    }

    /// Whether the primary position is attached to a live object.
    pub fn is_start_attached(self) -> bool {
        !self.entry().start_attach.obj.is_null()
    }

    /// Attached bone part identifier for the primary endpoint, or `None` when using the root transform.
    pub fn start_attach_parts_no(self) -> Option<i32> {
        let parts = self.entry().start_attach.parts_no;
        (parts >= 0).then_some(parts)
    }

    /// Local offset vector of the primary attachment.
    pub fn start_attach_offset(self) -> cVec3 {
        self.entry().start_attach.offset
    }

    /// Whether the capsule end position is attached to a live object.
    pub fn is_end_attached(self) -> bool {
        !self.entry().end_attach.obj.is_null()
    }

    /// Attached bone part identifier for the capsule end endpoint, or `None` when using the root transform.
    pub fn end_attach_parts_no(self) -> Option<i32> {
        let parts = self.entry().end_attach.parts_no;
        (parts >= 0).then_some(parts)
    }

    /// Local offset vector of the capsule end attachment.
    pub fn end_attach_offset(self) -> cVec3 {
        self.entry().end_attach.offset
    }

    /// Copies this active attack slot into an owned snapshot.
    pub fn snapshot(self) -> AttackSlotSnapshot {
        AttackSlotSnapshot {
            index: self.index,
            owner: self.owner(),
            shape: self.shape(),
            damage: self.damage(),
            damage_scale: self.damage_scale(),
            hit_types: self.hit_types(),
            hit_flags: self.hit_flags(),
            knockback_dir: self.knockback_dir(),
            use_timer: self.use_timer(),
            timer: self.timer(),
            use_hit_count: self.use_hit_count(),
            remaining_hits: self.remaining_hits(),
            delay: self.delay(),
            hit_interval: self.hit_interval(),
            hit_interval_timer: self.hit_interval_timer(),
            has_hit: self.has_hit(),
            hit_count: self.hit_count(),
            contact_point: self.contact_point(),
            start_attached: self.is_start_attached(),
            end_attached: self.is_end_attached(),
        }
    }
}

/// Write view of an active attack hitbox slot, valid while the `Scene` token is borrowed exclusively.
pub struct AttackSlotMut<'t> {
    mgr: NonNull<AttackManagerImplement>,
    inner: AttackSlotRef<'t>,
}

impl<'t> AttackSlotMut<'t> {
    fn mgr_mut(&mut self) -> &mut AttackManagerImplement {
        // SAFETY: `&mut Scene` guarantees exclusive access to the live manager for `'t`.
        unsafe { self.mgr.as_mut() }
    }

    fn entry_mut(&mut self) -> &mut AttackParameter {
        // SAFETY: `&mut Scene` guarantees exclusive access to this live pool entry for `'t`.
        unsafe { self.inner.ptr.as_mut() }
    }

    /// A read view that cannot outlive this write view.
    pub fn as_ref(&self) -> AttackSlotRef<'_> {
        self.inner
    }

    /// Updates the primary world position (sphere center, capsule start, or box center).
    pub fn set_pos(&mut self, pos: cVec3) {
        self.entry_mut().pos = pos;
    }

    /// Updates the capsule end world position.
    pub fn set_capsule_end(&mut self, end: cVec3) {
        self.entry_mut().capsule_end = end;
    }

    /// Updates the sphere or capsule radius.
    pub fn set_radius(&mut self, radius: f32) {
        self.entry_mut().radius = radius;
    }

    /// Updates the knockback direction vector through the manager.
    pub fn set_knockback_dir(&mut self, mut dir: cVec3) {
        let index = self.inner.index as i32;
        let mgr = self.mgr_mut();
        let set_dir = mgr.vt().vSetKnockbackDir;
        // SAFETY: `&mut Scene` guarantees exclusive access and `index < ATTACK_SLOT_COUNT`.
        unsafe { set_dir(&mut **mgr, index, &mut dir) };
    }

    /// Updates the multi-hit reset interval and resets the interval countdown.
    pub fn set_hit_interval(&mut self, interval: f32) {
        let index = self.inner.index as i32;
        let mgr = self.mgr_mut();
        let set_interval = mgr.vt().vSetHitInterval;
        // SAFETY: `&mut Scene` guarantees exclusive access and `index < ATTACK_SLOT_COUNT`.
        unsafe { set_interval(&mut **mgr, index, interval) };
    }

    /// Updates timer and hit-count expiry controls through the manager.
    pub fn set_lifetime(
        &mut self,
        use_timer: bool,
        duration: f32,
        use_hit_count: bool,
        remaining_hits: i32,
    ) {
        let index = self.inner.index as i32;
        let mgr = self.mgr_mut();
        let set_lifetime = mgr.vt().vSetLifetime;
        // SAFETY: `&mut Scene` guarantees exclusive access and `index < ATTACK_SLOT_COUNT`.
        unsafe {
            set_lifetime(
                &mut **mgr,
                index,
                BOOL::from(use_timer),
                duration,
                BOOL::from(use_hit_count),
                remaining_hits,
            );
        }
    }

    /// Attaches the primary endpoint to this slot's owner entity or one of its bone parts.
    pub fn attach_to_owner(
        &mut self,
        parts_no: Option<i32>,
        mut offset: cVec3,
        mut rotation: cVec3,
    ) -> bool {
        let Some(owner) = self.inner.owner() else {
            return false;
        };
        let Some(beh) = owner.get_behavior_mut::<Behavior>() else {
            return false;
        };
        let is_box = self.inner.entry().shape_type == AttackShapeType::BOX;
        let index = self.inner.index as i32;
        let parts = parts_no.unwrap_or(-1);
        let owner_obj = &raw mut **beh;
        let mgr = self.mgr_mut();
        if is_box {
            let attach = mgr.vt().vSetBoxAttach;
            // SAFETY: `&mut Scene` guarantees exclusive access; attaching to `owner` keeps the pointer valid while the slot is active.
            unsafe { attach(&mut **mgr, index, owner_obj, parts, &mut offset, &mut rotation) };
        } else {
            let attach = mgr.vt().vSetSphereAttach;
            // SAFETY: `&mut Scene` guarantees exclusive access; attaching to `owner` keeps the pointer valid while the slot is active.
            unsafe { attach(&mut **mgr, index, owner_obj, parts, &mut offset, &mut rotation) };
        }
        true
    }

    /// Attaches both capsule endpoints to this slot's owner entity or its bone parts.
    pub fn attach_capsule_to_owner(
        &mut self,
        start_parts_no: Option<i32>,
        mut start_offset: cVec3,
        mut start_rotation: cVec3,
        end_parts_no: Option<i32>,
        mut end_offset: cVec3,
        mut end_rotation: cVec3,
    ) -> bool {
        let Some(owner) = self.inner.owner() else {
            return false;
        };
        let Some(beh) = owner.get_behavior_mut::<Behavior>() else {
            return false;
        };
        let index = self.inner.index as i32;
        let owner_obj = &raw mut **beh;
        let mgr = self.mgr_mut();
        let attach = mgr.vt().vSetCapsuleAttach;
        // SAFETY: `&mut Scene` guarantees exclusive access; attaching both endpoints to `owner` keeps both pointers valid while the slot is active.
        unsafe {
            attach(
                &mut **mgr,
                index,
                owner_obj,
                start_parts_no.unwrap_or(-1),
                &mut start_offset,
                &mut start_rotation,
                owner_obj,
                end_parts_no.unwrap_or(-1),
                &mut end_offset,
                &mut end_rotation,
            );
        }
        true
    }

    /// Detaches the primary endpoint so the hitbox uses its world-space position.
    pub fn detach(&mut self) {
        let index = self.inner.index as i32;
        let mut zero = cVec3::ZERO;
        let mgr = self.mgr_mut();
        let attach = mgr.vt().vSetSphereAttach;
        // SAFETY: `&mut Scene` guarantees exclusive access and a null target object detaches cleanly.
        unsafe { attach(&mut **mgr, index, null_mut(), -1, &mut zero, &mut zero) };
    }

    /// Detaches both capsule endpoints so the capsule uses its world-space positions.
    pub fn detach_capsule(&mut self) {
        let index = self.inner.index as i32;
        let mut zero = cVec3::ZERO;
        let mgr = self.mgr_mut();
        let attach = mgr.vt().vSetCapsuleAttach;
        // SAFETY: `&mut Scene` guarantees exclusive access and null target objects detach cleanly.
        unsafe {
            attach(
                &mut **mgr,
                index,
                null_mut(),
                -1,
                &mut zero,
                &mut zero,
                null_mut(),
                -1,
                &mut zero,
                &mut zero,
            );
        }
    }

    /// Marks this attack slot to expire on the next manager update.
    pub fn expire(&mut self) {
        self.set_lifetime(true, 0.0, false, 0);
    }
}

/// Read view of the attack manager, valid while the `Scene` token is borrowed.
#[derive(Clone, Copy)]
pub struct AttackManagerRef<'t> {
    ptr: NonNull<AttackManagerImplement>,
    _token: PhantomData<(&'t (), *const ())>,
}

impl<'t> AttackManagerRef<'t> {
    fn mgr(self) -> &'t AttackManagerImplement {
        // SAFETY: `self.ptr` points to the live manager kept valid for `'t`.
        unsafe { self.ptr.as_ref() }
    }

    /// Returns a read view when the attack manager is allocated and initialized.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn get(_scene: &'t Scene<'_>) -> Option<Self> {
        // SAFETY: `&Scene` prevents concurrent mutation while querying the manager pointer.
        let ptr = NonNull::new(unsafe { GetAttackManager() })?;
        // SAFETY: `ptr` is non-null and valid for `'t`.
        let has_vt = unsafe { !ptr.as_ref().vt.is_null() };
        has_vt.then_some(Self {
            ptr,
            _token: PhantomData,
        })
    }

    /// Returns an active attack slot at `index`, or `None` if inactive or out of range.
    pub fn slot(self, index: usize) -> Option<AttackSlotRef<'t>> {
        let entry = self.mgr().attack_param_128.get(index)?;
        if !entry.active.get() {
            return None;
        }
        Some(AttackSlotRef {
            ptr: NonNull::from(entry),
            index: index as u8,
            _token: PhantomData,
        })
    }

    /// Iterates over all currently active attack slots.
    pub fn active_slots(self) -> impl Iterator<Item = AttackSlotRef<'t>> {
        self.mgr()
            .attack_param_128
            .as_slice()
            .iter()
            .enumerate()
            .filter(|&(_, entry)| entry.active.get())
            .map(|(index, entry)| AttackSlotRef {
                ptr: NonNull::from(entry),
                index: index as u8,
                _token: PhantomData,
            })
    }

    /// Number of currently active attack slots.
    pub fn active_count(self) -> usize {
        self.active_slots().count()
    }

    /// All attack parameter slots in the pool, including inactive entries.
    pub fn entries(self) -> &'t [AttackParameter; ATTACK_SLOT_COUNT] {
        &self.mgr().attack_param_128.items
    }
}

/// Write view of the attack manager, valid while the `Scene` token is borrowed exclusively.
pub struct AttackManagerMut<'t> {
    inner: AttackManagerRef<'t>,
}

impl<'t> AttackManagerMut<'t> {
    fn mgr_mut(&mut self) -> &mut AttackManagerImplement {
        // SAFETY: `&mut Scene` guarantees exclusive access to the live manager for `'t`.
        unsafe { self.inner.ptr.as_mut() }
    }

    /// Returns a write view when the attack manager is allocated and initialized.
    #[with_unchecked]
    pub fn get(_scene: &'t mut Scene<'_>) -> Option<Self> {
        // SAFETY: `&mut Scene` or caller guarantees exclusive scene-thread access while querying the manager pointer.
        unsafe { AttackManagerRef::get_unchecked() }.map(|inner| Self { inner })
    }

    /// A read view that cannot outlive this write view.
    pub fn as_ref(&self) -> AttackManagerRef<'_> {
        self.inner
    }

    /// Mutable access to all attack parameter slots in the pool, including inactive entries.
    pub fn entries_mut(&mut self) -> &mut [AttackParameter; ATTACK_SLOT_COUNT] {
        &mut self.mgr_mut().attack_param_128.items
    }

    /// Returns mutable access to the attack parameter slot at `index`, or `None` when out of range.
    pub fn attack_param_mut(&mut self, index: i32) -> Option<&mut AttackParameter> {
        let mgr = self.mgr_mut();
        let get_param = mgr.vt().vGetAttackParam;
        // SAFETY: `&mut Scene` guarantees exclusive access to the manager and slot array.
        unsafe { get_param(&mut **mgr, index).as_mut() }
    }

    /// Returns a write view of active attack slot `index`, or `None` if inactive or out of range.
    pub fn slot_mut(&mut self, index: usize) -> Option<AttackSlotMut<'_>> {
        let slot = self.inner.slot(index)?;
        Some(AttackSlotMut {
            mgr: self.inner.ptr,
            inner: slot,
        })
    }

    /// Registers a spherical attack hitbox owned by `owner`, returning its slot index if space is available.
    pub fn register_sphere_for(
        &mut self,
        owner: &mut cObj,
        mut center: cVec3,
        radius: f32,
        spec: AttackDamageSpec,
    ) -> Option<usize> {
        if owner.entity_info.is_null() {
            return None;
        }
        let mgr = self.mgr_mut();
        let register = mgr.vt().vRegisterSphere;
        // SAFETY: `&mut Scene` guarantees exclusive access and `owner.entity_info` is non-null.
        let idx = unsafe {
            register(
                &mut **mgr,
                owner,
                &mut center,
                radius,
                spec.damage,
                spec.hit_types,
                spec.hit_flags,
                spec.dmg_param,
                spec.delay,
                spec.damage_scale,
            )
        };
        (idx >= 0 && (idx as usize) < ATTACK_SLOT_COUNT).then_some(idx as usize)
    }

    /// Registers a spherical attack hitbox owned by `owner`, returning its slot index if space is available.
    pub fn register_sphere(
        &mut self,
        owner: EntityHandle,
        center: cVec3,
        radius: f32,
        spec: AttackDamageSpec,
    ) -> Option<usize> {
        let beh = owner.get_behavior_mut::<Behavior>()?;
        self.register_sphere_for(&mut beh.cObj, center, radius, spec)
    }

    /// Registers a capsule attack hitbox owned by `owner`, returning its slot index if space is available.
    pub fn register_capsule_for(
        &mut self,
        owner: &mut cObj,
        mut start: cVec3,
        mut end: cVec3,
        radius: f32,
        spec: AttackDamageSpec,
    ) -> Option<usize> {
        if owner.entity_info.is_null() {
            return None;
        }
        let mgr = self.mgr_mut();
        let register = mgr.vt().vRegisterCapsule;
        // SAFETY: `&mut Scene` guarantees exclusive access and `owner.entity_info` is non-null.
        let idx = unsafe {
            register(
                &mut **mgr,
                owner,
                &mut start,
                &mut end,
                radius,
                spec.damage,
                spec.hit_types,
                spec.hit_flags,
                spec.dmg_param,
                spec.delay,
                spec.damage_scale,
            )
        };
        (idx >= 0 && (idx as usize) < ATTACK_SLOT_COUNT).then_some(idx as usize)
    }

    /// Registers a capsule attack hitbox owned by `owner`, returning its slot index if space is available.
    pub fn register_capsule(
        &mut self,
        owner: EntityHandle,
        start: cVec3,
        end: cVec3,
        radius: f32,
        spec: AttackDamageSpec,
    ) -> Option<usize> {
        let beh = owner.get_behavior_mut::<Behavior>()?;
        self.register_capsule_for(&mut beh.cObj, start, end, radius, spec)
    }

    /// Registers an oriented box attack hitbox owned by `owner`, returning its slot index if space is available.
    pub fn register_box(
        &mut self,
        owner: EntityHandle,
        mut center: cVec3,
        mut rotation_euler: cVec3,
        mut size: cVec3,
        spec: AttackDamageSpec,
    ) -> Option<usize> {
        let beh = owner.get_behavior_mut::<Behavior>()?;
        if beh.entity_info.is_null() {
            return None;
        }
        let mgr = self.mgr_mut();
        let register = mgr.vt().vRegisterBox;
        // SAFETY: `&mut Scene` guarantees exclusive access and `beh.entity_info` is non-null.
        let idx = unsafe {
            register(
                &mut **mgr,
                &mut **beh,
                &mut center,
                &mut rotation_euler,
                &mut size,
                spec.damage,
                spec.hit_types,
                spec.hit_flags,
                spec.dmg_param,
                spec.delay,
                spec.damage_scale,
            )
        };
        (idx >= 0 && (idx as usize) < ATTACK_SLOT_COUNT).then_some(idx as usize)
    }

    /// Attaches slot `index` to its owner entity or one of its bone parts.
    pub fn attach_to_owner(
        &mut self,
        index: usize,
        parts_no: Option<i32>,
        offset: cVec3,
        rotation: cVec3,
    ) -> bool {
        let Some(mut slot) = self.slot_mut(index) else {
            return false;
        };
        slot.attach_to_owner(parts_no, offset, rotation)
    }

    /// Attaches both capsule endpoints of slot `index` to its owner entity or its bone parts.
    #[allow(clippy::too_many_arguments)]
    pub fn attach_capsule_to_owner(
        &mut self,
        index: usize,
        start_parts_no: Option<i32>,
        start_offset: cVec3,
        start_rotation: cVec3,
        end_parts_no: Option<i32>,
        end_offset: cVec3,
        end_rotation: cVec3,
    ) -> bool {
        let Some(mut slot) = self.slot_mut(index) else {
            return false;
        };
        slot.attach_capsule_to_owner(
            start_parts_no,
            start_offset,
            start_rotation,
            end_parts_no,
            end_offset,
            end_rotation,
        )
    }

    /// Updates lifetime controls on active slot `index`.
    pub fn set_lifetime(
        &mut self,
        index: usize,
        use_timer: bool,
        duration: f32,
        use_hit_count: bool,
        remaining_hits: i32,
    ) -> bool {
        let Some(mut slot) = self.slot_mut(index) else {
            return false;
        };
        slot.set_lifetime(use_timer, duration, use_hit_count, remaining_hits);
        true
    }

    /// Updates the multi-hit interval on active slot `index`.
    pub fn set_hit_interval(&mut self, index: usize, interval: f32) -> bool {
        let Some(mut slot) = self.slot_mut(index) else {
            return false;
        };
        slot.set_hit_interval(interval);
        true
    }

    /// Updates the knockback direction vector on active slot `index`.
    pub fn set_knockback_dir(&mut self, index: usize, dir: cVec3) -> bool {
        let Some(mut slot) = self.slot_mut(index) else {
            return false;
        };
        slot.set_knockback_dir(dir);
        true
    }

    /// Marks active slot `index` to expire on the next manager update.
    pub fn expire(&mut self, index: usize) -> bool {
        let Some(mut slot) = self.slot_mut(index) else {
            return false;
        };
        slot.expire();
        true
    }
}
