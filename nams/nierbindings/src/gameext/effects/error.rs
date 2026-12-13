//! Why an effect could not be found, read, registered or played.
//!
//! The variants carry the data a caller needs to show the problem in its own words; the effect
//! code itself holds no message text.

use crate::bindings::Effect::EffectContainerKind;
use crate::bindings::hap::EffectResourceState;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EffectError {
    /// The bank is not loaded right now.
    BankNotLoaded { kind: EffectContainerKind, id: i32 },
    /// The bank is still loading or already counting down to its release.
    BankNotReady {
        kind: EffectContainerKind,
        id: i32,
        state: EffectResourceState,
    },
    /// The engine could not register the bank or one of the banks it pulls in, for lack of a
    /// name, a free bank or a heap; nothing stays registered.
    RegistrationRefused { kind: EffectContainerKind, id: i32 },
    /// The bank is loaded but holds no effect under this number.
    NoSuchEffect {
        kind: EffectContainerKind,
        id: i32,
        no: i32,
    },
    /// Banks of this kind cannot be read from disk.
    NotOnDisk { kind: EffectContainerKind },
    /// The archive could not be read; `reason` is what the archive reader reported.
    FileUnreadable { path: String, reason: String },
    /// The file at `path` is not a DAT archive.
    NotAnArchive { path: String },
    /// The archive has no file for this effect.
    FileMissing { path: String, file: String },
    /// The file inside the archive is not an effect file.
    FileNotAnEst { path: String, file: String },
    /// The effect number has no file in an archive; files exist for 0 to 1999.
    NumberOutOfRange { no: i32 },
    /// The bytes are not an effect file.
    NotAnEst,
    /// The effect file is damaged.
    InvalidEst { reason: String },
    /// A variant or an edited file has no records left.
    NoRecordsLeft,
    /// The bone number does not fit into a record.
    BoneOutOfRange { bone: u16 },
    /// A record index is past the end of the file.
    RecordOutOfRange { index: usize },
    /// A record has 27 slots, numbered 0 to 26.
    NoSuchSlot { slot: usize },
    /// The record has no entry in this slot.
    SlotAbsent { slot: usize },
    /// Every record needs this slot.
    RequiredSlot { slot: usize },
    /// The field runs past the end of its slot.
    FieldOutOfRange { slot: usize, offset: usize },
    /// The value is of another kind than the field, or outside its range.
    ValueDoesNotFit { slot: usize, offset: usize },
    /// The file could not be written.
    WriteFailed,
    /// Our bank already holds a different effect under this number.
    NumberTaken { no: i32 },
    /// Every number of the editor bank is in use; `retired` of them wait for nothing to play from
    /// the bank.
    NoFreeNumber { retired: usize },
    /// The bank failed to load, or the engine dropped it.
    BankFailed { kind: EffectContainerKind, id: i32 },
    /// The bank already holds effects that are not ours, or another owner has it.
    BankTaken { kind: EffectContainerKind, id: i32 },
    /// The name is not `<mod>:<name>` with two non-empty parts.
    InvalidName { name: String },
    /// The bank's list of effects is longer than expected or never ends; the bank was left
    /// unchanged.
    NodeListTooLong,
    /// The engine's pool of effect nodes is used up.
    NodePoolExhausted,
    /// The engine's pool of banks is used up.
    BankPoolExhausted,
    /// The effect heap has no room left for the bytes of an effect.
    HeapExhausted,
    /// The engine's pool of effect controllers is used up.
    NoController,
}
