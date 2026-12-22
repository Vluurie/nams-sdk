//! `PhysicsManager`: the cloth on a model.
//!
//! Cloth is not animated but simulated. A model's cloth files, found by name in its archive, set
//! the simulation up, and the behavior steps it every frame at its own time scale. A player model
//! comes with two of them; NAMS adds further slots for models that need more.

use std::ptr::{from_mut, from_ref};

use crate::bindings::BOOL;
use crate::bindings::Math::Matrix4x4f;
use crate::bindings::cModel::Behavior::BAB::Player::PhysicsManager;
use crate::bindings::cModel::Behavior::{Behavior, Entity, GravityZoneReceiver};
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    GravityZoneReceiver_InZone, GravityZoneReceiver_Register, GravityZoneReceiver_Unregiter,
    PhysicsManager_ResetClothBones, PhysicsManager_SomeMatrixOp, PhysicsManager_SuspendUpdatev,
    PhysicsManager_Update, PhysicsManager_apply_clh, PhysicsManager_apply_clp,
    PhysicsManager_apply_clw, PhysicsManager_ctor, PhysicsManager_dtor, get_physics_file_from_dat,
};
use crate::c_str;
use crate::{AsCString, CStrPtr};

impl PhysicsManager {
    /// Puts the manager into its start state, inactive with no cloth entries and default values; it frees nothing, so a manager that holds entries leaks them.
    pub fn init(&mut self) {
        unsafe { PhysicsManager_ctor(self) };
    }

    /// Frees the cloth bone and cloth collision entries and empties both lists; the active flag stays as it is.
    pub fn destroy(&mut self) {
        unsafe { PhysicsManager_dtor(self) };
    }

    /// Deactivates the physics manager and frees its cloth bone/collision allocations.
    pub fn deactivate_and_destroy(&mut self) {
        self.isActive = BOOL::FALSE;
        self.destroy();
    }

    pub fn update(&mut self, time_scale: f32) {
        unsafe { PhysicsManager_Update(self, time_scale, BOOL::FALSE) };
    }

    /// Transforms every simulated cloth bone's world position by `matrix` when cloth simulation is active.
    #[allow(deprecated)]
    pub fn transform_cloth(&mut self, matrix: &Matrix4x4f) {
        if self.clothBoneCount > 0 && self.clothBoneEntries.is_null() {
            return;
        }
        // SAFETY: `clothBoneEntries` is non-null when counted and `SomeMatrixOp` only reads `matrix`.
        unsafe { PhysicsManager_SomeMatrixOp(self, from_ref(matrix).cast_mut()) };
    }

    /// Resets all simulated cloth bone positions and velocities back to the owning skeleton's current pose.
    #[allow(deprecated)]
    pub fn reset_cloth_bones(&mut self) {
        unsafe { PhysicsManager_ResetClothBones(self) };
    }

    /// Marks this physics manager to skip cloth simulation updates until resumed.
    #[allow(deprecated)]
    pub fn suspend_update(&mut self) {
        unsafe { PhysicsManager_SuspendUpdatev(self) };
    }

    /// Applies a `.clp` cloth parameter buffer to this manager for `behavior`.
    ///
    /// # Safety
    /// `file` must be null or point to a valid loaded `.clp` BXM buffer.
    pub unsafe fn load_clp(
        &mut self,
        file: *mut c_str,
        behavior: &mut Behavior,
        blend: f32,
    ) -> bool {
        let behavior: *mut Behavior = behavior;
        // SAFETY: caller guarantees `file` is null or a valid `.clp` buffer; `self` and `behavior` are live.
        unsafe { PhysicsManager_apply_clp(self, file, behavior, behavior, blend).get() }
    }

    /// Applies a `.clh` cloth collision buffer to this manager for `behavior`.
    ///
    /// # Safety
    /// `file` must be null or point to a valid loaded `.clh` BXM buffer.
    pub unsafe fn load_clh(&mut self, file: *mut c_str, behavior: &mut Behavior) {
        // SAFETY: caller guarantees `file` is null or a valid `.clh` buffer; `self` and `behavior` are live.
        unsafe {
            PhysicsManager_apply_clh(self, file, behavior);
        }
    }

    /// Applies a `.clw` cloth wind buffer to this manager for `behavior`.
    ///
    /// # Safety
    /// `file` must be null or point to a valid loaded `.clw` BXM buffer.
    pub unsafe fn load_clw(&mut self, file: *mut c_str, behavior: &mut Behavior) {
        // SAFETY: caller guarantees `file` is null or a valid `.clw` buffer; `self` and `behavior` are live.
        unsafe {
            PhysicsManager_apply_clw(self, file, behavior);
        }
    }
}

/// Pointer to the data of the file `name` in the merged archive index `dat_data`, null when the index is empty or holds no such file; an empty `name` gives the index's first block instead.
pub fn find_physics_file(dat_data: &mut impl Sized, name: &str) -> *mut c_str {
    unsafe {
        get_physics_file_from_dat(from_mut(dat_data).cast(), 0, name.as_cstring().as_cptr(), 0)
    }
}

impl GravityZoneReceiver {
    /// Whether this receiver is enabled and currently inside an active gravity zone.
    #[allow(deprecated)]
    pub fn in_zone(&self) -> bool {
        // SAFETY: `InZone` only reads flags on `self`.
        unsafe { GravityZoneReceiver_InZone(from_ref(self).cast_mut()) }.get()
    }

    /// Binds this gravity receiver to `entity` at `bone_index` (`u32::MAX` for root) and registers it with the gravity manager.
    #[allow(deprecated)]
    pub fn register(&mut self, entity: &mut Entity, bone_index: u32) {
        unsafe { GravityZoneReceiver_Register(self, entity, bone_index) };
    }

    /// Removes this gravity receiver from the active gravity manager list if registered.
    #[allow(deprecated)]
    pub fn unregister(&mut self) {
        unsafe { GravityZoneReceiver_Unregiter(self) };
    }
}
