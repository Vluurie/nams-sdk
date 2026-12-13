use std::borrow::Cow;
use std::slice::from_raw_parts;

use nierbindings::bindings::FileRead::{FileHandle, FileLoadEvent, FileLoadType};

/// Bytes a file's name occupies; a name of that length has no terminator.
const NAME_LEN: usize = 64;

/// A file of the file manager, lent to the file callbacks and valid only during that call.
pub struct FileEvent<'a> {
    event: &'a FileLoadEvent,
}

impl<'a> FileEvent<'a> {
    /// # Safety
    /// The event's name must be null or point at a 64-byte name, and its buffer must be null or
    /// hold `fileSize` bytes; both must stay valid as long as the view.
    pub(crate) unsafe fn new(event: &'a FileLoadEvent) -> Self {
        Self { event }
    }

    /// The path the file was requested with, in lower case.
    pub fn path(&self) -> Cow<'_, str> {
        if self.event.fileName.is_null() {
            return Cow::Borrowed("");
        }
        let ptr = self.event.fileName.cast::<u8>();
        let mut len = 0;
        // SAFETY: scans up to `NAME_LEN` bytes, stopping at the first NUL terminator.
        while len < NAME_LEN && unsafe { *ptr.add(len) } != 0 {
            len += 1;
        }
        // SAFETY: `len` bytes before the NUL terminator (or `NAME_LEN`) were read above.
        let name = unsafe { from_raw_parts(ptr, len) };
        String::from_utf8_lossy(name)
    }

    /// The handle of the file's entry in the file manager, the one the `FileHandle` lookups take.
    pub fn handle(&self) -> FileHandle {
        self.event.handle
    }

    /// The load type the file's entry records (`FILE_TYPE_CORE`, `FILE_TYPE_STAGE`, `FILE_TYPE_OBJECT`, …).
    pub fn file_type(&self) -> FileLoadType {
        self.event.fileType
    }

    /// The file's bytes; empty for a file that was not found.
    pub fn bytes(&self) -> &[u8] {
        let Ok(len) = usize::try_from(self.event.fileSize) else {
            return &[];
        };
        if self.event.dataBuffer.is_null() || len == 0 || len > isize::MAX as usize {
            return &[];
        }
        // SAFETY: the buffer holds `len` bytes and stays valid as long as the view.
        unsafe { from_raw_parts(self.event.dataBuffer.cast(), len) }
    }
}
