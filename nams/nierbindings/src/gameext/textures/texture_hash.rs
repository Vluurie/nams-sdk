//! Special K texture checksum: the crc32c over a texture's top mip that texture injection keys
//! replacement files by. Must stay bit-identical to the injection hasher, otherwise a
//! hash reported here would name a file the injection never looks for.
use std::ffi::c_void;
use std::slice::from_raw_parts;

const CRC32C_TABLE: [u32; 256] = {
    let mut table = [0u32; 256];
    let mut i = 0;
    while i < 256 {
        let mut c = i as u32;
        let mut k = 0;
        while k < 8 {
            c = if c & 1 != 0 {
                0x82F6_3B78 ^ (c >> 1)
            } else {
                c >> 1
            };
            k += 1;
        }
        table[i] = c;
        i += 1;
    }
    table
};

fn crc32c(data: &[u8]) -> u32 {
    crc32c_append(0, data)
}

fn crc32c_append(prev: u32, data: &[u8]) -> u32 {
    let mut crc = !prev;
    for &byte in data {
        crc = CRC32C_TABLE[((crc ^ byte as u32) & 0xff) as usize] ^ (crc >> 8);
    }
    !crc
}

/// The Special K checksum of the mip held in `data`, the same value [`special_k`] computes from a pointer; `None` when `data` is shorter than the mip or a size overflows.
pub fn special_k_bytes(
    data: &[u8],
    width: u32,
    height: u32,
    row_pitch: u32,
    format: u32,
) -> Option<u32> {
    let (stride, rows, packed_rows) = if is_block_compressed(format) {
        let block_size = if is_bc1_or_bc4(format) { 8u32 } else { 16u32 };
        (
            width.div_ceil(4).checked_mul(block_size)?,
            height.div_ceil(4),
            height / 4 + height % 4,
        )
    } else {
        (width.checked_mul(bytes_per_pixel(format))?, height, height)
    };
    if stride == row_pitch {
        let len = usize::try_from(stride.checked_mul(packed_rows)?).ok()?;
        return Some(crc32c(data.get(..len)?));
    }
    let mut checksum = 0;
    for row in 0..rows {
        let start = usize::try_from(row.checked_mul(row_pitch)?).ok()?;
        let end = start.checked_add(stride as usize)?;
        checksum = crc32c_append(checksum, data.get(start..end)?);
    }
    Some(checksum)
}

/// Checksum of the mip at `data`. `row_pitch` is the mapped pitch, which is padded for a staging
/// copy, so the rows are walked one at a time whenever it differs from the packed stride.
///
/// # Safety
/// `data` must be readable for the full mip described by the other arguments.
pub unsafe fn special_k(
    data: *const c_void,
    width: u32,
    height: u32,
    row_pitch: u32,
    format: u32,
) -> u32 {
    if data.is_null() {
        return 0;
    }
    let data_ptr = data as *const u8;
    let mut checksum: u32 = 0;

    if is_block_compressed(format) {
        let block_size = if is_bc1_or_bc4(format) { 8u32 } else { 16u32 };
        let stride = width.div_ceil(4) * block_size;
        if stride == row_pitch {
            let lod_size = stride * (height / 4 + height % 4);
            // SAFETY: caller guarantees `data` holds the full mip.
            let slice = unsafe { from_raw_parts(data_ptr, lod_size as usize) };
            checksum = crc32c(slice);
        } else {
            let mut ptr = data_ptr;
            let mut row = 0u32;
            while row < height {
                // SAFETY: caller guarantees `data` holds every padded block row.
                let slice = unsafe { from_raw_parts(ptr, stride as usize) };
                checksum = crc32c_append(checksum, slice);
                // SAFETY: advancing by `row_pitch` stays within the caller's mip buffer.
                ptr = unsafe { ptr.add(row_pitch as usize) };
                row += 4;
            }
        }
    } else {
        let scanlength = bytes_per_pixel(format) * width;
        if scanlength == row_pitch {
            let lod_size = scanlength * height;
            // SAFETY: caller guarantees `data` holds the full mip.
            let slice = unsafe { from_raw_parts(data_ptr, lod_size as usize) };
            checksum = crc32c(slice);
        } else {
            let mut ptr = data_ptr;
            for _ in 0..height {
                // SAFETY: caller guarantees `data` holds every padded pixel row.
                let slice = unsafe { from_raw_parts(ptr, scanlength as usize) };
                checksum = crc32c_append(checksum, slice);
                // SAFETY: advancing by `row_pitch` stays within the caller's mip buffer.
                ptr = unsafe { ptr.add(row_pitch as usize) };
            }
        }
    }

    checksum
}

fn is_block_compressed(format: u32) -> bool {
    matches!(format, 70..=84 | 94..=99)
}

fn is_bc1_or_bc4(format: u32) -> bool {
    matches!(format, 70 | 71 | 72 | 79 | 80 | 81)
}

fn bytes_per_pixel(format: u32) -> u32 {
    match format {
        2 | 3 => 16,
        6..=8 => 12,
        10..=20 => 8,
        28..=48 => 4,
        87..=91 => 4,
        49..=60 => 2,
        61..=65 => 1,
        _ => 4,
    }
}

#[cfg(test)]
mod tests {
    use super::{crc32c, crc32c_append, special_k, special_k_bytes};

    #[test]
    fn crc32c_matches_rfc3720() {
        assert_eq!(crc32c(b"123456789"), 0xe306_9283);
        assert_eq!(crc32c_append(crc32c(b"1234"), b"56789"), 0xe306_9283);
    }

    #[test]
    fn checked_hash_matches_existing_tight_and_padded_mips() {
        for (width, height, pitch, format, len) in [
            (8, 8, 16, 71, 32),
            (8, 8, 32, 71, 64),
            (7, 7, 28, 28, 196),
            (7, 7, 36, 28, 252),
            (1, 1, 8, 71, 8),
        ] {
            let bytes: Vec<_> = (0..len).map(|index| (index * 17) as u8).collect();
            let expected =
                unsafe { special_k(bytes.as_ptr().cast(), width, height, pitch, format) };
            assert_eq!(
                special_k_bytes(&bytes, width, height, pitch, format),
                Some(expected)
            );
        }
    }

    #[test]
    fn checked_hash_rejects_incomplete_and_overflowing_mips() {
        assert_eq!(special_k_bytes(&[0; 31], 8, 8, 16, 71), None);
        assert_eq!(special_k_bytes(&[0; 32], 8, 6, 16, 71), None);
        assert_eq!(special_k_bytes(&[0; 16], u32::MAX, 1, 16, 28), None);
        assert_eq!(special_k_bytes(&[0; 31], 4, 2, 16, 28), None);
    }
}
