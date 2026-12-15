//! Access point and transporter interaction controls.

#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

use crate::bindings::Hw::cVec3;
use crate::bindings::app::Enums::AnimationState;
use crate::bindings::app::MatrixPuid;
use crate::bindings::cModel::Behavior::BehaviorBa::BehaviorBeltConveyor;
use crate::bindings::cModel::Behavior::BehaviorBa::BehaviorGuimmick::{Ba2014, BaAccess};
use crate::bindings::cModel::Behavior::BehaviorBa::BehaviorParentedBa::BehaviorTransporterBa;
use crate::bindings::cModel::Behavior::BehaviorBg::BehaviorTransporter;
use crate::bindings::cModel::Behavior::BehaviorLibraryAccessPoint;
use crate::bindings::cModel::Entity::EntityHandle;
use crate::bindings::hap::Puid;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    BehaviorLibraryAccessPoint_vCanInteract, BehaviorTransporterBa_vClearActivateRequest,
    BehaviorTransporterBa_vRequestActivate,
};

impl BehaviorLibraryAccessPoint {
    /// Whether this library access point is active and open for interaction.
    #[allow(deprecated)]
    pub fn can_interact(&self) -> bool {
        // SAFETY: `self` is a live `BehaviorLibraryAccessPoint` and the callee only reads its state flags.
        unsafe { BehaviorLibraryAccessPoint_vCanInteract((&raw const *self).cast_mut()) }
    }

    /// Handle of the entity currently linked to this library access point, or `None` when unset.
    pub fn target_handle(&self) -> Option<EntityHandle> {
        self.target_handle.is_some().then_some(self.target_handle)
    }
}

impl BehaviorTransporterBa {
    /// Requests activation of this transporter access point.
    #[allow(deprecated)]
    pub fn request_activate(&mut self) {
        // SAFETY: `self` is a live `BehaviorTransporterBa`, exclusively borrowed for the call.
        unsafe { BehaviorTransporterBa_vRequestActivate(self) };
    }

    /// Clears any pending activation request on this transporter access point.
    #[allow(deprecated)]
    pub fn clear_activate_request(&mut self) {
        // SAFETY: `self` is a live `BehaviorTransporterBa`, exclusively borrowed for the call.
        unsafe { BehaviorTransporterBa_vClearActivateRequest(self) };
    }
}

impl BaAccess {
    /// Whether this access point starts disabled until enabled by an event.
    pub fn is_initially_disabled(&self) -> bool {
        self.is_initially_disabled.get()
    }

    /// Interaction prompt icon type configured on this access point.
    pub fn access_icon_type(&self) -> i32 {
        self.access_icon_type
    }
}

impl Ba2014 {
    /// Entity handle of the actor this prop is attached to, or `None` when unset.
    pub fn owner_handle(&self) -> Option<EntityHandle> {
        self.owner_handle.is_some().then_some(self.owner_handle)
    }

    /// Bone index on the owning actor to which this prop attaches.
    pub fn attach_bone_index(&self) -> i32 {
        self.attach_bone_index
    }

    /// Whether this prop is operating in locked box mode.
    pub fn is_dq_box_mode(&self) -> bool {
        self.is_dq_box_mode.get()
    }

    /// Whether the padlock on this prop has been removed.
    pub fn is_padlock_removed(&self) -> bool {
        self.padlock_removed.get()
    }

    /// Animation state recorded on this prop during the previous update.
    pub fn prev_state(&self) -> AnimationState {
        self.prev_state
    }
}

impl BehaviorBeltConveyor {
    /// World-space surface velocity vector imparted by this belt conveyor.
    pub fn conveyor_velocity(&self) -> cVec3 {
        self.conveyor_velocity
    }

    /// Scalar travel speed of this belt conveyor.
    pub fn conveyor_speed(&self) -> f32 {
        self.conveyor_speed
    }
}

impl BehaviorTransporter {
    /// PUID of the bunker destination associated with this transporter.
    pub fn bunker_puid(&self) -> &Puid {
        &self.bunker_puid
    }

    /// Matrix PUID of the teleport destination associated with this transporter.
    pub fn jump_to_matrix_puid(&self) -> &MatrixPuid {
        &self.jump_to_matrix_puid
    }
}
