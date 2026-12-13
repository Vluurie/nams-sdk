//! Seq files as values.
//!
//! A seq file is the bxm document `<clip>_<n>_seq.bxm` that sits next to its clip in an archive: a
//! root element with 1 element per track, each track holding its entry count and 1 child per
//! entry, every value an attribute in text. The file is read when the seq is attached to a clip,
//! and nothing keeps a tie to it, so a seq taken out of a clip, changed and written back attaches
//! again with its changes. Its entries are the 7 kinds a loaded seq holds: effect, sound and vibration
//! keys, flag and speed ranges, attack boxes and mesh visibility keys. Times are seconds into the
//! clip; start times are rounded to 1/30720 s when the seq is loaded.

use encoding_rs::SHIFT_JIS;

use crate::{
    bindings::{
        Animation::Motion::{
            AnimationSequenceMeshNode, AnimationSequenceVibNode, AttackSequenceNode,
            EffectSeqSource, NodeSequenceData, NodeSequenceEffectTrackNode,
            NodeSequenceFlagTrackNode, NodeSequenceSeTrackNodeReal, NodeSequenceSpeedTrackNode,
            SeqMeshAct,
        },
        Hw::cVec3,
    },
    gameext::{bxm_parser::BxmNode, effects::EffectName},
};

/// The `EffDataType` NAMS gives to an effect key that names one of NAMS's own effects; its
/// `EffDataId` is the name's [`EffectName::seq_id`].
pub const MOD_EFFECT_SOURCE: EffectSeqSource = unsafe { EffectSeqSource::from_repr(4) };

/// An effect key: plays effect `eff_no` of the source `eff_data_type`/`eff_data_id` at
/// `start_time`, on bone `parts_no`.
#[derive(Debug, Clone, PartialEq)]
pub struct SeqEffect {
    pub layer_flag: u32,
    pub start_time: f32,
    /// With bit 15 set the key plays when the clip stops instead of at its time.
    pub seq_flag: u16,
    /// How the effect follows the bone, 0 to 8.
    pub control_type: u8,
    pub eff_data_type: EffectSeqSource,
    pub eff_data_id: i32,
    pub eff_no: u32,
    pub parts_no: i32,
    pub scale: f32,
    pub offset: cVec3,
    pub parent_set_id: u8,
    /// One of NAMS's own effects, stored as `EffName`. With it the key is written as
    /// [`MOD_EFFECT_SOURCE`] with the name's seq id, whatever `eff_data_type` and `eff_data_id`
    /// hold. A loaded seq keeps only the id, so a key read from one has none.
    pub mod_effect: Option<EffectName>,
}

impl SeqEffect {
    /// The source and id the key is written with.
    fn source(&self) -> (EffectSeqSource, i32) {
        match &self.mod_effect {
            Some(name) => (
                MOD_EFFECT_SOURCE,
                name.seq_id().map_or(0, |id| id as i32),
            ),
            None => (self.eff_data_type, self.eff_data_id),
        }
    }
}

/// A sound key: posts the sound event `event_name` at `start_time`, from bone `parts_no`.
#[derive(Debug, Clone, PartialEq)]
pub struct SeqSound {
    pub layer_flag: u32,
    pub start_time: f32,
    /// With bit 15 set the key plays when the clip stops instead of at its time.
    pub seq_flag: u16,
    /// At most 47 bytes once encoded as Shift-JIS.
    pub event_name: String,
    pub parts_no: i32,
    pub flag: u32,
}

/// A flag range: between `start_time` and `end_time` the bits of `flags[0]` and `flags[1]` are on
/// in the actor's 2 seq flag words, and `free_args` is readable with them.
#[derive(Debug, Clone, PartialEq)]
pub struct SeqFlags {
    pub layer_flag: u32,
    pub start_time: f32,
    pub end_time: f32,
    /// Bit 0 must be set for the range to count; with bit 15 set it never counts.
    pub config: u16,
    pub flags: [u32; 2],
    pub free_args: [i16; 4],
}

/// A speed range: between `start_time` and `end_time` the clip plays at `speed` times its speed.
#[derive(Debug, Clone, PartialEq)]
pub struct SeqSpeed {
    pub layer_flag: u32,
    pub start_time: f32,
    pub end_time: f32,
    pub seq_flag: u16,
    pub speed: f32,
}

/// An attack box: between `start_time` and `end_time` a hit box of `shape` and `size` sits at
/// `offset`/`rot` on bone `parts_no` and hits with attack `no`, `dir` and `power`.
#[derive(Debug, Clone, PartialEq)]
pub struct SeqAttack {
    pub layer_flag: u32,
    pub start_time: f32,
    pub end_time: f32,
    pub seq_flag: u16,
    pub no: u16,
    pub shape: u8,
    pub dir: u8,
    pub power: u16,
    pub parts_no: i16,
    pub offset: cVec3,
    pub rot: cVec3,
    pub size: cVec3,
}

/// A vibration key: shakes the controller for `length` frames from `start_time`, each motor
/// going from its begin force to its end force.
#[derive(Debug, Clone, PartialEq)]
pub struct SeqVibration {
    pub layer_flag: u32,
    pub start_time: f32,
    /// With bit 15 set the key never plays.
    pub seq_flag: u16,
    pub length: i16,
    pub left_force_begin: f32,
    pub left_force_end: f32,
    pub right_force_begin: f32,
    pub right_force_end: f32,
}

/// A mesh key: at `start_time` shows or hides up to 4 meshes, `mesh_act[i]` acting on
/// `mesh_no[i]`.
#[derive(Debug, Clone, PartialEq)]
pub struct SeqMesh {
    pub layer_flag: u32,
    pub start_time: f32,
    /// With bit 15 set the key plays when the clip stops instead of at its time.
    pub seq_flag: u16,
    pub mesh_act: [SeqMeshAct; 4],
    pub mesh_no: [i32; 4],
}

/// The entries of 1 seq, track by track, in file order.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SeqFile {
    pub effects: Vec<SeqEffect>,
    pub sounds: Vec<SeqSound>,
    pub flags: Vec<SeqFlags>,
    pub speeds: Vec<SeqSpeed>,
    pub attacks: Vec<SeqAttack>,
    pub vibrations: Vec<SeqVibration>,
    pub meshes: Vec<SeqMesh>,
}

impl From<&NodeSequenceEffectTrackNode> for SeqEffect {
    fn from(e: &NodeSequenceEffectTrackNode) -> Self {
        Self {
            layer_flag: e.layer_flag,
            start_time: e.start_time,
            seq_flag: e.seq_flag.to_repr(),
            control_type: e.control_type,
            eff_data_type: e.eff_data_type,
            eff_data_id: e.eff_data_id,
            eff_no: e.eff_no,
            parts_no: e.parts_no,
            scale: e.scale,
            offset: cVec3::new(e.offset.x, e.offset.y, e.offset.z),
            parent_set_id: e.parent_set_id,
            mod_effect: None,
        }
    }
}

impl From<&NodeSequenceSeTrackNodeReal> for SeqSound {
    fn from(e: &NodeSequenceSeTrackNodeReal) -> Self {
        let name: Vec<u8> = e
            .event_name
            .iter()
            .map(|&c| c as u8)
            .take_while(|&c| c != 0)
            .collect();
        Self {
            layer_flag: e.layer_flag,
            start_time: e.start_time,
            seq_flag: e.seq_flag,
            event_name: SHIFT_JIS.decode_without_bom_handling(&name).0.into_owned(),
            parts_no: e.parts_no,
            flag: e.flag,
        }
    }
}

impl From<&NodeSequenceFlagTrackNode> for SeqFlags {
    fn from(e: &NodeSequenceFlagTrackNode) -> Self {
        Self {
            layer_flag: e.layer_flag,
            start_time: e.start_time,
            end_time: e.end_time,
            config: e.config,
            flags: e.flags,
            free_args: e.free_args,
        }
    }
}

impl From<&NodeSequenceSpeedTrackNode> for SeqSpeed {
    fn from(e: &NodeSequenceSpeedTrackNode) -> Self {
        Self {
            layer_flag: e.layer_flag,
            start_time: e.start_time,
            end_time: e.end_time,
            seq_flag: e.seq_flag,
            speed: e.speed,
        }
    }
}

impl From<&AttackSequenceNode> for SeqAttack {
    fn from(e: &AttackSequenceNode) -> Self {
        Self {
            layer_flag: e.layer_flag,
            start_time: e.start_time,
            end_time: e.end_time,
            seq_flag: e.seq_flag,
            no: e.main.no,
            shape: e.main.shape,
            dir: e.main.dir,
            power: e.main.power,
            parts_no: e.main.parts_no,
            offset: cVec3::new(e.offset.x, e.offset.y, e.offset.z),
            rot: cVec3::new(e.rot.x, e.rot.y, e.rot.z),
            size: cVec3::new(e.size.x, e.size.y, e.size.z),
        }
    }
}

impl From<&AnimationSequenceVibNode> for SeqVibration {
    fn from(e: &AnimationSequenceVibNode) -> Self {
        Self {
            layer_flag: e.layer_flag,
            start_time: e.start_time,
            seq_flag: e.seq_flag,
            length: e.length,
            left_force_begin: e.left_force_begin,
            left_force_end: e.left_force_end,
            right_force_begin: e.right_force_begin,
            right_force_end: e.right_force_end,
        }
    }
}

impl From<&AnimationSequenceMeshNode> for SeqMesh {
    fn from(e: &AnimationSequenceMeshNode) -> Self {
        Self {
            layer_flag: e.layer_flag,
            start_time: e.start_time,
            seq_flag: e.seq_flag,
            mesh_act: e.mesh_act,
            mesh_no: e.mesh_no,
        }
    }
}

impl NodeSequenceData {
    /// The entries of this loaded seq as values, in file order.
    pub fn to_seq_file(&self) -> SeqFile {
        SeqFile {
            effects: self.effects().iter().map(SeqEffect::from).collect(),
            sounds: self.sounds().iter().map(SeqSound::from).collect(),
            flags: self.flags().iter().map(SeqFlags::from).collect(),
            speeds: self.speeds().iter().map(SeqSpeed::from).collect(),
            attacks: self.attacks().iter().map(SeqAttack::from).collect(),
            vibrations: self.vibrations().iter().map(SeqVibration::from).collect(),
            meshes: self.meshes().iter().map(SeqMesh::from).collect(),
        }
    }
}

impl SeqFile {
    /// Reads a seq file. `None` when `bytes` are no bxm document. A track the file lacks is
    /// empty, and a value it lacks or that is no number reads as 0, as the seq loader's
    /// text-to-number conversion gives it.
    pub fn from_bxm(bytes: &[u8]) -> Option<Self> {
        let root = BxmNode::from_bytes(bytes).ok()?;
        Some(Self {
            effects: entries(&root, "EffectTrack", |e| {
                let mut effect = SeqEffect {
                    layer_flag: e.uint("LayerFlag"),
                    start_time: e.float("StartTime"),
                    seq_flag: e.uint("SeqFlag") as u16,
                    control_type: e.uint("ControlType") as u8,
                    eff_data_type: unsafe {
                        EffectSeqSource::from_repr(e.uint("EffDataType") as u8)
                    },
                    eff_data_id: e.int("EffDataId"),
                    eff_no: e.uint("EffNo"),
                    parts_no: e.int("PartsNo"),
                    scale: e.float("Scale"),
                    offset: cVec3::new(
                        e.float("OffsetX"),
                        e.float("OffsetY"),
                        e.float("OffsetZ"),
                    ),
                    parent_set_id: e.uint("ParentSetId") as u8,
                    mod_effect: e.attr("EffName").parse().ok(),
                };
                (effect.eff_data_type, effect.eff_data_id) = effect.source();
                effect
            }),
            sounds: entries(&root, "SeTrack", |e| SeqSound {
                layer_flag: e.uint("LayerFlag"),
                start_time: e.float("StartTime"),
                seq_flag: e.uint("SeqFlag") as u16,
                event_name: e.attr("EventName").to_owned(),
                parts_no: e.int("PartsNo"),
                flag: e.uint("Flag"),
            }),
            flags: entries(&root, "FlagsTrack", |e| {
                let free_args = e.ints::<4>("FreeArg");
                SeqFlags {
                    layer_flag: e.uint("LayerFlag"),
                    start_time: e.float("StartTime"),
                    end_time: e.float("EndTime"),
                    config: e.uint("Config") as u16,
                    flags: [e.uint("Flag0"), e.uint("Flag1")],
                    free_args: free_args.map(|v| v as i16),
                }
            }),
            speeds: entries(&root, "SpeedTrack", |e| SeqSpeed {
                layer_flag: e.uint("LayerFlag"),
                start_time: e.float("StartTime"),
                end_time: e.float("EndTime"),
                seq_flag: e.uint("SeqFlag") as u16,
                speed: e.float("Speed"),
            }),
            attacks: entries(&root, "AttackTrack", |e| SeqAttack {
                layer_flag: e.uint("LayerFlag"),
                start_time: e.float("StartTime"),
                end_time: e.float("EndTime"),
                seq_flag: e.uint("SeqFlag") as u16,
                no: e.uint("No") as u16,
                shape: e.uint("Shape") as u8,
                dir: e.uint("Dir") as u8,
                power: e.uint("Power") as u16,
                parts_no: e.int("PartsNo") as i16,
                offset: e.vec("Offset"),
                rot: e.vec("Rot"),
                size: e.vec("Size"),
            }),
            vibrations: entries(&root, "VibTrack", |e| SeqVibration {
                layer_flag: e.uint("LayerFlag"),
                start_time: e.float("StartTime"),
                seq_flag: e.uint("SeqFlag") as u16,
                length: e.int("Length") as i16,
                left_force_begin: e.float("LeftForceBegin"),
                left_force_end: e.float("LeftForceEnd"),
                right_force_begin: e.float("RightForceBegin"),
                right_force_end: e.float("RightForceEnd"),
            }),
            meshes: entries(&root, "MeshTrack", |e| SeqMesh {
                layer_flag: e.uint("LayerFlag"),
                start_time: e.float("StartTime"),
                seq_flag: e.uint("SeqFlag") as u16,
                mesh_act: e
                    .ints::<4>("MeshAct")
                    .map(|v| unsafe { SeqMeshAct::from_repr(v as u8) }),
                mesh_no: e.ints::<4>("MeshNo").map(|v| v as i32),
            }),
        })
    }

    /// This seq as a seq file: the bytes
    /// [`AnimationManager::attach_seq`](crate::bindings::Animation::AnimationManager::attach_seq)
    /// takes, or what to store as `<clip>_<n>_seq.bxm`. All 7 tracks are written, empty ones too,
    /// since a missing track is read from a node that does not exist. Floats are written so they
    /// read back as the same values.
    pub fn to_bxm(&self) -> Vec<u8> {
        let mut root = BxmNode::new("SeqRoot");
        root.push_child(seq_track("EffectTrack", &self.effects, |e| {
            let (source, id) = e.source();
            vec![
                ("LayerFlag", e.layer_flag.to_string()),
                ("StartTime", seq_float(e.start_time)),
                ("SeqFlag", e.seq_flag.to_string()),
                ("ControlType", e.control_type.to_string()),
                ("EffDataType", source.to_repr().to_string()),
                ("EffDataId", id.to_string()),
                (
                    "EffName",
                    e.mod_effect
                        .as_ref()
                        .map_or_else(String::new, |name| name.as_str().to_owned()),
                ),
                ("EffNo", e.eff_no.to_string()),
                ("PartsNo", e.parts_no.to_string()),
                ("Scale", seq_float(e.scale)),
                ("OffsetX", seq_float(e.offset.x)),
                ("OffsetY", seq_float(e.offset.y)),
                ("OffsetZ", seq_float(e.offset.z)),
                ("ParentSetId", e.parent_set_id.to_string()),
            ]
        }));
        root.push_child(seq_track("SeTrack", &self.sounds, |e| {
            vec![
                ("LayerFlag", e.layer_flag.to_string()),
                ("StartTime", seq_float(e.start_time)),
                ("SeqFlag", e.seq_flag.to_string()),
                ("EventName", e.event_name.clone()),
                ("PartsNo", e.parts_no.to_string()),
                ("Flag", e.flag.to_string()),
            ]
        }));
        root.push_child(seq_track("FlagsTrack", &self.flags, |e| {
            vec![
                ("LayerFlag", e.layer_flag.to_string()),
                ("StartTime", seq_float(e.start_time)),
                ("EndTime", seq_float(e.end_time)),
                ("Config", e.config.to_string()),
                ("Flag0", e.flags[0].to_string()),
                ("Flag1", e.flags[1].to_string()),
                ("FreeArg", seq_list(&e.free_args)),
            ]
        }));
        root.push_child(seq_track("SpeedTrack", &self.speeds, |e| {
            vec![
                ("LayerFlag", e.layer_flag.to_string()),
                ("StartTime", seq_float(e.start_time)),
                ("EndTime", seq_float(e.end_time)),
                ("SeqFlag", e.seq_flag.to_string()),
                ("Speed", seq_float(e.speed)),
            ]
        }));
        root.push_child(seq_track("AttackTrack", &self.attacks, |e| {
            vec![
                ("LayerFlag", e.layer_flag.to_string()),
                ("StartTime", seq_float(e.start_time)),
                ("EndTime", seq_float(e.end_time)),
                ("SeqFlag", e.seq_flag.to_string()),
                ("No", e.no.to_string()),
                ("Shape", e.shape.to_string()),
                ("Dir", e.dir.to_string()),
                ("Power", e.power.to_string()),
                ("PartsNo", e.parts_no.to_string()),
                ("Offset", seq_vec(e.offset)),
                ("Rot", seq_vec(e.rot)),
                ("Size", seq_vec(e.size)),
            ]
        }));
        root.push_child(seq_track("VibTrack", &self.vibrations, |e| {
            vec![
                ("LayerFlag", e.layer_flag.to_string()),
                ("StartTime", seq_float(e.start_time)),
                ("SeqFlag", e.seq_flag.to_string()),
                ("Length", e.length.to_string()),
                ("LeftForceBegin", seq_float(e.left_force_begin)),
                ("LeftForceEnd", seq_float(e.left_force_end)),
                ("RightForceBegin", seq_float(e.right_force_begin)),
                ("RightForceEnd", seq_float(e.right_force_end)),
            ]
        }));
        root.push_child(seq_track("MeshTrack", &self.meshes, |e| {
            vec![
                ("LayerFlag", e.layer_flag.to_string()),
                ("StartTime", seq_float(e.start_time)),
                ("SeqFlag", e.seq_flag.to_string()),
                ("MeshAct", seq_list(&e.mesh_act.map(|act| act.to_repr()))),
                ("MeshNo", seq_list(&e.mesh_no)),
            ]
        }));
        root.to_bytes()
    }
}

/// The entries of the track element `name`: its first `SeqNum` children by position.
fn entries<T>(root: &BxmNode, name: &str, read: impl Fn(&BxmNode) -> T) -> Vec<T> {
    let Some(track) = root.child(name) else {
        return Vec::new();
    };
    let count = usize::try_from(track.uint("SeqNum")).unwrap_or(0);
    track.children.iter().take(count).map(read).collect()
}

trait SeqValues {
    fn attr(&self, key: &str) -> &str;
    fn uint(&self, key: &str) -> u32;
    fn int(&self, key: &str) -> i32;
    fn float(&self, key: &str) -> f32;
    fn vec(&self, key: &str) -> cVec3;
    fn ints<const N: usize>(&self, key: &str) -> [i64; N];
}

impl SeqValues for BxmNode {
    fn attr(&self, key: &str) -> &str {
        self.get_attr(key).unwrap_or_default()
    }

    fn uint(&self, key: &str) -> u32 {
        leading_int(self.attr(key)) as u32
    }

    fn int(&self, key: &str) -> i32 {
        leading_int(self.attr(key)) as i32
    }

    fn float(&self, key: &str) -> f32 {
        leading_float(self.attr(key))
    }

    fn vec(&self, key: &str) -> cVec3 {
        let mut values = self.attr(key).split_whitespace().map(leading_float);
        cVec3::new(
            values.next().unwrap_or_default(),
            values.next().unwrap_or_default(),
            values.next().unwrap_or_default(),
        )
    }

    fn ints<const N: usize>(&self, key: &str) -> [i64; N] {
        let mut values = self.attr(key).split_whitespace().map(leading_int);
        std::array::from_fn(|_| values.next().unwrap_or_default())
    }
}

/// The number at the start of `text`, after any leading white space; 0 when there is none.
fn leading_int(text: &str) -> i64 {
    let text = text.trim_start();
    let end = text
        .char_indices()
        .find(|&(i, c)| !(c.is_ascii_digit() || (i == 0 && (c == '-' || c == '+'))))
        .map_or(text.len(), |(i, _)| i);
    text[..end].parse().unwrap_or_default()
}

/// The decimal number at the start of `text`, after any leading white space; 0 when there is
/// none.
fn leading_float(text: &str) -> f32 {
    let text = text.trim_start();
    (1..=text.len())
        .rev()
        .filter(|&end| text.is_char_boundary(end))
        .find_map(|end| text[..end].parse::<f64>().ok())
        .unwrap_or_default() as f32
}

/// A track element: `SeqNum` holds the entry count and every entry is 1 child, read back by
/// position. Empty values are left out, since the bxm writer stores an empty string as no string.
fn seq_track<T>(
    name: &str,
    entries: &[T],
    attributes: impl Fn(&T) -> Vec<(&'static str, String)>,
) -> BxmNode {
    let mut track = BxmNode::new(name).with_attr("SeqNum", entries.len().to_string());
    for entry in entries {
        let mut seq = BxmNode::new("Seq");
        for (key, value) in attributes(entry) {
            if !value.is_empty() {
                seq = seq.with_attr(key, value);
            }
        }
        track.push_child(seq);
    }
    track
}

/// `value` in the decimal form `atof` turns back into exactly `value`.
fn seq_float(value: f32) -> String {
    f64::from(value).to_string()
}

fn seq_vec(value: cVec3) -> String {
    format!(
        "{} {} {}",
        seq_float(value.x),
        seq_float(value.y),
        seq_float(value.z)
    )
}

fn seq_list<T: ToString>(values: &[T]) -> String {
    values
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(" ")
}
