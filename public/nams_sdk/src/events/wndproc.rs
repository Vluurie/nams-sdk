use std::ffi::c_void;
use std::mem::size_of;

use nierbindings::abi::Abi;

/// A window message, handed to the message callback before it is handled.
#[repr(C)]
#[non_exhaustive]
#[derive(Debug, Abi)]
pub struct WndprocEvent {
    /// Byte size of this struct in the sender's ABI.
    pub size: u32,
    /// The window handle, `HWND(hwnd)` in the `windows` crate.
    pub hwnd: *mut c_void,
    pub msg: u32,
    pub wparam: usize,
    pub lparam: isize,
    #[doc(hidden)]
    pub prevent_default: isize,
    #[doc(hidden)]
    pub prevented: bool,
}

impl WndprocEvent {
    /// A message event with these values, its `size` set to this struct's size and not prevented.
    pub const fn new(hwnd: *mut c_void, msg: u32, wparam: usize, lparam: isize) -> Self {
        Self {
            size: size_of::<Self>() as u32,
            hwnd,
            msg,
            wparam,
            lparam,
            prevent_default: 0,
            prevented: false,
        }
    }

    /// Swallows the message; the window procedure returns `result` instead of handling it.
    pub fn prevent_default(&mut self, result: isize) {
        self.prevent_default = result;
        self.prevented = true;
    }

    /// The result set with [`prevent_default`](Self::prevent_default), if any.
    pub fn prevented(&self) -> Option<isize> {
        self.prevented.then_some(self.prevent_default)
    }
}
