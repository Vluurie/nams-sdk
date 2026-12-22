#![allow(deprecated)]

use crate::bindings::GameGlobals;
use crate::bindings::cModel::CharaterController::{
    GamePadButton, MenuInputDevice, MenuInputLatch, MenuInputState, MenuInputTrigger,
};
use crate::bindings::cModel::MouseButton;
use crate::bindings::funcgen::Funcs::{
    DidMouseMoveWithoutClick, GetScreenHeight, MenuInputState_GetMouseMoveXNormalized,
    MenuInputState_GetMouseMoveYNormalized, MenuInputState_GetMousePosXNormalized,
    MenuInputState_GetMousePosYNormalized, MenuInputState_PlayEraseSound,
    MenuInputState_ReleaseHorizontalLatch, MenuInputState_ReleasePageLatch,
    MenuInputState_ReleaseVerticalLatch, MenuInputState_WasButtonPressed,
    MenuInputState_WasCancelPressed, MenuInputState_WasCancelPressedOrRightClicked,
    MenuInputState_WasCancelPressedOrRightClickedSilent, MenuInputState_WasConfirmPressed,
    MenuInputState_WasConfirmPressedOrTargetClicked, MenuInputState_WasDownInputPressed,
    MenuInputState_WasDownInputPressedSilent, MenuInputState_WasLeftInputPressed,
    MenuInputState_WasNextPagePressed, MenuInputState_WasPrevPagePressed,
    MenuInputState_WasRightInputPressed, MenuInputState_WasUpInputPressed,
    MenuInputState_WasUpInputPressedSilent, WasNavigationDownPressed,
    WasNavigationDownPressedNotAtEnd, WasNavigationLeftPressed, WasNavigationRightPressed,
    WasNavigationUpPressed, WasNavigationUpPressedNotAtStart,
};
use crate::bindings::lib::Game::STA_FLAGS_BITS_1;
use crate::game_globals;
use crate::gameext::play_sound;
use crate::gameext::ui::handle::PartRef;

impl MenuInputState {
    /// LB on the pad.
    pub fn was_prev_page_pressed(
        &mut self,
        pad_index: i32,
        trigger: MenuInputTrigger,
        play_sound: bool,
    ) -> bool {
        unsafe {
            MenuInputState_WasPrevPagePressed(self, pad_index, trigger, u32::from(play_sound)).get()
        }
    }

    /// RB on the pad.
    pub fn was_next_page_pressed(
        &mut self,
        pad_index: i32,
        trigger: MenuInputTrigger,
        play_sound: bool,
    ) -> bool {
        unsafe {
            MenuInputState_WasNextPagePressed(self, pad_index, trigger, u32::from(play_sound)).get()
        }
    }

    /// Whether any of `buttons` was pressed this frame: pad bits, and for the four directions the
    /// bound movement keys and the arrow keys too.
    pub fn was_button_pressed(&mut self, buttons: GamePadButton, pad_index: i32) -> bool {
        unsafe { MenuInputState_WasButtonPressed(self, buttons, pad_index).get() }
    }

    /// Plays the save-data erase sound, `core_save_erasure`.
    pub fn play_erase_sound(&mut self) {
        unsafe { MenuInputState_PlayEraseSound(self) }
    }

    /// Whether a mouse button or wheel direction of `buttons` is held.
    pub fn is_mouse_button_held(&self, buttons: GamePadButton) -> bool {
        (self.mouse_held & buttons) != 0
    }

    /// Whether left went down this frame (`TRIGGER_PRESS`) or went down or repeats (`TRIGGER_REPEAT`) on the d-pad or left stick of pad `pad_index`, the bound move-left key or the left arrow key; false while the horizontal latch holds, and `play_sound` plays the cursor sound on true.
    pub fn was_left_input_pressed(
        &mut self,
        pad_index: i32,
        trigger: MenuInputTrigger,
        play_sound: bool,
    ) -> bool {
        unsafe {
            MenuInputState_WasLeftInputPressed(self, pad_index, trigger, u32::from(play_sound))
                .get()
        }
    }

    /// Whether right went down this frame (`TRIGGER_PRESS`) or went down or repeats (`TRIGGER_REPEAT`) on the d-pad or left stick of pad `pad_index`, the bound move-right key or the right arrow key; false while the horizontal latch holds, and `play_sound` plays the cursor sound on true.
    pub fn was_right_input_pressed(
        &mut self,
        pad_index: i32,
        trigger: MenuInputTrigger,
        play_sound: bool,
    ) -> bool {
        unsafe {
            MenuInputState_WasRightInputPressed(self, pad_index, trigger, u32::from(play_sound))
                .get()
        }
    }

    /// Whether Escape, the right mouse button or a cancel button of pad `pad_index` went down this frame; `play_sound` plays the cancel sound on true.
    pub fn was_cancel_pressed_or_right_clicked(
        &mut self,
        pad_index: i32,
        play_sound: bool,
    ) -> bool {
        unsafe {
            MenuInputState_WasCancelPressedOrRightClicked(self, pad_index, u32::from(play_sound))
                .get()
        }
    }

    /// Whether Escape, the right mouse button or a cancel button of pad `pad_index` went down this frame, without a sound.
    pub fn was_cancel_pressed_or_right_clicked_silent(&mut self, pad_index: i32) -> bool {
        unsafe { MenuInputState_WasCancelPressedOrRightClickedSilent(self, pad_index).get() }
    }

    /// The cursor's x in the window, from 0 at the left to 1 at the right.
    pub fn mouse_pos_x_normalized(&mut self) -> f32 {
        unsafe { MenuInputState_GetMousePosXNormalized(self) }
    }

    /// The cursor's y in the window, from 0 at the top to 1 at the bottom.
    pub fn mouse_pos_y_normalized(&mut self) -> f32 {
        unsafe { MenuInputState_GetMousePosYNormalized(self) }
    }

    /// How far the mouse moved this frame, in window widths.
    pub fn mouse_move_x_normalized(&mut self) -> f32 {
        unsafe { MenuInputState_GetMouseMoveXNormalized(self) }
    }

    /// How far the mouse moved this frame, in window heights.
    pub fn mouse_move_y_normalized(&mut self) -> f32 {
        unsafe { MenuInputState_GetMouseMoveYNormalized(self) }
    }

    /// Confirm on the keyboard or pad, or a left click unless that click made the mouse the
    /// active device.
    pub fn was_confirm_pressed(&mut self, pad_index: i32, play_sound: bool) -> bool {
        unsafe { MenuInputState_WasConfirmPressed(self, pad_index, u32::from(play_sound)).get() }
    }

    /// Confirm on the keyboard or pad, or a left click while `pointer_on_target`.
    pub fn was_confirm_pressed_or_target_clicked(
        &mut self,
        pad_index: i32,
        play_sound: bool,
        pointer_on_target: bool,
    ) -> bool {
        unsafe {
            MenuInputState_WasConfirmPressedOrTargetClicked(
                self,
                pad_index,
                u32::from(play_sound),
                u32::from(pointer_on_target),
            )
            .get()
        }
    }

    /// Whether Escape or a cancel button of pad `pad_index` went down this frame, or the right mouse button when `accept_right_click`; `play_sound` plays the cancel sound on true.
    pub fn was_cancel_pressed(
        &mut self,
        pad_index: i32,
        play_sound: bool,
        accept_right_click: bool,
    ) -> bool {
        unsafe {
            MenuInputState_WasCancelPressed(
                self,
                pad_index,
                u32::from(play_sound),
                u32::from(accept_right_click),
            )
            .get()
        }
    }

    /// Whether up went down this frame (`TRIGGER_PRESS`) or went down or repeats (`TRIGGER_REPEAT`) on the d-pad or left stick of pad `pad_index`, the bound move-forward key, the up arrow key or the mouse wheel; false while the vertical latch holds, and `play_sound` plays the cursor sound on true.
    pub fn was_up_input_pressed(
        &mut self,
        pad_index: i32,
        trigger: MenuInputTrigger,
        play_sound: bool,
    ) -> bool {
        unsafe {
            MenuInputState_WasUpInputPressed(self, pad_index, trigger, u32::from(play_sound)).get()
        }
    }

    /// Whether down went down this frame (`TRIGGER_PRESS`) or went down or repeats (`TRIGGER_REPEAT`) on the d-pad or left stick of pad `pad_index`, the bound move-back key, the down arrow key or the mouse wheel; false while the vertical latch holds, and `play_sound` plays the cursor sound on true.
    pub fn was_down_input_pressed(
        &mut self,
        pad_index: i32,
        trigger: MenuInputTrigger,
        play_sound: bool,
    ) -> bool {
        unsafe {
            MenuInputState_WasDownInputPressed(self, pad_index, trigger, u32::from(play_sound))
                .get()
        }
    }

    /// [`Self::was_up_input_pressed`] without a sound.
    pub fn was_up_input_pressed_silent(
        &mut self,
        pad_index: i32,
        trigger: MenuInputTrigger,
    ) -> bool {
        unsafe { MenuInputState_WasUpInputPressedSilent(self, pad_index, trigger).get() }
    }

    /// [`Self::was_down_input_pressed`] without a sound.
    pub fn was_down_input_pressed_silent(
        &mut self,
        pad_index: i32,
        trigger: MenuInputTrigger,
    ) -> bool {
        unsafe { MenuInputState_WasDownInputPressedSilent(self, pad_index, trigger).get() }
    }

    /// Whether the cursor moves up this frame by pad 0, the keyboard or the wheel: only a fresh press counts when `is_at_first_item`, a press or repeat otherwise; false while down is pressed or repeats, always reads the shared menu input rather than `self`, and `play_sound` plays the cursor sound on true.
    pub fn was_navigation_up_pressed(&mut self, is_at_first_item: bool, play_sound: bool) -> bool {
        unsafe { WasNavigationUpPressed(i32::from(is_at_first_item), u32::from(play_sound)).get() }
    }

    /// Whether the cursor moves down this frame by pad 0, the keyboard or the wheel: only a fresh press counts when `is_at_last_item`, a press or repeat otherwise; false while up is pressed or repeats, always reads the shared menu input rather than `self`, and `play_sound` plays the cursor sound on true.
    pub fn was_navigation_down_pressed(&mut self, is_at_last_item: bool, play_sound: bool) -> bool {
        unsafe { WasNavigationDownPressed(i32::from(is_at_last_item), u32::from(play_sound)).get() }
    }

    /// Whether the cursor moves left this frame by pad 0 or the keyboard: only a fresh press counts when `is_at_first_item`, a press or repeat otherwise; false while right is pressed or repeats, always reads the shared menu input rather than `self`, and `play_sound` plays the cursor sound on true.
    pub fn was_navigation_left_pressed(
        &mut self,
        is_at_first_item: bool,
        play_sound: bool,
    ) -> bool {
        unsafe {
            WasNavigationLeftPressed(i32::from(is_at_first_item), u32::from(play_sound)).get()
        }
    }

    /// Whether the cursor moves right this frame by pad 0 or the keyboard: only a fresh press counts when `is_at_last_item`, a press or repeat otherwise; false while left is pressed or repeats, always reads the shared menu input rather than `self`, and `play_sound` plays the cursor sound on true.
    pub fn was_navigation_right_pressed(
        &mut self,
        is_at_last_item: bool,
        play_sound: bool,
    ) -> bool {
        unsafe {
            WasNavigationRightPressed(i32::from(is_at_last_item), u32::from(play_sound)).get()
        }
    }

    /// Whether up went down this frame by pad 0, the keyboard or the wheel, repeats not counted; false when `is_at_first_item` or while down is pressed or repeats, always reads the shared menu input rather than `self`, and `play_sound` plays the cursor sound on true.
    pub fn was_navigation_up_pressed_not_at_start(
        &mut self,
        is_at_first_item: bool,
        play_sound: bool,
    ) -> bool {
        unsafe {
            WasNavigationUpPressedNotAtStart(u32::from(is_at_first_item), u32::from(play_sound))
                .get()
        }
    }

    /// Whether down went down this frame by pad 0, the keyboard or the wheel, repeats not counted; false when `is_at_last_item` or while up is pressed or repeats, always reads the shared menu input rather than `self`, and `play_sound` plays the cursor sound on true.
    pub fn was_navigation_down_pressed_not_at_end(
        &mut self,
        is_at_last_item: bool,
        play_sound: bool,
    ) -> bool {
        unsafe {
            WasNavigationDownPressedNotAtEnd(u32::from(is_at_last_item), u32::from(play_sound))
                .get()
        }
    }
}

impl GameGlobals {
    /// The screen height in pixels, the scale menus multiply the normalized cursor height by.
    pub fn screen_height(&self) -> i32 {
        unsafe { GetScreenHeight() }
    }

    /// Whether the left mouse button went down this frame, as opposed to being held from before.
    pub fn is_mouse_left_pressed(&self) -> bool {
        self.g_MouseState.pressed.contains(MouseButton::Left)
    }

    /// Whether the mouse moved this frame while the left button did not go down.
    pub fn did_mouse_move_without_click(&self) -> bool {
        unsafe { DidMouseMoveWithoutClick() }.get()
    }

    /// Keeps the cursor free and shown this frame while the keyboard and mouse are in use; a menu
    /// that takes the mouse calls it every tick, else the cursor is held in the window's center.
    pub fn keep_cursor_free(&mut self) {
        self.g_GameFlagSets
            .STA_FLAGS_1
            .set_flag(STA_FLAGS_BITS_1::STA_MOUSE_CURSOR_ON, true);
    }

    /// The shared menu input state.
    pub fn menu_input(&self) -> &MenuInputState {
        &self.g_MenuInputState
    }

    /// The shared menu input state, writable.
    pub fn menu_input_mut(&mut self) -> &mut MenuInputState {
        &mut self.g_MenuInputState
    }
}

/// One direction or button of a menu in one tick.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MenuPress {
    /// Went down this tick.
    pub pressed: bool,
    /// Went down this tick, or is held long enough to repeat this tick.
    pub repeated: bool,
}

/// The device the player used last.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MenuDevice {
    Gamepad,
    #[default]
    Keyboard,
    /// The keyboard, with the mouse pointing.
    Mouse,
}

/// The menu input of one tick. A direction holds the pad's d-pad and left stick, the bound
/// movement key, the arrow key, and for up and down the mouse wheel.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MenuInput {
    pub up: MenuPress,
    pub down: MenuPress,
    pub left: MenuPress,
    pub right: MenuPress,
    /// LB on the pad.
    pub prev_page: MenuPress,
    /// RB on the pad.
    pub next_page: MenuPress,
    /// Confirm on the keyboard or the pad.
    pub confirm: bool,
    /// A left click, unless that click made the mouse the device in use.
    pub click: bool,
    /// Cancel on the keyboard or the pad, or a right click.
    pub cancel: bool,
    /// The cursor in the window, from 0 at the top left to 1 at the bottom right, while the
    /// mouse points.
    pub pointer: Option<(f32, f32)>,
    /// The mouse moved this tick.
    pub pointer_moved: bool,
    pub device: MenuDevice,
}

impl MenuInputState {
    /// The menu input of this tick, read without sounds.
    pub fn read(&mut self) -> MenuInput {
        let (press, repeat) = (
            MenuInputTrigger::TRIGGER_PRESS,
            MenuInputTrigger::TRIGGER_REPEAT,
        );
        let up = MenuPress {
            pressed: self.was_up_input_pressed_silent(0, press),
            repeated: self.was_up_input_pressed_silent(0, repeat),
        };
        let down = MenuPress {
            pressed: self.was_down_input_pressed_silent(0, press),
            repeated: self.was_down_input_pressed_silent(0, repeat),
        };
        let left = MenuPress {
            pressed: self.was_left_input_pressed(0, press, false),
            repeated: self.was_left_input_pressed(0, repeat, false),
        };
        let right = MenuPress {
            pressed: self.was_right_input_pressed(0, press, false),
            repeated: self.was_right_input_pressed(0, repeat, false),
        };
        let prev_page = MenuPress {
            pressed: self.was_prev_page_pressed(0, press, false),
            repeated: self.was_prev_page_pressed(0, repeat, false),
        };
        let next_page = MenuPress {
            pressed: self.was_next_page_pressed(0, press, false),
            repeated: self.was_next_page_pressed(0, repeat, false),
        };
        let scripted = game_globals()
            .g_GameFlagSets
            .STA_FLAGS_1
            .contains(STA_FLAGS_BITS_1::STA_DATA_DEL_EVENT);
        let pointing = self.device.contains(MenuInputDevice::DEVICE_MOUSE_POINTER);
        let device = if self.device.contains(MenuInputDevice::DEVICE_GAMEPAD) {
            MenuDevice::Gamepad
        } else if pointing {
            MenuDevice::Mouse
        } else {
            MenuDevice::Keyboard
        };
        MenuInput {
            up,
            down,
            left,
            right,
            prev_page,
            next_page,
            confirm: self.was_confirm_pressed_or_target_clicked(0, false, false),
            click: !scripted
                && !self
                    .device
                    .contains(MenuInputDevice::DEVICE_MOUSE_ACTIVATED)
                && self.mouse_pressed.contains(GamePadButton::PAD_LEFT),
            cancel: self.was_cancel_pressed_or_right_clicked_silent(0),
            pointer: (pointing && !scripted)
                .then(|| (self.mouse_pos_x_normalized(), self.mouse_pos_y_normalized())),
            pointer_moved: self.mouse_move_x_normalized() != 0.0
                || self.mouse_move_y_normalized() != 0.0,
            device,
        }
    }

    /// Blocks the directions of `latch` until they are let go, as a menu does when its
    /// selection wraps around, so a held direction does not wrap on.
    pub fn latch(&mut self, latch: MenuInputLatch) {
        self.latches |= latch;
    }

    /// Lifts the latches whose directions are no longer held; a menu calls it first every tick.
    pub fn release_latches(&mut self) {
        unsafe {
            MenuInputState_ReleaseVerticalLatch(self);
            MenuInputState_ReleaseHorizontalLatch(self);
            MenuInputState_ReleasePageLatch(self);
        }
    }

    /// Clears this frame's mouse, wheel, and pointer-movement edges so underlying menus stay idle.
    pub fn clear_frame_edges(&mut self) {
        let none = GamePadButton::default();
        self.mouse_pressed = none;
        self.mouse_released = none;
        self.mouse_repeat = none;
        self.wheel_pressed = none;
        self.wheel_released = none;
        self.wheel_repeat = none;
        self.move_x = 0.0;
        self.move_y = 0.0;
    }
}

impl PartRef<'_> {
    /// Whether `pointer`, as [`MenuInput::pointer`] gives it, lies on the part's rect.
    pub fn contains_pointer(&self, pointer: (f32, f32)) -> bool {
        let graphics = &game_globals().g_GraphicsGlobals;
        let to_x = 1.0 / graphics.m_iScreenWidth as f32;
        let to_y = 1.0 / graphics.m_iScreenHeight as f32;
        let bounds = self.bounds();
        let (x, y) = pointer;
        to_x * bounds.min_x <= x
            && x <= to_x * bounds.max_x
            && to_y * bounds.min_y <= y
            && y <= to_y * bounds.max_y
    }
}

/// The sounds menus play.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuSound {
    /// The selection moved.
    Cursor,
    /// A choice was confirmed.
    Decide,
    Cancel,
}

impl MenuSound {
    /// Plays the sound menus play for this event: `core_main_cursor`, `core_main_disicion` or `core_main_cancel`.
    pub fn play(self) {
        play_sound(match self {
            Self::Cursor => "core_main_cursor",
            Self::Decide => "core_main_disicion",
            Self::Cancel => "core_main_cancel",
        });
    }
}
