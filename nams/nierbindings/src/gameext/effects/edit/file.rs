use std::fs;
use std::path::Path;

use crate::gameext::est::validate::validate_est;
use crate::gameext::est::{self, Record};

use super::super::{EffectError, EffectName, ModEffectHandle, Readable};
use super::field::{Field, FieldKind, Fields};
use super::finalize::Finalize;
use super::problem::{Problem, check};
use super::slots::PART;

const PART_FLAG: Field = Field::new(PART, 0x04, FieldKind::U32);
/// `PART.flag[0]`: the record is never emitted.
const NEVER_EMITTED: u32 = 0x2000_0000;
/// The folder of a mod that holds its effect files, and their extension.
const MOD_FOLDER: &str = "effects";
const EXTENSION: &str = ".est";

/// An effect file opened for editing: its records in file order. A record keeps every byte it
/// was read with until one of its fields changes.
#[derive(Debug, Clone, Default)]
pub struct EffectFile {
    records: Vec<Record>,
}

impl EffectFile {
    /// A file without records.
    pub fn new() -> Self {
        Self::default()
    }

    /// The records of the file `source` gives.
    pub fn open(source: &(impl Readable + ?Sized)) -> Result<Self, EffectError> {
        let bytes = source.read()?;
        let records = est::parse(&bytes).ok_or(EffectError::NotAnEst)?;
        Ok(Self { records })
    }

    /// The records, in file order.
    pub fn records(&self) -> &[Record] {
        &self.records
    }

    /// Record `index`, to change in place; `Err(RecordOutOfRange)` past the last record.
    pub fn record_mut(&mut self, index: usize) -> Result<&mut Record, EffectError> {
        self.records
            .get_mut(index)
            .ok_or(EffectError::RecordOutOfRange { index })
    }

    /// Puts `record` in at `index`; the records from there on move one back. `index` may be the
    /// number of records, which appends it.
    pub fn insert(&mut self, index: usize, record: Record) -> Result<(), EffectError> {
        if index > self.records.len() {
            return Err(EffectError::RecordOutOfRange { index });
        }
        self.records.insert(index, record);
        Ok(())
    }

    /// Puts a copy of the record at `index` right after it.
    pub fn duplicate(&mut self, index: usize) -> Result<(), EffectError> {
        let record = self
            .records
            .get(index)
            .cloned()
            .ok_or(EffectError::RecordOutOfRange { index })?;
        self.insert(index + 1, record)
    }

    /// Takes record `index` out and returns it, the records after it moving up one; `Err(RecordOutOfRange)` past the last record.
    pub fn remove(&mut self, index: usize) -> Result<Record, EffectError> {
        if index >= self.records.len() {
            return Err(EffectError::RecordOutOfRange { index });
        }
        Ok(self.records.remove(index))
    }

    /// Moves the record at `from` to `to`; the records between close up.
    pub fn move_record(&mut self, from: usize, to: usize) -> Result<(), EffectError> {
        let record = self.remove(from)?;
        self.insert(to.min(self.records.len()), record)
    }

    /// Every reason a record never starts, by record in file order.
    pub fn problems(&self) -> Vec<Problem> {
        let mut problems = Vec::new();
        for (index, record) in self.records.iter().enumerate() {
            check(index, record, &mut problems);
        }
        problems
    }

    /// The bytes of the file, every record finalized.
    pub fn build(&self) -> Result<Vec<u8>, EffectError> {
        if self.records.is_empty() {
            return Err(EffectError::NoRecordsLeft);
        }
        let mut records = self.records.clone();
        for record in &mut records {
            record.finalize()?;
        }
        let bytes = est::build(&records);
        validate_est(&bytes).map_err(|reason| EffectError::InvalidEst { reason })?;
        Ok(bytes)
    }

    /// A copy in which only the record at `index` plays; every other record is never emitted.
    pub fn solo(&self, index: usize) -> Result<Self, EffectError> {
        if index >= self.records.len() {
            return Err(EffectError::RecordOutOfRange { index });
        }
        let mut copy = self.clone();
        for (at, record) in copy.records.iter_mut().enumerate() {
            if at != index && record.has(PART) {
                record.set_bits(PART_FLAG, NEVER_EMITTED, true)?;
            }
        }
        Ok(copy)
    }

    /// Writes the file into `mod_folder` as `effects/<name>.est`, where the mod loader reads it
    /// as `<mod>:<name>`, and puts it into the editor bank under `name` right away.
    pub fn save_to_mod(
        &self,
        mod_folder: &Path,
        name: &EffectName,
    ) -> Result<ModEffectHandle, EffectError> {
        let bytes = self.build()?;
        let folder = mod_folder.join(MOD_FOLDER);
        fs::create_dir_all(&folder).map_err(|_| EffectError::WriteFailed)?;
        let mut file_name = name.name().to_owned();
        file_name.push_str(EXTENSION);
        fs::write(folder.join(file_name), &bytes).map_err(|_| EffectError::WriteFailed)?;
        Ok(name.provide(bytes))
    }

    /// Builds the file and puts it into the editor bank under `name` at the next safe point.
    /// What played under `name` before goes on until it ends; new plays take this file.
    pub fn provide(&self, name: &EffectName) -> Result<ModEffectHandle, EffectError> {
        Ok(name.provide(self.build()?))
    }
}
