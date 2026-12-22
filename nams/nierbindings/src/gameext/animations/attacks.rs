//! Attack boxes: the hit boxes an attack clip opens.
//!
//! They come from the attack track of the clip's seq. Each entry is a box placed on a bone of the
//! actor, with its attack number, shape, direction and power, and is live over a stretch of the
//! clip. The animation manager's seq table answers which entries are live at the current time.

use std::mem::{MaybeUninit, offset_of};
use std::ptr::{copy_nonoverlapping, null_mut};

use super::SeqAttack;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    SeqDataWrapper_GetAttackSequence, SeqDataWrapper_GetFlagArgs, SeqDataWrapper_GetFlags,
};
use crate::bindings::{
    Animation::{
        AnimationManager,
        Motion::{AttackSequenceMainData, AttackSequenceNode},
        SeqDataWrapper,
    },
    Hw::cVec3,
    Math::{Matrix4x4f, cVec4},
    cModel::{cModel, cModelWork::Camera::EulerOrder},
};

const MAX_ATTACK_ENTRIES: usize = 10;

/// One active `<AttackTrack>` entry of the playing mot's `_seq.bxm`: `offset`, `rot` and
/// `size` are relative to bone `parts` (-1 = the model).
#[derive(Clone, Copy)]
pub struct AttackEntry {
    pub no: u16,
    pub shape: u8,
    pub dir: u8,
    pub power: u16,
    pub parts: i16,
    pub offset: cVec3,
    pub rot: cVec3,
    pub size: cVec3,
}

impl SeqDataWrapper {
    /// The attack entries active at the current animation time.
    pub fn attack_entries(&mut self) -> Vec<AttackEntry> {
        let mut found: [*mut AttackSequenceMainData; MAX_ATTACK_ENTRIES] =
            [null_mut(); MAX_ATTACK_ENTRIES];
        let count = unsafe {
            SeqDataWrapper_GetAttackSequence(self, found.as_mut_ptr(), MAX_ATTACK_ENTRIES as i32)
        };
        let count = usize::try_from(count).unwrap_or(0).min(MAX_ATTACK_ENTRIES);
        found[..count]
            .iter()
            .filter_map(|&main| {
                if main.is_null() {
                    return None;
                }
                let mut node = MaybeUninit::<AttackSequenceNode>::uninit();
                // SAFETY: `main` points to the `main` field inside a live `AttackSequenceNode`.
                let node = unsafe {
                    let src = main.cast::<u8>().sub(offset_of!(AttackSequenceNode, main));
                    copy_nonoverlapping(
                        src,
                        node.as_mut_ptr().cast::<u8>(),
                        size_of::<AttackSequenceNode>(),
                    );
                    node.assume_init()
                };
                Some(AttackEntry {
                    no: node.main.no,
                    shape: node.main.shape,
                    dir: node.main.dir,
                    power: node.main.power,
                    parts: node.main.parts_no,
                    offset: cVec3::new(node.offset.x, node.offset.y, node.offset.z),
                    rot: cVec3::new(node.rot.x, node.rot.y, node.rot.z),
                    size: cVec3::new(node.size.x, node.size.y, node.size.z),
                })
            })
            .collect()
    }

    /// Active sequence flag bitmask for word `flag_index` (`0..2`), or 0 when out of range.
    #[allow(deprecated)]
    pub fn flags_at(&mut self, flag_index: u32) -> u32 {
        if flag_index >= 2 {
            return 0;
        }
        unsafe { SeqDataWrapper_GetFlags(self, flag_index) }
    }

    /// Copies active sequence flag arguments at `arg_index` (`0..4`, or negative for all 4) into `out_args`, returning the count written.
    #[allow(deprecated)]
    pub fn flag_args_at(&mut self, out_args: &mut [i16], arg_index: i32) -> i32 {
        if out_args.is_empty() || arg_index >= 4 {
            return 0;
        }
        let max_args = i32::try_from(out_args.len()).unwrap_or(i32::MAX);
        // SAFETY: `out_args` is writable for `max_args` elements and `arg_index < 4` stays within `free_args`.
        unsafe { SeqDataWrapper_GetFlagArgs(self, out_args.as_mut_ptr(), max_args, arg_index) }
    }
}

impl AnimationManager {
    /// The attack entries of the playing mot's `_seq.bxm` active right now.
    pub fn attack_entries(&mut self) -> Vec<AttackEntry> {
        self.seq_table.attack_entries()
    }
}

/// The world space volume an attack entry hits in.
#[derive(Clone, Copy, Debug)]
pub enum SeqAttackVolume {
    /// Shape 0: a sphere of radius `size.x`.
    Sphere { center: cVec3, radius: f32 },
    /// Shape 1: a capsule of radius `size.x` along the entry's local y axis, `size.y` to each
    /// side of its center.
    Capsule {
        start: cVec3,
        end: cVec3,
        radius: f32,
    },
    /// Shape 2: a box spanning `-size` to `size` in `matrix`.
    Box {
        matrix: Matrix4x4f,
        half_extents: cVec3,
    },
}

impl cModel {
    /// Where `attack` sits on this model right now: rotated by its `rot` (radians, turned z, y,
    /// then x) and moved by its `offset`, both in the space of bone `parts_no`, or of the model
    /// when that is -1 or no bone of this model. `None` for a shape other than 0 to 2.
    pub fn seq_attack_volume(&self, attack: &SeqAttack) -> Option<SeqAttackVolume> {
        let model = self.model_transform_0x10.m_Matrix;
        let base = if attack.parts_no == -1 {
            model
        } else {
            self.modelInfoExt
                .get_bone(attack.parts_no as u16)
                .map_or(model, |bone| Matrix4x4f {
                    x: bone.world_axis_x,
                    y: bone.world_axis_y,
                    z: bone.world_axis_z,
                    w: cVec4::new(
                        bone.m_vPosition.x,
                        bone.m_vPosition.y,
                        bone.m_vPosition.z,
                        bone.m_vPosition.w,
                    ),
                })
        };
        let mut local = Matrix4x4f::from_euler(&attack.rot, EulerOrder::ZYX);
        local.w = cVec4::new(attack.offset.x, attack.offset.y, attack.offset.z, 1.0);
        let world = local.with_first_row_transformed(&base);
        let center = cVec3::new(world.w.x, world.w.y, world.w.z);
        let along_y = |sign: f32| {
            cVec3::new(
                world.w.x + sign * attack.size.y * world.y.x,
                world.w.y + sign * attack.size.y * world.y.y,
                world.w.z + sign * attack.size.y * world.y.z,
            )
        };
        match attack.shape {
            0 => Some(SeqAttackVolume::Sphere {
                center,
                radius: attack.size.x,
            }),
            1 => Some(SeqAttackVolume::Capsule {
                start: along_y(1.0),
                end: along_y(-1.0),
                radius: attack.size.x,
            }),
            2 => Some(SeqAttackVolume::Box {
                matrix: world,
                half_extents: attack.size,
            }),
            _ => None,
        }
    }
}
