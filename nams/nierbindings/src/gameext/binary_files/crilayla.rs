//! CRILAYLA compression.
//!
//! The `.cpk` archives are CRI File System archives, and a file inside one may be stored compressed
//! with CRILAYLA, CRI's own scheme. The CRI loader in the engine unpacks such a file when it loads
//! it. A compressed block keeps its first 256 bytes raw at its end and stores the rest as a bit
//! stream of literals and back-references, decoded from the back toward the front. NAMS reads a
//! file straight from the `.cpk` on disk and unpacks it with this module, as described in
//! `cpk_read`.
//!
//! ```text
//!   CRILAYLA │ sizes │ bit stream, decoded from the back ◄── │ 256 raw bytes
//! ```
//!

use crate::gameext::bytes::Reader;

const MAGIC: &[u8; 8] = b"CRILAYLA";
/// The magic and the two sizes a block starts with.
pub const HEADER: usize = 16;
/// How many bytes the unpacked data starts with that the block stores raw.
pub const PREFIX: usize = 0x100;
const MAX_UNCOMPRESSED: usize = 256 * 1024 * 1024;
const VLE_LENS: [u32; 4] = [2, 3, 5, 8];

/// The bit stream runs backwards from the byte before the raw prefix.
struct Bits<'a> {
    data: &'a [u8],
    pos: usize,
    pool: u8,
    left: u32,
}

impl Bits<'_> {
    fn take(&mut self, count: u32) -> Result<u32, String> {
        let mut out = 0u32;
        let mut made = 0;
        while made < count {
            if self.left == 0 {
                let byte = self.data.get(self.pos).ok_or("compressed stream ran out")?;
                self.pool = *byte;
                self.left = 8;
                self.pos = self.pos.wrapping_sub(1);
            }
            let take = self.left.min(count - made);
            out =
                (out << take) | ((u32::from(self.pool) >> (self.left - take)) & ((1 << take) - 1));
            self.left -= take;
            made += take;
        }
        Ok(out)
    }
}

/// True when `data` starts with the 8-byte magic `CRILAYLA` of a compressed block; nothing after the magic is checked.
pub fn is_compressed(data: &[u8]) -> bool {
    data.len() >= MAGIC.len() && &data[..MAGIC.len()] == MAGIC
}

/// Where the block whose first [`HEADER`] bytes are `header` stores the raw [`PREFIX`] bytes.
pub fn prefix_at(header: &[u8]) -> Option<usize> {
    if !is_compressed(header) {
        return None;
    }
    Some(Reader::new(header).u32_at(12)? as usize + HEADER)
}

/// Unpacks one CRILAYLA block: the first `0x100` bytes are stored raw at the
/// end of the block, the rest is decoded back to front.
pub fn decompress(data: &[u8]) -> Result<Vec<u8>, String> {
    if !is_compressed(data) || data.len() < HEADER + PREFIX {
        return Err("not a CRILAYLA block".to_string());
    }
    let r = Reader::new(data);
    let uncompressed = r.u32_at(8).ok_or("no size")? as usize;
    if uncompressed > MAX_UNCOMPRESSED {
        return Err("uncompressed size exceeds limit".to_string());
    }
    let total = uncompressed
        .checked_add(PREFIX)
        .ok_or("uncompressed size overflow")?;
    let prefix_at = prefix_at(data).ok_or("no prefix offset")?;
    let prefix = r
        .bytes_at(prefix_at, PREFIX)
        .ok_or("raw prefix out of range")?;

    let mut out = Vec::new();
    out.try_reserve_exact(total)
        .map_err(|_| "out of memory allocating decompressed buffer".to_string())?;
    out.resize(total, 0);
    out[..PREFIX].copy_from_slice(prefix);
    let mut bits = Bits {
        data,
        pos: data.len() - PREFIX - 1,
        pool: 0,
        left: 0,
    };
    let end = PREFIX + uncompressed - 1;
    let mut written = 0usize;
    while written < uncompressed {
        if bits.take(1)? == 0 {
            out[end - written] = bits.take(8)? as u8;
            written += 1;
            continue;
        }
        let mut src = end - written + bits.take(13)? as usize + 3;
        let mut length = 3usize;
        let mut level = 0;
        while level < VLE_LENS.len() {
            let this = bits.take(VLE_LENS[level])?;
            length += this as usize;
            if this != (1 << VLE_LENS[level]) - 1 {
                break;
            }
            level += 1;
        }
        if level == VLE_LENS.len() {
            loop {
                let this = bits.take(8)?;
                length += this as usize;
                if this != 255 {
                    break;
                }
            }
        }
        for _ in 0..length {
            if written >= uncompressed {
                return Err("back reference runs past the start".to_string());
            }
            let byte = *out.get(src).ok_or("back reference out of range")?;
            out[end - written] = byte;
            src = src.wrapping_sub(1);
            written += 1;
        }
    }
    Ok(out)
}
