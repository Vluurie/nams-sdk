//! UI animations.
//!
//! Every `cUIParts` carries one `cAnimationBase` clock in seconds, and the `cAnimation` slots a
//! `cUICtrlImpl` builds from its UID file when it is created are named windows on those clocks,
//! each listing the parts it drives. Starting a slot moves only its member parts into its window;
//! a clock wraps to the window start when the slot loops and otherwise holds paused at the end.
//! The clocks advance in the UI tick by the frame time scaled by the global speed factor, and
//! every tick the keyed values of the part's layer are sampled at its clock.

use crate::bindings::BOOL;
use crate::bindings::UI::{
    UIAnimState, UIAnimStateFlags, UIAnimTriggerFlags, VisibilityFlags, cAnimation, cAnimationBase,
    cUICtrl, cUICtrlImpl,
};
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    cUICtrl_HasAnimation, cUICtrl_IsAnimationDone, cUICtrl_IsNotReady, cUICtrl_PlayAnimation,
    cUICtrl_SetChildEnabled, cUICtrl_SetSortLayerRecursive, cUICtrlImpl_PlayAnimationImpl,
};
use crate::game_globals;

use super::handle::{PartMut, PartRef, UiMut, UiRef};

/// Animation the base show/hide machine plays when the show request is raised.
pub const ANIM_SHOW: i32 = 0;
/// Animation the base show/hide machine plays when the show request is cleared.
pub const ANIM_HIDE: i32 = 2;

impl UiRef<'_> {
    /// The number of animation slots of the UI's controller, 0 until it is parsed.
    pub fn animation_count(&self) -> usize {
        self.ctrl()
            .map_or(0, |ctrl| unsafe { ctrl.as_ref() }.get_animation_count())
    }

    /// Where the UI is in its show/hide sequence.
    pub fn anim_state(&self) -> UIAnimState {
        self.work().uiState
    }

    /// The class-private sub-state the engine's UIs step through their inner sequences with.
    pub fn appearance_state(&self) -> i32 {
        self.work().appearance_state
    }

    /// Whether the show request is raised.
    pub fn show_requested(&self) -> bool {
        self.work()
            .flag_visibilty_related_0x58
            .contains(VisibilityFlags::VISIBLE)
    }
}

impl UiMut<'_> {
    fn ctrl_mut(&mut self) -> &mut cUICtrl {
        &mut self.work_mut().base.controller
    }

    /// Puts the UI into `state` of its show/hide sequence without playing the animation that leads there.
    pub fn set_anim_state(&mut self, state: UIAnimState) {
        self.work_mut().uiState = state;
    }

    pub fn set_appearance_state(&mut self, state: i32) {
        self.work_mut().appearance_state = state;
    }

    /// Whether the UI renders; the show/hide machine clears it once hidden.
    pub fn set_enabled(&mut self, enabled: bool) {
        self.work_mut().base.base.isEnabled = BOOL::from(enabled);
    }

    /// One step of the show/hide machine every engine UI runs in its tick: the show request
    /// starts [`ANIM_SHOW`] and enables the UI, clearing it starts [`ANIM_HIDE`] and disables
    /// the UI once that is done. Returns whether the UI is alive, so content work belongs
    /// behind a `true`.
    pub fn step_show_hide(&mut self) -> bool {
        let requested = self.as_ref().show_requested();
        match self.as_ref().anim_state() {
            UIAnimState::HIDDEN | UIAnimState::DISABLED => {
                if !requested {
                    return false;
                }
                if self.has_animation(ANIM_SHOW) {
                    self.play_animation(ANIM_SHOW, UIAnimTriggerFlags::NONE, -1.0);
                }
                self.set_anim_state(UIAnimState::SHOWING);
                self.set_enabled(true);
            }
            UIAnimState::SHOWING => {
                if self.is_animation_done(ANIM_SHOW) {
                    self.set_anim_state(UIAnimState::VISIBLE);
                }
            }
            UIAnimState::VISIBLE => {
                if !requested {
                    if self.has_animation(ANIM_HIDE) {
                        self.play_animation(ANIM_HIDE, UIAnimTriggerFlags::NONE, -1.0);
                    }
                    self.set_anim_state(UIAnimState::HIDING);
                }
            }
            UIAnimState::HIDING => {
                if self.is_animation_done(ANIM_HIDE) {
                    self.set_anim_state(UIAnimState::DISABLED);
                    self.set_enabled(false);
                }
            }
            _ => {}
        }
        true
    }

    /// Whether the UI's controller has an animation slot with index `anim_index`; `false` until it is parsed.
    pub fn has_animation(&mut self, anim_index: i32) -> bool {
        self.ctrl_mut().has_animation(anim_index)
    }

    /// Whether slot `anim_index` and every part it moves are paused, which a play that does not loop reaches at the window end; `true` when the controller is not parsed or has no such slot.
    pub fn is_animation_done(&mut self, anim_index: i32) -> bool {
        self.ctrl_mut().is_animation_done(anim_index)
    }

    /// Starts slot `anim_index` on the parts it moves: their clocks take its window and start at `time` seconds with `EXPLICIT_TIME`, at the window end with `START_FROM_END`, else at its start, loop with `FORCE_LOOP` or when the slot loops, and stay paused with `PAUSED`; nothing until the controller is parsed or without such a slot.
    pub fn play_animation(&mut self, anim_index: i32, flags: UIAnimTriggerFlags, time: f32) {
        self.ctrl_mut().play_animation(anim_index, flags, time);
    }

    /// Starts slot `anim_index` with its parts' clocks running from the window start, looping when the slot loops; nothing until the controller is parsed or without such a slot.
    pub fn play_animation_from_start(&mut self, anim_index: i32) {
        self.ctrl_mut().play_animation_from_start(anim_index);
    }

    /// Plays `anim_index` so it wraps to its start at its end, whether its slot loops or not.
    pub fn play_animation_looped(&mut self, anim_index: i32) {
        self.ctrl_mut().play_animation_looped(anim_index);
    }

    /// Starts slot `anim_index` with its parts' clocks at the window end, so a slot that does not loop pauses there on the next tick; nothing until the controller is parsed or without such a slot.
    pub fn play_animation_from_end(&mut self, anim_index: i32) {
        self.ctrl_mut().play_animation_from_end(anim_index);
    }

    /// Holds `anim_index` at `time` seconds.
    pub fn play_animation_paused(&mut self, anim_index: i32, time: f32) {
        self.ctrl_mut().play_animation_paused(anim_index, time);
    }
}

/// A part's clock, readable: the window of the slot that last started the part and the time in
/// it the part's keyed values are sampled at, in seconds.
#[derive(Clone, Copy)]
pub struct PartClock<'a> {
    base: &'a cAnimationBase,
}

impl PartClock<'_> {
    /// The clock in seconds, the time the part's keyed values are sampled at.
    pub fn time(&self) -> f32 {
        self.base.current_time()
    }

    /// The window start in seconds, where a looping clock wraps to.
    pub fn start(&self) -> f32 {
        self.base.start_time()
    }

    /// The window end in seconds, where a clock that does not loop pauses.
    pub fn end(&self) -> f32 {
        self.base.end_time()
    }

    /// The animation index of the slot that last started the part.
    pub fn slot(&self) -> u8 {
        self.base.anim_index()
    }

    /// Whether the clock stands still; a part's clock stands at 0 until a slot starts it.
    pub fn is_paused(&self) -> bool {
        self.base.is_paused()
    }

    /// Whether the clock wraps to the window start at its end instead of pausing there.
    pub fn is_looped(&self) -> bool {
        self.base.is_looped()
    }
}

/// A part's clock, writable.
pub struct PartClockMut<'a> {
    base: &'a mut cAnimationBase,
}

impl PartClockMut<'_> {
    /// A read view of the clock that cannot outlive this write view.
    pub fn as_ref(&self) -> PartClock<'_> {
        PartClock { base: self.base }
    }

    /// Moves the clock to `time` seconds; the next tick samples the part there.
    pub fn set_time(&mut self, time: f32) {
        self.base.set_current_time(time);
    }

    /// Stops the clock, or lets it run on from where it stands.
    pub fn set_paused(&mut self, paused: bool) {
        self.base.set_paused(paused);
    }
}

impl PartRef<'_> {
    /// The part's animation clock: its time and the window of the slot that last started it.
    pub fn clock(&self) -> PartClock<'_> {
        PartClock {
            base: &self.part().anim_base,
        }
    }
}

impl PartMut<'_> {
    /// The part's animation clock, writable.
    pub fn clock_mut(&mut self) -> PartClockMut<'_> {
        PartClockMut {
            base: &mut self.part_mut().anim_base,
        }
    }

    /// Plays `anim_index` from the start on the controller a container part links.
    pub fn play_embedded_animation_from_start(&mut self, anim_index: i32) -> bool {
        self.part_mut()
            .get_linked_impl_mut()
            .filter(|ctrl| ctrl.is_setup_done())
            .map(|ctrl| ctrl.play_animation_from_start(anim_index))
            .is_some()
    }

    /// Plays `anim_index` so it wraps to its start at its end, whether its slot loops or not, on
    /// the controller a container part links.
    pub fn play_embedded_animation_looped(&mut self, anim_index: i32) -> bool {
        self.part_mut()
            .get_linked_impl_mut()
            .filter(|ctrl| ctrl.is_setup_done())
            .map(|ctrl| {
                ctrl.play_animation(anim_index, UIAnimTriggerFlags::FORCE_LOOP, 0.0);
            })
            .is_some()
    }

    /// Holds `anim_index` at `time` seconds on the controller a container part links.
    pub fn play_embedded_animation_paused(&mut self, anim_index: i32, time: f32) -> bool {
        self.part_mut()
            .get_linked_impl_mut()
            .filter(|ctrl| ctrl.is_setup_done())
            .map(|ctrl| ctrl.play_animation_paused(anim_index, time))
            .is_some()
    }
}

#[allow(deprecated)]
impl cUICtrl {
    /// Moves the parts of slot `anim_index` into its window. `time` is the clock in seconds they
    /// start at with [`UIAnimTriggerFlags::EXPLICIT_TIME`] and is ignored otherwise.
    pub fn play_animation(&mut self, anim_index: i32, flags: UIAnimTriggerFlags, time: f32) {
        unsafe {
            cUICtrl_PlayAnimation(self, anim_index, flags, time);
        }
    }

    /// Play animation from the start
    pub fn play_animation_from_start(&mut self, anim_index: i32) {
        self.play_animation(anim_index, UIAnimTriggerFlags::NONE, 0.0);
    }

    /// Plays `anim_index` so it wraps to its start at its end, whether its slot loops or not.
    pub fn play_animation_looped(&mut self, anim_index: i32) {
        self.play_animation(anim_index, UIAnimTriggerFlags::FORCE_LOOP, 0.0);
    }

    /// Holds `anim_index` at `time` seconds.
    pub fn play_animation_paused(&mut self, anim_index: i32, time: f32) {
        self.play_animation(
            anim_index,
            UIAnimTriggerFlags::PAUSED | UIAnimTriggerFlags::EXPLICIT_TIME,
            time,
        );
    }

    /// Play animation from the end
    pub fn play_animation_from_end(&mut self, anim_index: i32) {
        self.play_animation(anim_index, UIAnimTriggerFlags::START_FROM_END, 0.0);
    }

    /// Check if an animation exists at the given index
    pub fn has_animation(&mut self, anim_index: i32) -> bool {
        unsafe { cUICtrl_HasAnimation(self, anim_index) != 0 }
    }

    /// Whether this controller is not yet ready (still loading/initializing).
    pub fn is_not_ready(&mut self) -> bool {
        unsafe { cUICtrl_IsNotReady(self) != 0 }
    }

    /// Whether this controller is ready to receive animation/input.
    pub fn is_ready(&mut self) -> bool {
        !self.is_not_ready()
    }

    /// Play `anim_index` only if the controller is ready and has that animation.
    pub fn play_animation_if_ready(&mut self, anim_index: i32) {
        if !self.is_not_ready() && self.has_animation(anim_index) {
            self.play_animation(anim_index, UIAnimTriggerFlags::NONE, -1.0);
        }
    }

    /// Check if animation has finished playing
    pub fn is_animation_done(&mut self, anim_index: i32) -> bool {
        unsafe { cUICtrl_IsAnimationDone(self, anim_index) != 0 }
    }

    /// Set sort layer for this UI and all children recursively
    pub fn set_sort_layer_recursive(&mut self, sort_layer: u8) {
        unsafe {
            cUICtrl_SetSortLayerRecursive(self, sort_layer);
        }
    }

    /// Enable or disable a child part by its index
    pub fn set_child_enabled(&mut self, child_index: u32, enabled: bool) {
        unsafe {
            cUICtrl_SetChildEnabled(self, child_index as i32, BOOL::from(enabled));
        }
    }
}

#[allow(deprecated)]
impl cUICtrlImpl {
    /// Starts slot `anim_index` on the parts it moves, with `flags` and `time` as in [`UiMut::play_animation`]; nothing without such a slot, and whether the controller is parsed is not checked.
    pub fn play_animation(&mut self, anim_index: i32, flags: UIAnimTriggerFlags, time: f32) {
        unsafe {
            cUICtrlImpl_PlayAnimationImpl(self, anim_index, flags, time);
        }
    }

    /// Starts slot `anim_index` with its parts' clocks running from the window start, like [`Self::play_animation_from_start`]; it checks no readiness, unlike [`cUICtrl::play_animation_if_ready`].
    #[deprecated(note = "this checks nothing: use play_animation_from_start(anim_index)")]
    pub fn play_animation_if_ready(&mut self, anim_index: i32) {
        self.play_animation_from_start(anim_index);
    }

    /// Starts slot `anim_index` with its parts' clocks running from the window start, looping when the slot loops; nothing without such a slot.
    pub fn play_animation_from_start(&mut self, anim_index: i32) {
        self.play_animation(anim_index, UIAnimTriggerFlags::NONE, 0.0);
    }

    /// Holds `anim_index` at `time` seconds.
    pub fn play_animation_paused(&mut self, anim_index: i32, time: f32) {
        self.play_animation(
            anim_index,
            UIAnimTriggerFlags::PAUSED | UIAnimTriggerFlags::EXPLICIT_TIME,
            time,
        );
    }

    /// How many animation slots the controller built from its file.
    pub fn get_animation_count(&self) -> usize {
        usize::try_from(self.animationCount).unwrap_or(0)
    }

    /// The animation slot at position `index`, `None` past the last; a slot is played by the index it carries, which need not be its position.
    pub fn get_animation(&self, index: usize) -> Option<&cAnimation> {
        if self.animations.is_null() || index >= self.get_animation_count() {
            return None;
        }
        unsafe { self.animations.add(index).as_ref() }
    }

    /// The animation slot at position `index`, writable, `None` past the last; a slot is played by the index it carries, which need not be its position.
    pub fn get_animation_mut(&mut self, index: usize) -> Option<&mut cAnimation> {
        if self.animations.is_null() || index >= self.get_animation_count() {
            return None;
        }
        unsafe { self.animations.add(index).as_mut() }
    }
}

impl cAnimationBase {
    /// The clock in seconds.
    pub fn current_time(&self) -> f32 {
        self.currentTime
    }

    /// Moves the clock to `time` seconds.
    pub fn set_current_time(&mut self, time: f32) {
        self.currentTime = time;
    }

    /// The window start in seconds.
    pub fn start_time(&self) -> f32 {
        self.startTime
    }

    /// The window end in seconds.
    pub fn end_time(&self) -> f32 {
        self.endTime
    }

    /// The index of the slot that last started this clock; for a slot's own clock, the slot's index.
    pub fn anim_index(&self) -> u8 {
        self.animIndex
    }

    /// Whether the clock stands still.
    pub fn is_paused(&self) -> bool {
        self.stateFlags.contains(UIAnimStateFlags::PAUSED)
    }

    /// Whether the clock wraps to the window start at its end instead of pausing there.
    pub fn is_looped(&self) -> bool {
        self.stateFlags.contains(UIAnimStateFlags::LOOP)
    }

    /// Stops the clock, or lets it run on from where it stands.
    pub fn set_paused(&mut self, paused: bool) {
        self.stateFlags.set_flag(UIAnimStateFlags::PAUSED, paused);
    }

    /// Makes the clock wrap to the window start at its end, or pause there.
    pub fn set_looped(&mut self, looped: bool) {
        self.stateFlags.set_flag(UIAnimStateFlags::LOOP, looped);
    }

    /// The clock's state flags, which hold its paused and looped bits.
    pub fn state_flags(&self) -> UIAnimStateFlags {
        self.stateFlags
    }
}

/// All of `flags` combined with `|`, `NONE` for an empty slice.
pub fn combine_anim_flags(flags: &[UIAnimTriggerFlags]) -> UIAnimTriggerFlags {
    let mut result = UIAnimTriggerFlags::NONE;
    for flag in flags {
        result |= *flag;
    }
    result
}

/// Plays `anim_index` on each of the 7 tab controllers of the core menu item background.
pub fn play_core_menu_tabs_animation(anim_index: i32) {
    let Some(root) = (unsafe { game_globals().g_UICoreMenuItemBg.as_mut() }) else {
        return;
    };
    for tab in root.tabs.iter_mut() {
        tab.get_controller_mut().play_animation_if_ready(anim_index);
    }
}
