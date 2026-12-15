//! Extension methods to help with strings from C++

use std::ffi::{CStr, CString};
use std::ptr::null_mut;

use crate::bindings::funcgen::Funcs::{Str_AnsiToUtf8, Str_AnsiToUtf8Length};
use crate::{CStrPtr, c_wchar, game_globals, wchar_t};

pub const ANSI_TO_UTF8_BUFFER_SIZE: usize = 0x100;

pub trait AnsiToUtf8 {
    /// The game's own codepage conversion (`Str_AnsiToUtf8Length` + `Str_AnsiToUtf8`), with the
    /// 256-byte destination the callers use.
    fn ansi_to_utf8(&self) -> CString;
}

impl AnsiToUtf8 for CStr {
    fn ansi_to_utf8(&self) -> CString {
        let mut buffer = vec![0u8; ANSI_TO_UTF8_BUFFER_SIZE];
        unsafe {
            let len = Str_AnsiToUtf8Length(self.as_cptr(), 0, 1, null_mut());
            Str_AnsiToUtf8(
                buffer.as_mut_ptr().cast(),
                len,
                self.as_cptr(),
                0,
                1,
                game_globals().g_GraphicWorkHeap.as_ptr(),
            );
        }
        let end = buffer.iter().position(|&b| b == 0).unwrap_or(buffer.len());
        buffer.truncate(end);
        CString::new(buffer).unwrap_or_default()
    }
}

/// Extension methods for bounded UTF-16 `wchar_t` buffers.
pub trait CWcharArrayExt {
    /// Decodes UTF-16 code units up to the first NUL terminator or buffer end.
    fn to_string_lossy(&self) -> String;
    /// Writes `src` as NUL-terminated UTF-16, zeroing the remainder of the buffer.
    fn set_from_str(&mut self, src: &str);
}

impl CWcharArrayExt for [wchar_t] {
    fn to_string_lossy(&self) -> String {
        let units: Vec<u16> = self.iter().map(|w| w.0).take_while(|&u| u != 0).collect();
        String::from_utf16_lossy(&units)
    }

    fn set_from_str(&mut self, src: &str) {
        self.fill(wchar_t::TERMINATOR);
        let max_len = self.len().saturating_sub(1);
        for (dst, unit) in self.iter_mut().take(max_len).zip(src.encode_utf16()) {
            *dst = c_wchar(unit);
        }
    }
}
