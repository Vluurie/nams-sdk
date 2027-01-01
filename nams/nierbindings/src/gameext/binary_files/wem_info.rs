//! Binary `.wem` RIFF/WAVE header, waveform envelope, and PCM conversion helpers.
#![forbid(unsafe_code)]
#![deny(
    clippy::indexing_slicing,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::arithmetic_side_effects,
    clippy::unwrap_in_result,
    clippy::get_unwrap
)]

use crate::gameext::bytes::Reader;

const MAX_WAVEFORM_BINS: usize = 4096;
const VORBIS_FIRST_PACKET_OFFSET_AT: usize = 44;
const VORBIS_SILENCE_THRESHOLD: f32 = 10.0;
const RIFF_MAGIC: [u8; 4] = *b"RIFF";
const WAVE_MAGIC: [u8; 4] = *b"WAVE";
const WWISE_PCM_FMT_SIZE: u32 = 24;
const STANDARD_PCM_FMT_SIZE: u32 = 16;
const JUNK_ALIGN_SIZE: u32 = 4;
const VORBIS_FMT_SIZE: usize = 66;
const VORBIS_SEEK_TABLE_SIZE_AT: usize = 40;
const VORBIS_DECODER_SIZE_AT: usize = 56;
const MAX_VORBIS_DECODER_SIZE: u32 = 16 * 1024 * 1024;

/// Metadata decoded from a `.wem` RIFF `fmt ` chunk.
#[derive(Debug, Clone, Copy)]
pub struct WemInfo {
    pub channels: u16,
    pub sample_rate: u32,
    pub num_samples: i32,
}

impl WemInfo {
    /// Length of the sound in milliseconds; `0.0` when sample rate is zero.
    pub fn duration_ms(&self) -> f64 {
        if self.sample_rate == 0 {
            return 0.0;
        }
        self.num_samples as f64 / self.sample_rate as f64 * 1000.0
    }
}

const fn find_riff_chunk<'a>(bytes: &'a [u8], wanted: &[u8; 4]) -> Option<&'a [u8]> {
    let r = Reader::new(bytes);
    match (r.array_at::<4>(0), r.array_at::<4>(8)) {
        (Some(RIFF_MAGIC), Some(WAVE_MAGIC)) => {}
        _ => return None,
    }
    let mut at = 12usize;
    while let Some(body) = at.checked_add(8) {
        if body > bytes.len() {
            break;
        }
        let Some(tag) = r.array_at::<4>(at) else {
            break;
        };
        let Some(size_at) = at.checked_add(4) else {
            break;
        };
        let Some(size_u32) = r.u32_at(size_at) else {
            break;
        };
        let size = size_u32 as usize;
        let [a, b, c, d] = tag;
        let [wa, wb, wc, wd] = *wanted;
        if a == wa && b == wb && c == wc && d == wd {
            return r.bytes_at(body, size);
        }
        let Some(end) = body.checked_add(size) else {
            break;
        };
        let Some(next) = end.checked_add(size & 1) else {
            break;
        };
        if next <= at {
            break;
        }
        at = next;
    }
    None
}

/// Reads the `fmt ` chunk of a Wwise `.wem` container.
pub const fn parse_wem(bytes: &[u8]) -> Option<WemInfo> {
    let Some(fmt) = find_riff_chunk(bytes, b"fmt ") else {
        return None;
    };
    let r = Reader::new(fmt);
    let (Some(tag), Some(channels), Some(sample_rate), Some(block_align)) =
        (r.u16_at(0), r.u16_at(2), r.u32_at(4), r.u16_at(12))
    else {
        return None;
    };
    let is_pcm = tag == 0x0001 || tag == 0xFFFE;
    let num_samples = if !is_pcm {
        let Some(samples) = r.u32_at(24) else {
            return None;
        };
        samples as i32
    } else if let Some(data) = find_riff_chunk(bytes, b"data") {
        let ba = block_align as usize;
        if ba == 0 {
            return None;
        }
        let Some(frames) = data.len().checked_div(ba) else {
            return None;
        };
        frames as i32
    } else {
        return None;
    };
    Some(WemInfo {
        channels,
        sample_rate,
        num_samples,
    })
}

/// Reads the format tag from a `.wem` `fmt ` chunk (`0xFFFF` Vorbis, `0x0002` ADPCM, `0xFFFE`/`0x0001` PCM).
pub const fn wem_format_tag(bytes: &[u8]) -> Option<u16> {
    let Some(fmt) = find_riff_chunk(bytes, b"fmt ") else {
        return None;
    };
    Reader::new(fmt).u16_at(0)
}

/// Checks that a `.wem` can be handed to the sound engine, and says what is wrong if it cannot.
///
/// The decoder takes the sizes it allocates from the Vorbis header without checking them, so a
/// file that is cut off inside the header can crash the audio thread.
pub fn check_playable_wem(bytes: &[u8]) -> Result<WemInfo, &'static str> {
    let info = parse_wem(bytes).ok_or("not a valid wem")?;
    if wem_format_tag(bytes) != Some(0xFFFF) {
        return Ok(info);
    }
    let fmt = find_riff_chunk(bytes, b"fmt ").ok_or("missing fmt chunk")?;
    if fmt.len() < VORBIS_FMT_SIZE {
        return Err("the Vorbis header is cut off");
    }
    let header = Reader::new(fmt);
    let first_packet = header
        .u32_at(VORBIS_FIRST_PACKET_OFFSET_AT)
        .ok_or("the Vorbis header is cut off")?;
    let seek_table = header
        .u32_at(VORBIS_SEEK_TABLE_SIZE_AT)
        .ok_or("the Vorbis header is cut off")?;
    let decoder = header
        .u32_at(VORBIS_DECODER_SIZE_AT)
        .ok_or("the Vorbis header is cut off")?;
    if seek_table as usize > bytes.len() || first_packet as usize > bytes.len() {
        return Err("the Vorbis header points past the end of the file");
    }
    if decoder > MAX_VORBIS_DECODER_SIZE {
        return Err("the Vorbis header asks for an impossible amount of memory");
    }
    Ok(info)
}

const fn default_channel_mask(channels: u16) -> u32 {
    match channels {
        1 => 0x0000_0004,
        2 => 0x0000_0003,
        4 => 0x0000_0033,
        6 => 0x0000_003F,
        8 => 0x0000_063F,
        n => match 1u32.checked_shl(n as u32) {
            Some(v) => v.wrapping_sub(1),
            None => 0x0000_0003,
        },
    }
}

fn convert_samples_to_i16_le(
    data: &[u8],
    is_float: bool,
    bits_per_sample: u16,
) -> Result<Vec<u8>, &'static str> {
    if is_float {
        if bits_per_sample != 32 {
            return Err("only 32-bit IEEE float WAV is supported");
        }
        let count = data.len().checked_div(4).unwrap_or(0);
        let out_len = count.checked_mul(2).ok_or("audio buffer too large")?;
        let mut out = Vec::with_capacity(out_len);
        let reader = Reader::new(data);
        let mut off = 0usize;
        while let Some(sample) = reader.f32_at(off) {
            let clamped = if sample.is_finite() {
                sample.clamp(-1.0, 1.0)
            } else {
                0.0
            };
            let scaled = (clamped * 32767.0).round() as i16;
            out.extend_from_slice(&scaled.to_le_bytes());
            let Some(next) = off.checked_add(4) else {
                break;
            };
            off = next;
        }
        return Ok(out);
    }

    match bits_per_sample {
        16 => {
            let aligned = data
                .len()
                .checked_div(2)
                .and_then(|n| n.checked_mul(2))
                .unwrap_or(0);
            Ok(data.get(..aligned).unwrap_or(&[]).to_vec())
        }
        8 => {
            let out_len = data.len().checked_mul(2).ok_or("audio buffer too large")?;
            let mut out = Vec::with_capacity(out_len);
            for &b in data {
                let s = (i16::from(b).wrapping_sub(128)).wrapping_shl(8);
                out.extend_from_slice(&s.to_le_bytes());
            }
            Ok(out)
        }
        24 => {
            let count = data.len().checked_div(3).unwrap_or(0);
            let out_len = count.checked_mul(2).ok_or("audio buffer too large")?;
            let mut out = Vec::with_capacity(out_len);
            let reader = Reader::new(data);
            let mut off = 0usize;
            while let Some(triple) = reader.array_at::<3>(off) {
                let [_, mid, hi] = triple;
                out.push(mid);
                out.push(hi);
                let Some(next) = off.checked_add(3) else {
                    break;
                };
                off = next;
            }
            Ok(out)
        }
        32 => {
            let count = data.len().checked_div(4).unwrap_or(0);
            let out_len = count.checked_mul(2).ok_or("audio buffer too large")?;
            let mut out = Vec::with_capacity(out_len);
            let reader = Reader::new(data);
            let mut off = 0usize;
            while let Some(sample) = reader.i32_at(off) {
                let scaled = (sample >> 16) as i16;
                out.extend_from_slice(&scaled.to_le_bytes());
                let Some(next) = off.checked_add(4) else {
                    break;
                };
                off = next;
            }
            Ok(out)
        }
        _ => Err("unsupported PCM bit depth"),
    }
}

/// Wraps interleaved 16-bit signed little-endian PCM bytes in a standard RIFF `.wav` container.
pub fn encode_pcm_wav(channels: u16, sample_rate: u32, pcm_i16_le: &[u8]) -> Option<Vec<u8>> {
    if channels == 0 || sample_rate == 0 {
        return None;
    }
    let block_align = channels.checked_mul(2)?;
    let avg_bytes_per_sec = sample_rate.checked_mul(u32::from(block_align))?;
    let data_len = u32::try_from(pcm_i16_le.len()).ok()?;
    let pad = pcm_i16_le.len() & 1;
    let riff_body = 4u32
        .checked_add(8)?
        .checked_add(STANDARD_PCM_FMT_SIZE)?
        .checked_add(8)?
        .checked_add(data_len)?
        .checked_add(pad as u32)?;
    let total = usize::try_from(riff_body).ok()?.checked_add(8)?;

    let mut out = Vec::with_capacity(total);
    out.extend_from_slice(&RIFF_MAGIC);
    out.extend_from_slice(&riff_body.to_le_bytes());
    out.extend_from_slice(&WAVE_MAGIC);
    out.extend_from_slice(b"fmt ");
    out.extend_from_slice(&STANDARD_PCM_FMT_SIZE.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&channels.to_le_bytes());
    out.extend_from_slice(&sample_rate.to_le_bytes());
    out.extend_from_slice(&avg_bytes_per_sec.to_le_bytes());
    out.extend_from_slice(&block_align.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_len.to_le_bytes());
    out.extend_from_slice(pcm_i16_le);
    if pad == 1 {
        out.push(0);
    }
    Some(out)
}

/// Converts a PCM `.wem` (`0x0001` or `0xFFFE`) buffer into a standard 16-bit PCM `.wav`.
pub fn pcm_wem_to_wav(wem_bytes: &[u8]) -> Result<Vec<u8>, &'static str> {
    let fmt = find_riff_chunk(wem_bytes, b"fmt ").ok_or("missing RIFF fmt chunk")?;
    let data = find_riff_chunk(wem_bytes, b"data").ok_or("missing RIFF data chunk")?;
    let r = Reader::new(fmt);
    let tag = r.u16_at(0).ok_or("truncated fmt chunk")?;
    if tag != 0x0001 && tag != 0xFFFE {
        return Err("not a PCM WEM");
    }
    let channels = r.u16_at(2).ok_or("truncated fmt chunk")?;
    let sample_rate = r.u32_at(4).ok_or("truncated fmt chunk")?;
    let bits_per_sample = r.u16_at(14).ok_or("truncated fmt chunk")?;
    let is_float = tag == 0xFFFE && fmt.len() >= 26 && r.u16_at(24) == Some(3);
    let pcm_i16 = convert_samples_to_i16_le(data, is_float, bits_per_sample)?;
    encode_pcm_wav(channels, sample_rate, &pcm_i16).ok_or("invalid PCM parameters")
}

/// Converts a standard PCM or IEEE float `.wav` buffer into a Wwise 16-bit PCM `.wem` (`0xFFFE`).
pub fn wav_to_pcm_wem(wav_bytes: &[u8]) -> Result<Vec<u8>, &'static str> {
    let fmt = find_riff_chunk(wav_bytes, b"fmt ").ok_or("missing RIFF fmt chunk")?;
    let data = find_riff_chunk(wav_bytes, b"data").ok_or("missing RIFF data chunk")?;
    let r = Reader::new(fmt);
    let tag = r.u16_at(0).ok_or("truncated fmt chunk")?;
    let channels = r.u16_at(2).ok_or("truncated fmt chunk")?;
    let sample_rate = r.u32_at(4).ok_or("truncated fmt chunk")?;
    let bits_per_sample = r.u16_at(14).ok_or("truncated fmt chunk")?;
    if channels == 0 || sample_rate == 0 {
        return Err("invalid WAV channel count or sample rate");
    }
    let (is_float, channel_mask) = match tag {
        0x0001 => (false, default_channel_mask(channels)),
        0x0003 => (true, default_channel_mask(channels)),
        0xFFFE => {
            let mask = r
                .u32_at(20)
                .filter(|&m| m != 0)
                .unwrap_or_else(|| default_channel_mask(channels));
            let sub_tag = if fmt.len() >= 26 {
                r.u16_at(24).unwrap_or(1)
            } else {
                1
            };
            match sub_tag {
                1 => (false, mask),
                3 => (true, mask),
                _ => return Err("unsupported WAVEFORMATEXTENSIBLE subformat"),
            }
        }
        _ => return Err("unsupported WAV format tag (expected PCM or IEEE float)"),
    };

    let pcm_i16 = convert_samples_to_i16_le(data, is_float, bits_per_sample)?;
    let block_align = channels.checked_mul(2).ok_or("channel count overflow")?;
    let avg_bytes_per_sec = sample_rate
        .checked_mul(u32::from(block_align))
        .ok_or("sample rate overflow")?;
    let data_len = u32::try_from(pcm_i16.len()).map_err(|_| "WAV data exceeds 4 GiB")?;
    let pad = pcm_i16.len() & 1;
    let riff_body = 4u32
        .checked_add(8)
        .and_then(|n| n.checked_add(WWISE_PCM_FMT_SIZE))
        .and_then(|n| n.checked_add(8))
        .and_then(|n| n.checked_add(JUNK_ALIGN_SIZE))
        .and_then(|n| n.checked_add(8))
        .and_then(|n| n.checked_add(data_len))
        .and_then(|n| n.checked_add(pad as u32))
        .ok_or("WEM size overflow")?;
    let total = usize::try_from(riff_body)
        .ok()
        .and_then(|n| n.checked_add(8))
        .ok_or("WEM size overflow")?;

    let mut out = Vec::with_capacity(total);
    out.extend_from_slice(&RIFF_MAGIC);
    out.extend_from_slice(&riff_body.to_le_bytes());
    out.extend_from_slice(&WAVE_MAGIC);
    out.extend_from_slice(b"fmt ");
    out.extend_from_slice(&WWISE_PCM_FMT_SIZE.to_le_bytes());
    out.extend_from_slice(&0xFFFEu16.to_le_bytes());
    out.extend_from_slice(&channels.to_le_bytes());
    out.extend_from_slice(&sample_rate.to_le_bytes());
    out.extend_from_slice(&avg_bytes_per_sec.to_le_bytes());
    out.extend_from_slice(&block_align.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(&6u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(&channel_mask.to_le_bytes());
    out.extend_from_slice(b"JUNK");
    out.extend_from_slice(&JUNK_ALIGN_SIZE.to_le_bytes());
    out.extend_from_slice(&[0u8; 4]);
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_len.to_le_bytes());
    out.extend_from_slice(&pcm_i16);
    if pad == 1 {
        out.push(0);
    }
    Ok(out)
}

fn pcm_waveform_peaks(
    data: &[u8],
    channels: u16,
    bits_per_sample: u16,
    bins: usize,
) -> Option<Vec<f32>> {
    let bytes_per_sample: usize = match bits_per_sample {
        8 => 1,
        16 => 2,
        _ => return None,
    };
    let ch = usize::from(channels.max(1));
    let frame_bytes = bytes_per_sample.checked_mul(ch)?;
    let total_frames = data.len().checked_div(frame_bytes)?;
    if total_frames == 0 {
        return None;
    }
    let reader = Reader::new(data);
    let mut peaks = vec![0.0f32; bins];
    for (bin_idx, slot) in peaks.iter_mut().enumerate() {
        let start_frame = bin_idx.checked_mul(total_frames)?.checked_div(bins)?;
        let next_bin = bin_idx.checked_add(1)?;
        let end_frame = next_bin
            .checked_mul(total_frames)?
            .checked_div(bins)?
            .max(start_frame.saturating_add(1))
            .min(total_frames);
        let span = end_frame.saturating_sub(start_frame);
        let stride = span.checked_div(64).unwrap_or(0).max(1);
        let mut peak = 0.0f32;
        let mut frame = start_frame;
        while frame < end_frame {
            let Some(frame_off) = frame.checked_mul(frame_bytes) else {
                break;
            };
            let mut ch_idx = 0usize;
            while ch_idx < ch {
                let Some(sample_off) = ch_idx
                    .checked_mul(bytes_per_sample)
                    .and_then(|o| frame_off.checked_add(o))
                else {
                    break;
                };
                let amp = if bytes_per_sample == 2 {
                    reader
                        .i16_at(sample_off)
                        .map(|s| (f32::from(s) / 32768.0).abs())
                        .unwrap_or(0.0)
                } else {
                    reader
                        .u8_at(sample_off)
                        .map(|s| ((f32::from(s) - 128.0) / 128.0).abs())
                        .unwrap_or(0.0)
                };
                if amp > peak {
                    peak = amp;
                }
                ch_idx = ch_idx.saturating_add(1);
            }
            frame = frame.saturating_add(stride);
        }
        *slot = peak.clamp(0.0, 1.0);
    }
    Some(peaks)
}

fn vorbis_packet_envelope(fmt: &[u8], data: &[u8], bins: usize) -> Option<Vec<f32>> {
    let first_pkt = Reader::new(fmt).u32_at(VORBIS_FIRST_PACKET_OFFSET_AT)? as usize;
    if first_pkt >= data.len() {
        return None;
    }
    let reader = Reader::new(data);
    let mut pos = first_pkt;
    let mut packet_count = 0usize;
    while let Some(header_end) = pos.checked_add(2) {
        if header_end > data.len() {
            break;
        }
        let Some(pkt_len) = reader.u16_at(pos) else {
            break;
        };
        if pkt_len == 0 {
            break;
        }
        let Some(next) = header_end.checked_add(usize::from(pkt_len)) else {
            break;
        };
        if next > data.len() {
            break;
        }
        packet_count = packet_count.saturating_add(1);
        pos = next;
    }
    if packet_count == 0 {
        return None;
    }

    let mut sums = vec![0.0f32; bins];
    let mut counts = vec![0u32; bins];
    let mut maxes = vec![0.0f32; bins];
    pos = first_pkt;
    let mut pkt_idx = 0usize;
    while pkt_idx < packet_count {
        let Some(header_end) = pos.checked_add(2) else {
            break;
        };
        let Some(pkt_len) = reader.u16_at(pos) else {
            break;
        };
        let Some(next) = header_end.checked_add(usize::from(pkt_len)) else {
            break;
        };
        let bin = pkt_idx
            .checked_mul(bins)
            .and_then(|n| n.checked_div(packet_count))
            .unwrap_or(0)
            .min(bins.saturating_sub(1));
        let energy = (f32::from(pkt_len) - VORBIS_SILENCE_THRESHOLD).max(0.0);
        if let Some(sum) = sums.get_mut(bin) {
            *sum += energy;
        }
        if let Some(cnt) = counts.get_mut(bin) {
            *cnt = cnt.saturating_add(1);
        }
        if let Some(mx) = maxes.get_mut(bin) {
            if energy > *mx {
                *mx = energy;
            }
        }
        pkt_idx = pkt_idx.saturating_add(1);
        pos = next;
    }

    let mut raw = vec![0.0f32; bins];
    let mut global_max = 0.0f32;
    for i in 0..bins {
        let cnt = counts.get(i).copied().unwrap_or(0);
        let avg = if cnt > 0 {
            sums.get(i).copied().unwrap_or(0.0) / (cnt as f32)
        } else {
            0.0
        };
        let mx = maxes.get(i).copied().unwrap_or(0.0);
        let blended = avg * 0.65 + mx * 0.35;
        if let Some(dst) = raw.get_mut(i) {
            *dst = blended;
        }
        if blended > global_max {
            global_max = blended;
        }
    }

    if global_max > 0.0 {
        for v in &mut raw {
            *v = (*v / global_max).clamp(0.0, 1.0);
        }
    }
    Some(raw)
}

/// Computes `bins` normalized (`0.0..=1.0`) waveform peaks from a PCM or Wwise Vorbis `.wem` buffer.
pub fn wem_waveform_peaks(bytes: &[u8], bins: usize) -> Option<Vec<f32>> {
    if bins == 0 {
        return None;
    }
    let clamped_bins = bins.min(MAX_WAVEFORM_BINS);
    let fmt = find_riff_chunk(bytes, b"fmt ")?;
    let data = find_riff_chunk(bytes, b"data")?;
    let fmt_r = Reader::new(fmt);
    let tag = fmt_r.u16_at(0)?;
    match tag {
        0x0001 | 0xFFFE => {
            let channels = fmt_r.u16_at(2)?;
            let bits = fmt_r.u16_at(14)?;
            pcm_waveform_peaks(data, channels, bits, clamped_bins)
        }
        0xFFFF => vorbis_packet_envelope(fmt, data, clamped_bins),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vorbis(fmt_len: usize, fields: &[(usize, u32)], data_len: usize) -> Vec<u8> {
        let mut fmt = vec![0u8; fmt_len];
        let mut put = |at: usize, bytes: &[u8]| {
            for (slot, byte) in fmt.iter_mut().skip(at).zip(bytes) {
                *slot = *byte;
            }
        };
        put(0, &0xFFFFu16.to_le_bytes());
        put(2, &2u16.to_le_bytes());
        put(4, &48000u32.to_le_bytes());
        put(24, &296_873u32.to_le_bytes());
        for (at, value) in fields {
            put(*at, &value.to_le_bytes());
        }
        let mut out = b"RIFF\0\0\0\0WAVEfmt ".to_vec();
        out.extend_from_slice(&(fmt_len as u32).to_le_bytes());
        out.extend_from_slice(&fmt);
        out.extend_from_slice(b"data");
        out.extend_from_slice(&(data_len as u32).to_le_bytes());
        out.resize(out.len().saturating_add(data_len), 0);
        out
    }

    fn check(bytes: &[u8]) -> Result<i32, &'static str> {
        check_playable_wem(bytes).map(|info| info.num_samples)
    }

    #[test]
    fn a_complete_vorbis_header_is_playable() {
        let fields = [
            (VORBIS_SEEK_TABLE_SIZE_AT, 16),
            (VORBIS_FIRST_PACKET_OFFSET_AT, 48),
            (VORBIS_DECODER_SIZE_AT, 40_000),
        ];
        assert_eq!(check(&vorbis(VORBIS_FMT_SIZE, &fields, 64)), Ok(296_873));
    }

    #[test]
    fn a_cut_off_vorbis_header_is_refused() {
        for len in [28, 40, 44, 60, VORBIS_FMT_SIZE - 1] {
            let bytes = vorbis(len, &[], 64);
            assert!(parse_wem(&bytes).is_some(), "header of {len} bytes");
            assert_eq!(check(&bytes), Err("the Vorbis header is cut off"));
        }
    }

    #[test]
    fn sizes_the_file_cannot_hold_are_refused() {
        for at in [
            VORBIS_SEEK_TABLE_SIZE_AT,
            VORBIS_FIRST_PACKET_OFFSET_AT,
            VORBIS_DECODER_SIZE_AT,
        ] {
            let bytes = vorbis(VORBIS_FMT_SIZE, &[(at, 0xFC00_0000)], 64);
            assert!(check(&bytes).is_err(), "field at {at}");
        }
    }

    #[test]
    fn a_pcm_file_is_playable() {
        let wav = encode_pcm_wav(1, 48000, &[0; 64]).unwrap_or_default();
        let wem = wav_to_pcm_wem(&wav).unwrap_or_default();
        assert_eq!(check(&wem), Ok(32));
    }
}
