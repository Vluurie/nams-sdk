use crate::gameext::bnk::builder::{
    HIRC_EVENT, HIRC_MUSIC_PLAYLIST, HIRC_MUSIC_SEGMENT, HIRC_MUSIC_SWITCH, HIRC_MUSIC_TRACK,
    HIRC_SOUND,
};
use crate::gameext::bnk::HIRC_FX_SHARESET;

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

struct Cursor<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl<'a> Cursor<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, at: 0 }
    }

    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        let out = self.bytes.get(self.at..self.at + n)?;
        self.at += n;
        Some(out)
    }

    fn u8(&mut self) -> Option<u8> {
        Some(self.take(1)?[0])
    }

    fn i16(&mut self) -> Option<i16> {
        Some(i16::from_le_bytes(self.take(2)?.try_into().ok()?))
    }

    fn u32(&mut self) -> Option<u32> {
        Some(u32::from_le_bytes(self.take(4)?.try_into().ok()?))
    }

    fn i32(&mut self) -> Option<i32> {
        Some(i32::from_le_bytes(self.take(4)?.try_into().ok()?))
    }

    fn f64(&mut self) -> Option<f64> {
        Some(f64::from_le_bytes(self.take(8)?.try_into().ok()?))
    }

    fn skip(&mut self, n: usize) -> Option<()> {
        self.take(n).map(|_| ())
    }
}

fn skip_node_base_params(c: &mut Cursor<'_>) -> Option<NodeBase> {
    c.skip(1)?;
    let num_fx = c.u8()?;
    let mut fx_ids = Vec::new();
    if num_fx > 0 {
        c.skip(1)?;
        for _ in 0..num_fx {
            c.skip(1)?;
            fx_ids.push(c.u32()?);
            c.skip(2)?;
        }
    }
    c.skip(1)?;
    let bus_id = c.u32()?;
    let parent_id = c.u32()?;
    c.skip(1)?;

    let props = c.u8()?;
    c.skip(props as usize + props as usize * 4)?;
    let ranged = c.u8()?;
    c.skip(ranged as usize + ranged as usize * 8)?;

    let positioning = c.u8()?;
    if positioning & 1 != 0 && (positioning >> 3) & 1 != 0 {
        let bits3d = c.u8()?;
        c.skip(4)?;
        if bits3d & 3 != 1 {
            return None;
        }
    }

    let aux = c.u8()?;
    if (aux >> 3) & 1 != 0 {
        c.skip(16)?;
    }
    c.skip(6)?;

    let state_groups = c.u32()?;
    if state_groups != 0 {
        return None;
    }
    let rtpc = c.take(2)?;
    if rtpc != [0, 0] {
        return None;
    }
    Some(NodeBase {
        bus_id,
        parent_id,
        fx_ids,
    })
}

fn skip_music_node_params(c: &mut Cursor<'_>) -> Option<MusicNode> {
    c.skip(1)?;
    let base = skip_node_base_params(c)?;
    let children = c.u32()?;
    let first = if children > 0 { c.u32()? } else { 0 };
    c.skip(((children.max(1) - 1) * 4) as usize)?;
    c.skip(8 + 8 + 4 + 1 + 1 + 1)?;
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
    let mut c = Cursor::new(body);
    c.skip(1)?;
    let sources = c.u32()?;
    if sources != 1 {
        return None;
    }
    c.skip(4)?;
    c.skip(1)?;
    out.wem_id = Some(c.u32()?);
    Some(())
}

fn read_segment(body: &[u8], out: &mut BankSummary) -> Option<()> {
    let mut c = Cursor::new(body);
    let _ = skip_music_node_params(&mut c)?;
    out.duration_ms = Some(c.f64()?);
    let markers = c.u32()?;
    for _ in 0..markers {
        c.skip(4)?;
        out.marker_positions.push(c.f64()?);
        let name_len = c.u32()?;
        c.skip(name_len as usize)?;
    }
    Some(())
}

fn read_playlist(body: &[u8], out: &mut BankSummary) -> Option<()> {
    let mut c = Cursor::new(body);
    let node = skip_music_node_params(&mut c)?;
    out.playlist_bus_id = node.base.bus_id;
    out.playlist_parent_id = node.base.parent_id;
    out.rules = c.u32()?;
    for _ in 0..out.rules {
        let src = c.u32()?;
        c.skip(src as usize * 4)?;
        let dst = c.u32()?;
        c.skip(dst as usize * 4)?;
        c.skip(12 + 4 + 4 + 1)?;
        c.skip(12 + 4 + 4 + 2 + 1 + 1)?;
        if c.u8()? != 0 {
            return None;
        }
    }
    let items = c.u32()?;
    for _ in 0..items {
        let segment_id = c.u32()?;
        c.skip(4)?;
        let children = c.u32()?;
        let rs_type = c.i32()?;
        let loop_count = c.i16()?;
        c.skip(2 + 2 + 4 + 2 + 1 + 1)?;
        if segment_id != 0 && children == 0 && rs_type == -1 {
            out.leaf_loop = Some(loop_count);
        }
    }
    Some(())
}

/// Summarizes a Wwise `.bnk`: id and version from `BKHD`, and from `HIRC` its events, `.wem` id, music segment, playlist and switch and FX ShareSets; `None` without a `HIRC` chunk, when a chunk or object reaches past the end, or on an object this reader does not follow, such as an event with several actions or a node with state groups, RTPCs or stingers.
pub fn parse_bank(bytes: &[u8]) -> Option<BankSummary> {
    let mut out = BankSummary::default();
    let mut at = 0usize;
    let mut saw_hirc = false;

    while at + 8 <= bytes.len() {
        let tag = bytes.get(at..at + 4)?;
        let size = u32::from_le_bytes(bytes.get(at + 4..at + 8)?.try_into().ok()?) as usize;
        let body = bytes.get(at + 8..at + 8 + size)?;

        if tag == b"BKHD" {
            let mut c = Cursor::new(body);
            out.version = c.u32()?;
            out.bank_id = c.u32()?;
        } else if tag == b"HIRC" {
            saw_hirc = true;
            let mut c = Cursor::new(body);
            out.objects = c.u32()?;
            for _ in 0..out.objects {
                let kind = c.u8()?;
                let obj_size = c.u32()? as usize;
                if obj_size < 4 {
                    return None;
                }
                let uid = c.u32()?;
                let obj_body = c.take(obj_size - 4)?;
                match kind {
                    HIRC_EVENT => {
                        let mut e = Cursor::new(obj_body);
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
                        let mut s = Cursor::new(obj_body);
                        let node = skip_music_node_params(&mut s)?;
                        out.switch_child = node.first_child;
                        out.switch_bus_id = node.base.bus_id;
                        out.switch_parent_id = node.base.parent_id;
                        out.switch_fx = node.base.fx_ids;
                    }
                    HIRC_FX_SHARESET => out.fx_shareset_ids.push(uid),
                    HIRC_SOUND if out.wem_id.is_none() => {
                        let mut s = Cursor::new(obj_body);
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

        at += 8 + size;
    }

    saw_hirc.then_some(out)
}
