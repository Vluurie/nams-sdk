use std::ops::Range;

use crate::gameext::est::{Record, SLOTS};

use super::super::EffectError;

/// How a field is stored, little-endian.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldKind {
    U8,
    I8,
    U16,
    I16,
    U32,
    I32,
    F32,
}

impl FieldKind {
    /// Bytes the field takes.
    pub const fn width(self) -> usize {
        match self {
            FieldKind::U8 | FieldKind::I8 => 1,
            FieldKind::U16 | FieldKind::I16 => 2,
            FieldKind::U32 | FieldKind::I32 | FieldKind::F32 => 4,
        }
    }

    /// True for [`FieldKind::F32`], the one kind stored as a float.
    pub const fn is_float(self) -> bool {
        matches!(self, FieldKind::F32)
    }

    /// `number` as a value of this kind: a float as is, a whole number rounded.
    pub fn value(self, number: f64) -> Value {
        if self.is_float() {
            Value::Float(number as f32)
        } else {
            Value::Int(number.round() as i64)
        }
    }

    fn decode(self, bytes: &[u8]) -> Value {
        let mut word = [0; 4];
        word[..bytes.len()].copy_from_slice(bytes);
        match self {
            FieldKind::U8 => Value::Int(word[0].into()),
            FieldKind::I8 => Value::Int(i8::from_le_bytes([word[0]]).into()),
            FieldKind::U16 => Value::Int(u16::from_le_bytes([word[0], word[1]]).into()),
            FieldKind::I16 => Value::Int(i16::from_le_bytes([word[0], word[1]]).into()),
            FieldKind::U32 => Value::Int(u32::from_le_bytes(word).into()),
            FieldKind::I32 => Value::Int(i32::from_le_bytes(word).into()),
            FieldKind::F32 => Value::Float(f32::from_le_bytes(word)),
        }
    }

    /// The bytes of `value`, the first [`Self::width`] of them used; `None` when it is of
    /// another kind or out of range.
    fn encode(self, value: Value) -> Option<[u8; 4]> {
        let mut word = [0; 4];
        match (self, value) {
            (FieldKind::U8, Value::Int(v)) => {
                word[..1].copy_from_slice(&u8::try_from(v).ok()?.to_le_bytes())
            }
            (FieldKind::I8, Value::Int(v)) => {
                word[..1].copy_from_slice(&i8::try_from(v).ok()?.to_le_bytes())
            }
            (FieldKind::U16, Value::Int(v)) => {
                word[..2].copy_from_slice(&u16::try_from(v).ok()?.to_le_bytes())
            }
            (FieldKind::I16, Value::Int(v)) => {
                word[..2].copy_from_slice(&i16::try_from(v).ok()?.to_le_bytes())
            }
            (FieldKind::U32, Value::Int(v)) => {
                word.copy_from_slice(&u32::try_from(v).ok()?.to_le_bytes())
            }
            (FieldKind::I32, Value::Int(v)) => {
                word.copy_from_slice(&i32::try_from(v).ok()?.to_le_bytes())
            }
            (FieldKind::F32, Value::Float(v)) => word.copy_from_slice(&v.to_le_bytes()),
            _ => return None,
        }
        Some(word)
    }
}

/// A field of a record: its slot, its byte offset in the slot and how it is stored.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Field {
    pub slot: usize,
    pub offset: usize,
    pub kind: FieldKind,
}

impl Field {
    /// The field stored as `kind` at byte `offset` of slot `slot`, an index into [`SLOTS`]; nothing is checked until it is read or written.
    pub const fn new(slot: usize, offset: usize, kind: FieldKind) -> Self {
        Self { slot, offset, kind }
    }

    /// The byte range of the field in its slot; checked against the slot's size.
    fn range(self) -> Result<Range<usize>, EffectError> {
        let size = SLOTS
            .get(self.slot)
            .ok_or(EffectError::NoSuchSlot { slot: self.slot })?
            .size;
        let end = self.offset + self.kind.width();
        if end > size {
            return Err(EffectError::FieldOutOfRange {
                slot: self.slot,
                offset: self.offset,
            });
        }
        Ok(self.offset..end)
    }

    fn does_not_fit(self) -> EffectError {
        EffectError::ValueDoesNotFit {
            slot: self.slot,
            offset: self.offset,
        }
    }
}

/// The value of a field: whole numbers for the integer kinds, a float for [`FieldKind::F32`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Value {
    Int(i64),
    Float(f32),
}

impl Value {
    /// The value as an `f64`, whole number or float alike; an integer past 2^53 loses its lowest bits.
    pub fn number(self) -> f64 {
        match self {
            Value::Int(value) => value as f64,
            Value::Float(value) => f64::from(value),
        }
    }
}

/// Reading and writing the fields of a record where they sit. Every other byte of the record
/// stays as it was.
pub trait Fields {
    /// The value of `field`; `None` when the record has no entry in its slot or the field does
    /// not fit into the slot.
    fn field(&self, field: Field) -> Option<Value>;

    fn set_field(&mut self, field: Field, value: Value) -> Result<(), EffectError>;

    /// Sets or clears the bits of `mask` in an unsigned field.
    fn set_bits(&mut self, field: Field, mask: u32, on: bool) -> Result<(), EffectError> {
        let current = match self.field(field) {
            Some(Value::Int(current)) => current,
            Some(Value::Float(_)) => return Err(field.does_not_fit()),
            None => return Err(EffectError::SlotAbsent { slot: field.slot }),
        };
        let mask = i64::from(mask);
        let value = if on { current | mask } else { current & !mask };
        self.set_field(field, Value::Int(value))
    }
}

impl Fields for Record {
    fn field(&self, field: Field) -> Option<Value> {
        let range = field.range().ok()?;
        let bytes = self.raw(field.slot)?.get(range)?;
        Some(field.kind.decode(bytes))
    }

    fn set_field(&mut self, field: Field, value: Value) -> Result<(), EffectError> {
        let range = field.range()?;
        let word = field.kind.encode(value).ok_or(field.does_not_fit())?;
        let bytes = self
            .raw_mut(field.slot)
            .ok_or(EffectError::SlotAbsent { slot: field.slot })?
            .get_mut(range)
            .ok_or(EffectError::FieldOutOfRange {
                slot: field.slot,
                offset: field.offset,
            })?;
        bytes.copy_from_slice(&word[..field.kind.width()]);
        Ok(())
    }
}
