use nierbindings::abi::Abi;

/// What happens with the frame, returned by the pre-update callback.
#[repr(u32)]
#[non_exhaustive]
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq, Abi)]
pub enum OnUpdateResult {
    /// Ticks the scene and ends the frame as usual.
    #[default]
    Normal,
    /// Skips the scene tick and calls every plugin's `pre_update` again at once, in the same
    /// frame. Return it only for a bounded number of calls: returned every time, the frame never
    /// ends and the game hangs.
    NoFrame,
    /// Ticks the scene and runs `on_post_scene_tick`, then the next tick follows at once in the
    /// same frame, so this tick is never drawn.
    NoRender,
}

impl OnUpdateResult {
    #[doc(hidden)]
    pub fn from_raw(raw: u32) -> Self {
        match raw {
            1 => Self::NoFrame,
            2 => Self::NoRender,
            _ => Self::Normal,
        }
    }
}
