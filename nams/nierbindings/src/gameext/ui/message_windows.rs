//! Message windows: the text windows of `cUIMessageWindowManager` that scripts write lines and selections to.

use std::ptr::from_mut;

use crate::bindings::UI::{
    SpeakerIndex, cUICenterMessageWindow, cUIMessageWindow, cUIMessageWindowManager,
    cUINormalMessageWindow, cUINovelWindow, cUIPlayableMessageWindow, cUIPodTalkWindow,
    eUIMessageWindowState,
};
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    PromptManager_fade, PromptManager_kill_pod_talk, PromptManager_set_default_talk_range,
    PromptManager_set_talk_range, cUIMessageWindowManager_AbortAllWindows,
    cUIMessageWindowManager_CleanupPodTalkWindow, cUIMessageWindowManager_ClearWindow,
    cUIMessageWindowManager_HasPrompt, cUIMessageWindowManager_IsBusy,
    cUIMessageWindowManager_IsWindowCreated, cUIMessageWindowManager_PodNoiseAppear,
    cUIMessageWindowManager_PodNoiseDisappear, cUIMessageWindow_BeginChoiceSelect,
    cUIMessageWindow_vIsBlockedByFade, cUIMessageWindow_vIsWorkActive,
    cUIMessageWindow_vSetWindowAlpha,
};
use crate::bindings::hap::{HashedString, PromptType};
use crate::bindings::lib::variants::Variant;
use crate::game_globals;
use crate::gameext::threads::CanTouchUi;
use crate::generics::{DynamicArray, pair};
use crate::rtti::ClassOf;

/// A message window managed by `cUIMessageWindowManager`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MessageWindowKind {
    Talk,
    Playable,
    Hacking,
    Center,
    Novel,
    PodTalk,
}

impl MessageWindowKind {
    pub const ALL: [Self; 6] = [
        Self::Talk,
        Self::Playable,
        Self::Hacking,
        Self::Center,
        Self::Novel,
        Self::PodTalk,
    ];

    /// The window type scripts name this window with.
    pub fn prompt_type(self) -> PromptType {
        match self {
            Self::Talk => PromptType::WINTYPE_TALK,
            Self::Playable => PromptType::WINTYPE_PLAYABLE,
            Self::Hacking => PromptType::WINTYPE_PLAYABLE_HACKING,
            Self::Center => PromptType::WINTYPE_CENTER,
            Self::Novel => PromptType::WINTYPE_NOVEL,
            Self::PodTalk => PromptType::WINTYPE_PODTALK,
        }
    }

    /// Lowercase identifier for this message window.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Talk => "talk",
            Self::Playable => "playable",
            Self::Hacking => "hacking",
            Self::Center => "center",
            Self::Novel => "novel",
            Self::PodTalk => "pod_talk",
        }
    }
}

/// A window that can hold a selection.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SelectionWindow {
    Talk,
    Novel,
    PodTalk,
}

/// A selection that waits for an answer.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct OpenSelection {
    pub window: SelectionWindow,
    /// The number of rows to pick from.
    pub choices: u32,
}

impl SelectionWindow {
    pub const ALL: [Self; 3] = [Self::Talk, Self::Novel, Self::PodTalk];

    /// The window type scripts name this window with.
    pub fn prompt_type(self) -> PromptType {
        match self {
            Self::Talk => PromptType::WINTYPE_TALK,
            Self::Novel => PromptType::WINTYPE_NOVEL,
            Self::PodTalk => PromptType::WINTYPE_PODTALK,
        }
    }
}

/// The message windows, readable while the token is borrowed.
pub fn message_windows(_ui: &impl CanTouchUi) -> &cUIMessageWindowManager {
    &game_globals().g_UIMessageWindowManager
}

/// The name of the line a script puts with `params`: the message symbol as the script wrote it.
/// `None` for a line the script gave as plain text.
pub fn line_name(params: &DynamicArray<pair<HashedString, Variant>>) -> Option<String> {
    params.variant("id")?.string()
}

impl cUIMessageWindowManager {
    /// Whether `kind` is currently open.
    pub fn is_open(&self, kind: MessageWindowKind) -> bool {
        let state = match kind {
            MessageWindowKind::Talk => self.m_NormalWindow.m_eWindowState,
            MessageWindowKind::Playable => self.m_PlayableWindow.m_eWindowState,
            MessageWindowKind::Hacking => self.m_HackingWindow.m_eWindowState,
            MessageWindowKind::Center => self.m_CenterWindow.m_eWindowState,
            MessageWindowKind::Novel => self.m_NovelWindow.m_eWindowState,
            MessageWindowKind::PodTalk => self.m_PodTalkWindow.m_eWindowState,
        };
        state != eUIMessageWindowState::MSGWIN_CLOSED
    }

    /// Every message window whose state is not closed.
    pub fn open_windows(&self) -> Vec<MessageWindowKind> {
        MessageWindowKind::ALL
            .into_iter()
            .filter(|&kind| self.is_open(kind))
            .collect()
    }

    /// Whether all blocking message windows are closed and have no pending fade or close state.
    pub fn all_idle(&self) -> bool {
        !self.m_PodTalkWindow.is_pod_talk_active.get()
            && self.m_NovelWindow.m_eWindowState == eUIMessageWindowState::MSGWIN_CLOSED
            && self.m_PodTalkWindow.m_eWindowState == eUIMessageWindowState::MSGWIN_CLOSED
            && self.m_NormalWindow.m_eWindowState == eUIMessageWindowState::MSGWIN_CLOSED
            && !self.m_NormalWindow.keep_window_open_flag.get()
            && !self.m_NormalWindow.pending_clear_text.get()
            && self.m_PodTalkWindow.pod_talk_fade_timer == 0.0
            && self.m_CenterWindow.m_eWindowState == eUIMessageWindowState::MSGWIN_CLOSED
            && !self.m_CenterWindow.keep_window_open_flag.get()
            && !self.m_CenterWindow.pending_clear_text.get()
    }

    /// The selection that waits for an answer; `None` while no window holds one.
    pub fn open_selection(&self) -> Option<OpenSelection> {
        SelectionWindow::ALL.into_iter().find_map(|window| {
            let (state, choices) = match window {
                SelectionWindow::Talk => (
                    self.m_NormalWindow.m_eWindowState,
                    self.m_NormalWindow.m_iChoiceCount,
                ),
                SelectionWindow::Novel => (
                    self.m_NovelWindow.m_eWindowState,
                    self.m_NovelWindow.m_iChoiceCount,
                ),
                SelectionWindow::PodTalk => (
                    self.m_PodTalkWindow.m_eWindowState,
                    self.m_PodTalkWindow.m_iChoiceCount,
                ),
            };
            let choices = u32::try_from(choices).unwrap_or(0);
            (state == eUIMessageWindowState::MSGWIN_FINISHED && choices > 0)
                .then_some(OpenSelection { window, choices })
        })
    }

    /// Current display state of message window `kind`.
    pub fn window_state(&self, kind: MessageWindowKind) -> eUIMessageWindowState {
        match kind {
            MessageWindowKind::Talk => self.m_NormalWindow.m_eWindowState,
            MessageWindowKind::Playable => self.m_PlayableWindow.m_eWindowState,
            MessageWindowKind::Hacking => self.m_HackingWindow.m_eWindowState,
            MessageWindowKind::Center => self.m_CenterWindow.m_eWindowState,
            MessageWindowKind::Novel => self.m_NovelWindow.m_eWindowState,
            MessageWindowKind::PodTalk => self.m_PodTalkWindow.m_eWindowState,
        }
    }

    /// Number of selection choices currently offered by `kind`, or 0 when none.
    pub fn choice_count(&self, kind: MessageWindowKind) -> u32 {
        let count = match kind {
            MessageWindowKind::Talk => self.m_NormalWindow.m_iChoiceCount,
            MessageWindowKind::Playable => self.m_PlayableWindow.m_iChoiceCount,
            MessageWindowKind::Hacking => self.m_HackingWindow.m_iChoiceCount,
            MessageWindowKind::Center => self.m_CenterWindow.m_iChoiceCount,
            MessageWindowKind::Novel => self.m_NovelWindow.m_iChoiceCount,
            MessageWindowKind::PodTalk => self.m_PodTalkWindow.m_iChoiceCount,
        };
        u32::try_from(count).unwrap_or(0)
    }

    /// Zero-based selected choice index of selection `window`.
    pub fn selected_choice(&self, window: SelectionWindow) -> i32 {
        match window {
            SelectionWindow::Talk => {
                self.m_NormalWindow.m_iChoiceCursor - self.m_NormalWindow.m_iFirstChoiceRow
            }
            SelectionWindow::Novel => {
                self.m_NovelWindow.m_iChoiceCursor - self.m_NovelWindow.m_iFirstChoiceRow
            }
            SelectionWindow::PodTalk => {
                self.m_PodTalkWindow.m_iChoiceCursor - self.m_PodTalkWindow.m_iFirstChoiceRow
            }
        }
    }

    /// Active speaker portrait index shown by the pod talk window.
    pub fn pod_talk_speaker(&self) -> SpeakerIndex {
        self.m_PodTalkWindow.active_speaker_idx
    }

    /// Active fade identifier of the pod talk window.
    pub fn pod_talk_fade_id(&self) -> i32 {
        self.m_PodTalkWindow.fadeId
    }

    /// Whether message window `kind` currently owns an allocated UI work object.
    pub fn has_window_work(&self, kind: MessageWindowKind) -> bool {
        match kind {
            MessageWindowKind::Talk => !self.m_NormalWindow.m_pWindowUI.is_null(),
            MessageWindowKind::Playable => !self.m_PlayableWindow.subtitle_item.is_null(),
            MessageWindowKind::Hacking => !self.m_HackingWindow.subtitle_item.is_null(),
            MessageWindowKind::Center => !self.m_CenterWindow.m_pWindowUI.is_null(),
            MessageWindowKind::Novel => self.m_NovelWindow.has_work(),
            MessageWindowKind::PodTalk => !self.m_PodTalkWindow.m_pWindowUI.is_null(),
        }
    }

    /// Aborts all six managed message windows (talk, playable, hacking, center, novel, and pod talk).
    #[allow(deprecated)]
    pub fn abort_all_windows(&mut self) {
        // SAFETY: `self` is a live `cUIMessageWindowManager`, exclusively borrowed for the call.
        unsafe { cUIMessageWindowManager_AbortAllWindows(self) };
    }

    /// Clears the text inside the message window matching `prompt_type`.
    #[allow(deprecated)]
    pub fn clear_window(&mut self, prompt_type: PromptType) {
        unsafe { cUIMessageWindowManager_ClearWindow(self, prompt_type) };
    }

    /// Whether the message window matching `prompt_type` is busy.
    #[allow(deprecated)]
    pub fn is_busy(&mut self, prompt_type: PromptType) -> bool {
        unsafe { cUIMessageWindowManager_IsBusy(self, prompt_type) }.get()
    }

    /// Whether the message window matching `prompt_type` has an active prompt.
    #[allow(deprecated)]
    pub fn has_prompt(&mut self, prompt_type: PromptType) -> bool {
        unsafe { cUIMessageWindowManager_HasPrompt(self, prompt_type) }.get()
    }

    /// Starts choice selection with `choice_count` rows on the matching selection window.
    #[allow(deprecated)]
    pub fn begin_choice_select(&mut self, prompt_type: PromptType, choice_count: i32) -> bool {
        let win: *mut cUIMessageWindow = match prompt_type {
            PromptType::WINTYPE_TALK | PromptType::WINTYPE_SIMPLE_TALK => {
                from_mut(&mut self.m_NormalWindow).cast()
            }
            PromptType::WINTYPE_NOVEL => from_mut(&mut self.m_NovelWindow).cast(),
            PromptType::WINTYPE_PODTALK => from_mut(&mut self.m_PodTalkWindow).cast(),
            _ => return false,
        };
        // SAFETY: talk, novel, and pod talk windows inherit `cUIMessageWindow` at offset 0.
        unsafe { cUIMessageWindow_BeginChoiceSelect(win, choice_count) }.get()
    }

    /// Sets the prompt talk range on this manager.
    #[allow(deprecated)]
    pub fn set_talk_range(&mut self, talk_range: f32) {
        unsafe { PromptManager_set_talk_range(self, talk_range) };
    }

    /// Resets the prompt talk range on this manager to its default value.
    #[allow(deprecated)]
    pub fn set_default_talk_range(&mut self) {
        unsafe { PromptManager_set_default_talk_range(self) };
    }

    /// Triggers a black (`white == false`) or white (`white == true`) prompt fade over `frames`.
    #[allow(deprecated)]
    pub fn fade(&mut self, white: bool, frames: u32) {
        unsafe { PromptManager_fade(self, u32::from(white), frames) };
    }

    /// Terminates any active pod talk window.
    #[allow(deprecated)]
    pub fn kill_pod_talk(&mut self) {
        unsafe { PromptManager_kill_pod_talk(self) };
    }

    /// Prepares the pod talk noise overlay for appearance.
    #[allow(deprecated)]
    pub fn pod_noise_appear(&mut self) {
        unsafe { cUIMessageWindowManager_PodNoiseAppear(self) };
    }

    /// Closes an active pod talk window if needed and runs the noise disappear transition.
    #[allow(deprecated)]
    pub fn pod_noise_disappear(&mut self) {
        let created = unsafe {
            cUIMessageWindowManager_IsWindowCreated(self, PromptType::WINTYPE_PODTALK)
        } != 0;
        if (created || self.m_PodTalkWindow.is_pod_talk_active.get())
            && !self.m_PodTalkWindow.is_pod_talk_opening.get()
        {
            unsafe { cUIMessageWindowManager_CleanupPodTalkWindow(self) };
        }
        unsafe { cUIMessageWindowManager_PodNoiseDisappear(self) };
    }
}

impl cUIMessageWindow {
    /// Which message window subclass this window is.
    pub fn window_kind(&self) -> Option<MessageWindowKind> {
        let class = self.class()?;
        if class.is::<cUINormalMessageWindow>() {
            Some(MessageWindowKind::Talk)
        } else if class.is::<cUIPlayableMessageWindow>() {
            if self.window_type == PromptType::WINTYPE_PLAYABLE_HACKING {
                Some(MessageWindowKind::Hacking)
            } else {
                Some(MessageWindowKind::Playable)
            }
        } else if class.is::<cUICenterMessageWindow>() {
            Some(MessageWindowKind::Center)
        } else if class.is::<cUINovelWindow>() {
            Some(MessageWindowKind::Novel)
        } else if class.is::<cUIPodTalkWindow>() {
            Some(MessageWindowKind::PodTalk)
        } else {
            None
        }
    }

    /// Which selection window this window is; `None` for windows that hold no selection.
    pub fn selection_window(&self) -> Option<SelectionWindow> {
        let class = self.class()?;
        if class.is::<cUINormalMessageWindow>() {
            Some(SelectionWindow::Talk)
        } else if class.is::<cUINovelWindow>() {
            Some(SelectionWindow::Novel)
        } else if class.is::<cUIPodTalkWindow>() {
            Some(SelectionWindow::PodTalk)
        } else {
            None
        }
    }

    /// Whether the window waits in its selection state and its input lock has run out.
    pub fn takes_choice(&self) -> bool {
        self.m_eWindowState == eUIMessageWindowState::MSGWIN_FINISHED
            && self.input_lock_timer <= 0.0
    }

    /// Whether a non-selection message line has finished revealing and awaits advance input.
    pub fn waits_advance(&self) -> bool {
        self.m_eWindowState == eUIMessageWindowState::MSGWIN_TYPING && self.m_iChoiceCount == 0
    }

    /// Puts the cursor on row `choice` of the selection, counted from its first row; `false` when
    /// the selection has no such row. The highlight on screen does not follow.
    pub fn set_choice(&mut self, choice: u32) -> bool {
        let Ok(row) = i32::try_from(choice) else {
            return false;
        };
        if row >= self.m_iChoiceCount {
            return false;
        }
        self.m_iChoiceCursor = self.m_iFirstChoiceRow + row;
        true
    }

    /// Current display state of this message window.
    pub fn window_state(&self) -> eUIMessageWindowState {
        self.m_eWindowState
    }

    /// Number of visible glyphs parsed for the active message line.
    pub fn glyph_count(&self) -> i32 {
        self.glyph_count
    }

    /// Language index used to format the active message line.
    pub fn language_index(&self) -> u32 {
        self.language_index
    }

    /// Number of choices in the active selection, or 0 when none.
    pub fn choice_count(&self) -> i32 {
        self.m_iChoiceCount
    }

    /// Current highlighted row index inside the choice list.
    pub fn choice_cursor(&self) -> i32 {
        self.m_iChoiceCursor
    }

    /// Zero-based selected choice index relative to the first choice row.
    pub fn selected_choice(&self) -> i32 {
        self.m_iChoiceCursor - self.m_iFirstChoiceRow
    }

    /// Remaining seconds before advance or selection input is accepted.
    pub fn input_lock_remaining(&self) -> f32 {
        self.input_lock_timer
    }

    /// Whether a hold-to-skip or hold-to-confirm gesture is currently active.
    pub fn is_hold_active(&self) -> bool {
        self.m_bHoldActive
    }

    /// Accumulated hold frames for the current hold gesture.
    pub fn hold_frames(&self) -> i32 {
        self.m_iHoldFrames
    }

    /// Frame threshold required to complete the hold gesture.
    pub fn hold_threshold(&self) -> i32 {
        self.m_iHoldThreshold
    }

    /// Whether pressing cancel closes the active choice window.
    pub fn cancel_closes_choice_window(&self) -> bool {
        self.cancel_closes_choice_window.get()
    }

    /// Whether aborting or skipping this message window is currently locked.
    pub fn is_abort_locked(&self) -> bool {
        self.abort_locked.get()
    }

    /// Whether active screen fade animations are currently blocking this message window.
    #[allow(deprecated)]
    pub fn is_blocked_by_fade(&mut self) -> bool {
        // SAFETY: `cUIMessageWindow_vIsBlockedByFade` only queries the locked fade manager and is shared by all subclasses.
        unsafe { cUIMessageWindow_vIsBlockedByFade(self) }.get()
    }

    /// Whether this window's UI work is allocated and has non-idle state flags; `None` for novel windows.
    #[allow(deprecated)]
    pub fn is_work_active(&mut self) -> Option<bool> {
        if matches!(self.window_kind(), None | Some(MessageWindowKind::Novel)) {
            return None;
        }
        // SAFETY: all non-novel message window subclasses share `cUIMessageWindow_vIsWorkActive`, which checks for null work.
        Some(unsafe { cUIMessageWindow_vIsWorkActive(self) }.get())
    }

    /// Sets the talk, playable, or center window opacity in `0.0..=1.0`; false for non-finite values or other window kinds.
    #[allow(deprecated)]
    pub fn set_window_alpha(&mut self, alpha: f32) -> bool {
        if !alpha.is_finite() {
            return false;
        }
        if !matches!(
            self.window_kind(),
            Some(
                MessageWindowKind::Talk
                    | MessageWindowKind::Playable
                    | MessageWindowKind::Hacking
                    | MessageWindowKind::Center
            )
        ) {
            return false;
        }
        // SAFETY: talk, playable, hacking, and center windows share `cUIMessageWindow_vSetWindowAlpha`, which validates work and part lookup.
        unsafe { cUIMessageWindow_vSetWindowAlpha(self, alpha.clamp(0.0, 1.0)) };
        true
    }
}

impl cUIPlayableMessageWindow {
    /// Whether the playable subtitle widget work is currently allocated.
    pub fn has_subtitle_work(&self) -> bool {
        !self.subtitle_item.is_null()
    }

    /// Communication character model identifiers requested for this playable message window.
    pub fn commu_model_ids(&self) -> [i32; 2] {
        [self.commu_model_id_0, self.commu_model_id_1]
    }

    /// Number of communication models active for this playable message window.
    pub fn commu_model_count(&self) -> u32 {
        self.commu_model_count
    }

    /// Whether a communication portrait load request has started.
    pub fn is_commu_request_started(&self) -> bool {
        self.commu_request_started.get()
    }

    /// Display mode index for the communication portrait overlay.
    pub fn commu_display_mode(&self) -> i32 {
        self.commu_display_mode
    }
}

impl cUIPodTalkWindow {
    /// Current display state of the pod talk window.
    pub fn window_state(&self) -> eUIMessageWindowState {
        self.m_eWindowState
    }

    /// Speaker portrait index displayed in the pod talk window.
    pub fn speaker(&self) -> SpeakerIndex {
        self.active_speaker_idx
    }

    /// Active fade identifier of the pod talk window.
    pub fn fade_id(&self) -> i32 {
        self.fadeId
    }

    /// Number of choices offered by the pod talk window.
    pub fn choice_count(&self) -> i32 {
        self.m_iChoiceCount
    }

    /// Zero-based selected choice index of the pod talk window.
    pub fn selected_choice(&self) -> i32 {
        self.m_iChoiceCursor - self.m_iFirstChoiceRow
    }

    /// Elapsed frame time tracked by the pod talk window.
    pub fn frame_time(&self) -> f32 {
        self.frame_time
    }
}

impl cUINovelWindow {
    /// Current display state of the novel window.
    pub fn window_state(&self) -> eUIMessageWindowState {
        self.m_eWindowState
    }

    /// Number of choices offered by the novel window.
    pub fn choice_count(&self) -> i32 {
        self.m_iChoiceCount
    }

    /// Zero-based selected choice index of the novel window.
    pub fn selected_choice(&self) -> i32 {
        self.m_iChoiceCursor - self.m_iFirstChoiceRow
    }

    /// Whether the novel window has an active secondary sub-window widget.
    pub fn has_sub_window(&self) -> bool {
        !self.m_pSubWindowUI.is_null()
    }

    /// Current background image asynchronous load state.
    pub fn bg_image_load_state(&self) -> i32 {
        self.m_iBgImageLoadState
    }

    /// Background image identifier queued for loading, or negative when none.
    pub fn pending_bg_image_id(&self) -> i32 {
        self.m_iPendingBgImageId
    }

    /// Background image identifiers currently held in the two double-buffered slots.
    pub fn loaded_bg_image_ids(&self) -> [i32; 2] {
        self.m_iLoadedBgImageIds
    }

    /// Zero-based index of the active background slot, or `None` when no background is displayed.
    pub fn active_bg_slot(&self) -> Option<usize> {
        let idx = self.m_iActiveBgSlotPlusOne.checked_sub(1)?;
        usize::try_from(idx).ok().filter(|&i| i < 2)
    }

    /// Current background image cross-fade transition state.
    pub fn bg_transition_state(&self) -> i32 {
        self.m_iBgTransitionState
    }

    /// Whether the novel window is running in menu novel playback mode.
    pub fn is_novel_play_mode(&self) -> bool {
        self.m_bIsNovelPlayMode.get()
    }

    /// Whether the novel window currently owns its active UI work widget.
    pub fn has_work(&self) -> bool {
        if self.m_bIsNovelPlayMode.get() {
            !self.m_pChoiceUI.is_null()
        } else {
            !self.m_pWindowUI.is_null()
        }
    }
}
