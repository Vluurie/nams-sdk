#[derive(Debug, Clone, Copy)]
pub struct WemInfo {
    pub channels: u16,
    pub sample_rate: u32,
    pub num_samples: i32,
}

impl WemInfo {
    /// The length of the sound in milliseconds, its sample count over its sample rate; 0 when the sample rate is 0.
    pub fn duration_ms(&self) -> f64 {
        if self.sample_rate == 0 {
            return 0.0;
        }
        self.num_samples as f64 / self.sample_rate as f64 * 1000.0
    }
}

fn u16le(b: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes(b.get(at..at + 2)?.try_into().ok()?))
}

fn u32le(b: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(b.get(at..at + 4)?.try_into().ok()?))
}

/// Reads the `fmt ` chunk of a Wwise `.wem` (a RIFF/WAVE container).
pub fn parse_wem(bytes: &[u8]) -> Option<WemInfo> {
    if bytes.get(0..4)? != b"RIFF" || bytes.get(8..12)? != b"WAVE" {
        return None;
    }

    let mut at = 12usize;
    while at + 8 <= bytes.len() {
        let tag = bytes.get(at..at + 4)?;
        let size = u32le(bytes, at + 4)? as usize;
        let body = at + 8;
        if tag == b"fmt " {
            let f = bytes.get(body..body + size)?;
            return Some(WemInfo {
                channels: u16le(f, 2)?,
                sample_rate: u32le(f, 4)?,
                num_samples: u32le(f, 24)? as i32,
            });
        }
        at = body + size + (size & 1);
    }
    None
}

/// The format tag of a `.wem`'s `fmt ` chunk: 0xFFFF Vorbis, 0x0002 ADPCM, 0xFFFE PCM.
pub fn wem_format_tag(bytes: &[u8]) -> Option<u16> {
    if bytes.get(0..4)? != b"RIFF" || bytes.get(8..12)? != b"WAVE" {
        return None;
    }
    let mut at = 12usize;
    while at.checked_add(8)? <= bytes.len() {
        let size = u32le(bytes, at + 4)? as usize;
        if bytes.get(at..at + 4)? == b"fmt " {
            return u16le(bytes, at + 8);
        }
        at = at.checked_add(8)?.checked_add(size)?.checked_add(size & 1)?;
    }
    None
}
