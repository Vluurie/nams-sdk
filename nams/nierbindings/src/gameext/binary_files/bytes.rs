//! Little-endian reading and writing for the game's binary formats.
//!
//! Three shapes, matching how the formats are actually built:
//! [`Reader`] walks a buffer, [`Writer`] appends to one, and [`Patch`] writes
//! at fixed offsets in a buffer whose size is known up front.

use std::mem::size_of;

/// Reads little-endian values from a buffer, either at an offset or by
/// walking forward. Every read is bounds-checked and returns `None` past the
/// end.
#[derive(Debug, Clone)]
pub struct Reader<'a> {
    data: &'a [u8],
    pos: usize,
}

macro_rules! reader_at {
    ($($name:ident, $walk:ident -> $ty:ty;)*) => {$(
        pub const fn $name(&self, at: usize) -> Option<$ty> {
            let Some((_, rest)) = self.data.split_at_checked(at) else {
                return None;
            };
            match rest.first_chunk::<{ size_of::<$ty>() }>() {
                Some(bytes) => Some(<$ty>::from_le_bytes(*bytes)),
                None => None,
            }
        }

        pub const fn $walk(&mut self) -> Option<$ty> {
            let Some(value) = self.$name(self.pos) else {
                return None;
            };
            self.pos += size_of::<$ty>();
            Some(value)
        }
    )*};
}

impl<'a> Reader<'a> {
    /// A reader at the first byte of `data`.
    pub const fn new(data: &'a [u8]) -> Self {
        Self { data, pos: 0 }
    }

    /// A reader over `data` whose walking reads start at byte `pos`; a `pos` past the end is kept and every walking read then returns `None`.
    pub const fn at(data: &'a [u8], pos: usize) -> Self {
        Self { data, pos }
    }

    /// The byte offset the next walking read starts at.
    pub const fn pos(&self) -> usize {
        self.pos
    }

    /// Moves the read position to byte `pos`; a position past the end is kept and every walking read then returns `None`.
    pub const fn seek(&mut self, pos: usize) -> &mut Self {
        self.pos = pos;
        self
    }

    /// Moves the read position `count` bytes forward, stopping at `usize::MAX` instead of overflowing.
    pub const fn skip(&mut self, count: usize) -> &mut Self {
        self.pos = self.pos.saturating_add(count);
        self
    }

    /// The size of the whole buffer in bytes, whatever the read position.
    pub const fn len(&self) -> usize {
        self.data.len()
    }

    /// True when the buffer holds no bytes at all, whatever the read position.
    pub const fn is_empty(&self) -> bool {
        self.data.is_empty()
    }

    /// The bytes from the read position to the end of the buffer, 0 when the position is past the end.
    pub const fn remaining(&self) -> usize {
        self.data.len().saturating_sub(self.pos)
    }

    reader_at! {
        u8_at,  u8  -> u8;
        i8_at,  i8  -> i8;
        u16_at, u16 -> u16;
        i16_at, i16 -> i16;
        u32_at, u32 -> u32;
        i32_at, i32 -> i32;
        u64_at, u64 -> u64;
        i64_at, i64 -> i64;
        f32_at, f32 -> f32;
        f64_at, f64 -> f64;
    }

    /// The `len` bytes starting at byte `at`, without moving the read position; `None` when they run past the end.
    pub const fn bytes_at(&self, at: usize, len: usize) -> Option<&'a [u8]> {
        let Some((_, rest)) = self.data.split_at_checked(at) else {
            return None;
        };
        match rest.split_at_checked(len) {
            Some((out, _)) => Some(out),
            None => None,
        }
    }

    /// The next `len` bytes, moving the read position past them; `None` without moving when they run past the end.
    pub const fn bytes(&mut self, len: usize) -> Option<&'a [u8]> {
        let Some(out) = self.bytes_at(self.pos, len) else {
            return None;
        };
        self.pos += len;
        Some(out)
    }

    /// The next 4 bytes as a four-character tag such as a file magic, moving the read position past them; `None` without moving when fewer than 4 are left.
    pub const fn tag(&mut self) -> Option<[u8; 4]> {
        let Some(bytes) = self.bytes(4) else {
            return None;
        };
        match bytes.first_chunk::<4>() {
            Some(tag) => Some(*tag),
            None => None,
        }
    }

    /// The next `count` little-endian `f32` values, moving the read position past them; `None` when one runs past the end, with the position left after the last value that fit.
    pub fn f32s(&mut self, count: usize) -> Option<Vec<f32>> {
        (0..count).map(|_| self.f32()).collect()
    }

    /// `count` little-endian `u32` values one after the other from byte `at`, without moving the read position; `None` when one runs past the end.
    pub fn u32s_at(&self, at: usize, count: usize) -> Option<Vec<u32>> {
        (0..count).map(|i| self.u32_at(at + i * 4)).collect()
    }

    /// The next `count` little-endian `u32` values, moving the read position past them; `None` when one runs past the end, with the position left after the last value that fit.
    pub fn u32s(&mut self, count: usize) -> Option<Vec<u32>> {
        (0..count).map(|_| self.u32()).collect()
    }

    /// `count` little-endian `u16` values one after the other from byte `at`, without moving the read position; `None` when one runs past the end.
    pub fn u16s_at(&self, at: usize, count: usize) -> Option<Vec<u16>> {
        (0..count).map(|i| self.u16_at(at + i * 2)).collect()
    }

    /// `count` little-endian `f32` values one after the other from byte `at`, without moving the read position; `None` when one runs past the end.
    pub fn f32s_at(&self, at: usize, count: usize) -> Option<Vec<f32>> {
        (0..count).map(|i| self.f32_at(at + i * 4)).collect()
    }

    /// A NUL-terminated string, up to `cap` bytes.
    pub const fn cstr_at(&self, at: usize, cap: usize) -> Option<&'a str> {
        let Some(raw) = self.bytes_at(at, cap) else {
            return None;
        };
        let mut end = 0;
        while end < raw.len() && raw[end] != 0 {
            end += 1;
        }
        let Some((text, _)) = raw.split_at_checked(end) else {
            return None;
        };
        match std::str::from_utf8(text) {
            Ok(text) => Some(text),
            Err(_) => None,
        }
    }
}

/// Appends little-endian values to a growing buffer.
#[derive(Debug, Clone, Default)]
pub struct Writer {
    data: Vec<u8>,
}

macro_rules! writer_put {
    ($($name:ident($ty:ty);)*) => {$(
        pub fn $name(&mut self, value: $ty) -> &mut Self {
            self.data.extend_from_slice(&value.to_le_bytes());
            self
        }
    )*};
}

impl Writer {
    /// A writer with nothing written yet.
    pub fn new() -> Self {
        Self::default()
    }

    /// A writer with nothing written yet and room reserved for `capacity` bytes.
    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            data: Vec::with_capacity(capacity),
        }
    }

    /// The number of bytes written so far.
    pub fn len(&self) -> usize {
        self.data.len()
    }

    /// True when nothing has been written yet.
    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }

    /// The bytes written so far.
    pub fn as_slice(&self) -> &[u8] {
        &self.data
    }

    /// Ends the writer and hands back the bytes written.
    pub fn finish(self) -> Vec<u8> {
        self.data
    }

    writer_put! {
        u8(u8); i8(i8);
        u16(u16); i16(i16);
        u32(u32); i32(i32);
        u64(u64); i64(i64);
        f32(f32); f64(f64);
    }

    /// Appends `value` as it is.
    pub fn bytes(&mut self, value: &[u8]) -> &mut Self {
        self.data.extend_from_slice(value);
        self
    }

    /// Appends every value of `values` as a little-endian `f32`, in order.
    pub fn f32s(&mut self, values: &[f32]) -> &mut Self {
        for v in values {
            self.f32(*v);
        }
        self
    }

    /// Appends `count` zero bytes.
    pub fn zeros(&mut self, count: usize) -> &mut Self {
        self.data.resize(self.data.len() + count, 0);
        self
    }

    /// A string padded with NULs to exactly `cap` bytes, truncated if longer.
    pub fn cstr(&mut self, value: &str, cap: usize) -> &mut Self {
        let raw = value.as_bytes();
        let take = raw.len().min(cap.saturating_sub(1));
        self.data.extend_from_slice(&raw[..take]);
        self.zeros(cap - take)
    }

    /// Pads to the next multiple of `align`.
    pub fn align(&mut self, align: usize) -> &mut Self {
        let pad = self.data.len().next_multiple_of(align) - self.data.len();
        self.zeros(pad)
    }
}

/// Writes little-endian values at fixed offsets in an already-sized buffer,
/// for formats whose layout is computed before the content is filled in.
///
/// Writing past the end is ignored rather than panicking, so a miscomputed
/// offset shows up as a wrong file instead of a crash inside the game.
#[derive(Debug)]
pub struct Patch<'a> {
    data: &'a mut [u8],
}

macro_rules! patch_put {
    ($($name:ident($ty:ty);)*) => {$(
        pub fn $name(&mut self, at: usize, value: $ty) -> &mut Self {
            self.write(at, &value.to_le_bytes());
            self
        }
    )*};
}

impl<'a> Patch<'a> {
    /// A patch that writes into `data` in place; the buffer never grows.
    pub fn new(data: &'a mut [u8]) -> Self {
        Self { data }
    }

    /// The size of the buffer in bytes.
    pub fn len(&self) -> usize {
        self.data.len()
    }

    /// True when the buffer holds no bytes, so every write is dropped.
    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }

    fn write(&mut self, at: usize, value: &[u8]) {
        let Some(end) = at.checked_add(value.len()) else {
            return;
        };
        if end > self.data.len() {
            return;
        }
        self.data[at..end].copy_from_slice(value);
    }

    patch_put! {
        u8(u8); i8(i8);
        u16(u16); i16(i16);
        u32(u32); i32(i32);
        u64(u64); i64(i64);
        f32(f32); f64(f64);
    }

    /// Copies `value` to byte `at`; writes nothing when it does not fit entirely before the end.
    pub fn bytes(&mut self, at: usize, value: &[u8]) -> &mut Self {
        self.write(at, value);
        self
    }

    /// Writes `values` as little-endian `f32` values one after the other from byte `at`; a value that does not fit before the end is dropped, the ones before it are written.
    pub fn f32s(&mut self, at: usize, values: &[f32]) -> &mut Self {
        for (i, v) in values.iter().enumerate() {
            self.f32(at + i * 4, *v);
        }
        self
    }

    /// Writes `value` as one byte, 1 for true and 0 for false, at byte `at`; writes nothing past the end.
    pub fn bool_u8(&mut self, at: usize, value: bool) -> &mut Self {
        self.u8(at, u8::from(value))
    }
}
