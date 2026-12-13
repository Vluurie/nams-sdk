//! The pads: `PadDeviceState` per XInput pad, `PhysicalControllerInputs` per user,
//! `MappedControllerInputs` per action.

use std::ptr::null_mut;

use crate::bindings::cModel::CharaterController::{
    GamePadButton, InputIndex, MappedControllerInputs, PadDeviceState, PhysicalControllerInputs,
};
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    MappedControllerInputs_GetBoundButton, MappedControllerInputs_GetBoundButtons,
    SetAllUsersVibrationEnabled, SetPadVibrationRunning,
};
use crate::game_globals;
use crate::gameext::threads::{CanReadInput, CanWriteInput};

/// Which copy of the users' pads to use.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PadView {
    /// The pads as polled.
    Raw,
    /// Cleared while the window is inactive, unless "play while inactive" is on. The player's
    /// character reads this copy.
    Focused,
    /// Cleared while the player's keys are stopped.
    PlayerKeys,
}

impl PhysicalControllerInputs {
    /// Every button up, both sticks and triggers at rest and no pad connected.
    pub fn cleared() -> Self {
        bytemuck::Zeroable::zeroed()
    }

    /// Whether `button` is held. With several buttons, whether all are held.
    pub fn is_held(&self, button: GamePadButton) -> bool {
        self.held.contains(button)
    }

    /// Whether `button` was pressed this frame.
    pub fn was_pressed(&self, button: GamePadButton) -> bool {
        self.pressed.contains(button)
    }

    /// Whether `button` was released this frame.
    pub fn was_released(&self, button: GamePadButton) -> bool {
        self.released.contains(button)
    }

    /// Whether `button` repeats this frame.
    pub fn is_repeating(&self, button: GamePadButton) -> bool {
        self.repeat.contains(button)
    }

    /// The left stick, each axis -1000..1000, right and down positive.
    pub fn left_stick(&self) -> (f32, f32) {
        (self.thumb_lx, self.thumb_ly)
    }

    /// The right stick, each axis -1000..1000, right and down positive.
    pub fn right_stick(&self) -> (f32, f32) {
        (self.thumb_r.x, self.thumb_r.y)
    }

    /// The left and right trigger, each 0..1000.
    pub fn triggers(&self) -> (f32, f32) {
        (self.left_trigger, self.right_trigger)
    }

    /// Whether the pad is connected.
    pub fn is_connected(&self) -> bool {
        self.connected != 0
    }

    /// Presses `button` for this frame.
    pub fn press(&mut self, button: GamePadButton) {
        self.held |= button;
        self.pressed |= button;
        self.repeat |= button;
    }

    /// Makes `button` read as untouched this frame.
    pub fn clear(&mut self, button: GamePadButton) {
        let keep = !button;
        self.held &= keep;
        self.pressed &= keep;
        self.released &= keep;
        self.repeat &= keep;
    }
}

impl PadDeviceState {
    /// Presses `button` for this frame.
    pub fn press(&mut self, button: GamePadButton) {
        self.held |= button;
        self.pressed |= button;
        self.repeat |= button;
    }

    /// Makes `button` read as untouched this frame.
    pub fn clear(&mut self, button: GamePadButton) {
        let keep = !button;
        self.held &= keep;
        self.pressed &= keep;
        self.released &= keep;
        self.repeat &= keep;
    }
}

impl MappedControllerInputs {
    /// Whether `input` is held, for the menus.
    pub fn menu_held(&self, input: InputIndex) -> bool {
        self.menu_held
            .get(usize::from(input))
            .is_some_and(|held| *held != 0)
    }

    /// Whether `input` was pressed this frame, for the menus.
    pub fn menu_pressed(&self, input: InputIndex) -> bool {
        self.menu_pressed
            .get(usize::from(input))
            .is_some_and(|pressed| *pressed != 0)
    }
}

/// The pads, on every token that can read input.
pub trait GamepadInput: CanReadInput {
    /// The four users' pads in `view`.
    fn pads(&self, view: PadView) -> &[PhysicalControllerInputs; 4] {
        match view {
            PadView::Raw => &game_globals().g_PhysicalControllerInputsRaw,
            PadView::Focused => &game_globals().g_PhysicalControllerInputs,
            PadView::PlayerKeys => &game_globals().g_PhysicalControllerInputsPlKeyGated,
        }
    }

    /// The four users' pads in `view`, mutable. Changes made in `on_input` are overwritten; use
    /// [`pad_device_mut`](GamepadInput::pad_device_mut) there.
    fn pads_mut(&mut self, view: PadView) -> &mut [PhysicalControllerInputs; 4]
    where
        Self: CanWriteInput,
    {
        match view {
            PadView::Raw => &mut game_globals().g_PhysicalControllerInputsRaw,
            PadView::Focused => &mut game_globals().g_PhysicalControllerInputs,
            PadView::PlayerKeys => &mut game_globals().g_PhysicalControllerInputsPlKeyGated,
        }
    }

    /// The pad of `user` (0..4, 0 is the player) in `view`.
    fn pad(&self, user: usize, view: PadView) -> Option<&PhysicalControllerInputs> {
        self.pads(view).get(user)
    }

    /// The pad of `user` in `view`, mutable. Changes made in `on_input` are overwritten; use
    /// [`pad_device_mut`](GamepadInput::pad_device_mut) there.
    fn pad_mut(&mut self, user: usize, view: PadView) -> Option<&mut PhysicalControllerInputs>
    where
        Self: CanWriteInput,
    {
        self.pads_mut(view).get_mut(user)
    }

    /// The free debug camera's copy of the first pad.
    fn debug_camera_pad(&self) -> &PhysicalControllerInputs {
        &game_globals().g_DebugCamInputs
    }

    /// The free debug camera's copy of the first pad, mutable. Changes made in `on_input` are
    /// overwritten.
    fn debug_camera_pad_mut(&mut self) -> &mut PhysicalControllerInputs
    where
        Self: CanWriteInput,
    {
        &mut game_globals().g_DebugCamInputs
    }

    /// The XInput read of pad `index` (0..4). Not readable from a lane, which writes vibration
    /// into it.
    fn pad_device(&self, index: usize) -> Option<&PadDeviceState>
    where
        Self: CanWriteInput,
    {
        game_globals().g_PadDeviceStates.get(index)
    }

    /// The XInput read of pad `index`, mutable. Changes made in `on_input` apply to the whole
    /// frame.
    fn pad_device_mut(&mut self, index: usize) -> Option<&mut PadDeviceState>
    where
        Self: CanWriteInput,
    {
        game_globals().g_PadDeviceStates.get_mut(index)
    }

    /// Turns vibration on or off for all pads. Reset every frame from the vibration setting.
    #[allow(deprecated)]
    fn set_vibration_enabled(&mut self, enabled: bool)
    where
        Self: CanWriteInput,
    {
        unsafe { SetAllUsersVibrationEnabled(i32::from(enabled)) };
    }

    /// Lets running vibrations continue, or stops them at the next poll. Reset every frame.
    #[allow(deprecated)]
    fn set_vibration_running(&mut self, running: bool)
    where
        Self: CanWriteInput,
    {
        unsafe { SetPadVibrationRunning(i32::from(running)) }
    }

    /// The state of each action through the player's pad bindings.
    fn mapped(&self) -> &MappedControllerInputs {
        &game_globals().g_MappedControllerInputs
    }

    /// The first pad button bound to `action`, empty if none.
    #[allow(deprecated)]
    fn bound_button(&self, action: InputIndex) -> GamePadButton {
        unsafe { MappedControllerInputs_GetBoundButton(null_mut(), action) }
    }

    /// All pad buttons bound to `action`.
    #[allow(deprecated)]
    fn bound_buttons(&self, action: InputIndex) -> GamePadButton {
        unsafe { MappedControllerInputs_GetBoundButtons(null_mut(), action) }
    }
}

impl<T: CanReadInput> GamepadInput for T {}
