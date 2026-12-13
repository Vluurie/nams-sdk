//! HAP action documents.

pub mod metaparams;

use std::borrow::Cow;
use std::fmt;
use std::mem::discriminant;

use crate::bindings::Hw::cVec3;
use crate::gameext::hap::system::HapSystem;
use crate::gameext::threads::CanReadHap;
use encoding_rs::SHIFT_JIS;

/// One value of an element, in the type the class wrote it with.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub enum Value {
    F64(f64),
    F32(f32),
    U64(u64),
    I64(i64),
    U32(u32),
    I32(i32),
    U16(u16),
    I16(i16),
    U8(u8),
    I8(i8),
    Bool(bool),
    Text(Vec<u8>),
}

impl PartialEq for Value {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Value::F64(a), Value::F64(b)) => a.to_bits() == b.to_bits(),
            (Value::F32(a), Value::F32(b)) => a.to_bits() == b.to_bits(),
            (Value::U64(a), Value::U64(b)) => a == b,
            (Value::I64(a), Value::I64(b)) => a == b,
            (Value::U32(a), Value::U32(b)) => a == b,
            (Value::I32(a), Value::I32(b)) => a == b,
            (Value::U16(a), Value::U16(b)) => a == b,
            (Value::I16(a), Value::I16(b)) => a == b,
            (Value::U8(a), Value::U8(b)) => a == b,
            (Value::I8(a), Value::I8(b)) => a == b,
            (Value::Bool(a), Value::Bool(b)) => a == b,
            (Value::Text(a), Value::Text(b)) => a == b,
            _ => false,
        }
    }
}

impl Value {
    /// Borrows or decodes the text of a valid Shift-JIS string value.
    pub fn text(&self) -> Option<Cow<'_, str>> {
        let Self::Text(bytes) = self else { return None };
        SHIFT_JIS.decode_without_bom_handling_and_without_replacement(bytes)
    }

    /// The value of an integer or a bool; `None` for floats and text.
    pub fn integer(&self) -> Option<i128> {
        Some(match *self {
            Value::U64(v) => v.into(),
            Value::I64(v) => v.into(),
            Value::U32(v) => v.into(),
            Value::I32(v) => v.into(),
            Value::U16(v) => v.into(),
            Value::I16(v) => v.into(),
            Value::U8(v) => v.into(),
            Value::I8(v) => v.into(),
            Value::Bool(v) => v.into(),
            Value::F64(_) | Value::F32(_) | Value::Text(_) => return None,
        })
    }

    /// The value of a float; `None` for everything else.
    pub fn float(&self) -> Option<f64> {
        match *self {
            Value::F64(v) => Some(v),
            Value::F32(v) => Some(v.into()),
            _ => None,
        }
    }

    fn with_count(&self, len: usize) -> Option<Self> {
        Some(match self {
            Self::U8(_) => Self::U8(len.try_into().ok()?),
            Self::I8(_) => Self::I8(len.try_into().ok()?),
            Self::U16(_) => Self::U16(len.try_into().ok()?),
            Self::I16(_) => Self::I16(len.try_into().ok()?),
            Self::U32(_) => Self::U32(len.try_into().ok()?),
            Self::I32(_) => Self::I32(len.try_into().ok()?),
            Self::U64(_) => Self::U64(len.try_into().ok()?),
            Self::I64(_) => Self::I64(len.try_into().ok()?),
            _ => return None,
        })
    }
}

/// The vector type recorded by the archive in this run.
#[derive(Clone, Copy, Debug)]
pub struct XyzType(u32);

impl XyzType {
    /// Copies the registered vector type for use with owned documents from this run.
    pub fn get(hap: &impl CanReadHap) -> Option<Self> {
        Some(Self(HapSystem::get(hap).class_by_name("cVec4")?.type_id()))
    }
}

/// Why an element edit could not be applied.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FieldEditError {
    /// The replacement differs from the stored scalar type.
    WrongScalarType,
    /// The text contains NUL or cannot be represented losslessly in Shift-JIS.
    InvalidText,
    /// The element does not contain a typed XYZ field.
    ExpectedXyz,
    /// The count and entries do not form a counted list.
    ExpectedList,
    /// The supplied entry is missing its value element name.
    ExpectedValue,
    /// The requested index lies outside the list.
    IndexOutOfBounds,
    /// The new length does not fit the stored count.
    CountOverflow,
}

impl fmt::Display for FieldEditError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::WrongScalarType => "replacement has a different scalar type",
            Self::InvalidText => "text must be NUL-free and representable in Shift-JIS",
            Self::ExpectedXyz => "expected an XYZ field",
            Self::ExpectedList => "expected a counted list with matching entries",
            Self::ExpectedValue => "expected a list entry named value",
            Self::IndexOutOfBounds => "field index out of bounds",
            Self::CountOverflow => "list length exceeds its count field",
        })
    }
}

impl std::error::Error for FieldEditError {}

/// One element: the name and type id the class asked for, the values it wrote into the element
/// and the elements it opened inside.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Element {
    pub name: String,
    pub type_id: u32,
    pub values: Vec<Value>,
    pub children: Vec<Element>,
}

impl Element {
    /// An element name as a class passes it: Shift-JIS bytes.
    pub fn name_from_bytes(bytes: &[u8]) -> String {
        SHIFT_JIS.decode_without_bom_handling(bytes).0.into_owned()
    }

    /// Borrows this element for reading.
    pub fn as_ref(&self) -> ElementRef<'_> {
        ElementRef { element: self }
    }

    /// Borrows this element for editing.
    pub fn as_mut(&mut self) -> ElementMut<'_> {
        ElementMut { element: self }
    }
}

/// A read-only view of a document element.
#[derive(Clone, Copy, Debug)]
pub struct ElementRef<'a> {
    element: &'a Element,
}

impl<'a> ElementRef<'a> {
    /// The name written by the class.
    pub fn name(self) -> &'a str {
        &self.element.name
    }

    /// The type id written for this element.
    pub fn type_id(self) -> u32 {
        self.element.type_id
    }

    /// The scalar values in archive order.
    pub fn values(self) -> &'a [Value] {
        &self.element.values
    }

    /// The child elements in archive order.
    pub fn children(self) -> impl ExactSizeIterator<Item = Self> + DoubleEndedIterator {
        self.element.children.iter().map(Element::as_ref)
    }

    /// Copies the element and its descendants.
    pub fn to_owned(self) -> Element {
        self.element.clone()
    }

    /// Reads the three components of a vector field.
    pub fn xyz(self, ty: XyzType) -> Option<cVec3> {
        let [Value::F32(x), Value::F32(y), Value::F32(z)] = self.values() else {
            return None;
        };
        (self.type_id() == ty.0 && self.element.children.is_empty()).then(|| cVec3::new(*x, *y, *z))
    }

    fn list_count_index(self) -> Option<usize> {
        if !self.values().is_empty() {
            return None;
        }
        let children = &self.element.children;
        let index = children
            .iter()
            .take_while(|child| matches!(child.name.as_str(), "layer" | "link"))
            .count();
        let (count, entries) = children[index..].split_first()?;
        if !matches!(count.name.as_str(), "size" | "count") {
            return None;
        }
        let [value] = count.values.as_slice() else {
            return None;
        };
        (count.children.is_empty()
            && !matches!(value, Value::Bool(_))
            && value.integer()? == entries.len() as i128
            && entries.iter().all(|entry| entry.name == "value"))
        .then_some(index)
    }

    /// The value entries of a size- or count-prefixed field in document order.
    pub fn list_entries(self) -> Option<impl ExactSizeIterator<Item = Self> + DoubleEndedIterator> {
        Some(
            self.element.children[self.list_count_index()? + 1..]
                .iter()
                .map(Element::as_ref),
        )
    }
}

/// An exclusive view of a document element.
pub struct ElementMut<'a> {
    element: &'a mut Element,
}

impl ElementMut<'_> {
    /// Replaces a scalar at its archive index while preserving its type.
    pub fn set_value(&mut self, index: usize, value: Value) -> Result<(), FieldEditError> {
        let slot = self
            .element
            .values
            .get_mut(index)
            .ok_or(FieldEditError::IndexOutOfBounds)?;
        if discriminant(slot) != discriminant(&value) {
            return Err(FieldEditError::WrongScalarType);
        }
        if let Value::Text(bytes) = &value
            && (bytes.contains(&0) || value.text().is_none())
        {
            return Err(FieldEditError::InvalidText);
        }
        *slot = value;
        Ok(())
    }

    /// Encodes a string into an existing text slot without changing any other value.
    pub fn set_text(&mut self, index: usize, text: &str) -> Result<(), FieldEditError> {
        let slot = self
            .element
            .values
            .get_mut(index)
            .ok_or(FieldEditError::IndexOutOfBounds)?;
        let Value::Text(bytes) = slot else {
            return Err(FieldEditError::WrongScalarType);
        };
        if text.contains('\0') {
            return Err(FieldEditError::InvalidText);
        }
        if SHIFT_JIS
            .decode_without_bom_handling_and_without_replacement(bytes)
            .as_deref()
            == Some(text)
        {
            return Ok(());
        }
        let (encoded, _, errors) = SHIFT_JIS.encode(text);
        if errors || SHIFT_JIS.decode_without_bom_handling(&encoded).0 != text {
            return Err(FieldEditError::InvalidText);
        }
        *bytes = encoded.into_owned();
        Ok(())
    }

    /// Borrows the current contents for reading.
    pub fn as_ref(&self) -> ElementRef<'_> {
        self.element.as_ref()
    }

    /// Borrows the child at its index in archive order for editing.
    pub fn child_mut(&mut self, index: usize) -> Option<ElementMut<'_>> {
        self.element.children.get_mut(index).map(Element::as_mut)
    }

    /// Borrows a counted list entry by its index among the values.
    pub fn list_entry_mut(&mut self, index: usize) -> Result<ElementMut<'_>, FieldEditError> {
        let count = self
            .as_ref()
            .list_count_index()
            .ok_or(FieldEditError::ExpectedList)?;
        self.element.children[count + 1..]
            .get_mut(index)
            .map(Element::as_mut)
            .ok_or(FieldEditError::IndexOutOfBounds)
    }

    /// Writes the three components of a vector field.
    pub fn set_xyz(&mut self, ty: XyzType, xyz: cVec3) -> Result<(), FieldEditError> {
        self.as_ref().xyz(ty).ok_or(FieldEditError::ExpectedXyz)?;
        self.element
            .values
            .clone_from_slice(&xyz.to_array().map(Value::F32));
        Ok(())
    }

    /// Inserts a supplied value at an entry index, including the end of the list.
    pub fn insert_list_entry(
        &mut self,
        index: usize,
        entry: Element,
    ) -> Result<(), FieldEditError> {
        let count = self
            .as_ref()
            .list_count_index()
            .ok_or(FieldEditError::ExpectedList)?;
        let children = &mut self.element.children;
        let len = children.len() - count - 1;
        if index > len {
            return Err(FieldEditError::IndexOutOfBounds);
        }
        if entry.name != "value" {
            return Err(FieldEditError::ExpectedValue);
        }
        let next = children[count].values[0]
            .with_count(len + 1)
            .ok_or(FieldEditError::CountOverflow)?;
        children.insert(count + 1 + index, entry);
        children[count].values[0] = next;
        Ok(())
    }

    /// Removes the value at an entry index and updates the stored count.
    pub fn remove_list_entry(&mut self, index: usize) -> Result<Element, FieldEditError> {
        let count = self
            .as_ref()
            .list_count_index()
            .ok_or(FieldEditError::ExpectedList)?;
        let children = &mut self.element.children;
        let len = children.len() - count - 1;
        if index >= len {
            return Err(FieldEditError::IndexOutOfBounds);
        }
        let next = children[count].values[0]
            .with_count(len - 1)
            .ok_or(FieldEditError::CountOverflow)?;
        let entry = children.remove(count + 1 + index);
        children[count].values[0] = next;
        Ok(entry)
    }
}

/// The top-level elements of a list.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Document {
    pub elements: Vec<Element>,
}

impl Document {
    /// Borrows the top-level elements for reading in archive order.
    pub fn roots(&self) -> impl ExactSizeIterator<Item = ElementRef<'_>> + DoubleEndedIterator {
        self.elements.iter().map(Element::as_ref)
    }

    /// Borrows the top-level element at its index for editing.
    pub fn root_mut(&mut self, index: usize) -> Option<ElementMut<'_>> {
        self.elements.get_mut(index).map(Element::as_mut)
    }
}
