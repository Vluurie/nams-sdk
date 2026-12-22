//! `CharacterController`: the input a character acts on.
//!
//! Every `Pl0000` has one. Each frame it reads the keyboard and mouse or the gamepad and keeps
//! what it found as the actions pressed this frame and the actions held. A press is buffered as
//! well: each action has a count of frames during which the press still counts, so an input that
//! lands a moment before the character can act on it is not lost. A press from code goes through
//! the same bits and buffers, which is how NAMS keybinds reach the character:
//!
//! ```ignore
//! cc.press_action(CCFlags::Dash, Some(InputBuffer::Dash));
//! ```

#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    CharacterController_ClearInputBuffers, CharacterController_ClearLockOnDevicePress,
    CharacterController_GetGamepadCameraBasis, CharacterController_GetMoveAngle,
    CharacterController_GetMoveMagnitude, CharacterController_GetMoveMagnitudeSq,
    CharacterController_GetMoveYaw, CharacterController_GetSelf_DestructHeldTime,
    CharacterController_GetTurnAngle, CharacterController_GetTurnInput,
    CharacterController_GetTurnMagnitude, CharacterController_GetTurnMagnitudeSq,
    CharacterController_GetTurnYaw, CharacterController_IsCameraResetHeld,
    CharacterController_IsCameraResetPressed, CharacterController_IsDashBuffered,
    CharacterController_IsHeavyAttackBuffered, CharacterController_IsHeavyAttackHeld,
    CharacterController_IsHeavyAttackPressed, CharacterController_IsInteractBuffered,
    CharacterController_IsInteractHeld, CharacterController_IsJumpBuffered,
    CharacterController_IsLightAttackBuffered, CharacterController_IsLightAttackHeld,
    CharacterController_IsLightAttackPressed, CharacterController_IsLockOnBuffered,
    CharacterController_IsLockOnDeviceBuffered, CharacterController_IsLockOnHeld,
    CharacterController_IsLockOnSwitchLeftPressed, CharacterController_IsLockOnSwitchPressed,
    CharacterController_IsLockOnSwitchRightPressed, CharacterController_IsPodProgramBuffered,
    CharacterController_IsPodProgramHeld, CharacterController_IsSelf_DestructHeld,
    CharacterController_IsShootBuffered, CharacterController_IsShooting,
    CharacterController_IsSwitchWeaponSetPressed, CharacterController_IsUseItemPressed,
    CharacterController_SetControlledPlayer, CharacterController_SetPressBufferFrames,
};
use std::mem::MaybeUninit;
use std::ptr::{from_mut, from_ref};

use crate::bindings::{
    BOOL,
    Hw::cVec3,
    Math::Matrix4x4f,
    cModel::{
        BasicInputs,
        Behavior::BAB::{BehaviorAppBase, Pl0000::Pl0000},
        CharaterController::{
            CCFlags, CharacterController, GamepadHandler, InputIndex, KeyboardHandler,
            KeyboardMousePhysical, MappedControllerInputs, MouseHandler,
        },
        cModelWork::Camera::CamMovementDelta,
    },
    funcgen::Funcs::CharacterController_ctor,
};
use crate::gameext::cobjext::IscObjChild;
use crate::zeroed_unchecked;

impl MappedControllerInputs {
    /// Whether `input` was pressed this frame.
    pub fn pressed(&self, input: InputIndex) -> bool {
        let index = usize::from(input);
        index < 0x11 && self.pressed[index] != 0
    }

    /// Whether `input` is held.
    pub fn held(&self, input: InputIndex) -> bool {
        let index = usize::from(input);
        index < 0x11 && self.held[index] != 0
    }
}

impl GamepadHandler {
    /// The character this gamepad handler belongs to.
    pub fn owner(&self) -> Option<&BehaviorAppBase> {
        unsafe { self.owner.as_ref() }
    }
}

impl MouseHandler {
    /// The character this mouse handler belongs to.
    pub fn owner(&self) -> Option<&BehaviorAppBase> {
        unsafe { self.owner.as_ref() }
    }
}

impl KeyboardHandler {
    /// The keyboard state this handler reads.
    pub fn key_state(&self) -> &KeyboardMousePhysical {
        unsafe { &*self.key_state }
    }
}

impl CharacterController {
    ///Makes a new character controller calling its ctor ([CharacterController_ctor])
    pub fn new() -> Self {
        let mut cc = MaybeUninit::<Self>::zeroed();
        // SAFETY: `cc` is aligned and zero-initialized before `CharacterController_ctor`.
        unsafe {
            CharacterController_ctor(cc.as_mut_ptr());
            cc.assume_init()
        }
    }

    /// The character this input belongs to.
    pub fn character(&self) -> Option<&BehaviorAppBase> {
        unsafe { self.character.as_ref() }
    }

    ///Sets the controller player of the [CharacterController]
    #[allow(deprecated)]
    pub fn set_controlled_player(&mut self, pl0000: &mut Pl0000) {
        // SAFETY: `self` and `pl0000` are valid mutable objects; `Pl0000` begins with `BehaviorAppBase`.
        unsafe {
            CharacterController_SetControlledPlayer(
                self,
                from_mut(pl0000).cast::<BehaviorAppBase>(),
            )
        }
    }

    ///Whether the play pressed the inputs to be shooting
    #[allow(deprecated)]
    pub fn is_shooting(&self) -> bool {
        // SAFETY: `self` is a live controller the query only reads.
        unsafe { CharacterController_IsShooting(from_ref(self).cast_mut()) != 0 }
    }

    /// Whether the pod-program button is held while the player may act. While the flag that
    /// blocks pod programs is set, a held button asks for the "input disabled" popup instead and
    /// counts as not held.
    #[allow(deprecated)]
    pub fn pod_program_held(&self) -> bool {
        unsafe { CharacterController_IsPodProgramHeld((&raw const *self).cast_mut()) != 0 }
    }

    /// Whether the camera reset is pressed: the third mouse button, the reset-camera key or the
    /// gamepad's reset-camera button, each only while that input device is enabled.
    #[allow(deprecated)]
    pub fn camera_reset_pressed(&self) -> bool {
        unsafe { CharacterController_IsCameraResetPressed((&raw const *self).cast_mut()).get() }
    }

    /// Whether the mouse turns the camera this frame: the mouse is enabled and has moved the camera.
    /// [`Self::camera_turn_input`] is the mouse movement then.
    pub fn camera_turned_by_mouse(&self) -> bool {
        self.mouse_input_enabled.get() && 0.0 < self.mouse_handler.turn_magnitude
    }

    /// How far this frame's input asks the camera to turn: the mouse movement while the mouse
    /// moves the camera, else the camera keys while they do, else the right stick. Zero when no
    /// input device is enabled.
    #[allow(deprecated)]
    pub fn camera_turn_input(&self) -> CamMovementDelta {
        let mut delta: CamMovementDelta = unsafe { zeroed_unchecked() };
        unsafe { CharacterController_GetTurnInput((&raw const *self).cast_mut(), &mut delta) };
        delta
    }

    /// Whether this character takes gamepad input.
    pub fn gamepad_enabled(&self) -> bool {
        self.controller_input_enabled.get()
    }

    /// Whether mouse input is on; pre-update copies keyboard-and-mouse use into it when player-controlled.
    pub fn mouse_enabled(&self) -> bool {
        self.mouse_input_enabled.get()
    }

    /// Whether keyboard input is on; pre-update copies keyboard-and-mouse use into it when player-controlled.
    pub fn keyboard_enabled(&self) -> bool {
        self.keyboard_input_enabled.get()
    }

    /// Whether a status abnormality swaps light/interact and heavy/jump; player pre-update rewrites it.
    pub fn attack_buttons_swapped(&self) -> bool {
        self.attack_buttons_swapped.get()
    }

    /// Whether a status abnormality reverses the movement direction; player pre-update rewrites it.
    pub fn move_direction_reversed(&self) -> bool {
        self.move_direction_reversed.get()
    }

    /// 4x4 basis turning stick input into a world direction; `None` while gamepad input is off (unwritten).
    #[allow(deprecated)]
    pub fn gamepad_camera_basis(&self) -> Option<Matrix4x4f> {
        if !self.controller_input_enabled {
            return None;
        }
        let mut basis = Matrix4x4f::identity();
        // SAFETY: `self` is a live controller the call only reads; `basis` is a writable matrix.
        unsafe {
            CharacterController_GetGamepadCameraBasis((&raw const *self).cast_mut(), &mut basis)
        };
        Some(basis)
    }

    /// Whether interact is held, with swapped buttons honoured; the raw bit is 0, 1 or 8, tested non-zero.
    #[allow(deprecated)]
    pub fn interact_held(&self) -> bool {
        // SAFETY: `self` is a live controller the query only reads.
        unsafe { CharacterController_IsInteractHeld((&raw const *self).cast_mut()) }.get()
    }

    /// Whether a lock-on target switch either way was pressed this frame, on keyboard or gamepad.
    #[allow(deprecated)]
    pub fn lock_on_switch_pressed(&self) -> bool {
        // SAFETY: `self` is a live controller the query only reads.
        unsafe { CharacterController_IsLockOnSwitchPressed((&raw const *self).cast_mut()) }.get()
    }

    /// Seconds of scaled time self-destruct is held: the keyboard's while above 0, else the gamepad's.
    #[allow(deprecated)]
    pub fn self_destruct_held_seconds(&self) -> f32 {
        // SAFETY: `self` is a live controller the query only reads.
        unsafe { CharacterController_GetSelf_DestructHeldTime((&raw const *self).cast_mut()) }
    }

    /// Whether the interact action is currently buffered.
    #[allow(deprecated)]
    pub fn interact_buffered(&self) -> bool {
        // SAFETY: `self` is a live controller the query only reads.
        unsafe { CharacterController_IsInteractBuffered((&raw const *self).cast_mut()) }.get()
    }

    /// Whether the light-attack action is currently buffered.
    #[allow(deprecated)]
    pub fn light_attack_buffered(&self) -> bool {
        // SAFETY: `self` is a live controller the query only reads.
        unsafe { CharacterController_IsLightAttackBuffered((&raw const *self).cast_mut()) }.get()
    }

    /// Whether the heavy-attack action is currently buffered.
    #[allow(deprecated)]
    pub fn heavy_attack_buffered(&self) -> bool {
        // SAFETY: `self` is a live controller the query only reads.
        unsafe { CharacterController_IsHeavyAttackBuffered((&raw const *self).cast_mut()) }.get()
    }

    /// Whether the jump action is currently buffered.
    #[allow(deprecated)]
    pub fn jump_buffered(&self) -> bool {
        // SAFETY: `self` is a live controller the query only reads.
        unsafe { CharacterController_IsJumpBuffered((&raw const *self).cast_mut()) }.get()
    }

    /// Whether the pod-program action is currently buffered.
    #[allow(deprecated)]
    pub fn pod_program_buffered(&self) -> bool {
        // SAFETY: `self` is a live controller the query only reads.
        unsafe { CharacterController_IsPodProgramBuffered((&raw const *self).cast_mut()) }.get()
    }

    /// Whether the camera-reset button is held on any enabled input device.
    #[allow(deprecated)]
    pub fn camera_reset_held(&self) -> bool {
        // SAFETY: `self` is a live controller the query only reads.
        unsafe { CharacterController_IsCameraResetHeld((&raw const *self).cast_mut()) }.get()
    }

    /// Whether the lock-on button is held on any enabled input device.
    #[allow(deprecated)]
    pub fn lock_on_held(&self) -> bool {
        // SAFETY: `self` is a live controller the query only reads.
        unsafe { CharacterController_IsLockOnHeld((&raw const *self).cast_mut()) }.get()
    }

    /// Whether the self-destruct button combination is currently held.
    #[allow(deprecated)]
    pub fn self_destruct_held(&self) -> bool {
        // SAFETY: `self` is a live controller the query only reads.
        unsafe { CharacterController_IsSelf_DestructHeld((&raw const *self).cast_mut()) }.get()
    }

    /// Whether lock-on target switch left was pressed this frame.
    #[allow(deprecated)]
    pub fn lock_on_switch_left_pressed(&self) -> bool {
        // SAFETY: `self` is a live controller the query only reads.
        unsafe { CharacterController_IsLockOnSwitchLeftPressed((&raw const *self).cast_mut()) }
            .get()
    }

    /// Whether lock-on target switch right was pressed this frame.
    #[allow(deprecated)]
    pub fn lock_on_switch_right_pressed(&self) -> bool {
        // SAFETY: `self` is a live controller the query only reads.
        unsafe { CharacterController_IsLockOnSwitchRightPressed((&raw const *self).cast_mut()) }
            .get()
    }

    /// Sets the press buffer window in frames (at least 0) until the next input update resets it to 20.
    #[allow(deprecated)]
    pub fn set_press_buffer_frames(&mut self, frames: i32) {
        // SAFETY: `self` is a live controller; the call writes only its press buffer windows.
        unsafe { CharacterController_SetPressBufferFrames(self, frames.max(0)) };
    }

    /// Whether a dash press is buffered and permitted; clears the dash buffer and requests the disabled-input popup when blocked.
    #[allow(deprecated)]
    pub fn dash_buffered(&mut self) -> bool {
        // SAFETY: `self` is a live controller exclusively borrowed for the buffer check.
        unsafe { CharacterController_IsDashBuffered(self) != 0 }
    }

    /// Whether a pod-fire press is buffered and permitted; clears the fire buffer and requests the disabled-input popup when blocked.
    #[allow(deprecated)]
    pub fn shoot_buffered(&mut self) -> bool {
        // SAFETY: `self` is a live controller exclusively borrowed for the buffer check.
        unsafe { CharacterController_IsShootBuffered(self) != 0 }
    }

    /// Whether a lock-on press is buffered and permitted; clears the lock-on buffer and requests the disabled-input popup when blocked.
    #[allow(deprecated)]
    pub fn lock_on_buffered(&mut self) -> bool {
        // SAFETY: `self` is a live controller exclusively borrowed for the buffer check.
        unsafe { CharacterController_IsLockOnBuffered(self) != 0 }
    }

    /// Whether weapon-set switch was pressed this frame while permitted and camera reset is not held.
    #[allow(deprecated)]
    pub fn switch_weapon_set_pressed(&mut self) -> bool {
        // SAFETY: `self` is a live controller exclusively borrowed for the input query.
        u32::from(unsafe { CharacterController_IsSwitchWeaponSetPressed(self) }) != 0
    }

    /// Whether quick-item use was pressed this frame while permitted and camera reset is not held.
    #[allow(deprecated)]
    pub fn use_item_pressed(&mut self) -> bool {
        // SAFETY: `self` is a live controller exclusively borrowed for the input query.
        unsafe { CharacterController_IsUseItemPressed(self) != 0 }
    }

    /// Whether light attack was pressed this frame while permitted, honouring swapped attack buttons.
    #[allow(deprecated)]
    pub fn light_attack_pressed(&mut self) -> bool {
        // SAFETY: `self` is a live controller exclusively borrowed for the input query.
        u32::from(unsafe { CharacterController_IsLightAttackPressed(self) }) != 0
    }

    /// Whether heavy attack was pressed this frame while permitted, honouring swapped attack buttons.
    #[allow(deprecated)]
    pub fn heavy_attack_pressed(&mut self) -> bool {
        // SAFETY: `self` is a live controller exclusively borrowed for the input query.
        u32::from(unsafe { CharacterController_IsHeavyAttackPressed(self) }) != 0
    }

    /// Whether light attack is held this frame while permitted, honouring swapped attack buttons.
    #[allow(deprecated)]
    pub fn light_attack_held(&mut self) -> bool {
        // SAFETY: `self` is a live controller exclusively borrowed for the input query.
        u32::from(unsafe { CharacterController_IsLightAttackHeld(self) }) != 0
    }

    /// Whether heavy attack is held this frame while permitted, honouring swapped attack buttons.
    #[allow(deprecated)]
    pub fn heavy_attack_held(&mut self) -> bool {
        // SAFETY: `self` is a live controller exclusively borrowed for the input query.
        u32::from(unsafe { CharacterController_IsHeavyAttackHeld(self) }) != 0
    }

    /// Clears all buffered action counters across mouse, keyboard, gamepad, and combined input buffers.
    #[allow(deprecated)]
    pub fn clear_input_buffers(&mut self) {
        // SAFETY: `self` is a live controller exclusively borrowed for clearing its input buffers.
        unsafe { CharacterController_ClearInputBuffers(self) };
    }

    /// Marks `action` as pressed this frame and held, and arms its input buffer with the press window.
    pub fn press_action(&mut self, action: CCFlags, buffer: Option<InputBuffer>) {
        self.pressed_actions |= action;
        self.held_actions |= action;
        if let Some(slot) = buffer {
            let frames = self.press_buffer_frames;
            *slot.field(&mut self.buffered_actions) = frames;
        }
    }

    /// Marks a raw bit as pressed only, for bits that are never held (weapon switch, pod cycle).
    pub fn press_raw_bit(&mut self, bit: u32) {
        self.pressed_actions = self.pressed_actions | bit;
    }

    /// Marks `action` as held for this frame.
    pub fn hold_action(&mut self, action: CCFlags) {
        self.held_actions |= action;
    }

    /// Clears `action` from held, pressed and its input buffer.
    pub fn clear_action(&mut self, action: CCFlags, buffer: Option<InputBuffer>) {
        self.held_actions &= !action;
        self.pressed_actions &= !action;
        if let Some(slot) = buffer {
            *slot.field(&mut self.buffered_actions) = 0;
        }
    }

    /// Remaining frames in the input buffer for `buffer`.
    pub fn buffered_frames(&self, buffer: InputBuffer) -> i32 {
        *buffer.field_ref(&self.buffered_actions)
    }

    /// Clamps the remaining input buffer for `buffer` to at most `max_frames`.
    pub fn clamp_buffer(&mut self, buffer: InputBuffer, max_frames: i32) {
        let slot = buffer.field(&mut self.buffered_actions);
        let limit = max_frames.max(0);
        if *slot > limit {
            *slot = limit;
        }
    }

    /// Bitmask of actions held this frame.
    pub fn held_actions(&self) -> CCFlags {
        self.held_actions
    }

    /// Bitmask of actions newly pressed this frame.
    pub fn pressed_actions(&self) -> CCFlags {
        self.pressed_actions
    }

    /// Whether every bit in `action` is held this frame.
    pub fn is_action_held(&self, action: CCFlags) -> bool {
        self.held_actions.contains(action)
    }

    /// Whether every bit in `action` was pressed this frame.
    pub fn is_action_pressed(&self, action: CCFlags) -> bool {
        self.pressed_actions.contains(action)
    }

    /// Analog movement input magnitude from 0 to 1, returning zero while movement input is suppressed.
    #[allow(deprecated)]
    pub fn move_magnitude(&self) -> f32 {
        // SAFETY: `self` is a live controller the query only reads.
        unsafe { CharacterController_GetMoveMagnitude(from_ref(self).cast_mut()) }
    }

    /// Squared analog movement input magnitude, returning zero while movement input is suppressed.
    #[allow(deprecated)]
    pub fn move_magnitude_sq(&self) -> f32 {
        // SAFETY: `self` is a live controller the query only reads.
        unsafe { CharacterController_GetMoveMagnitudeSq(from_ref(self).cast_mut()) }
    }

    /// World-space movement yaw angle in radians, flipped by pi when movement direction is reversed.
    #[allow(deprecated)]
    pub fn move_yaw(&self) -> f32 {
        // SAFETY: `self` is a live controller the query only reads.
        unsafe { CharacterController_GetMoveYaw(from_ref(self).cast_mut()) }
    }

    /// Active input device movement angle in radians, flipped by pi when movement direction is reversed.
    #[allow(deprecated)]
    pub fn move_angle(&self) -> f32 {
        // SAFETY: `self` is a live controller the query only reads.
        unsafe { CharacterController_GetMoveAngle(from_ref(self).cast_mut()) }
    }

    /// Camera turn input magnitude from the active input device.
    #[allow(deprecated)]
    pub fn turn_magnitude(&self) -> f32 {
        // SAFETY: `self` is a live controller the query only reads.
        unsafe { CharacterController_GetTurnMagnitude(from_ref(self).cast_mut()) }
    }

    /// Squared camera turn input magnitude from the active input device.
    #[allow(deprecated)]
    pub fn turn_magnitude_sq(&self) -> f32 {
        // SAFETY: `self` is a live controller the query only reads.
        unsafe { CharacterController_GetTurnMagnitudeSq(from_ref(self).cast_mut()) }
    }

    /// Camera turn input angle in radians from the active input device.
    #[allow(deprecated)]
    pub fn turn_angle(&self) -> f32 {
        // SAFETY: `self` is a live controller the query only reads.
        unsafe { CharacterController_GetTurnAngle(from_ref(self).cast_mut()) }
    }

    /// Camera turn yaw angle in radians from the active input device.
    #[allow(deprecated)]
    pub fn turn_yaw(&self) -> f32 {
        // SAFETY: `self` is a live controller the query only reads.
        unsafe { CharacterController_GetTurnYaw(from_ref(self).cast_mut()) }
    }

    /// Whether a lock-on press is currently buffered on an enabled keyboard or gamepad device.
    #[allow(deprecated)]
    pub fn is_lock_on_device_buffered(&self) -> bool {
        if self.keyboard_input_enabled.get() && self.keyboard_handler.keys.arr.p_items.is_null() {
            return self.controller_input_enabled.get()
                && self.gamepad_handler.input_buffer.lock_on > 0;
        }
        // SAFETY: `self` is a live controller with valid keyboard key buffer when keyboard input is enabled.
        unsafe { CharacterController_IsLockOnDeviceBuffered(from_ref(self).cast_mut()) }.get()
    }

    /// Clears the pending lock-on press state on enabled keyboard and gamepad devices.
    #[allow(deprecated)]
    pub fn clear_lock_on_device_press(&mut self) {
        if self.keyboard_input_enabled.get() && self.keyboard_handler.keys.arr.p_items.is_null() {
            if self.controller_input_enabled.get() {
                self.gamepad_handler.input_buffer.lock_on = 0;
            }
            return;
        }
        // SAFETY: `self` is a live controller with valid keyboard key buffer when keyboard input is enabled.
        unsafe { CharacterController_ClearLockOnDevicePress(self) };
    }

    /// Camera yaw angle in radians sampled for movement direction.
    pub fn camera_yaw(&self) -> f32 {
        self.camera_yaw
    }

    /// Whether the character is touching the ground.
    #[deprecated(note = "moved to Pl0000::touches_ground")]
    pub fn touches_ground(&self) -> bool {
        self.character()
            .and_then(IscObjChild::downcast::<Pl0000>)
            .is_some_and(Pl0000::touches_ground)
    }

    /// Number of jumps performed since leaving the ground.
    #[deprecated(note = "moved to Pl0000::jump_count")]
    pub fn jump_count(&self) -> i32 {
        self.character()
            .and_then(IscObjChild::downcast::<Pl0000>)
            .map_or(0, Pl0000::jump_count)
    }

    /// Elapsed jump timer in seconds.
    #[deprecated(note = "moved to Pl0000::jump_timer")]
    pub fn jump_timer(&self) -> f32 {
        self.character()
            .and_then(IscObjChild::downcast::<Pl0000>)
            .map_or(0.0, Pl0000::jump_timer)
    }

    /// Whether the character is currently sprinting.
    #[deprecated(note = "moved to Pl0000::is_sprinting")]
    pub fn is_sprinting(&self) -> bool {
        self.character()
            .and_then(IscObjChild::downcast::<Pl0000>)
            .is_some_and(Pl0000::is_sprinting)
    }

    /// Whether the character is currently dashing.
    #[deprecated(note = "moved to Pl0000::is_dashing")]
    pub fn is_dashing(&self) -> bool {
        self.character()
            .and_then(IscObjChild::downcast::<Pl0000>)
            .is_some_and(Pl0000::is_dashing)
    }

    /// Character level cached on this controller.
    #[deprecated(note = "moved to Pl0000::level")]
    pub fn level(&self) -> i32 {
        self.character()
            .and_then(IscObjChild::downcast::<Pl0000>)
            .map_or(0, Pl0000::level)
    }

    /// Whether noclip collision bypass including ground is active.
    #[deprecated(note = "moved to Pl0000::is_noclip")]
    pub fn is_noclip(&self) -> bool {
        self.character()
            .and_then(IscObjChild::downcast::<Pl0000>)
            .is_some_and(Pl0000::is_noclip)
    }

    /// Enables or disables noclip collision bypass with a timer duration in seconds.
    #[deprecated(note = "moved to Pl0000::set_noclip")]
    pub fn set_noclip(&mut self, enabled: bool, duration: f32) {
        if self
            .character()
            .and_then(IscObjChild::downcast::<Pl0000>)
            .is_none()
        {
            return;
        }
        let pl_ptr = self.character.cast::<Pl0000>();
        // SAFETY: `self.character` passed `downcast::<Pl0000>()` above; `noclip_including_ground` and `noclip_timer` lie outside `self`.
        unsafe {
            (&raw mut (*pl_ptr).noclip_including_ground).write(BOOL::from(enabled));
            (&raw mut (*pl_ptr).noclip_timer).write(if enabled { duration.max(0.0) } else { 0.0 });
        }
    }

    /// Airborne movement velocity vector.
    #[deprecated(note = "moved to Pl0000::air_move_velocity")]
    pub fn air_move_velocity(&self) -> cVec3 {
        self.character()
            .and_then(IscObjChild::downcast::<Pl0000>)
            .map_or(cVec3::ZERO, Pl0000::air_move_velocity)
    }
}

impl Default for CharacterController {
    fn default() -> Self {
        Self::new()
    }
}

/// A slot in [`BasicInputs`], the per-action input buffer.
#[derive(Clone, Copy)]
pub enum InputBuffer {
    LightAttack,
    HeavyAttack,
    Jump,
    Interact,
    PodProgram,
    LockOn,
    PodFire,
    Dash,
}

impl InputBuffer {
    fn field(self, inputs: &mut BasicInputs) -> &mut i32 {
        match self {
            Self::LightAttack => &mut inputs.light_attack,
            Self::HeavyAttack => &mut inputs.heavy_attack,
            Self::Jump => &mut inputs.jump,
            Self::Interact => &mut inputs.interact,
            Self::PodProgram => &mut inputs.pod_program,
            Self::LockOn => &mut inputs.lock_on,
            Self::PodFire => &mut inputs.pod_fire,
            Self::Dash => &mut inputs.dash,
        }
    }

    fn field_ref(self, inputs: &BasicInputs) -> &i32 {
        match self {
            Self::LightAttack => &inputs.light_attack,
            Self::HeavyAttack => &inputs.heavy_attack,
            Self::Jump => &inputs.jump,
            Self::Interact => &inputs.interact,
            Self::PodProgram => &inputs.pod_program,
            Self::LockOn => &inputs.lock_on,
            Self::PodFire => &inputs.pod_fire,
            Self::Dash => &inputs.dash,
        }
    }
}
