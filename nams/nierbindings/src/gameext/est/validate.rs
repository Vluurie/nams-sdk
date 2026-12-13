pub const EST_MAGIC: &[u8; 4] = b"EFF\0";
const EST_MAX_RECORDS: usize = 4096;
const EST_MAX_TYPES: usize = 64;
const EST_REQUIRED_TYPES: [&[u8; 4]; 3] = [b"PART", b"EMIF", b"TEX "];

fn u32_le(bytes: &[u8], at: usize) -> Option<u32> {
    let s = bytes.get(at..at + 4)?;
    Some(u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}

fn f32_le(bytes: &[u8], at: usize) -> Option<f32> {
    let s = bytes.get(at..at + 4)?;
    Some(f32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}

/// Checks an effect file: the `EFF\0` magic, at most 4096 records and 64 slots each, a filled `PART`, `EMIF` and `TEX ` entry somewhere in the file, and the position of every `MOVE` entry inside the bytes; the number of `MOVE` entries of 16 bytes or more, or the reason as `Err`.
pub fn validate_est(bytes: &[u8]) -> Result<usize, String> {
    if bytes.len() < 28 || &bytes[0..4] != EST_MAGIC {
        return Err("not an effect file (missing EFF magic)".to_string());
    }
    let present = est_record_types(bytes)?;
    for want in EST_REQUIRED_TYPES {
        if !present.iter().any(|id| id == want) {
            let name = String::from_utf8_lossy(want).trim_end().to_string();
            return Err(format!(
                "no {name} record — this is not a playable effect and would crash on emit"
            ));
        }
    }
    est_move_offsets(bytes).map(|offsets| offsets.len())
}

fn est_record_types(bytes: &[u8]) -> Result<Vec<[u8; 4]>, String> {
    let record_count = u32_le(bytes, 4).ok_or("truncated header")? as usize;
    let types_at = u32_le(bytes, 12).ok_or("truncated header")? as usize;
    let type_number = u32_le(bytes, 24).ok_or("truncated header")? as usize;
    if record_count > EST_MAX_RECORDS || type_number > EST_MAX_TYPES {
        return Err("implausible effect header".to_string());
    }
    let mut out = Vec::new();
    for i in 0..record_count {
        for j in 0..type_number {
            let t = types_at + (i * type_number + j) * 16;
            let id = bytes.get(t + 4..t + 8).ok_or("truncated type table")?;
            let size = u32_le(bytes, t + 8).ok_or("truncated type table")?;
            if size == 0 {
                continue;
            }
            let mut tag = [0u8; 4];
            tag.copy_from_slice(id);
            if !out.contains(&tag) {
                out.push(tag);
            }
        }
    }
    Ok(out)
}

/// Where the three position floats after the flag start in every `MOVE` entry of 16 bytes or more, record by record; `Err` when the header is cut short, names more than 4096 records or 64 slots, or a table or a `MOVE` position reaches past the end.
pub fn est_move_offsets(bytes: &[u8]) -> Result<Vec<usize>, String> {
    let record_count = u32_le(bytes, 4).ok_or("truncated header")? as usize;
    let offsets_at = u32_le(bytes, 8).ok_or("truncated header")? as usize;
    let types_at = u32_le(bytes, 12).ok_or("truncated header")? as usize;
    let type_number = u32_le(bytes, 24).ok_or("truncated header")? as usize;
    if record_count > EST_MAX_RECORDS || type_number > EST_MAX_TYPES {
        return Err("implausible effect header".to_string());
    }
    let mut out = Vec::new();
    for i in 0..record_count {
        let rec_off = u32_le(bytes, offsets_at + i * 4).ok_or("truncated record offsets")? as usize;
        for j in 0..type_number {
            let t = types_at + (i * type_number + j) * 16;
            let id = bytes.get(t + 4..t + 8).ok_or("truncated type table")?;
            if id != b"MOVE" {
                continue;
            }
            let size = u32_le(bytes, t + 8).ok_or("truncated type table")?;
            let rel = u32_le(bytes, t + 12).ok_or("truncated type table")? as usize;
            if size < 16 {
                continue;
            }
            let at = rec_off + rel + 4;
            if f32_le(bytes, at + 8).is_none() {
                return Err("truncated MOVE record".to_string());
            }
            out.push(at);
        }
    }
    Ok(out)
}
