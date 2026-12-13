use std::ptr::null_mut;

use crate::bindings::Hw::KeyCode;
use crate::bindings::Hw::SaveData::EKeyboardAction;
use crate::bindings::cModel::CharaterController::{GamePadButton, InputIndex};
use crate::bindings::cModel::MouseButton;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::KeyboardBindings_GetKeyCodeForAction;
use crate::gameext::input::{GamepadInput, KeyboardInput, MouseInput};
use crate::gameext::threads::{CanReadInput, CanWriteInput};

const PADS: usize = 4;

/// A player action, on every device it can come from.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PlayerAction {
    MoveForward,
    MoveBack,
    MoveLeft,
    MoveRight,
    AutoRun,
    Walk,
    Jump,
    Dash,
    Interact,
    LightAttack,
    HeavyAttack,
    Shoot,
    LockOn,
    PodProgram,
    NextPod,
    PreviousPod,
    SwitchWeapons,
    UseItems,
    ToggleLight,
    CameraUp,
    CameraDown,
    CameraLeft,
    CameraRight,
    ResetCamera,
    SelfDestruct,
    SystemMenu,
    ShortcutMenu,
}

impl PlayerAction {
    /// The keyboard actions it is bound through; empty when the keyboard has none.
    pub const fn keyboard(self) -> &'static [EKeyboardAction] {
        match self {
            Self::MoveForward => &[EKeyboardAction::KA_MOVE_FORWARD],
            Self::MoveBack => &[EKeyboardAction::KA_MOVE_BACK],
            Self::MoveLeft => &[EKeyboardAction::KA_MOVE_LEFT],
            Self::MoveRight => &[EKeyboardAction::KA_MOVE_RIGHT],
            Self::AutoRun => &[EKeyboardAction::KA_AUTO_RUN],
            Self::Walk => &[EKeyboardAction::KA_WALK, EKeyboardAction::KA_WALK_2],
            Self::Jump => &[EKeyboardAction::KA_JUMP],
            Self::Interact => &[EKeyboardAction::KA_INTERACT],
            Self::LightAttack => &[EKeyboardAction::KA_LIGHT_ATTACK],
            Self::HeavyAttack => &[EKeyboardAction::KA_HEAVY_ATTACK],
            Self::Shoot => &[EKeyboardAction::KA_SHOOT, EKeyboardAction::KA_SHOOT_2],
            Self::LockOn => &[EKeyboardAction::KA_LOCK_ON],
            Self::PodProgram => &[EKeyboardAction::KA_POD_PROGRAM],
            Self::ToggleLight => &[EKeyboardAction::KA_TOGGLE_LIGHT],
            Self::CameraUp => &[EKeyboardAction::KA_CAMERA_UP],
            Self::CameraDown => &[EKeyboardAction::KA_CAMERA_DOWN],
            Self::CameraLeft => &[EKeyboardAction::KA_CAMERA_LEFT],
            Self::CameraRight => &[EKeyboardAction::KA_CAMERA_RIGHT],
            Self::ResetCamera => &[EKeyboardAction::KA_RESET_CAMERA],
            Self::SelfDestruct => &[EKeyboardAction::KA_SELF_DESTRUCT],
            Self::SystemMenu => &[EKeyboardAction::KA_SYSTEM_MENU],
            Self::ShortcutMenu => &[EKeyboardAction::KA_SHORTCUT_MENU],
            Self::Dash
            | Self::NextPod
            | Self::PreviousPod
            | Self::SwitchWeapons
            | Self::UseItems => &[],
        }
    }

    /// The pad action it is bound through, `None` when the pads have none.
    pub const fn pad(self) -> Option<InputIndex> {
        match self {
            Self::Jump => Some(InputIndex::Jump),
            Self::Dash => Some(InputIndex::Dash),
            Self::Interact => Some(InputIndex::Interact),
            Self::LightAttack => Some(InputIndex::Light),
            Self::HeavyAttack => Some(InputIndex::Heavy),
            Self::Shoot => Some(InputIndex::Shoot),
            Self::LockOn => Some(InputIndex::LockOn),
            Self::PodProgram => Some(InputIndex::PodProgram),
            Self::NextPod => Some(InputIndex::NextPod),
            Self::PreviousPod => Some(InputIndex::PrevPod),
            Self::SwitchWeapons => Some(InputIndex::SwitchWs),
            Self::UseItems => Some(InputIndex::UseItems),
            Self::ToggleLight => Some(InputIndex::ToggleLight),
            Self::ResetCamera => Some(InputIndex::ResetCamera),
            Self::SelfDestruct => Some(InputIndex::Self_Destruct),
            Self::SystemMenu => Some(InputIndex::SystemMenu),
            Self::ShortcutMenu => Some(InputIndex::ShortcutMenu),
            Self::MoveForward
            | Self::MoveBack
            | Self::MoveLeft
            | Self::MoveRight
            | Self::AutoRun
            | Self::Walk
            | Self::CameraUp
            | Self::CameraDown
            | Self::CameraLeft
            | Self::CameraRight => None,
        }
    }
}

/// The key `action` is bound to, `KEY_NONE` when it has none.
#[allow(deprecated)]
pub fn bound_key(action: EKeyboardAction) -> KeyCode {
    unsafe { KeyboardBindings_GetKeyCodeForAction(null_mut(), action) }
}

fn mouse_button(key: KeyCode) -> Option<MouseButton> {
    if key == KeyCode::KEY_MOUSE_LEFT {
        Some(MouseButton::Left)
    } else if key == KeyCode::KEY_MOUSE_RIGHT {
        Some(MouseButton::Right)
    } else if key == KeyCode::KEY_MOUSE_MIDDLE {
        Some(MouseButton::Middle)
    } else {
        None
    }
}

fn keys(action: PlayerAction) -> impl Iterator<Item = KeyCode> {
    action
        .keyboard()
        .iter()
        .map(|&action| bound_key(action))
        .filter(|&key| key != KeyCode::KEY_NONE)
}

fn buttons<T: GamepadInput + ?Sized>(input: &T, action: PlayerAction) -> GamePadButton {
    action.pad().map_or(unsafe { GamePadButton::from_repr(0) }, |index| {
        input.bound_buttons(index)
    })
}

#[derive(Clone, Copy)]
enum Edge {
    Held,
    Pressed,
}

fn on_any_device<T>(input: &T, action: PlayerAction, edge: Edge) -> bool
where
    T: ActionInput + CanWriteInput + ?Sized,
{
    let key = keys(action).any(|key| match (mouse_button(key), edge) {
        (Some(button), Edge::Held) => input.mouse_device().held.contains(button),
        (Some(button), Edge::Pressed) => input.mouse_device().pressed.contains(button),
        (None, Edge::Held) => input.keyboard_device().is_held(key),
        (None, Edge::Pressed) => input.keyboard_device().was_pressed(key),
    });
    let buttons = buttons(input, action);
    key || (0..PADS)
        .filter_map(|index| input.pad_device(index))
        .any(|pad| {
            let state = match edge {
                Edge::Held => pad.held,
                Edge::Pressed => pad.pressed,
            };
            (state & buttons).any()
        })
}

/// The keys, mouse buttons and pad buttons currently bound to a [`PlayerAction`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BoundActionInputs {
    /// Keyboard keys bound to the action.
    pub keys: Vec<KeyCode>,
    /// Mouse buttons bound to the action.
    pub mouse_buttons: MouseButton,
    /// Pad buttons bound to the action.
    pub pad_buttons: GamePadButton,
}

/// The player's actions on every device, as the devices were read this frame. What
/// [`block_action`](ActionInput::block_action) takes in `on_input`, no part of the frame sees.
pub trait ActionInput: KeyboardInput + MouseInput + GamepadInput {
    /// The keys, mouse buttons and pad buttons currently bound to `action`.
    fn bound_inputs(&self, action: PlayerAction) -> BoundActionInputs {
        let mut bound_keys = Vec::new();
        let mut mouse_buttons = MouseButton::default();
        for key in keys(action) {
            if let Some(button) = mouse_button(key) {
                mouse_buttons |= button;
            } else if !bound_keys.contains(&key) {
                bound_keys.push(key);
            }
        }
        BoundActionInputs {
            keys: bound_keys,
            mouse_buttons,
            pad_buttons: buttons(self, action),
        }
    }

    /// Whether `action` is held on any device.
    fn action_held(&self, action: PlayerAction) -> bool
    where
        Self: CanWriteInput,
    {
        on_any_device(self, action, Edge::Held)
    }

    /// Whether `action` was pressed this frame on any device.
    fn action_pressed(&self, action: PlayerAction) -> bool
    where
        Self: CanWriteInput,
    {
        on_any_device(self, action, Edge::Pressed)
    }

    /// Takes `action` off every device: its keys, its mouse buttons and its pad buttons.
    fn block_action(&mut self, action: PlayerAction)
    where
        Self: CanWriteInput,
    {
        for key in keys(action) {
            match mouse_button(key) {
                Some(button) => self.mouse_device_mut().clear(button),
                None => self.keyboard_device_mut().clear(key),
            }
        }
        let buttons = buttons(self, action);
        for index in 0..PADS {
            if let Some(pad) = self.pad_device_mut(index) {
                pad.clear(buttons);
            }
        }
    }
}

impl<T: CanReadInput> ActionInput for T {}
