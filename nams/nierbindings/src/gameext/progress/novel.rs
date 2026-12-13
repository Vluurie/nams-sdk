//! The novel player.
//!
//! A novel is a text file read page by page in the novel window: the stories under Intel and
//! Novels, and the ones a quest plays through its `SoundNovelAction`. The player is created over the
//! file's text, indexes its labels and is ticked each frame. A tick reads the next part of the text
//! into the window, waits where the text asks for the button, and on a choice continues at the
//! label the player picked. The novel ends at `<EXIT>` or at the end of the file. NAMS adds novels
//! from `novel_<name>.toml` and plays their text through the same player.
//!
//! ```text
//!   M6010_S0050_N.txt ──► player ──► novel window
//!
//!   <label_START>
//!   <page>
//!   Do you want to hear the story again?<bt_wait>
//!   <sele_START>Yes
//!   <sele_BYE>No
//!   </page>
//! ```

use crate::bindings::funcgen::Funcs::{hap_novel_Player_Create, hap_novel_Player_Tick};
use crate::bindings::hap::novel::{Player, PlayerOptions};
use crate::c_str;

impl Player {
    /// Frees the novel player in `slot`, which clears and closes its message window, and puts a new one there with `options`, over the `size` bytes of novel text at `data`, which it reads in place and does not copy; false when indexing the text's labels fails.
    pub fn create(
        slot: &mut *mut Player,
        data: &mut c_str,
        size: u64,
        options: &mut PlayerOptions,
    ) -> bool {
        unsafe { hap_novel_Player_Create(slot, data, size, options) }
    }

    /// Runs the novel player in `slot` for one frame, holding while its wait counter runs down or the message window is busy; false when the slot is empty or the novel no longer runs.
    pub fn tick(slot: &mut *mut Player) -> bool {
        unsafe { hap_novel_Player_Tick(slot) }
    }
}
