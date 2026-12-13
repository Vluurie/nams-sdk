//! The mouse: `MouseHardwareState`, the device read, and `MouseState`, its per-frame copy.

use crate::bindings::cModel::{MouseButton, MouseHardwareState, MouseState};
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{RequestCursorLock, RequestShowCursor, SetCursorClientPos};
use crate::game_globals;
use crate::gameext::threads::{CanReadInput, CanWriteInput};

/// The first side button in the button bits of the device read and the frame. The device read
/// itself only sets the three `MouseButton`s; the side buttons are added right after it.
pub const MOUSE_X1: u32 = 0x8;
/// The second side button, see [`MOUSE_X1`].
pub const MOUSE_X2: u32 = 0x10;

impl MouseState {
    /// Whether `button` is held.
    pub fn is_held(&self, button: MouseButton) -> bool {
        self.held.contains(button)
    }

    /// Whether `button` was pressed this frame.
    pub fn was_pressed(&self, button: MouseButton) -> bool {
        self.pressed.contains(button)
    }

    /// Whether `button` was released this frame.
    pub fn was_released(&self, button: MouseButton) -> bool {
        self.released.contains(button)
    }

    /// Whether `button` repeats this frame.
    pub fn is_repeating(&self, button: MouseButton) -> bool {
        self.repeat.contains(button)
    }

    /// Mouse movement this frame in DirectInput counts, right and down positive.
    pub fn movement(&self) -> (f32, f32) {
        (self.move_x, self.move_y)
    }

    /// Cursor position in client pixels, `None` outside the game view.
    pub fn cursor(&self) -> Option<(f32, f32)> {
        (self.cursor_in_window != 0).then_some((self.cursor_x, self.cursor_y))
    }

    /// Takes this frame's buttons, movement, wheel and cursor from the device read.
    pub fn capture(&mut self, device: &MouseHardwareState) {
        self.valid = device.valid;
        self.cursor_visible = device.cursor_visible;
        self.move_x = device.move_x;
        self.move_y = device.move_y;
        self.cursor_x = device.cursor_x;
        self.cursor_y = device.cursor_y;
        self.held = device.held;
        self.pressed = device.pressed;
        self.released = device.released;
        self.repeat = device.repeat;
        self.wheel = device.wheel;
        self.cursor_in_window = device.cursor_in_window;
    }
}

impl MouseHardwareState {
    /// Presses `button` for this frame.
    pub fn press(&mut self, button: MouseButton) {
        self.held |= button;
        self.pressed |= button;
        self.repeat |= button;
    }

    /// Makes `button` read as untouched this frame.
    pub fn clear(&mut self, button: MouseButton) {
        let keep = !button;
        self.held &= keep;
        self.pressed &= keep;
        self.released &= keep;
        self.repeat &= keep;
    }
}

/// The mouse, on every token that can read input.
pub trait MouseInput: CanReadInput {
    /// The frame's mouse state.
    fn mouse(&self) -> &MouseState {
        &game_globals().g_MouseState
    }

    /// The frame's mouse state, mutable. Changes made in `on_input` are overwritten; use
    /// [`mouse_device_mut`](MouseInput::mouse_device_mut) there.
    fn mouse_mut(&mut self) -> &mut MouseState
    where
        Self: CanWriteInput,
    {
        &mut game_globals().g_MouseState
    }

    /// The device read.
    fn mouse_device(&self) -> &MouseHardwareState {
        &game_globals().g_MouseHardwareState
    }

    /// The device read, mutable. Changes made in `on_input` apply to the whole frame.
    fn mouse_device_mut(&mut self) -> &mut MouseHardwareState
    where
        Self: CanWriteInput,
    {
        &mut game_globals().g_MouseHardwareState
    }

    /// Requests a cursor lock for the next frame. Call it every frame from `pre_update`; calls in
    /// `on_input` are overwritten.
    #[allow(deprecated)]
    fn request_cursor_lock(&mut self, lock: bool)
    where
        Self: CanWriteInput,
    {
        unsafe { RequestCursorLock(i32::from(lock)) }
    }

    /// Requests cursor visibility for the next frame. Call it every frame from `pre_update`; calls
    /// in `on_input` are overwritten.
    #[allow(deprecated)]
    fn request_cursor_visible(&mut self, visible: bool)
    where
        Self: CanWriteInput,
    {
        unsafe { RequestShowCursor(i32::from(visible)) }
    }

    /// Moves the cursor to (`x`, `y`) in client pixels.
    #[allow(deprecated)]
    fn move_cursor_to(&mut self, x: f32, y: f32)
    where
        Self: CanWriteInput,
    {
        unsafe { SetCursorClientPos(x, y) }
    }
}

impl<T: CanReadInput> MouseInput for T {}
