# `nierbindings::gameext::input`

_Generated from the comments in the source._

## `nierbindings::gameext::input::action`

Source: [action.rs](../../../../nams/nierbindings/src/gameext/input/action.rs)

| Item | What it does |
| --- | --- |
| `enum PlayerAction` | A player action, on every device it can come from. |
| `const fn PlayerAction::keyboard(self) -> &'static [EKeyboardAction]` | The keyboard actions it is bound through; empty when the keyboard has none. |
| `const fn PlayerAction::pad(self) -> Option<InputIndex>` | The pad action it is bound through, `None` when the pads have none. |
| `fn bound_key(action: EKeyboardAction) -> KeyCode` | The key `action` is bound to, `KEY_NONE` when it has none. |
| `struct BoundActionInputs` | The keys, mouse buttons and pad buttons currently bound to a `PlayerAction`. |
| `trait ActionInput` | The player's actions on every device, as the devices were read this frame. What `block_action` takes in `on_input`, no part of the frame sees. |

## `nierbindings::gameext::input::gamepad`

The pads: `PadDeviceState` per XInput pad, `PhysicalControllerInputs` per user, `MappedControllerInputs` per action.

Source: [gamepad.rs](../../../../nams/nierbindings/src/gameext/input/gamepad.rs)

| Item | What it does |
| --- | --- |
| `enum PadView` | Which copy of the users' pads to use. |
| `fn PhysicalControllerInputs::cleared() -> Self` | Every button up, both sticks and triggers at rest and no pad connected. |
| `fn PhysicalControllerInputs::is_held(&self, button: GamePadButton) -> bool` | Whether `button` is held. With several buttons, whether all are held. |
| `fn PhysicalControllerInputs::was_pressed(&self, button: GamePadButton) -> bool` | Whether `button` was pressed this frame. |
| `fn PhysicalControllerInputs::was_released(&self, button: GamePadButton) -> bool` | Whether `button` was released this frame. |
| `fn PhysicalControllerInputs::is_repeating(&self, button: GamePadButton) -> bool` | Whether `button` repeats this frame. |
| `fn PhysicalControllerInputs::left_stick(&self) -> (f32, f32)` | The left stick, each axis -1000..1000, right and down positive. |
| `fn PhysicalControllerInputs::right_stick(&self) -> (f32, f32)` | The right stick, each axis -1000..1000, right and down positive. |
| `fn PhysicalControllerInputs::triggers(&self) -> (f32, f32)` | The left and right trigger, each 0..1000. |
| `fn PhysicalControllerInputs::is_connected(&self) -> bool` | Whether the pad is connected. |
| `fn PhysicalControllerInputs::press(&mut self, button: GamePadButton)` | Presses `button` for this frame. |
| `fn PhysicalControllerInputs::clear(&mut self, button: GamePadButton)` | Makes `button` read as untouched this frame. |
| `fn PadDeviceState::press(&mut self, button: GamePadButton)` | Presses `button` for this frame. |
| `fn PadDeviceState::clear(&mut self, button: GamePadButton)` | Makes `button` read as untouched this frame. |
| `fn MappedControllerInputs::menu_held(&self, input: InputIndex) -> bool` | Whether `input` is held, for the menus. |
| `fn MappedControllerInputs::menu_pressed(&self, input: InputIndex) -> bool` | Whether `input` was pressed this frame, for the menus. |
| `trait GamepadInput` | The pads, on every token that can read input. |

## `nierbindings::gameext::input::keyboard`

The keyboard: `KeyBank`, a bit set over `KeyCode`, and `KeyboardMousePhysical`, four of them.

Source: [keyboard.rs](../../../../nams/nierbindings/src/gameext/input/keyboard.rs)

| Item | What it does |
| --- | --- |
| `fn key_word(key: KeyCode) -> usize` | The index into `KeyBank::words` that holds `key`. |
| `fn key_mask(key: KeyCode) -> u32` | `key`'s bit inside its word. |
| `fn KeyBank::words(&self) -> [u32; 6]` | The six bit words. |
| `fn KeyBank::contains(&self, key: KeyCode) -> bool` | Whether `key` is set. |
| `fn KeyBank::insert(&mut self, key: KeyCode)` | Sets `key`. |
| `fn KeyBank::remove(&mut self, key: KeyCode)` | Clears `key`. |
| `fn KeyBank::is_empty(&self) -> bool` | Whether no key is set. |
| `fn KeyBank::keys(&self) -> impl Iterator<Item = KeyCode> + '_` | The set keys, lowest code first. |
| `fn KeyboardMousePhysical::is_held(&self, key: KeyCode) -> bool` | Whether `key` is held. |
| `fn KeyboardMousePhysical::was_pressed(&self, key: KeyCode) -> bool` | Whether `key` was pressed this frame. |
| `fn KeyboardMousePhysical::was_released(&self, key: KeyCode) -> bool` | Whether `key` was released this frame. |
| `fn KeyboardMousePhysical::is_repeating(&self, key: KeyCode) -> bool` | Whether `key` repeats this frame. |
| `fn KeyboardMousePhysical::press(&mut self, key: KeyCode)` | Presses `key` for this frame. |
| `fn KeyboardMousePhysical::clear(&mut self, key: KeyCode)` | Makes `key` read as untouched this frame. |
| `fn KeyboardMousePhysical::copy_key(&mut self, from: KeyCode, to: KeyCode)` | Adds `from`'s state to `to`. |
| `trait KeyboardInput` | The keyboard, on every token that can read input. |

## `nierbindings::gameext::input::mouse`

The mouse: `MouseHardwareState`, the device read, and `MouseState`, its per-frame copy.

Source: [mouse.rs](../../../../nams/nierbindings/src/gameext/input/mouse.rs)

| Item | What it does |
| --- | --- |
| `const MOUSE_X1` | The first side button in the button bits of the device read and the frame. The device read itself only sets the three `MouseButton`s; the side buttons are added right after it. |
| `const MOUSE_X2` | The second side button, see `MOUSE_X1`. |
| `fn MouseState::is_held(&self, button: MouseButton) -> bool` | Whether `button` is held. |
| `fn MouseState::was_pressed(&self, button: MouseButton) -> bool` | Whether `button` was pressed this frame. |
| `fn MouseState::was_released(&self, button: MouseButton) -> bool` | Whether `button` was released this frame. |
| `fn MouseState::is_repeating(&self, button: MouseButton) -> bool` | Whether `button` repeats this frame. |
| `fn MouseState::movement(&self) -> (f32, f32)` | Mouse movement this frame in DirectInput counts, right and down positive. |
| `fn MouseState::cursor(&self) -> Option<(f32, f32)>` | Cursor position in client pixels, `None` outside the game view. |
| `fn MouseState::capture(&mut self, device: &MouseHardwareState)` | Takes this frame's buttons, movement, wheel and cursor from the device read. |
| `fn MouseHardwareState::press(&mut self, button: MouseButton)` | Presses `button` for this frame. |
| `fn MouseHardwareState::clear(&mut self, button: MouseButton)` | Makes `button` read as untouched this frame. |
| `trait MouseInput` | The mouse, on every token that can read input. |

## `nierbindings::gameext::input::vibration`

Controller vibration.

Source: [vibration.rs](../../../../nams/nierbindings/src/gameext/input/vibration.rs)

| Item | What it does |
| --- | --- |
| `enum VibrationMotor` | One of the two rumble motors of a pad. |
| `fn start_vibration(_input: &mut impl CanWriteInput, user: u32, motor: VibrationMotor, start: f32, end: f32, frames: i32) -> bool` | Ramps `motor` of the pad of `user` (0..4, 0 is the player) linearly from `start` to `end` strength (each clamped to 0..1) over `frames` frames from the next pad poll, replacing that motor's ramp, and returns false when `user` is 4 or more or has no pad; `frames` 0 or less stops that motor, and the next poll drops the ramp while the vibration setting is off, the keyboard and mouse are in use, the pad is unplugged, the window is minimized or under the overlay, or the window is inactive without play in background. |
| `fn stop_vibration(_input: &mut impl CanWriteInput, user: u32) -> bool` | Stops both motors of the pad of `user` (0..4, 0 is the player) at the next pad poll and returns false when `user` is 4 or more or has no pad. |
