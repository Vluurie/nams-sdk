//! Little-endian reading and writing for NieR:Automata binary formats.
//!
//! Three shapes, matching how the formats are actually built:
//! [`Reader`] walks a buffer, [`Writer`] appends to one, and [`Patch`] writes
//! at fixed offsets in a buffer whose size is known up front.

use std::mem::size_of;
use std::str::from_utf8;

use encoding_rs::{SHIFT_JIS, UTF_16BE, UTF_16LE};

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

macro_rules! reader_be_at {
    ($($name:ident, $walk:ident -> $ty:ty;)*) => {$(
        pub const fn $name(&self, at: usize) -> Option<$ty> {
            let Some((_, rest)) = self.data.split_at_checked(at) else {
                return None;
            };
            match rest.first_chunk::<{ size_of::<$ty>() }>() {
                Some(bytes) => Some(<$ty>::from_be_bytes(*bytes)),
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

    /// Advances by `count` bytes when all `count` bytes remain; returns `None` without moving otherwise.
    pub const fn skip_checked(&mut self, count: usize) -> Option<()> {
        if self.bytes(count).is_some() {
            Some(())
        } else {
            None
        }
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

    reader_be_at! {
        be_u16_at, be_u16 -> u16;
        be_i16_at, be_i16 -> i16;
        be_u32_at, be_u32 -> u32;
        be_i32_at, be_i32 -> i32;
        be_u64_at, be_u64 -> u64;
        be_i64_at, be_i64 -> i64;
        be_f32_at, be_f32 -> f32;
        be_f64_at, be_f64 -> f64;
    }

    /// Reads a 16-bit IEEE-754 half-precision float at byte `at` and converts it to `f32`.
    pub const fn f16_at(&self, at: usize) -> Option<f32> {
        let Some(bits) = self.u16_at(at) else {
            return None;
        };
        Some(f16_to_f32(bits))
    }

    /// Reads a fixed `N`-byte array starting at byte `at`; `None` when it runs past the end.
    pub const fn array_at<const N: usize>(&self, at: usize) -> Option<[u8; N]> {
        let Some(slice) = self.bytes_at(at, N) else {
            return None;
        };
        match slice.first_chunk::<N>() {
            Some(arr) => Some(*arr),
            None => None,
        }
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

    /// Whether `count` records of `stride` bytes starting at `at` fit inside the buffer without overflow.
    pub const fn fits(&self, at: usize, count: usize, stride: usize) -> bool {
        let Some(bytes) = count.checked_mul(stride) else {
            return false;
        };
        let Some(end) = at.checked_add(bytes) else {
            return false;
        };
        end <= self.data.len()
    }

    /// The next `count` little-endian `f32` values, moving the read position past them; `None` when one runs past the end, leaving the position unchanged.
    pub fn f32s(&mut self, count: usize) -> Option<Vec<f32>> {
        if !self.fits(self.pos, count, size_of::<f32>()) {
            return None;
        }
        (0..count).map(|_| self.f32()).collect()
    }

    /// `count` little-endian `u32` values one after the other from byte `at`, without moving the read position; `None` when one runs past the end.
    pub fn u32s_at(&self, at: usize, count: usize) -> Option<Vec<u32>> {
        if !self.fits(at, count, size_of::<u32>()) {
            return None;
        }
        (0..count).map(|i| self.u32_at(at + i * 4)).collect()
    }

    /// The next `count` little-endian `u32` values, moving the read position past them; `None` when one runs past the end, leaving the position unchanged.
    pub fn u32s(&mut self, count: usize) -> Option<Vec<u32>> {
        if !self.fits(self.pos, count, size_of::<u32>()) {
            return None;
        }
        (0..count).map(|_| self.u32()).collect()
    }

    /// `count` little-endian `u16` values one after the other from byte `at`, without moving the read position; `None` when one runs past the end.
    pub fn u16s_at(&self, at: usize, count: usize) -> Option<Vec<u16>> {
        if !self.fits(at, count, size_of::<u16>()) {
            return None;
        }
        (0..count).map(|i| self.u16_at(at + i * 2)).collect()
    }

    /// `count` little-endian `f32` values one after the other from byte `at`, without moving the read position; `None` when one runs past the end.
    pub fn f32s_at(&self, at: usize, count: usize) -> Option<Vec<f32>> {
        if !self.fits(at, count, size_of::<f32>()) {
            return None;
        }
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
        match from_utf8(text) {
            Ok(text) => Some(text),
            Err(_) => None,
        }
    }

    /// A NUL-terminated UTF-8 string starting at `at`, stopping at NUL, `max_len` bytes, or EOF.
    pub const fn cstr_until(&self, at: usize, max_len: usize) -> Option<&'a str> {
        let Some((_, tail)) = self.data.split_at_checked(at) else {
            return None;
        };
        let limit = if tail.len() < max_len {
            tail.len()
        } else {
            max_len
        };
        let mut end = 0;
        while end < limit && tail[end] != 0 {
            end += 1;
        }
        let Some((text, _)) = tail.split_at_checked(end) else {
            return None;
        };
        match from_utf8(text) {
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
        if let Some(next_len) = self.data.len().checked_add(count) {
            self.data.resize(next_len, 0);
        }
        self
    }

    /// A string padded with NULs to exactly `cap` bytes, truncated if longer.
    pub fn cstr(&mut self, value: &str, cap: usize) -> &mut Self {
        let raw = value.as_bytes();
        let take = raw.len().min(cap.saturating_sub(1));
        self.data.extend_from_slice(&raw[..take]);
        self.zeros(cap - take)
    }

    /// Pads to the next multiple of `align` (no-op when `align <= 1`).
    pub fn align(&mut self, align: usize) -> &mut Self {
        if align <= 1 {
            return self;
        }
        if let Some(aligned) = self.data.len().checked_next_multiple_of(align) {
            self.zeros(aligned - self.data.len());
        }
        self
    }
}

/// Writes little-endian values at fixed offsets in an already-sized buffer,
/// for formats whose layout is computed before the content is filled in.
///
/// Writing past the end is ignored rather than panicking.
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
            let Some(off) = i.checked_mul(4).and_then(|d| at.checked_add(d)) else {
                break;
            };
            self.f32(off, *v);
        }
        self
    }

    /// Writes `value` as one byte, 1 for true and 0 for false, at byte `at`; writes nothing past the end.
    pub fn bool_u8(&mut self, at: usize, value: bool) -> &mut Self {
        self.u8(at, u8::from(value))
    }
}

/// Compares two byte slices for equality in `const` contexts.
pub const fn eq_bytes(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut i = 0;
    while i < a.len() {
        if a[i] != b[i] {
            return false;
        }
        i += 1;
    }
    true
}

/// Reads bit `bit` in MSB-first order from 32-bit `words`; `false` when out of bounds.
pub const fn msb_bit_get(words: &[u32], bit: usize) -> bool {
    let idx = bit >> 5;
    if idx >= words.len() {
        return false;
    }
    (words[idx] & (0x8000_0000u32 >> (bit & 31))) != 0
}

/// Sets or clears bit `bit` in MSB-first order inside 32-bit `words`; `false` when out of bounds.
pub const fn msb_bit_set(words: &mut [u32], bit: usize, value: bool) -> bool {
    let idx = bit >> 5;
    if idx >= words.len() {
        return false;
    }
    let mask = 0x8000_0000u32 >> (bit & 31);
    if value {
        words[idx] |= mask;
    } else {
        words[idx] &= !mask;
    }
    true
}

/// Reads bit `bit` in LSB-first order from `bytes`; `false` when out of bounds.
pub const fn lsb_byte_bit_get(bytes: &[u8], bit: usize) -> bool {
    let idx = bit >> 3;
    if idx >= bytes.len() {
        return false;
    }
    (bytes[idx] & (1u8 << (bit & 7))) != 0
}

/// Sets or clears bit `bit` in LSB-first order inside `bytes`; `false` when out of bounds.
pub const fn lsb_byte_bit_set(bytes: &mut [u8], bit: usize, value: bool) -> bool {
    let idx = bit >> 3;
    if idx >= bytes.len() {
        return false;
    }
    let mask = 1u8 << (bit & 7);
    if value {
        bytes[idx] |= mask;
    } else {
        bytes[idx] &= !mask;
    }
    true
}

/// Converts an IEEE-754 binary16 bit pattern to `f32`.
pub const fn f16_to_f32(bits: u16) -> f32 {
    let sign = (((bits >> 15) & 1) as u32) << 31;
    let exp = ((bits >> 10) & 0x1F) as u32;
    let mant = (bits & 0x3FF) as u32;
    let out = if exp == 0 {
        if mant == 0 {
            sign
        } else {
            let mut m = mant;
            let mut e = 127i32 - 14;
            while (m & 0x400) == 0 {
                m <<= 1;
                e -= 1;
            }
            m &= 0x3FF;
            sign | ((e as u32) << 23) | (m << 13)
        }
    } else if exp == 31 {
        sign | (0xFF << 23) | (mant << 13)
    } else {
        sign | ((exp + 112) << 23) | (mant << 13)
    };
    f32::from_bits(out)
}

/// Decodes little-endian UTF-16 code units from `bytes` up to the first NUL unit.
pub fn decode_utf16_le(bytes: &[u8]) -> String {
    let units: Vec<u16> = bytes
        .chunks_exact(2)
        .filter_map(|pair| <[u8; 2]>::try_from(pair).ok().map(u16::from_le_bytes))
        .take_while(|&unit| unit != 0)
        .collect();
    String::from_utf16_lossy(&units)
}

/// Decodes text bytes by detecting UTF-8/UTF-16 BOMs, BOM-less UTF-16, strict UTF-8, or Shift-JIS.
pub fn decode_text_bytes(bytes: &[u8]) -> (String, &'static str) {
    if let Some(rest) = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]) {
        return (String::from_utf8_lossy(rest).into_owned(), "UTF-8 BOM");
    }
    if let Some(rest) = bytes.strip_prefix(&[0xFF, 0xFE]) {
        let (decoded, _) = UTF_16LE.decode_without_bom_handling(rest);
        return (decoded.into_owned(), "UTF-16 LE");
    }
    if let Some(rest) = bytes.strip_prefix(&[0xFE, 0xFF]) {
        let (decoded, _) = UTF_16BE.decode_without_bom_handling(rest);
        return (decoded.into_owned(), "UTF-16 BE");
    }
    if bytes.len() >= 4 && bytes.len() % 2 == 0 {
        let sample = &bytes[..bytes.len().min(256)];
        let pairs = sample.len() / 2;
        let mut even_zero = 0usize;
        let mut odd_zero = 0usize;
        for chunk in sample.chunks_exact(2) {
            if chunk[0] == 0 {
                even_zero += 1;
            }
            if chunk[1] == 0 {
                odd_zero += 1;
            }
        }
        if odd_zero * 4 >= pairs && even_zero * 8 < pairs {
            let (decoded, _) = UTF_16LE.decode_without_bom_handling(bytes);
            return (decoded.into_owned(), "UTF-16 LE");
        }
        if even_zero * 4 >= pairs && odd_zero * 8 < pairs {
            let (decoded, _) = UTF_16BE.decode_without_bom_handling(bytes);
            return (decoded.into_owned(), "UTF-16 BE");
        }
    }
    if let Ok(text) = from_utf8(bytes) {
        return (text.to_owned(), "UTF-8");
    }
    let (decoded, _) = SHIFT_JIS.decode_without_bom_handling(bytes);
    (decoded.into_owned(), "Shift-JIS")
}
