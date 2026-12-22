//! Bone constraints: the `.sop` file of a model.
//!
//! An object's archive can carry 1 `.sop` file. When the animation manager is initialised it takes
//! the first one from the object's own archive and keeps a pointer into it, so the constraints live
//! and go with the archive. On each tick that poses the bones, after the clips have posed them and
//! the bone expressions have run, the manager runs the constraints in file order while its update
//! flags allow it; initialisation allows it. A constraint writes the local rotation of 1 bone, or
//! for 1 kind its local translation, from the local rotation of another bone.

use crate::bindings::Animation::{AnimationManager, AnimationManagerUpdateFlags, SopName};
use crate::gameext::bytes::{Reader, Writer};

const SOP_MAGIC: &[u8; 4] = b"sop\0";
const SOP_VERSION: u32 = 0x2011_0911;
const SOP_HEADER_SIZE: usize = 12;
const SOP_RECORD_HEADER_SIZE: usize = 8;
const SOP_BONE_SIZE: usize = 8;
const SOP_VALUE_SIZE: usize = 12;
const SOP_FLOAT: u32 = 1;

/// A bone a constraint names, by part number. A negative part number names no bone, and the
/// record then does nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SopBone {
    pub name: SopName,
    pub part_no: i32,
}

/// A named value of a constraint, as stored. Only values of type 1 are read, as floats; a
/// constraint reads any other value, and a missing one, as 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SopValue {
    pub name: SopName,
    pub value_type: u32,
    pub bits: u32,
}

impl SopValue {
    /// A float value, the only type a constraint reads.
    pub fn float(name: SopName, value: f32) -> Self {
        Self {
            name,
            value_type: SOP_FLOAT,
            bits: value.to_bits(),
        }
    }

    /// The value when it is a float.
    pub fn as_float(&self) -> Option<f32> {
        (self.value_type == SOP_FLOAT).then(|| f32::from_bits(self.bits))
    }
}

/// The values of a constraint by kind, as its kind reads them. Angles are in degrees. A rate of 0
/// gives the output none of the input's turn, 1 all of it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SopConstraint {
    /// The output's local rotation becomes the input's, scaled by `rotate_rate`.
    CopyRotate { rotate_rate: f32 },
    /// The output's local rotation becomes the twist of the input's about an axis, scaled by
    /// `roll_rate`. The axis is -Z turned by `axis_angle`.
    AxisRoll { axis_angle: [f32; 2], roll_rate: f32 },
    /// As [`SopConstraint::AxisRoll`], with the rest of the input's turn added: the swing that
    /// moves the axis, scaled by `roll_rate1`, then the twist about it, scaled by `roll_rate0`.
    AxisRollBlend {
        axis_angle: [f32; 2],
        roll_rate0: f32,
        roll_rate1: f32,
    },
    /// The output turns so the Z axis of a frame follows the input. The frame is turned by
    /// `axis_angle`. How far the input turns the frame's Z axis is split into its share toward
    /// the frame's Y axis, scaled by `yaw_rate` and clamped to `yaw_limit`, and its share toward
    /// the frame's X axis, scaled by `pitch_rate` and clamped to `pitch_limit`.
    YawPitchRotate {
        axis_angle: [f32; 3],
        yaw_rate: f32,
        yaw_limit: [f32; 2],
        pitch_rate: f32,
        pitch_limit: [f32; 2],
    },
    /// The output moves instead of turning: its local translation becomes
    /// (`move_length` × m + `move_offset`) / 100 along -Z turned by `move_angle`. m is 0 while the
    /// input's local rotation leaves its axis, -Z turned by `axis_angle`, in place and 1 when it
    /// points the axis the opposite way, clamped to `move_range` / 100.
    AxisMove {
        axis_angle: [f32; 2],
        move_angle: [f32; 2],
        move_offset: f32,
        move_length: f32,
        move_range: [f32; 2],
    },
}

impl SopConstraint {
    /// The record kind of this constraint.
    pub fn kind(&self) -> SopName {
        match self {
            SopConstraint::CopyRotate { .. } => SopName::CopyRotate,
            SopConstraint::AxisRoll { .. } => SopName::AxisRoll,
            SopConstraint::AxisRollBlend { .. } => SopName::AxisRollBlend,
            SopConstraint::YawPitchRotate { .. } => SopName::YawPitchRotate,
            SopConstraint::AxisMove { .. } => SopName::AxisMove,
        }
    }

    /// The named values, in the order the shipped records hold them.
    pub fn values(&self) -> Vec<SopValue> {
        let f = SopValue::float;
        match *self {
            SopConstraint::CopyRotate { rotate_rate } => vec![f(SopName::RotateRate, rotate_rate)],
            SopConstraint::AxisRoll {
                axis_angle,
                roll_rate,
            } => vec![
                f(SopName::AxisAngle0, axis_angle[0]),
                f(SopName::AxisAngle1, axis_angle[1]),
                f(SopName::RollRate, roll_rate),
            ],
            SopConstraint::AxisRollBlend {
                axis_angle,
                roll_rate0,
                roll_rate1,
            } => vec![
                f(SopName::AxisAngle0, axis_angle[0]),
                f(SopName::AxisAngle1, axis_angle[1]),
                f(SopName::RollRate0, roll_rate0),
                f(SopName::RollRate1, roll_rate1),
            ],
            SopConstraint::YawPitchRotate {
                axis_angle,
                yaw_rate,
                yaw_limit,
                pitch_rate,
                pitch_limit,
            } => vec![
                f(SopName::AxisAngle0, axis_angle[0]),
                f(SopName::AxisAngle1, axis_angle[1]),
                f(SopName::AxisAngle2, axis_angle[2]),
                f(SopName::YawRate, yaw_rate),
                f(SopName::YawLimit0, yaw_limit[0]),
                f(SopName::YawLimit1, yaw_limit[1]),
                f(SopName::PitchRate, pitch_rate),
                f(SopName::PitchLimit0, pitch_limit[0]),
                f(SopName::PitchLimit1, pitch_limit[1]),
            ],
            SopConstraint::AxisMove {
                axis_angle,
                move_angle,
                move_offset,
                move_length,
                move_range,
            } => vec![
                f(SopName::AxisAngle0, axis_angle[0]),
                f(SopName::AxisAngle1, axis_angle[1]),
                f(SopName::MoveAngle0, move_angle[0]),
                f(SopName::MoveAngle1, move_angle[1]),
                f(SopName::MoveOffset, move_offset),
                f(SopName::MoveLength, move_length),
                f(SopName::MoveRange0, move_range[0]),
                f(SopName::MoveRange1, move_range[1]),
            ],
        }
    }
}

/// One constraint of a `.sop` file, as stored.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SopRecord {
    pub kind: SopName,
    pub outputs: Vec<SopBone>,
    pub inputs: Vec<SopBone>,
    pub values: Vec<SopValue>,
}

impl SopRecord {
    /// A record laid out like the shipped ones: the output bone, the input bone, the unnamed value
    /// every shipped record starts with, then the values of `constraint`.
    pub fn new(constraint: SopConstraint, output_part_no: i32, input_part_no: i32) -> Self {
        let mut values = vec![SopValue {
            name: SopName::UnnamedParam_64de2725,
            value_type: 0,
            bits: 0,
        }];
        values.extend(constraint.values());
        Self {
            kind: constraint.kind(),
            outputs: vec![SopBone {
                name: SopName::OutputObject,
                part_no: output_part_no,
            }],
            inputs: vec![SopBone {
                name: SopName::InputObject,
                part_no: input_part_no,
            }],
            values,
        }
    }

    /// The part number of the bone the constraint writes: the first output named `OutputObject`.
    pub fn output(&self) -> Option<i32> {
        self.outputs
            .iter()
            .find(|bone| bone.name == SopName::OutputObject)
            .map(|bone| bone.part_no)
    }

    /// The part number of the bone the constraint reads: the first input named `InputObject`.
    pub fn input(&self) -> Option<i32> {
        self.inputs
            .iter()
            .find(|bone| bone.name == SopName::InputObject)
            .map(|bone| bone.part_no)
    }

    /// The value `name` as a constraint reads it: the first value of that name when it is a
    /// float, else 0.
    pub fn value(&self, name: SopName) -> f32 {
        self.values
            .iter()
            .find(|value| value.name == name)
            .and_then(SopValue::as_float)
            .unwrap_or(0.0)
    }

    /// The constraint this record runs; `None` for a kind no constraint runs for.
    pub fn constraint(&self) -> Option<SopConstraint> {
        let v = |name| self.value(name);
        Some(match self.kind {
            SopName::CopyRotate => SopConstraint::CopyRotate {
                rotate_rate: v(SopName::RotateRate),
            },
            SopName::AxisRoll => SopConstraint::AxisRoll {
                axis_angle: [v(SopName::AxisAngle0), v(SopName::AxisAngle1)],
                roll_rate: v(SopName::RollRate),
            },
            SopName::AxisRollBlend => SopConstraint::AxisRollBlend {
                axis_angle: [v(SopName::AxisAngle0), v(SopName::AxisAngle1)],
                roll_rate0: v(SopName::RollRate0),
                roll_rate1: v(SopName::RollRate1),
            },
            SopName::YawPitchRotate => SopConstraint::YawPitchRotate {
                axis_angle: [
                    v(SopName::AxisAngle0),
                    v(SopName::AxisAngle1),
                    v(SopName::AxisAngle2),
                ],
                yaw_rate: v(SopName::YawRate),
                yaw_limit: [v(SopName::YawLimit0), v(SopName::YawLimit1)],
                pitch_rate: v(SopName::PitchRate),
                pitch_limit: [v(SopName::PitchLimit0), v(SopName::PitchLimit1)],
            },
            SopName::AxisMove => SopConstraint::AxisMove {
                axis_angle: [v(SopName::AxisAngle0), v(SopName::AxisAngle1)],
                move_angle: [v(SopName::MoveAngle0), v(SopName::MoveAngle1)],
                move_offset: v(SopName::MoveOffset),
                move_length: v(SopName::MoveLength),
                move_range: [v(SopName::MoveRange0), v(SopName::MoveRange1)],
            },
            _ => return None,
        })
    }

    fn size(&self) -> usize {
        SOP_RECORD_HEADER_SIZE
            + (self.outputs.len() + self.inputs.len()) * SOP_BONE_SIZE
            + self.values.len() * SOP_VALUE_SIZE
    }
}

/// A `.sop` file: the constraints, run in this order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SopFile {
    pub version: u32,
    pub records: Vec<SopRecord>,
}

impl Default for SopFile {
    fn default() -> Self {
        Self {
            version: SOP_VERSION,
            records: Vec::new(),
        }
    }
}

impl SopFile {
    /// Reads a `.sop` file, each record found through the offset table after the header; `None` when the magic is wrong or a read runs past the end, and the version is taken as it is.
    pub fn parse(bytes: &[u8]) -> Option<Self> {
        let r = Reader::new(bytes);
        if r.bytes_at(0, 4)? != SOP_MAGIC {
            return None;
        }
        let count = r.u32_at(8)? as usize;
        let records = r
            .u32s_at(SOP_HEADER_SIZE, count)?
            .into_iter()
            .map(|at| parse_sop_record(&r, at as usize))
            .collect::<Option<_>>()?;
        Some(Self {
            version: r.u32_at(4)?,
            records,
        })
    }

    /// The file, laid out like the shipped ones: the records in order, one after the other.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = Writer::new();
        w.bytes(SOP_MAGIC)
            .u32(self.version)
            .u32(u32::try_from(self.records.len()).expect("too many sop records"));
        let mut at = SOP_HEADER_SIZE + self.records.len() * 4;
        for record in &self.records {
            w.u32(u32::try_from(at).expect("sop file over 4 GiB"));
            at += record.size();
        }
        for record in &self.records {
            w.u32(u32::from(record.kind))
                .u8(sop_count(record.outputs.len()))
                .u8(sop_count(record.inputs.len()))
                .u8(sop_count(record.values.len()))
                .u8(0);
            for bone in record.outputs.iter().chain(&record.inputs) {
                w.u32(u32::from(bone.name)).i32(bone.part_no);
            }
            for value in &record.values {
                w.u32(u32::from(value.name))
                    .u32(value.value_type)
                    .u32(value.bits);
            }
        }
        w.finish()
    }
}

fn parse_sop_record(r: &Reader, at: usize) -> Option<SopRecord> {
    if !r.fits(at, 1, SOP_RECORD_HEADER_SIZE) {
        return None;
    }
    let outputs = r.u8_at(at + 4)? as usize;
    let inputs = r.u8_at(at + 5)? as usize;
    let values = r.u8_at(at + 6)? as usize;
    let bones_at = at.checked_add(SOP_RECORD_HEADER_SIZE)?;
    let total_bones = outputs.checked_add(inputs)?;
    if !r.fits(bones_at, total_bones, SOP_BONE_SIZE) {
        return None;
    }
    let values_at = bones_at.checked_add(total_bones.checked_mul(SOP_BONE_SIZE)?)?;
    if !r.fits(values_at, values, SOP_VALUE_SIZE) {
        return None;
    }
    let bone = |i: usize| {
        let p = bones_at + i * SOP_BONE_SIZE;
        Some(SopBone {
            name: sop_name(r.u32_at(p)?),
            part_no: r.i32_at(p + 4)?,
        })
    };
    Some(SopRecord {
        kind: sop_name(r.u32_at(at)?),
        outputs: (0..outputs).map(bone).collect::<Option<_>>()?,
        inputs: (outputs..total_bones).map(bone).collect::<Option<_>>()?,
        values: (0..values)
            .map(|i| {
                let p = values_at + i * SOP_VALUE_SIZE;
                Some(SopValue {
                    name: sop_name(r.u32_at(p)?),
                    value_type: r.u32_at(p + 4)?,
                    bits: r.u32_at(p + 8)?,
                })
            })
            .collect::<Option<_>>()?,
    })
}

fn sop_name(raw: u32) -> SopName {
    unsafe { SopName::new_unchecked(raw) }
}

fn sop_count(len: usize) -> u8 {
    u8::try_from(len).expect("a sop record holds at most 255 bones and 255 values")
}

impl AnimationManager {
    /// Whether this manager runs its bone constraints on the ticks it poses the bones.
    pub fn sop_enabled(&self) -> bool {
        self.update_flags
            .contains(AnimationManagerUpdateFlags::ApplySop)
    }

    /// Lets this manager run its bone constraints, or stops it; the bones keep what they were
    /// last given until something else writes them.
    pub fn set_sop_enabled(&mut self, enabled: bool) {
        self.update_flags
            .set_flag(AnimationManagerUpdateFlags::ApplySop, enabled);
    }

    /// The bone constraint file this manager runs, inside the object's loaded archive; `None` when
    /// the archive has none. The bytes end with the last record.
    pub fn sop_bytes(&self) -> Option<&[u8]> {
        let base = self.sop.file.cast::<u8>().cast_const();
        if base.is_null() {
            return None;
        }
        let word = |at: usize| unsafe { base.add(at).cast::<u32>().read_unaligned() } as usize;
        let byte = |at: usize| unsafe { *base.add(at) } as usize;
        let count = word(8);
        let mut end = SOP_HEADER_SIZE + count * 4;
        for i in 0..count {
            let at = word(SOP_HEADER_SIZE + i * 4);
            let size = SOP_RECORD_HEADER_SIZE
                + (byte(at + 4) + byte(at + 5)) * SOP_BONE_SIZE
                + byte(at + 6) * SOP_VALUE_SIZE;
            end = end.max(at + size);
        }
        Some(unsafe { std::slice::from_raw_parts(base, end) })
    }

    /// [`Self::sop_bytes`] as a file.
    pub fn sop_file(&self) -> Option<SopFile> {
        SopFile::parse(self.sop_bytes()?)
    }
}
