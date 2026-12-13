//! Visibility of the timed HUD elements.

#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

use crate::bindings::UI::{HudElementVisibility, HudSkill};
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::UpdateHudElementVisibility;
use crate::gameext::threads::Scene;

impl HudElementVisibility {
    /// A hidden element that needs the HUD chip `skill`; [`Self::update`] decides when it shows.
    pub fn new(skill: HudSkill) -> Self {
        Self { skill, timer: -1.0 }
    }

    /// Updates the element once and returns whether it shows: hidden when the played character lacks its HUD chip, while the `PlayerUIMask` scene state is active, in script event mode and in other UI states; otherwise shown, with the HUD Control chip only while a 300-frame timer lasts, refilled by `hold` and lowered by the scene time scale on each update.
    #[allow(deprecated)]
    pub fn update(&mut self, _scene: &Scene<'_>, hold: bool) -> bool {
        // SAFETY: `self` is a live element; `&Scene` keeps the HAP tick, the lanes and the other tasks out while the callee reads the scene states, the played character and the UI state.
        unsafe { UpdateHudElementVisibility(self, i32::from(hold)) }
    }

    /// Whether the last update showed the element.
    pub fn is_shown(&self) -> bool {
        self.timer > 0.0
    }
}
