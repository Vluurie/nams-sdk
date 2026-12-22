use std::iter::FusedIterator;

use crate::gameext::bnk::builder::{
    HIRC_EVENT, HIRC_MUSIC_PLAYLIST, HIRC_MUSIC_SEGMENT, HIRC_MUSIC_SWITCH, HIRC_MUSIC_TRACK,
    HIRC_SOUND,
};
use crate::gameext::bnk::HIRC_FX_SHARESET;
use crate::gameext::bytes::Reader;

#[derive(Debug, Default)]
pub struct BankSummary {
    pub bank_id: u32,
    pub version: u32,
    pub objects: u32,
    pub event_id: Option<u32>,
    pub action_id: Option<u32>,
    pub event_ids: Vec<u32>,
    pub wem_id: Option<u32>,
    pub duration_ms: Option<f64>,
    pub marker_positions: Vec<f64>,
    pub leaf_loop: Option<i16>,
    pub rules: u32,
    pub playlist_bus_id: u32,
    pub playlist_parent_id: u32,
    pub switch_id: u32,
    pub switch_child: u32,
    pub switch_bus_id: u32,
    pub switch_parent_id: u32,
    pub switch_fx: Vec<u32>,
    pub fx_shareset_ids: Vec<u32>,
}

#[derive(Debug, Default)]
struct NodeBase {
    bus_id: u32,
    parent_id: u32,
    fx_ids: Vec<u32>,
}

#[derive(Debug, Default)]
struct MusicNode {
    first_child: u32,
    base: NodeBase,
}

fn skip_node_base_params(c: &mut Reader<'_>) -> Option<NodeBase> {
    c.skip_checked(1)?;
    let num_fx = c.u8()?;
    let mut fx_ids = Vec::new();
    if num_fx > 0 {
        c.skip_checked(1)?;
        for _ in 0..num_fx {
            c.skip_checked(1)?;
            fx_ids.push(c.u32()?);
            c.skip_checked(2)?;
        }
    }
    c.skip_checked(1)?;
    let bus_id = c.u32()?;
    let parent_id = c.u32()?;
    c.skip_checked(1)?;

    let props = c.u8()? as usize;
    c.skip_checked(props.checked_mul(5)?)?;
    let ranged = c.u8()? as usize;
    c.skip_checked(ranged.checked_mul(9)?)?;

    let positioning = c.u8()?;
    if positioning & 1 != 0 && (positioning >> 3) & 1 != 0 {
        let bits3d = c.u8()?;
        c.skip_checked(4)?;
        if bits3d & 3 != 1 {
            return None;
        }
    }

    let aux = c.u8()?;
    if (aux >> 3) & 1 != 0 {
        c.skip_checked(16)?;
    }
    c.skip_checked(6)?;

    let state_groups = c.u32()?;
    if state_groups != 0 {
        return None;
    }
    let rtpc = c.bytes(2)?;
    if rtpc != [0, 0] {
        return None;
    }
    Some(NodeBase {
        bus_id,
        parent_id,
        fx_ids,
    })
}

fn skip_music_node_params(c: &mut Reader<'_>) -> Option<MusicNode> {
    c.skip_checked(1)?;
    let base = skip_node_base_params(c)?;
    let children = c.u32()?;
    let first = if children > 0 { c.u32()? } else { 0 };
    let extra_children = usize::try_from(children.saturating_sub(1)).ok()?;
    c.skip_checked(extra_children.checked_mul(4)?)?;
    c.skip_checked(8 + 8 + 4 + 1 + 1 + 1)?;
    let stingers = c.u32()?;
    if stingers != 0 {
        return None;
    }
    Some(MusicNode {
        first_child: first,
        base,
    })
}

fn read_track(body: &[u8], out: &mut BankSummary) -> Option<()> {
    let mut c = Reader::new(body);
    c.skip_checked(1)?;
    let sources = c.u32()?;
    if sources != 1 {
        return None;
    }
    c.skip_checked(4)?;
    c.skip_checked(1)?;
    out.wem_id = Some(c.u32()?);
    Some(())
}

fn read_segment(body: &[u8], out: &mut BankSummary) -> Option<()> {
    let mut c = Reader::new(body);
    let _ = skip_music_node_params(&mut c)?;
    out.duration_ms = Some(c.f64()?);
    let markers = c.u32()?;
    for _ in 0..markers {
        c.skip_checked(4)?;
        out.marker_positions.push(c.f64()?);
        let name_len = c.u32()?;
        c.skip_checked(name_len as usize)?;
    }
    Some(())
}

fn read_playlist(body: &[u8], out: &mut BankSummary) -> Option<()> {
    let mut c = Reader::new(body);
    let node = skip_music_node_params(&mut c)?;
    out.playlist_bus_id = node.base.bus_id;
    out.playlist_parent_id = node.base.parent_id;
    out.rules = c.u32()?;
    for _ in 0..out.rules {
        let src = usize::try_from(c.u32()?).ok()?;
        c.skip_checked(src.checked_mul(4)?)?;
        let dst = usize::try_from(c.u32()?).ok()?;
        c.skip_checked(dst.checked_mul(4)?)?;
        c.skip_checked(12 + 4 + 4 + 1)?;
        c.skip_checked(12 + 4 + 4 + 2 + 1 + 1)?;
        if c.u8()? != 0 {
            return None;
        }
    }
    let items = c.u32()?;
    for _ in 0..items {
        let segment_id = c.u32()?;
        c.skip_checked(4)?;
        let children = c.u32()?;
        let rs_type = c.i32()?;
        let loop_count = c.i16()?;
        c.skip_checked(2 + 2 + 4 + 2 + 1 + 1)?;
        if segment_id != 0 && children == 0 && rs_type == -1 {
            out.leaf_loop = Some(loop_count);
        }
    }
    Some(())
}

/// Summarizes a Wwise `.bnk`: id and version from `BKHD`, and from `HIRC` its events, `.wem` id, music segment, playlist and switch and FX ShareSets; `None` without a `HIRC` chunk, when a chunk or object reaches past the end, or on an object this reader does not follow, such as an event with several actions or a node with state groups, RTPCs or stingers.
pub fn parse_bank(bytes: &[u8]) -> Option<BankSummary> {
    let mut out = BankSummary::default();
    let mut top = Reader::new(bytes);
    let mut saw_hirc = false;

    while top.remaining() >= 8 {
        let tag = top.tag()?;
        let size = top.u32()? as usize;
        let body = top.bytes(size)?;

        if &tag == b"BKHD" {
            let mut c = Reader::new(body);
            out.version = c.u32()?;
            out.bank_id = c.u32()?;
        } else if &tag == b"HIRC" {
            saw_hirc = true;
            let mut c = Reader::new(body);
            out.objects = c.u32()?;
            for _ in 0..out.objects {
                let kind = c.u8()?;
                let obj_size = c.u32()? as usize;
                if obj_size < 4 {
                    return None;
                }
                let uid = c.u32()?;
                let obj_body = c.bytes(obj_size - 4)?;
                match kind {
                    HIRC_EVENT => {
                        let mut e = Reader::new(obj_body);
                        if e.u32()? != 1 {
                            return None;
                        }
                        let action = e.u32()?;
                        if out.event_id.is_none() {
                            out.event_id = Some(uid);
                            out.action_id = Some(action);
                        }
                        out.event_ids.push(uid);
                    }
                    HIRC_MUSIC_SWITCH => {
                        out.switch_id = uid;
                        let mut s = Reader::new(obj_body);
                        let node = skip_music_node_params(&mut s)?;
                        out.switch_child = node.first_child;
                        out.switch_bus_id = node.base.bus_id;
                        out.switch_parent_id = node.base.parent_id;
                        out.switch_fx = node.base.fx_ids;
                    }
                    HIRC_FX_SHARESET => out.fx_shareset_ids.push(uid),
                    HIRC_SOUND if out.wem_id.is_none() => {
                        let mut s = Reader::new(obj_body);
                        s.u32()?;
                        s.u8()?;
                        out.wem_id = Some(s.u32()?);
                    }
                    HIRC_MUSIC_TRACK => read_track(obj_body, &mut out)?,
                    HIRC_MUSIC_SEGMENT => read_segment(obj_body, &mut out)?,
                    HIRC_MUSIC_PLAYLIST => read_playlist(obj_body, &mut out)?,
                    _ => {}
                }
            }
        }
    }

    saw_hirc.then_some(out)
}

const DIDX_ENTRY_SIZE: usize = 12;
const BKHD_MAGIC: u32 = u32::from_le_bytes(*b"BKHD");
const DIDX_MAGIC: u32 = u32::from_le_bytes(*b"DIDX");
const DATA_MAGIC: u32 = u32::from_le_bytes(*b"DATA");
const HIRC_MAGIC: u32 = u32::from_le_bytes(*b"HIRC");
const _: () = assert!(size_of::<usize>() >= size_of::<u32>());

/// Borrowed view of one `HIRC` object inside a [`BankView`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HircObjectRef<'a> {
    pub kind: u8,
    pub id: u32,
    pub payload: &'a [u8],
}

/// Lazy iterator over `HIRC` objects in a [`BankView`].
#[derive(Clone, Debug)]
pub struct BankHircObjects<'a> {
    reader: Reader<'a>,
    remaining: usize,
}

impl<'a> BankHircObjects<'a> {
    /// Advances to the next `HIRC` object; `None` at end or on truncation.
    pub const fn next_object(&mut self) -> Option<HircObjectRef<'a>> {
        if self.remaining == 0 {
            return None;
        }
        let (Some(kind), Some(size)) = (self.reader.u8(), self.reader.u32()) else {
            self.remaining = 0;
            return None;
        };
        let size = size as usize;
        if size < 4 {
            self.remaining = 0;
            return None;
        }
        let Some(body) = self.reader.bytes(size) else {
            self.remaining = 0;
            return None;
        };
        let Some(id) = Reader::new(body).u32_at(0) else {
            self.remaining = 0;
            return None;
        };
        let Some((_, payload)) = body.split_at_checked(4) else {
            self.remaining = 0;
            return None;
        };
        self.remaining -= 1;
        Some(HircObjectRef { kind, id, payload })
    }
}

impl<'a> Iterator for BankHircObjects<'a> {
    type Item = HircObjectRef<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        self.next_object()
    }
}

impl FusedIterator for BankHircObjects<'_> {}

/// Borrowed view of one top-level chunk inside a [`BankView`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BankChunkRef<'a> {
    pub tag: [u8; 4],
    pub data: &'a [u8],
}

/// Borrowed view of one embedded `.wem` entry inside a [`BankView`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EmbeddedWemRef<'a> {
    pub id: u32,
    pub offset: usize,
    pub bytes: &'a [u8],
}

/// Lazy iterator over top-level chunks in a [`BankView`].
#[derive(Clone, Debug)]
pub struct BankChunks<'a> {
    reader: Reader<'a>,
}

impl<'a> BankChunks<'a> {
    /// Advances to the next top-level chunk in file order; `None` at EOF or truncation.
    pub const fn next_chunk(&mut self) -> Option<BankChunkRef<'a>> {
        let Some(tag) = self.reader.tag() else {
            self.reader.seek(self.reader.len());
            return None;
        };
        let Some(size) = self.reader.u32() else {
            self.reader.seek(self.reader.len());
            return None;
        };
        let Some(data) = self.reader.bytes(size as usize) else {
            self.reader.seek(self.reader.len());
            return None;
        };
        Some(BankChunkRef { tag, data })
    }
}

impl<'a> Iterator for BankChunks<'a> {
    type Item = BankChunkRef<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        self.next_chunk()
    }
}

impl FusedIterator for BankChunks<'_> {}

/// Zero-copy read-only view of a Wwise `.bnk` over borrowed bytes.
#[derive(Clone, Copy, Debug)]
pub struct BankView<'a> {
    bytes: &'a [u8],
    version: Option<u32>,
    bank_id: Option<u32>,
    didx: &'a [u8],
    data: &'a [u8],
    hirc: &'a [u8],
    wem_count: usize,
}

impl<'a> BankView<'a> {
    /// Validates every top-level chunk and `DIDX`/`DATA` span in `bytes` without allocating.
    pub const fn parse(bytes: &'a [u8]) -> Option<Self> {
        let Some(first_magic) = Reader::new(bytes).u32_at(0) else {
            return None;
        };
        if first_magic != BKHD_MAGIC {
            return None;
        }
        let mut iter = BankChunks {
            reader: Reader::new(bytes),
        };
        let mut version = None;
        let mut bank_id = None;
        let mut didx: &'a [u8] = &[];
        let mut data: &'a [u8] = &[];
        let mut hirc: &'a [u8] = &[];
        while iter.reader.remaining() >= 8 {
            let Some(chunk) = iter.next_chunk() else {
                return None;
            };
            let magic = u32::from_le_bytes(chunk.tag);
            if magic == BKHD_MAGIC {
                let body = Reader::new(chunk.data);
                if let (Some(v), Some(id)) = (body.u32_at(0), body.u32_at(4)) {
                    version = Some(v);
                    bank_id = Some(id);
                }
            } else if magic == DIDX_MAGIC {
                didx = chunk.data;
            } else if magic == DATA_MAGIC {
                data = chunk.data;
            } else if magic == HIRC_MAGIC {
                hirc = chunk.data;
            }
        }
        let wem_count = didx.len() / DIDX_ENTRY_SIZE;
        Some(Self {
            bytes,
            version,
            bank_id,
            didx,
            data,
            hirc,
            wem_count,
        })
    }

    /// Underlying borrowed `.bnk` bytes.
    pub const fn bytes(&self) -> &'a [u8] {
        self.bytes
    }

    /// Bank format version from `BKHD`.
    pub const fn version(&self) -> Option<u32> {
        self.version
    }

    /// Bank identifier from `BKHD`.
    pub const fn bank_id(&self) -> Option<u32> {
        self.bank_id
    }

    /// Number of embedded `.wem` entries in `DIDX`.
    pub const fn wem_count(&self) -> usize {
        self.wem_count
    }

    /// Lazy iterator over all top-level chunks in file order.
    pub const fn chunks(&self) -> BankChunks<'a> {
        BankChunks {
            reader: Reader::new(self.bytes),
        }
    }

    /// Borrowed embedded `.wem` entry `index`, or `None` when out of bounds or past `DATA`.
    pub const fn wem(&self, index: usize) -> Option<EmbeddedWemRef<'a>> {
        if index >= self.wem_count {
            return None;
        }
        let Some(at) = index.checked_mul(DIDX_ENTRY_SIZE) else {
            return None;
        };
        let mut r = Reader::at(self.didx, at);
        let (Some(id), Some(offset), Some(size)) = (r.u32(), r.u32(), r.u32()) else {
            return None;
        };
        let offset = offset as usize;
        let Some(bytes) = Reader::new(self.data).bytes_at(offset, size as usize) else {
            return None;
        };
        Some(EmbeddedWemRef { id, offset, bytes })
    }

    /// Lazy iterator over all valid embedded `.wem` entries in `DIDX` order.
    pub fn wems(&self) -> impl Iterator<Item = EmbeddedWemRef<'a>> + 'a {
        let view = *self;
        (0..self.wem_count).filter_map(move |index| view.wem(index))
    }

    /// Permissive lazy iterator over all `HIRC` objects without rejecting complex nodes.
    pub const fn hirc_objects(&self) -> BankHircObjects<'a> {
        let mut reader = Reader::new(self.hirc);
        let remaining = match reader.u32() {
            Some(count) => count as usize,
            None => 0,
        };
        BankHircObjects { reader, remaining }
    }

    /// Parses the `HIRC` hierarchy summary on demand when supported by [`parse_bank`].
    pub fn summary(&self) -> Option<BankSummary> {
        parse_bank(self.bytes)
    }
}
