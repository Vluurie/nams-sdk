//! Seqs: the time lines that run with a clip.
//!
//! A seq is a `<clip>_<n>_seq.bxm` file attached to a clip node and read into tracks: effect,
//! sound and vibration keys, flag and speed ranges, attack boxes and mesh visibility keys. A clip
//! carries up to 4 seqs, and all clips of an animation manager share its 1 table of 24. The
//! tracks are read again every tick while the clip plays; stopping the clip plays the stop keys of
//! its seqs, and freeing it frees them.

use std::ffi::CStr;

use super::AnimSlot;
use crate::{
    CStrPtr,
    bindings::{
        Animation::{
            AnimationManager,
            Motion::{
                AnimationSequenceMeshNode, AnimationSequenceVibNode, AttackSequenceNode,
                NodeSequence, NodeSequenceData, NodeSequenceEffectTrackNode,
                NodeSequenceFlagTrackNode, NodeSequenceSeTrackNodeReal, NodeSequenceSpeedTrackNode,
            },
            MotionSeq,
        },
        app::Enums::eObj,
        funcgen::Funcs::{
            AnimationManager_AttachSeqToSlot, AnimationManager_FindSeqFile,
            AnimationManager_LoadSeqFile, AnimationManagerNodes_GetSlotSequenceNode,
            AnimationManagerNodes_ReleaseSlotSeqs,
        },
    },
    gameext::bxm_parser::BxmNode,
};

const SEQ_NAME_SIZE: usize = 32;
const SEQ_FILE_EXT: &[u8] = b"_seq.bxm";

impl AnimationManager {
    /// The clip on `slot` when it can carry seqs.
    #[allow(deprecated)]
    pub fn seq_node(&self, slot: AnimSlot) -> Option<&NodeSequence> {
        unsafe {
            AnimationManagerNodes_GetSlotSequenceNode(
                (&raw const self.nodes).cast_mut(),
                slot.raw(),
            )
            .as_ref()
        }
    }

    /// Mutable [`Self::seq_node`].
    #[allow(deprecated)]
    pub fn seq_node_mut(&mut self, slot: AnimSlot) -> Option<&mut NodeSequence> {
        unsafe { AnimationManagerNodes_GetSlotSequenceNode(&mut self.nodes, slot.raw()).as_mut() }
    }

    /// Attaches the seq file `<name>_seq.bxm` of the loaded motion packs to the clip on `slot`.
    /// Returns the seq's position on that clip; `None` when the file is missing, the clip cannot
    /// carry seqs or already carries four, all 24 seqs of the manager are in use, the manager's
    /// clips are not bound, or the file name does not fit the game's name buffers.
    #[allow(deprecated)]
    pub fn load_seq(&mut self, name: &CStr, slot: AnimSlot) -> Option<u32> {
        if !self.seq_name_fits(name.to_bytes()) {
            return None;
        }
        u32::try_from(unsafe { AnimationManager_LoadSeqFile(self, name.as_cptr(), slot.raw()) })
            .ok()
    }

    /// [`Self::load_seq`] from the bytes of a seq file, attached under `name`. The bytes are only
    /// read during the call; `None` also when they are no complete bxm file.
    #[allow(deprecated)]
    pub fn attach_seq(&mut self, bxm: &[u8], name: &CStr, slot: AnimSlot) -> Option<u32> {
        let len = name.to_bytes().len();
        if len == 0 || len >= SEQ_NAME_SIZE || BxmNode::from_bytes(bxm).is_err() {
            return None;
        }
        u32::try_from(unsafe {
            AnimationManager_AttachSeqToSlot(
                self,
                bxm.as_ptr().cast_mut().cast(),
                name.as_cptr(),
                slot.raw(),
            )
        })
        .ok()
    }

    /// Frees every seq attached to the clip on `slot`, without playing the keys a seq plays when
    /// its clip stops.
    #[allow(deprecated)]
    pub fn release_seqs(&mut self, slot: AnimSlot) {
        unsafe { AnimationManagerNodes_ReleaseSlotSeqs(&mut self.nodes, slot.raw()) }
    }

    /// The seq file attached for `name`, looked up pack by pack in order, each with its own
    /// prefix. Returns the pack, the file's name in that pack's archive and its bytes; `None`
    /// when no loaded pack holds it or the name overruns the 32-byte file name buffers.
    #[allow(deprecated)]
    pub fn seq_file(&self, name: &CStr) -> Option<(usize, &str, &[u8])> {
        if !self.seq_name_fits(name.to_bytes()) {
            return None;
        }
        let data = unsafe {
            AnimationManager_FindSeqFile((self as *const Self).cast_mut(), name.as_cptr())
        }
        .cast::<u8>()
        .cast_const();
        if data.is_null() {
            return None;
        }
        self.motion_packs
            .iter()
            .enumerate()
            .filter(|(_, pack)| pack.is_loaded())
            .find_map(|(index, pack)| {
                let (file, bytes) = pack.file_at(data)?;
                Some((index, file, bytes))
            })
    }

    /// Whether the file names the seq lookup builds from `name` fit the game's 32-byte buffers,
    /// which end the game when overrun: `<pack prefix>_<name>_seq.bxm` when `name` starts with a
    /// digit or has at most 6 characters (a 5-character name is tried with a leading `0` first),
    /// else `<name>_seq.bxm`, or a 64-byte path when `name` holds a slash.
    fn seq_name_fits(&self, name: &[u8]) -> bool {
        if name.is_empty() || name.len() >= SEQ_NAME_SIZE {
            return false;
        }
        if !name[0].is_ascii_digit() && name.len() > 6 {
            let size = if name.iter().any(|&c| c == b'/' || c == b'\\') {
                64
            } else {
                32
            };
            return name.len() + SEQ_FILE_EXT.len() < size;
        }
        let longest = if name.len() == 5 { 6 } else { name.len() };
        self.motion_packs
            .iter()
            .filter(|pack| pack.archive != eObj::OBJ_INVALID)
            .all(|pack| {
                let prefix = pack
                    .prefix
                    .iter()
                    .position(|&c| c == 0)
                    .unwrap_or(pack.prefix.len());
                prefix + 1 + longest + SEQ_FILE_EXT.len() < 32
            })
    }
}

impl NodeSequence {
    /// The seqs attached to this clip, in the order they were attached.
    pub fn seqs(&self) -> impl Iterator<Item = &MotionSeq> {
        let table = unsafe { self.seq_table.as_ref() };
        let count = self.seq_count.clamp(0, 4) as usize;
        self.seq_indices[..count].iter().filter_map(move |&index| {
            let seq = *table?.seqs.get(usize::try_from(index).ok()?)?;
            unsafe { seq.as_ref() }
        })
    }

    /// Mutable [`Self::seqs`].
    pub fn seqs_mut(&mut self) -> impl Iterator<Item = &mut MotionSeq> {
        let table = unsafe { self.seq_table.as_ref() };
        let count = self.seq_count.clamp(0, 4) as usize;
        self.seq_indices[..count].iter().filter_map(move |&index| {
            let seq = *table?.seqs.get(usize::try_from(index).ok()?)?;
            unsafe { seq.as_mut() }
        })
    }
}

impl MotionSeq {
    /// The name the seq was attached under.
    pub fn name(&self) -> &CStr {
        let bytes: &[u8; SEQ_NAME_SIZE] = unsafe { &*(&raw const self.name).cast() };
        CStr::from_bytes_until_nul(bytes).unwrap_or_default()
    }
}

unsafe fn track<'a, T>(nodes: *mut T, count: i64) -> &'a [T] {
    match usize::try_from(count) {
        Ok(len) if len > 0 && !nodes.is_null() => unsafe { std::slice::from_raw_parts(nodes, len) },
        _ => &[],
    }
}

unsafe fn track_mut<'a, T>(nodes: *mut T, count: i64) -> &'a mut [T] {
    match usize::try_from(count) {
        Ok(len) if len > 0 && !nodes.is_null() => unsafe {
            std::slice::from_raw_parts_mut(nodes, len)
        },
        _ => &mut [],
    }
}

impl NodeSequenceData {
    /// Effect keys.
    pub fn effects(&self) -> &[NodeSequenceEffectTrackNode] {
        unsafe { track(self.effect_track.nodes, self.effect_track.count.into()) }
    }

    /// Mutable [`Self::effects`].
    pub fn effects_mut(&mut self) -> &mut [NodeSequenceEffectTrackNode] {
        unsafe { track_mut(self.effect_track.nodes, self.effect_track.count.into()) }
    }

    /// Sound keys.
    pub fn sounds(&self) -> &[NodeSequenceSeTrackNodeReal] {
        unsafe { track(self.se_track.nodes, self.se_track.count.into()) }
    }

    /// Mutable [`Self::sounds`].
    pub fn sounds_mut(&mut self) -> &mut [NodeSequenceSeTrackNodeReal] {
        unsafe { track_mut(self.se_track.nodes, self.se_track.count.into()) }
    }

    /// Flag ranges.
    pub fn flags(&self) -> &[NodeSequenceFlagTrackNode] {
        unsafe { track(self.flags_track.nodes, self.flags_track.count.into()) }
    }

    /// Mutable [`Self::flags`].
    pub fn flags_mut(&mut self) -> &mut [NodeSequenceFlagTrackNode] {
        unsafe { track_mut(self.flags_track.nodes, self.flags_track.count.into()) }
    }

    /// Playback speed ranges.
    pub fn speeds(&self) -> &[NodeSequenceSpeedTrackNode] {
        unsafe { track(self.speed_track.nodes, self.speed_track.count.into()) }
    }

    /// Mutable [`Self::speeds`].
    pub fn speeds_mut(&mut self) -> &mut [NodeSequenceSpeedTrackNode] {
        unsafe { track_mut(self.speed_track.nodes, self.speed_track.count.into()) }
    }

    /// Attack hit box ranges.
    pub fn attacks(&self) -> &[AttackSequenceNode] {
        unsafe { track(self.attack_track.nodes, self.attack_track.count.into()) }
    }

    /// Mutable [`Self::attacks`].
    pub fn attacks_mut(&mut self) -> &mut [AttackSequenceNode] {
        unsafe { track_mut(self.attack_track.nodes, self.attack_track.count.into()) }
    }

    /// Controller vibration keys.
    pub fn vibrations(&self) -> &[AnimationSequenceVibNode] {
        unsafe { track(self.vib_track.nodes, self.vib_track.count.into()) }
    }

    /// Mutable [`Self::vibrations`].
    pub fn vibrations_mut(&mut self) -> &mut [AnimationSequenceVibNode] {
        unsafe { track_mut(self.vib_track.nodes, self.vib_track.count.into()) }
    }

    /// Mesh show and hide keys.
    pub fn meshes(&self) -> &[AnimationSequenceMeshNode] {
        unsafe { track(self.mesh_track.nodes, self.mesh_track.count.into()) }
    }

    /// Mutable [`Self::meshes`].
    pub fn meshes_mut(&mut self) -> &mut [AnimationSequenceMeshNode] {
        unsafe { track_mut(self.mesh_track.nodes, self.mesh_track.count.into()) }
    }
}
