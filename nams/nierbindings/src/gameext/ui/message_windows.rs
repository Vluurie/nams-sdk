//! Message windows: the text windows of `cUIMessageWindowManager` that scripts write lines and selections to.

use crate::bindings::UI::{
    cUICenterMessageWindow, cUIMessageWindow, cUIMessageWindowManager, cUINormalMessageWindow,
    cUINovelWindow, cUIPlayableMessageWindow, cUIPodTalkWindow, eUIMessageWindowState,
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
        self.m_PodTalkWindow.int_0x454 == 0
            && self.m_NovelWindow.m_eWindowState == eUIMessageWindowState::MSGWIN_CLOSED
            && self.m_PodTalkWindow.m_eWindowState == eUIMessageWindowState::MSGWIN_CLOSED
            && self.m_NormalWindow.m_eWindowState == eUIMessageWindowState::MSGWIN_CLOSED
            && self.m_NormalWindow.uint_0x318 == 0
            && self.m_NormalWindow.uint_0x150 == 0
            && self.m_PodTalkWindow.float_0x3e4 == 0.0
            && self.m_CenterWindow.m_eWindowState == eUIMessageWindowState::MSGWIN_CLOSED
            && self.m_CenterWindow.uint_0x318 == 0
            && self.m_CenterWindow.uint_0x150 == 0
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
}
