//! Fullscreen UI filter effects (CRT, glitch, grey overlays).

#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    UIGlobalFilterData_EnableFilterByFlag, UIGlobalFilterData_ResetFilter,
};
use crate::game_globals;

/// The request bits of the fullscreen UI filters, which the filter tick reads every frame to bring each filter in or fade it out.
pub fn ui_global_filter_flags() -> u32 {
    game_globals().UI_FILTER_DATA.filterFlags as u32
}

/// Requests the glitch screen filter at `level`, 0, 1 or 2, in place of the level asked before; any other value, `u32::MAX` included, removes the request.
#[allow(deprecated)]
pub fn set_ui_glitch_level(level: u32) {
    unsafe {
        UIGlobalFilterData_EnableFilterByFlag(game_globals().UI_FILTER_DATA.as_ptr(), level as i32);
    }
}

/// Shows screen overlay `overlay`, 0 to 3, of the four the player's status ailments use, in place of the one shown before; any other value, `u32::MAX` included, removes the overlay.
pub fn set_ui_overlay(overlay: u32) {
    unsafe {
        UIGlobalFilterData_ResetFilter(game_globals().UI_FILTER_DATA.as_ptr(), overlay as i32);
    }
}

/// Requests the glitch screen filter at level `flag`, 0, 1 or 2, as [`set_ui_glitch_level`] does; `flag` is a level, not a bit.
#[deprecated(note = "the argument is a level, not a flag: use set_ui_glitch_level(level)")]
pub fn enable_ui_filter_flag(flag: u32) {
    set_ui_glitch_level(flag);
}

/// Shows screen overlay `filter_type`, 0 to 3, as [`set_ui_overlay`] does; only other values remove the overlay.
#[deprecated(note = "0 to 3 show an overlay, only other values reset: use set_ui_overlay(overlay)")]
pub fn reset_ui_filter(filter_type: u32) {
    set_ui_overlay(filter_type);
}
