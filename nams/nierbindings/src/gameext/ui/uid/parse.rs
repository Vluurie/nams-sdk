use crate::gameext::bytes::Reader;
use super::layer::kind_of;
use super::{
    ANIM_SIZE, Channel, ENTRY_SIZE, ENTRY2_SIZE, EXTENSION_BYTES, HEADER_SIZE, KEY_SIZE, Key,
    LAYER_REFS, MAX_LAYERS, OFFSET_BLOB, OFFSET_EXT, OFFSET_EXT_TYPE, OFFSET_TEXTURE_SWAP,
    OFFSET_TRACK_COUNT, OFFSET_TRACKS, OFFSET_TYPE, TRACK_HEADER_SIZE, Track, UidAnimation,
    UidError, UidExtension, UidFile, UidLayer, file_blob_size,
};

struct RawLayer {
    entry: [u8; ENTRY_SIZE],
    blob_at: usize,
    track_count: usize,
    tracks_at: usize,
    extension_type: u32,
    extension_at: usize,
}

fn bad(at: usize) -> UidError {
    UidError::BadOffset { at }
}

/// `count` items of `size` bytes at `at`, checked to lie inside the file.
fn span(reader: &Reader<'_>, at: usize, count: usize, size: usize) -> Result<(), UidError> {
    let len = count.checked_mul(size).ok_or(bad(at))?;
    reader.bytes_at(at, len).map(drop).ok_or(bad(at))
}

impl UidFile {
    /// Reads a `.uid`.
    pub fn open(bytes: &[u8]) -> Result<Self, UidError> {
        if bytes.len() < HEADER_SIZE {
            return Err(UidError::TooShort);
        }
        let reader = Reader::new(bytes);
        let header = |at: usize| reader.u32_at(at).ok_or(UidError::TooShort);
        let layer_count = header(0x00)? as usize;
        let animation_count = header(0x08)? as usize;
        let entries_at = header(0x0c)? as usize;
        let entry2_at = header(0x10)? as usize;
        let animations_at = header(0x14)? as usize;
        let frame_duration = reader.f32_at(0x18).ok_or(UidError::TooShort)?;
        let alignment_flags = header(0x1c)?;
        let reserved = [header(0x20)?, header(0x24)?, header(0x28)?, header(0x2c)?];
        if layer_count > MAX_LAYERS {
            return Err(UidError::TooManyLayers { count: layer_count });
        }
        span(&reader, entries_at, layer_count, ENTRY_SIZE)?;
        if animation_count > 0 {
            span(&reader, animations_at, animation_count, ANIM_SIZE)?;
        }

        let mut starts = vec![
            HEADER_SIZE,
            entries_at,
            entries_at + layer_count * ENTRY_SIZE,
            entry2_at,
            entry2_at + header(0x04)? as usize * ENTRY2_SIZE,
            bytes.len(),
        ];
        if animation_count > 0 {
            starts.push(animations_at);
            starts.push(animations_at + animation_count * ANIM_SIZE);
        }

        let mut raws = Vec::with_capacity(layer_count);
        for index in 0..layer_count {
            let at = entries_at + index * ENTRY_SIZE;
            let entry: [u8; ENTRY_SIZE] = reader
                .bytes_at(at, ENTRY_SIZE)
                .and_then(|bytes| bytes.try_into().ok())
                .ok_or(bad(at))?;
            let fields = Reader::new(&entry);
            let field = |offset: usize| fields.u32_at(offset).unwrap_or(0);
            let blob_at = field(OFFSET_BLOB) as usize;
            let track_count = field(OFFSET_TRACK_COUNT) as usize;
            let tracks_at = field(OFFSET_TRACKS) as usize;
            let extension_type = field(OFFSET_EXT_TYPE);
            let extension_at = field(OFFSET_EXT) as usize;
            if field(OFFSET_TEXTURE_SWAP) != 0 {
                return Err(bad(at + OFFSET_TEXTURE_SWAP));
            }
            if blob_at != 0 {
                reader.bytes_at(blob_at, 0).ok_or(bad(blob_at))?;
                starts.push(blob_at);
            }
            if track_count > 0 {
                span(&reader, tracks_at, track_count, TRACK_HEADER_SIZE)?;
                starts.push(tracks_at);
                starts.push(tracks_at + track_count * TRACK_HEADER_SIZE);
                for track in 0..track_count {
                    let head = tracks_at + track * TRACK_HEADER_SIZE;
                    let data = reader.u32_at(head).ok_or(bad(head))? as usize;
                    let keys = reader.u32_at(head + 4).ok_or(bad(head))? as usize;
                    span(&reader, data, keys, KEY_SIZE)?;
                    starts.push(data);
                    starts.push(data + keys * KEY_SIZE);
                }
            }
            if extension_at != 0 {
                reader.bytes_at(extension_at, 0).ok_or(bad(extension_at))?;
                starts.push(extension_at);
            }
            raws.push(RawLayer {
                entry,
                blob_at,
                track_count,
                tracks_at,
                extension_type,
                extension_at,
            });
        }
        starts.sort_unstable();
        starts.dedup();
        let next_after = |at: usize| starts.iter().copied().find(|start| *start > at);

        let mut layers = Vec::with_capacity(layer_count);
        for (index, raw) in raws.into_iter().enumerate() {
            let kind = kind_of(Reader::new(&raw.entry).u32_at(OFFSET_TYPE).unwrap_or(0));
            let mut blob = Vec::new();
            if raw.blob_at != 0 {
                let end = next_after(raw.blob_at).ok_or(bad(raw.blob_at))?;
                blob = reader
                    .bytes_at(raw.blob_at, end - raw.blob_at)
                    .ok_or(bad(raw.blob_at))?
                    .to_vec();
                if let Some(size) = file_blob_size(kind)
                    && blob.len() < size
                {
                    blob.resize(size, 0);
                }
            }
            let mut tracks = Vec::with_capacity(raw.track_count);
            for track in 0..raw.track_count {
                let head = raw.tracks_at + track * TRACK_HEADER_SIZE;
                let word = |offset: usize| reader.u32_at(head + offset).ok_or(bad(head + offset));
                let float = |offset: usize| reader.f32_at(head + offset).ok_or(bad(head + offset));
                let data = word(0x00)? as usize;
                let count = word(0x04)? as usize;
                let channel = Channel::from_index(word(0x08)?);
                let min = float(0x0c)?;
                let scale = float(0x10)?;
                let start = float(0x14)?;
                let end = float(0x18)?;
                let wrap = word(0x1c)? != 0;
                let mut keys = Vec::with_capacity(count);
                for key in 0..count {
                    let at = data + key * KEY_SIZE;
                    let time = reader.f32_at(at).ok_or(bad(at))?;
                    let fraction = reader.u16_at(at + 4).ok_or(bad(at))?;
                    keys.push(Key { time, fraction });
                }
                tracks.push(Track::from_parts(
                    channel, min, scale, start, end, wrap, keys,
                ));
            }
            let extension = if raw.extension_at == 0 {
                None
            } else {
                let data: [u8; EXTENSION_BYTES] = reader
                    .bytes_at(raw.extension_at, EXTENSION_BYTES)
                    .and_then(|bytes| bytes.try_into().ok())
                    .ok_or(UidError::BadExtension { index })?;
                Some(UidExtension::from_parts(raw.extension_type, data))
            };
            layers.push(UidLayer::from_parts(raw.entry, blob, extension, tracks));
        }

        let mut animations = Vec::with_capacity(animation_count);
        for slot in 0..animation_count {
            let at = animations_at + slot * ANIM_SIZE;
            let index = reader.u32_at(at).ok_or(bad(at))?;
            let start_time = reader.f32_at(at + 0x04).ok_or(bad(at))?;
            let end_time = reader.f32_at(at + 0x08).ok_or(bad(at))?;
            let looped = reader.u32_at(at + 0x0c).ok_or(bad(at))? != 0;
            let refs = reader.bytes_at(at + 0x10, LAYER_REFS).ok_or(bad(at))?;
            let layers_listed = refs
                .iter()
                .filter(|id| **id != 0xff)
                .map(|id| u32::from(*id))
                .collect();
            animations.push(UidAnimation {
                index,
                start_time,
                end_time,
                looped,
                layers: layers_listed,
            });
        }

        Ok(Self::from_parts(
            frame_duration,
            alignment_flags,
            reserved,
            layers,
            animations,
        ))
    }
}
