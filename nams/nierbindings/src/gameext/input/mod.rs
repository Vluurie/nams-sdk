//! Keyboard, mouse and pad input.

pub mod action;
pub mod gamepad;
pub mod keyboard;
pub mod mouse;
pub mod vibration;

pub use action::{ActionInput, BoundActionInputs, PlayerAction};
pub use gamepad::GamepadInput;
pub use keyboard::KeyboardInput;
pub use mouse::MouseInput;
