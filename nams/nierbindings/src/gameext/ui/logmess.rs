//! The notification log: the lines that appear when the player obtains an item or a quest moves on.
//!
//! The HUD manager keeps the lines on show, each with its icon and the seconds it has left. A NAMS
//! plugin puts a line of its own in through the text bridge.

use std::mem::zeroed;

use crate::bindings::UI::sLogCtrl;
use crate::bindings::UI::sLogCtrlType;

impl sLogCtrl {
    ///Constructor prototype, msg has a max length of 16 or 17
    pub fn new(time_in_frames: f32, msg: &str, typ: sLogCtrlType) -> Self {
        let mut res: sLogCtrl = unsafe { zeroed() };
        res.remaining_time_secs = time_in_frames;
        res.icon = typ;
        let cap = res.wchar_t_arr.len().saturating_sub(1);
        for (dst, unit) in res.wchar_t_arr[..cap].iter_mut().zip(msg.encode_utf16()) {
            dst.0 = unit;
        }
        res
    }
}
