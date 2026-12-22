//! Access point and transporter interaction controls.

#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

use nams_sdk_derive::with_unchecked;

use crate::bindings::BOOL;
use crate::bindings::Hw::cVec3;
use crate::bindings::app::Enums::AnimationState;
use crate::bindings::app::MatrixPuid;
use crate::bindings::cModel::Behavior::BehaviorBa::BehaviorBeltConveyor;
use crate::bindings::cModel::Behavior::BehaviorBa::BehaviorGuimmick::{Ba2014, BaAccess};
use crate::bindings::cModel::Behavior::BehaviorBa::BehaviorParentedBa::BehaviorTransporterBa;
use crate::bindings::cModel::Behavior::BehaviorBg::BehaviorTransporter;
use crate::bindings::cModel::Behavior::BehaviorLibraryAccessPoint;
use crate::bindings::cModel::Entity::EntityHandle;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    BehaviorLibraryAccessPoint_vCanInteract, BehaviorTransporterBa_vClearActivateRequest,
    BehaviorTransporterBa_vRequestActivate, hap_FastTravel_transporterIsReadyToUnlock,
};
use crate::bindings::hap::Puid;
use crate::game_globals;
use crate::gameext::hap::fast_travel::is_fast_travel_unlocked;
use crate::gameext::threads::{CanPlay, Scene};

const STATE_ENTER_TRANSPORT: u32 = 0xccdd_8a18;
const STATE_IDLE: u32 = 0x8132_d7f8;
const STATE_ACCESS: u32 = 0xc232_b756;
const STATE_BOOTING: u32 = 0x6be1_ad8e;
const STATE_START_TRANSPORT: u32 = 0xfb1e_0e70;
const STATE_LEAVE_TRANSPORT: u32 = 0xa9d8_258e;

/// Active state of a `BehaviorTransporterBa` access point.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransporterState {
    /// Player arriving at this access point from a transport jump.
    EnterTransport,
    /// Idle and ready for interaction or jamming checks.
    Idle,
    /// Player interacting with the access point menu.
    Access,
    /// Access point booting up on initial unlock.
    Booting,
    /// Starting an outbound transport jump.
    StartTransport,
    /// Completing departure from this access point.
    LeaveTransport,
}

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

    /// Current transporter state machine phase, or `None` for another state.
    pub fn transporter_state(&self) -> Option<TransporterState> {
        match u32::from(self.state) {
            STATE_ENTER_TRANSPORT => Some(TransporterState::EnterTransport),
            STATE_IDLE => Some(TransporterState::Idle),
            STATE_ACCESS => Some(TransporterState::Access),
            STATE_BOOTING => Some(TransporterState::Booting),
            STATE_START_TRANSPORT => Some(TransporterState::StartTransport),
            STATE_LEAVE_TRANSPORT => Some(TransporterState::LeaveTransport),
            _ => None,
        }
    }

    /// Whether the jammed barrier effect is currently shown on this access point.
    pub fn is_jammed(&self) -> bool {
        self.jammed_shown.get()
    }

    /// Whether the unlocked fast-travel marker effect is currently shown on this access point.
    pub fn is_marker_shown(&self) -> bool {
        self.marker_shown.get()
    }

    /// Fast-travel codename of this access point, or `None` when empty.
    pub fn location_name(&self) -> Option<String> {
        let name = self.name.to_string();
        (!name.is_empty()).then_some(name)
    }

    /// Whether this access point's fast-travel location is unlocked in the active save.
    pub fn is_unlocked(&self, _scene: &Scene<'_>) -> bool {
        self.location_name()
            .is_some_and(|name| is_fast_travel_unlocked(&name))
    }

    /// Whether this access point's fast-travel entry is ready to be unlocked.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn is_ready_to_unlock(&mut self, _token: &impl CanPlay) -> bool {
        // SAFETY: `g_StateObject_FastTravel` is initialized and `self.name` is a live `HashedString`.
        unsafe {
            hap_FastTravel_transporterIsReadyToUnlock(
                game_globals().g_StateObject_FastTravel.as_ptr(),
                &mut self.name,
            )
        }
    }

    /// Whether the access interaction prompt is skipped on this access point.
    pub fn is_access_prompt_skipped(&self) -> bool {
        self.skip_access_prompt.get()
    }

    /// Sets whether the access interaction prompt is skipped on this access point.
    pub fn set_skip_access_prompt(&mut self, skip: bool) {
        self.skip_access_prompt = BOOL::from(skip);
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
