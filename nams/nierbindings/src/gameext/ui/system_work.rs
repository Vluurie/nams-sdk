//! Read views for loading screen UI work and modal black system dialogs.

#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

use std::marker::PhantomData;
use std::ptr::NonNull;
use std::slice;

use crate::bindings::UI::DialogUI::WorkBlack;
use crate::bindings::UI::{
    DialogResult, UIWorkIconState, UIWorkMainState, UIWorkOverlayState, UIWorkSubState,
    g_UI_Work_Manager,
};
use crate::gameext::runtime::stringext::CWcharArrayExt;
use crate::gameext::threads::{CanTouchUi, Frame};
use crate::{c_wstr, game_globals, wchar_t};

/// Read view of loading screen, saving icon, and screen overlay UI state.
#[derive(Clone, Copy)]
pub struct UiWorkManagerRef<'t> {
    ptr: NonNull<g_UI_Work_Manager>,
    _token: PhantomData<&'t ()>,
}

impl<'t> UiWorkManagerRef<'t> {
    /// Borrows the UI work manager for reading on a UI-capable thread.
    pub fn of(_ui: &'t impl CanTouchUi) -> Self {
        Self {
            ptr: NonNull::from(&*game_globals().g_UiWorkManager),
            _token: PhantomData,
        }
    }

    /// Borrows the UI work manager for reading after update and draw finish.
    pub fn of_frame(_frame: &'t Frame<'_>) -> Self {
        Self {
            ptr: NonNull::from(&*game_globals().g_UiWorkManager),
            _token: PhantomData,
        }
    }

    fn mgr(self) -> &'t g_UI_Work_Manager {
        // SAFETY: `CanTouchUi` or `&Frame` prevents concurrent UI task mutation for `'t`.
        unsafe { self.ptr.as_ref() }
    }

    /// Current top-level loading and transition state.
    pub fn main_state(self) -> UIWorkMainState {
        self.mgr().mainState
    }

    /// Current sub-state of the active UI work transition.
    pub fn sub_state(self) -> UIWorkSubState {
        self.mgr().subState
    }

    /// Display state of the corner loading and saving icons.
    pub fn icon_state(self) -> UIWorkIconState {
        self.mgr().iconState
    }

    /// Display state of the dark screen transition overlay.
    pub fn overlay_state(self) -> UIWorkOverlayState {
        self.mgr().overlayState
    }

    /// Display state of the full loading screen UI.
    pub fn loading_screen_state(self) -> UIWorkOverlayState {
        self.mgr().loadingScreenState
    }

    /// Whether the loading screen overlay is flagged to show.
    pub fn is_loading_overlay_shown(self) -> bool {
        self.mgr().showLoadingOverlay.get()
    }

    /// Whether the loading screen is currently active.
    pub fn is_load_screen_active(self) -> bool {
        self.mgr().loadScreenActive.get()
    }

    /// Whether the loading complete signal has been raised.
    pub fn is_loading_complete(self) -> bool {
        self.mgr().loading_complete_signal.get()
    }

    /// Whether a quick-save indicator cycle is active.
    pub fn is_quick_save(self) -> bool {
        self.mgr().quickSave.get()
    }

    /// Whether a UI language reload is pending.
    pub fn is_language_reload_pending(self) -> bool {
        self.mgr().language_reload_pending.get()
    }

    /// Whether the full loading screen is forced for the active transition.
    pub fn force_full_loading_screen(self) -> bool {
        self.mgr().force_full_loading_screen.get()
    }

    /// Configured minimum wait duration in seconds for the loading screen.
    pub fn loading_wait_duration(self) -> f32 {
        self.mgr().loading_screen_wait_duration
    }

    /// Elapsed wait time in seconds on the loading screen.
    pub fn loading_wait_timer(self) -> f32 {
        self.mgr().loading_screen_wait_timer
    }

    /// Configured delay duration in seconds before dismissing the loading overlay.
    pub fn loading_delay_duration(self) -> f32 {
        self.mgr().loading_delay_duration
    }

    /// Elapsed delay timer in seconds before dismissing the loading overlay.
    pub fn loading_delay_timer(self) -> f32 {
        self.mgr().loading_delay_timer
    }

    /// Whether the full loading screen widget is allocated.
    pub fn has_loading_ui(self) -> bool {
        !self.mgr().ui_loading.is_null()
    }

    /// Whether the corner loading spinner widget is allocated.
    pub fn has_loading_spinner(self) -> bool {
        !self.mgr().loading_spinner_ui.is_null()
    }

    /// Whether the corner saving icon widget is allocated.
    pub fn has_saving_icon(self) -> bool {
        !self.mgr().saving_icon_ui.is_null()
    }

    /// Whether the dark transition overlay widget is allocated.
    pub fn has_dark_overlay(self) -> bool {
        !self.mgr().dark_overlay_ui.is_null()
    }
}

/// Read view of the modal black system dialog, valid while a UI token is borrowed.
#[derive(Clone, Copy)]
pub struct ModalDialogRef<'t> {
    ptr: NonNull<WorkBlack>,
    _token: PhantomData<&'t ()>,
}

impl<'t> ModalDialogRef<'t> {
    /// Borrows the modal black dialog state for reading on a UI-capable thread.
    pub fn of(_ui: &'t impl CanTouchUi) -> Self {
        Self {
            ptr: NonNull::from(&*game_globals().GLOBAL_WORK_BLACK),
            _token: PhantomData,
        }
    }

    fn dialog(self) -> &'t WorkBlack {
        // SAFETY: `CanTouchUi` prevents concurrent UI task mutation for `'t`.
        unsafe { self.ptr.as_ref() }
    }

    /// Whether the modal black dialog is currently open or transitioning.
    pub fn is_open(self) -> bool {
        let dialog = self.dialog();
        dialog.state != 0 || !dialog.c_ui_dialog.is_null()
    }

    /// Whether the modal black dialog is ready to accept confirm or cancel input.
    pub fn is_ready_for_input(self) -> bool {
        let dialog = self.dialog();
        dialog.state == 2 || (dialog.state == 3 && dialog.sub_state != 0)
    }

    /// Current lifecycle state of the modal black dialog.
    pub fn state(self) -> u32 {
        self.dialog().state
    }

    /// Current sub-state within the active modal dialog lifecycle phase.
    pub fn sub_state(self) -> i32 {
        self.dialog().sub_state
    }

    /// Presentation and button layout mode of the modal dialog.
    pub fn dialog_mode(self) -> i32 {
        self.dialog().dialog_mode
    }

    /// Default button choice selected when the dialog opened.
    pub fn default_selection(self) -> DialogResult {
        self.dialog().default_selection
    }

    /// Currently highlighted button choice in the modal dialog.
    pub fn current_selection(self) -> DialogResult {
        self.dialog().current_selection
    }

    /// Final confirmed answer recorded by the modal dialog.
    pub fn final_answer(self) -> DialogResult {
        self.dialog().final_answer
    }

    /// Whether the user confirmed the affirmative option.
    pub fn is_confirmed_yes(self) -> bool {
        self.dialog().confirmed_yes.get()
    }

    /// Remaining input lockout delay in seconds before buttons respond.
    pub fn input_delay_remaining(self) -> f32 {
        self.dialog().input_delay_timer
    }

    fn decode_text(ptr: *mut c_wstr, len: u64) -> Option<String> {
        let count = usize::try_from(len).ok()?;
        if ptr.is_null() || count == 0 {
            return None;
        }
        // SAFETY: `WorkBlack::Setup` allocates `count` UTF-16 code units including the trailing NUL when `ptr` is non-null.
        let slice = unsafe { slice::from_raw_parts(ptr.cast::<wchar_t>(), count) };
        Some(slice.to_string_lossy())
    }

    /// Title text currently loaded in the modal dialog, or `None` when absent.
    pub fn title(self) -> Option<String> {
        let dialog = self.dialog();
        Self::decode_text(dialog.title_text, dialog.title_len)
    }

    /// Body text currently loaded in the modal dialog, or `None` when absent.
    pub fn body(self) -> Option<String> {
        let dialog = self.dialog();
        Self::decode_text(dialog.body_text, dialog.body_len)
    }
}
