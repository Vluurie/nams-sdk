//! Zero-copy Wwise `.wai` audio index parser (`WwiseInfo`, `WwiseStreamInfo`, `WwiseVoiceInfo`).

#![forbid(unsafe_code)]

use crate::gameext::bnk::builder::wwise_fnv1_hash;
use crate::gameext::bytes::Reader;

const HEADER_SIZE: usize = 0x10;
const DIR_STRIDE: usize = 0x20;
const NAME_STRIDE: usize = 0x20;
const STREAM_STRIDE: usize = 0x10;
const EVENT_STRIDE: usize = 0x14;
const VOICE_HASH_SIZE: usize = 4;
const VOICE_DURATION_SIZE: usize = 4;
const _: () = assert!(size_of::<usize>() >= size_of::<u32>());

const LANG_JAPANESE: u32 = wwise_fnv1_hash("Japanese");
const LANG_ENGLISH_US: u32 = wwise_fnv1_hash("English(US)");
const LANG_ENGLISH_UK: u32 = wwise_fnv1_hash("English(UK)");
const LANG_GERMAN: u32 = wwise_fnv1_hash("German");
const LANG_FRENCH_FR: u32 = wwise_fnv1_hash("French(France)");
const LANG_SPANISH_ES: u32 = wwise_fnv1_hash("Spanish(Spain)");
const LANG_ITALIAN: u32 = wwise_fnv1_hash("Italian");
const LANG_FRENCH_CA: u32 = wwise_fnv1_hash("French(Canada)");
const LANG_SPANISH_US: u32 = wwise_fnv1_hash("Spanish(US)");

/// Resolves a Wwise language FNV-1 hash to its canonical folder name.
pub const fn wai_language_name(hash: u32) -> Option<&'static str> {
    match hash {
        LANG_JAPANESE => Some("Japanese"),
        LANG_ENGLISH_US => Some("English(US)"),
        LANG_ENGLISH_UK => Some("English(UK)"),
        LANG_GERMAN => Some("German"),
        LANG_FRENCH_FR => Some("French(France)"),
        LANG_SPANISH_ES => Some("Spanish(Spain)"),
        LANG_ITALIAN => Some("Italian"),
        LANG_FRENCH_CA => Some("French(Canada)"),
        LANG_SPANISH_US => Some("Spanish(US)"),
        _ => None,
    }
}

/// Kind of `.wai` table stored in a [`WaiView`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WaiKind {
    EventTable,
    StreamIndex,
    VoiceDurations,
}

/// Directory partition entry inside a stream-index `.wai`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WaiDirectoryRef<'a> {
    pub name: &'a str,
    pub start_index: u32,
    pub end_index: u32,
}

/// `.wsp` stream entry inside a stream-index `.wai`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WaiStreamEntry {
    pub wem_id: u32,
    pub size: u32,
    pub offset: u32,
    pub wsp_name_index: i16,
    pub wsp_index: i16,
}

/// Wwise event entry inside an event-table `.wai` (`WwiseInfo.wai`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WaiEventEntry {
    pub hash: u32,
    pub value_0x4: f32,
    pub flags: u32,
    pub priority_flags: u32,
    pub category_flags: u32,
}

/// Zero-copy bounds-checked view over a `.wai` audio table.
#[derive(Clone, Copy, Debug)]
pub struct WaiView<'a> {
    bytes: &'a [u8],
    kind: WaiKind,
    dir_count: usize,
    name_count: usize,
    lang_count: usize,
    voice_stride: usize,
    names_offset: usize,
    entries_offset: usize,
    entry_count: usize,
}

impl<'a> WaiView<'a> {
    /// Validates a `.wai` header and table spans over `bytes`.
    pub const fn parse(bytes: &'a [u8]) -> Option<Self> {
        if bytes.len() < HEADER_SIZE {
            return None;
        }
        let r = Reader::new(bytes);
        let (Some(field_0x04), Some(field_0x08), Some(entry_count)) =
            (r.u32_at(0x04), r.u32_at(0x08), r.u32_at(0x0C))
        else {
            return None;
        };
        let entry_count = entry_count as usize;
        if field_0x04 == 0 && field_0x08 == EVENT_STRIDE as u32 {
            if !r.fits(HEADER_SIZE, entry_count, EVENT_STRIDE) {
                return None;
            }
            return Some(Self {
                bytes,
                kind: WaiKind::EventTable,
                dir_count: 0,
                name_count: 0,
                lang_count: 0,
                voice_stride: 0,
                names_offset: HEADER_SIZE,
                entries_offset: HEADER_SIZE,
                entry_count,
            });
        }
        if field_0x04 == 0 || field_0x08 == 0 {
            return None;
        }
        let lang_count = field_0x04 as usize;
        if let Some(lang_bytes) = lang_count.checked_mul(VOICE_DURATION_SIZE)
            && let Some(voice_stride) = lang_bytes.checked_add(VOICE_HASH_SIZE)
            && voice_stride == field_0x08 as usize
            && let Some(entries_offset) = HEADER_SIZE.checked_add(lang_bytes)
            && let Some(entries_bytes) = entry_count.checked_mul(voice_stride)
            && let Some(total) = entries_offset.checked_add(entries_bytes)
            && total == bytes.len()
        {
            return Some(Self {
                bytes,
                kind: WaiKind::VoiceDurations,
                dir_count: 0,
                name_count: 0,
                lang_count,
                voice_stride,
                names_offset: HEADER_SIZE,
                entries_offset,
                entry_count,
            });
        }
        let dir_count = field_0x04 as usize;
        let name_count = field_0x08 as usize;
        if !r.fits(HEADER_SIZE, dir_count, DIR_STRIDE) {
            return None;
        }
        let Some(dirs_bytes) = dir_count.checked_mul(DIR_STRIDE) else {
            return None;
        };
        let Some(names_offset) = HEADER_SIZE.checked_add(dirs_bytes) else {
            return None;
        };
        if !r.fits(names_offset, name_count, NAME_STRIDE) {
            return None;
        }
        let Some(names_bytes) = name_count.checked_mul(NAME_STRIDE) else {
            return None;
        };
        let Some(entries_offset) = names_offset.checked_add(names_bytes) else {
            return None;
        };
        if !r.fits(entries_offset, entry_count, STREAM_STRIDE) {
            return None;
        }
        Some(Self {
            bytes,
            kind: WaiKind::StreamIndex,
            dir_count,
            name_count,
            lang_count: 0,
            voice_stride: 0,
            names_offset,
            entries_offset,
            entry_count,
        })
    }

    /// Which `.wai` table layout this view holds.
    pub const fn kind(&self) -> WaiKind {
        self.kind
    }

    /// Number of directory entries (non-zero for stream-index `.wai`).
    pub const fn directory_count(&self) -> usize {
        self.dir_count
    }

    /// Number of `.wsp` base-name entries (non-zero for stream-index `.wai`).
    pub const fn wsp_name_count(&self) -> usize {
        self.name_count
    }

    /// Number of languages stored per record (non-zero for voice-durations `.wai`).
    pub const fn language_count(&self) -> usize {
        self.lang_count
    }

    /// Number of event, stream, or voice-duration records.
    pub const fn entry_count(&self) -> usize {
        self.entry_count
    }

    /// Wwise FNV-1 language hash at `index` when [`Self::kind`] is [`WaiKind::VoiceDurations`].
    pub const fn language_hash(&self, index: usize) -> Option<u32> {
        if !matches!(self.kind, WaiKind::VoiceDurations) || index >= self.lang_count {
            return None;
        }
        let Some(offset) = index.checked_mul(VOICE_DURATION_SIZE) else {
            return None;
        };
        let Some(at) = HEADER_SIZE.checked_add(offset) else {
            return None;
        };
        Reader::new(self.bytes).u32_at(at)
    }

    /// Voice event hash at `entry_index` when [`Self::kind`] is [`WaiKind::VoiceDurations`].
    pub const fn voice_hash(&self, entry_index: usize) -> Option<u32> {
        if !matches!(self.kind, WaiKind::VoiceDurations) || entry_index >= self.entry_count {
            return None;
        }
        let Some(offset) = entry_index.checked_mul(self.voice_stride) else {
            return None;
        };
        let Some(at) = self.entries_offset.checked_add(offset) else {
            return None;
        };
        Reader::new(self.bytes).u32_at(at)
    }

    /// Voice duration in seconds for `entry_index` and `lang_index`.
    pub const fn voice_duration(&self, entry_index: usize, lang_index: usize) -> Option<f32> {
        if !matches!(self.kind, WaiKind::VoiceDurations)
            || entry_index >= self.entry_count
            || lang_index >= self.lang_count
        {
            return None;
        }
        let Some(entry_off) = entry_index.checked_mul(self.voice_stride) else {
            return None;
        };
        let Some(lang_off) = lang_index.checked_mul(VOICE_DURATION_SIZE) else {
            return None;
        };
        let Some(base) = self.entries_offset.checked_add(entry_off) else {
            return None;
        };
        let Some(with_hash) = base.checked_add(VOICE_HASH_SIZE) else {
            return None;
        };
        let Some(at) = with_hash.checked_add(lang_off) else {
            return None;
        };
        Reader::new(self.bytes).f32_at(at)
    }

    /// Lazy iterator over `(entry_index, hash)` pairs in a voice-durations `.wai`.
    pub fn voice_entries(&self) -> impl Iterator<Item = (usize, u32)> + 'a {
        let view = *self;
        let len = if matches!(self.kind, WaiKind::VoiceDurations) {
            self.entry_count
        } else {
            0
        };
        (0..len).filter_map(move |i| view.voice_hash(i).map(|hash| (i, hash)))
    }

    /// Directory entry `index` of a stream-index `.wai`.
    pub const fn directory(&self, index: usize) -> Option<WaiDirectoryRef<'a>> {
        if index >= self.dir_count {
            return None;
        }
        let at = HEADER_SIZE + index * DIR_STRIDE;
        let r = Reader::new(self.bytes);
        let (Some(start_index), Some(end_index)) = (r.u32_at(at + 0x18), r.u32_at(at + 0x1C))
        else {
            return None;
        };
        let name = match r.cstr_until(at, 16) {
            Some(s) => s,
            None => "",
        };
        Some(WaiDirectoryRef {
            name,
            start_index,
            end_index,
        })
    }

    /// `.wsp` base name `index` of a stream-index `.wai`.
    pub const fn wsp_name(&self, index: usize) -> Option<&'a str> {
        if index >= self.name_count {
            return None;
        }
        let at = self.names_offset + index * NAME_STRIDE;
        Reader::new(self.bytes).cstr_until(at, 16)
    }

    /// Event entry `index` when [`Self::kind`] is [`WaiKind::EventTable`].
    pub const fn event(&self, index: usize) -> Option<WaiEventEntry> {
        if !matches!(self.kind, WaiKind::EventTable) || index >= self.entry_count {
            return None;
        }
        let at = self.entries_offset + index * EVENT_STRIDE;
        let r = Reader::new(self.bytes);
        let (
            Some(hash),
            Some(value_0x4),
            Some(flags),
            Some(priority_flags),
            Some(category_flags),
        ) = (
            r.u32_at(at),
            r.f32_at(at + 0x04),
            r.u32_at(at + 0x08),
            r.u32_at(at + 0x0C),
            r.u32_at(at + 0x10),
        )
        else {
            return None;
        };
        Some(WaiEventEntry {
            hash,
            value_0x4,
            flags,
            priority_flags,
            category_flags,
        })
    }

    /// Stream entry `index` when [`Self::kind`] is [`WaiKind::StreamIndex`].
    pub const fn stream(&self, index: usize) -> Option<WaiStreamEntry> {
        if !matches!(self.kind, WaiKind::StreamIndex) || index >= self.entry_count {
            return None;
        }
        let at = self.entries_offset + index * STREAM_STRIDE;
        let r = Reader::new(self.bytes);
        let (Some(wem_id), Some(size), Some(offset), Some(wsp_name_index), Some(wsp_index)) = (
            r.u32_at(at),
            r.u32_at(at + 0x04),
            r.u32_at(at + 0x08),
            r.i16_at(at + 0x0C),
            r.i16_at(at + 0x0E),
        ) else {
            return None;
        };
        Some(WaiStreamEntry {
            wem_id,
            size,
            offset,
            wsp_name_index,
            wsp_index,
        })
    }

    /// Formats the `.wsp` filename (without directory) for a stream entry.
    pub fn wsp_filename(&self, entry: &WaiStreamEntry) -> Option<String> {
        let name_idx = usize::try_from(entry.wsp_name_index).ok()?;
        let base = self.wsp_name(name_idx)?;
        let idx = i32::from(entry.wsp_index);
        if idx < 0 {
            return None;
        }
        Some(format!("{base}_{}_{:03}.wsp", idx / 1000, idx % 1000))
    }

    /// Directory name owning stream entry `entry_index`, if matched.
    pub fn stream_directory_name(&self, entry_index: usize) -> Option<&'a str> {
        let idx = u32::try_from(entry_index).ok()?;
        for d in 0..self.dir_count {
            if let Some(dir) = self.directory(d)
                && idx >= dir.start_index
                && idx < dir.end_index
            {
                return Some(dir.name);
            }
        }
        None
    }

    /// Lazy iterator over all event entries.
    pub fn events(&self) -> impl Iterator<Item = WaiEventEntry> + 'a {
        let view = *self;
        let len = if matches!(self.kind, WaiKind::EventTable) {
            self.entry_count
        } else {
            0
        };
        (0..len).filter_map(move |i| view.event(i))
    }

    /// Lazy iterator over all stream entries with their indices.
    pub fn streams(&self) -> impl Iterator<Item = (usize, WaiStreamEntry)> + 'a {
        let view = *self;
        let len = if matches!(self.kind, WaiKind::StreamIndex) {
            self.entry_count
        } else {
            0
        };
        (0..len).filter_map(move |i| view.stream(i).map(|e| (i, e)))
    }
}
