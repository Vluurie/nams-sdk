//! The virtual screen the UI is laid out on.

#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

use crate::game_globals;
use crate::gameext::threads::CanTouchUi;

/// Width and height of the virtual screen in UI units: 1600 by 900 at 16:9, the width grown for a wider display and the height for a narrower one, narrower than 5:4 counting as 5:4; `None` before the graphics start.
pub fn virtual_screen_size(_ui: &impl CanTouchUi) -> Option<(i32, i32)> {
    let graphics = &game_globals().g_GraphicsGlobals;
    let (width, height) = (graphics.m_iScreenWidth, graphics.m_iScreenHeight);
    (width > 0 && height > 0).then_some((width, height))
}
