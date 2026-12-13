//! Seq files written back from loaded seqs.
//!
//! A seq file is a bxm document: a root element with 1 child per track, each track holding its
//! entry count and 1 child per entry, and every value an attribute in text. Entries are read back
//! by position and values by attribute name, and a track that is missing is read from a node that
//! does not exist, so a written file holds all 7 tracks.

use crate::bindings::Animation::Motion::NodeSequenceData;

impl NodeSequenceData {
    /// This seq as a seq file: the bytes
    /// [`AnimationManager::attach_seq`](crate::bindings::Animation::AnimationManager::attach_seq)
    /// takes, or what to save as `<name>_seq.bxm`. All seven tracks are written, empty ones too.
    /// Floats are written so the game reads back the same values; start times snap to 1/30720 s
    /// again when it loads them.
    pub fn to_bxm(&self) -> Vec<u8> {
        self.to_seq_file().to_bxm()
    }
}
