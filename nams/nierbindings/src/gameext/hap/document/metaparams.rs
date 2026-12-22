//! Meta-parameters of layout placements and generator items.

use std::fmt;

use crate::bindings::lib::TypeId;
use crate::gameext::scenestate::crc32;

use super::{Document, Element, ElementMut, ElementRef, Value};

pub use MetaParamsMut as LayoutParamsMut;
pub use MetaParamsRef as LayoutParamsRef;

const INT: u32 = 0x1451_dab1;
const UINT: u32 = 0x562e_f932;
const FLOAT: u32 = 0xc9a5_5e95;
const BOOL: u32 = 0x5581_3692;
const STRING: u32 = 0xfffb_77c9;
const ROUTE: u32 = 0xa64a_a8b6;
const MATRIX: u32 = 0xba69_fd65;
const ACTION: u32 = 0x5f4c_b613;

/// The class code and target ID stored in a parameter reference.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ParamPuid {
    pub code: u32,
    pub id: u32,
}

/// A parameter body in its archived type, with strings borrowed as Shift-JIS bytes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MetaParamValue<'a> {
    Empty,
    Int(i32),
    UInt(u32),
    Float(f32),
    Bool(bool),
    String(&'a [u8]),
    RoutePuid(ParamPuid),
    MatrixPuid { target: ParamPuid, n_parts: i32 },
    ActionPuid(ParamPuid),
    Other(u32),
}

impl MetaParamValue<'_> {
    /// The file code for this body.
    pub fn code(self) -> u32 {
        match self {
            Self::Empty => 0,
            Self::Int(_) => INT,
            Self::UInt(_) => UINT,
            Self::Float(_) => FLOAT,
            Self::Bool(_) => BOOL,
            Self::String(_) => STRING,
            Self::RoutePuid(_) => ROUTE,
            Self::MatrixPuid { .. } => MATRIX,
            Self::ActionPuid(_) => ACTION,
            Self::Other(code) => code,
        }
    }

    fn scalar(self) -> Option<Value> {
        Some(match self {
            Self::Int(v) => Value::I32(v),
            Self::UInt(v) => Value::U32(v),
            Self::Float(v) => Value::F32(v),
            Self::Bool(v) => Value::Bool(v),
            Self::String(v) => Value::Text(v.to_vec()),
            _ => return None,
        })
    }

    fn reference(self) -> Option<(usize, ParamPuid)> {
        match self {
            Self::ActionPuid(puid) => Some((0, puid)),
            Self::RoutePuid(puid) => Some((1, puid)),
            Self::MatrixPuid { target, .. } => Some((2, target)),
            _ => None,
        }
    }

    /// Creates input fields for a named entry to be read by the native archive.
    pub fn archive_input(self, name: &[u8]) -> Result<Document, MetaParamError> {
        check_text(name)?;
        self.check_authored()?;
        let mut fields = vec![
            leaf("name", Value::Text(name.to_vec())),
            leaf("code", Value::U32(self.code())),
        ];
        if let Some(scalar) = self.scalar() {
            fields.push(leaf("body", scalar));
        } else if let Some((depth, puid)) = self.reference() {
            let mut children = vec![
                leaf("code", Value::U32(puid.code)),
                leaf("id", Value::U32(puid.id)),
            ];
            for _ in 0..depth {
                children = vec![branch("id", children)];
            }
            if let Self::MatrixPuid { n_parts, .. } = self {
                children.push(matrix_parts(n_parts));
            }
            fields.push(branch("body", children));
        }
        Ok(Document {
            elements: vec![branch(
                "param",
                vec![leaf("count", Value::U64(1)), branch("value", fields)],
            )],
        })
    }

    fn check_authored(self) -> Result<(), MetaParamError> {
        match self {
            Self::String(bytes) => check_text(bytes),
            Self::Other(code) => Err(MetaParamError::UnsupportedCode(code)),
            _ => Ok(()),
        }
    }
}

/// Why a placement parameter could not be read or changed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MetaParamError {
    ExpectedPlacement,
    ExpectedGeneratorItems,
    InvalidBlock,
    InvalidEntry,
    InvalidBody(u32),
    InvalidText,
    WrongType,
    IndexOutOfBounds,
    UnsupportedCode(u32),
    MissingLayout(u32),
    ArchiveRefused,
    ChangedOnRead,
}

impl fmt::Display for MetaParamError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ExpectedPlacement => f.write_str("expected a layout placement"),
            Self::ExpectedGeneratorItems => {
                f.write_str("expected an EnemyGenerator action with a counted items list")
            }
            Self::InvalidBlock => f.write_str("expected a param block with a matching count"),
            Self::InvalidEntry => f.write_str("expected a named parameter entry with a type code"),
            Self::InvalidBody(code) => write!(f, "invalid body for parameter code {code:#010x}"),
            Self::InvalidText => f.write_str("parameter text contains a NUL byte"),
            Self::WrongType => f.write_str("the replacement has a different parameter type"),
            Self::IndexOutOfBounds => f.write_str("index is outside the list"),
            Self::UnsupportedCode(code) => write!(f, "cannot author parameter code {code:#010x}"),
            Self::MissingLayout(id) => write!(f, "layout {id:#010x} is not loaded"),
            Self::ArchiveRefused => f.write_str("the parameter archive refused the block"),
            Self::ChangedOnRead => f.write_str("the parameter block changed during native parsing"),
        }
    }
}

impl std::error::Error for MetaParamError {}

fn leaf(name: &str, value: Value) -> Element {
    Element {
        name: name.into(),
        values: vec![value],
        ..Element::default()
    }
}

fn branch(name: &str, children: Vec<Element>) -> Element {
    Element {
        name: name.into(),
        children,
        ..Element::default()
    }
}

fn matrix_parts(value: i32) -> Element {
    Element {
        type_id: u32::from(TypeId::Int),
        ..leaf("nParts", Value::I32(value))
    }
}

fn check_text(bytes: &[u8]) -> Result<(), MetaParamError> {
    if bytes.contains(&0) {
        Err(MetaParamError::InvalidText)
    } else {
        Ok(())
    }
}

fn scalar(element: &Element) -> Option<&Value> {
    match (element.children.as_slice(), element.values.as_slice()) {
        ([], [value]) => Some(value),
        _ => None,
    }
}

fn read_puid(mut element: &Element, depth: usize) -> Option<ParamPuid> {
    for _ in 0..depth {
        let [id] = element.children.as_slice() else {
            return None;
        };
        if !element.values.is_empty() || id.name != "id" {
            return None;
        }
        element = id;
    }
    let [code, id] = element.children.as_slice() else {
        return None;
    };
    if !element.values.is_empty() || code.name != "code" || id.name != "id" {
        return None;
    }
    let Value::U32(code) = scalar(code)? else {
        return None;
    };
    let Value::U32(id) = scalar(id)? else {
        return None;
    };
    Some(ParamPuid {
        code: *code,
        id: *id,
    })
}

fn read_matrix(body: &Element) -> Option<MetaParamValue<'_>> {
    let (id, rest) = body.children.split_first()?;
    if !body.values.is_empty() || id.name != "id" {
        return None;
    }
    let n_parts = match rest {
        [] => -1,
        [parts] if parts.name == "nParts" => {
            let Value::I32(value) = scalar(parts)? else {
                return None;
            };
            *value
        }
        _ => return None,
    };
    Some(MetaParamValue::MatrixPuid {
        target: read_puid(id, 1)?,
        n_parts,
    })
}

fn decode(code: u32, body: &Element) -> Result<MetaParamValue<'_>, MetaParamError> {
    let invalid = MetaParamError::InvalidBody(code);
    Ok(match (code, scalar(body)) {
        (INT, Some(Value::I32(v))) => MetaParamValue::Int(*v),
        (UINT, Some(Value::U32(v))) => MetaParamValue::UInt(*v),
        (FLOAT, Some(Value::F32(v))) => MetaParamValue::Float(*v),
        (BOOL, Some(Value::Bool(v))) => MetaParamValue::Bool(*v),
        (STRING, Some(Value::Text(v))) => {
            check_text(v)?;
            MetaParamValue::String(v)
        }
        (ROUTE, _) => MetaParamValue::RoutePuid(read_puid(body, 1).ok_or(invalid)?),
        (MATRIX, _) => read_matrix(body).ok_or(invalid)?,
        (ACTION, _) => MetaParamValue::ActionPuid(read_puid(body, 0).ok_or(invalid)?),
        (0 | INT | UINT | FLOAT | BOOL | STRING, _) => return Err(invalid),
        _ => MetaParamValue::Other(code),
    })
}

/// A named parameter borrowed from its placement block.
#[derive(Clone, Copy, Debug)]
pub struct MetaParamRef<'a> {
    pub name: &'a [u8],
    pub value: MetaParamValue<'a>,
    entry: &'a Element,
    block: &'a Element,
}

impl<'a> MetaParamRef<'a> {
    fn read(block: &'a Element, entry: &'a Element) -> Result<Self, MetaParamError> {
        let [name, code, rest @ ..] = entry.children.as_slice() else {
            return Err(MetaParamError::InvalidEntry);
        };
        if entry.name != "value"
            || !entry.values.is_empty()
            || name.name != "name"
            || code.name != "code"
        {
            return Err(MetaParamError::InvalidEntry);
        }
        let Some(Value::Text(name)) = scalar(name) else {
            return Err(MetaParamError::InvalidEntry);
        };
        let Some(Value::U32(code)) = scalar(code) else {
            return Err(MetaParamError::InvalidEntry);
        };
        check_text(name)?;
        let value = match (*code, rest) {
            (0, []) => MetaParamValue::Empty,
            (_, [body]) if body.name == "body" => decode(*code, body)?,
            _ => return Err(MetaParamError::InvalidBody(*code)),
        };
        Ok(Self {
            name,
            value,
            entry,
            block,
        })
    }

    /// The full body tree, including fields of unfamiliar registered types.
    pub fn body(self) -> Option<ElementRef<'a>> {
        self.entry.children.get(2).map(Element::as_ref)
    }

    /// Copies the entry with the element types needed to insert it in another placement.
    pub fn to_owned(self) -> MetaParamEntry {
        MetaParamEntry {
            entry: self.entry.clone(),
            block_type: self.block.type_id,
            count_type: self.block.children[0].type_id,
        }
    }
}

/// An owned parameter entry with its native archive element types.
#[derive(Clone, Debug)]
pub struct MetaParamEntry {
    entry: Element,
    block_type: u32,
    count_type: u32,
}

fn placement(element: &Element) -> Result<(), MetaParamError> {
    if element.name == "value"
        && element.children.iter().any(|e| e.name == "id")
        && element.children.iter().any(|e| e.name == "objId")
    {
        Ok(())
    } else {
        Err(MetaParamError::ExpectedPlacement)
    }
}

fn generator_item_position(
    action: &Element,
    index: usize,
) -> Result<(usize, usize), MetaParamError> {
    let code = action
        .children
        .iter()
        .find(|field| field.name == "code")
        .and_then(scalar);
    if action.name != "action" || code != Some(&Value::U32(crc32("EnemyGenerator"))) {
        return Err(MetaParamError::ExpectedGeneratorItems);
    }
    let mut lists = action
        .children
        .iter()
        .enumerate()
        .filter(|(_, field)| field.name == "items");
    let (list_index, items) = lists.next().ok_or(MetaParamError::ExpectedGeneratorItems)?;
    if lists.next().is_some() {
        return Err(MetaParamError::ExpectedGeneratorItems);
    }
    let first = items
        .as_ref()
        .list_count_index()
        .ok_or(MetaParamError::ExpectedGeneratorItems)?
        + 1;
    if index >= items.children.len() - first {
        return Err(MetaParamError::IndexOutOfBounds);
    }
    Ok((list_index, first + index))
}

fn block_index(fields: &[Element]) -> Result<Option<usize>, MetaParamError> {
    let mut found = fields
        .iter()
        .enumerate()
        .filter(|(_, field)| field.name == "param");
    let Some((index, block)) = found.next() else {
        return Ok(None);
    };
    if found.next().is_some() || !block.values.is_empty() {
        return Err(MetaParamError::InvalidBlock);
    }
    let Some((count, entries)) = block.children.split_first() else {
        return Err(MetaParamError::InvalidBlock);
    };
    if count.name != "count" || scalar(count) != Some(&Value::U64(entries.len() as u64)) {
        return Err(MetaParamError::InvalidBlock);
    }
    for entry in entries {
        MetaParamRef::read(block, entry)?;
    }
    Ok(Some(index))
}

/// The ordered parameters of one object entry, including an omitted empty block.
#[derive(Clone, Copy, Debug)]
pub struct MetaParamsRef<'a> {
    block: Option<&'a Element>,
}

impl<'a> MetaParamsRef<'a> {
    fn from_fields(fields: &'a [Element]) -> Result<Self, MetaParamError> {
        Ok(Self {
            block: block_index(fields)?.map(|i| &fields[i]),
        })
    }

    /// The number of named entries.
    pub fn len(self) -> usize {
        self.block.map_or(0, |block| block.children.len() - 1)
    }

    /// Whether this placement has no named entries.
    pub fn is_empty(self) -> bool {
        self.len() == 0
    }

    /// Reads each entry in archive order, including repeated names.
    pub fn entries(
        self,
    ) -> impl ExactSizeIterator<Item = Result<MetaParamRef<'a>, MetaParamError>> + DoubleEndedIterator
    {
        (0..self.len()).map(move |index| self.get(index))
    }

    /// Copies an explicitly present block with all its archive element types.
    pub fn to_owned(self) -> Option<MetaParamBlock> {
        Some(MetaParamBlock {
            document: Document {
                elements: vec![self.block?.clone()],
            },
        })
    }

    /// Reads the parameter at its index in archive order.
    pub fn get(self, index: usize) -> Result<MetaParamRef<'a>, MetaParamError> {
        let block = self.block.ok_or(MetaParamError::IndexOutOfBounds)?;
        let entry = block.children[1..]
            .get(index)
            .ok_or(MetaParamError::IndexOutOfBounds)?;
        MetaParamRef::read(block, entry)
    }
}

/// An exclusive view of an object entry's ordered parameters.
pub struct MetaParamsMut<'a> {
    fields: &'a mut Vec<Element>,
    block: Option<usize>,
}

impl<'a> MetaParamsMut<'a> {
    fn from_fields(fields: &'a mut Vec<Element>) -> Result<Self, MetaParamError> {
        Ok(Self {
            block: block_index(fields)?,
            fields,
        })
    }

    /// Borrows the current entries for reading.
    pub fn as_ref(&self) -> MetaParamsRef<'_> {
        MetaParamsRef {
            block: self.block.map(|i| &self.fields[i]),
        }
    }

    fn entry_mut(&mut self, index: usize) -> Result<&mut Element, MetaParamError> {
        let at = self.block.ok_or(MetaParamError::IndexOutOfBounds)?;
        self.fields[at].children[1..]
            .get_mut(index)
            .ok_or(MetaParamError::IndexOutOfBounds)
    }

    /// Changes a name while preserving its type, body and position.
    pub fn rename(&mut self, index: usize, name: &[u8]) -> Result<(), MetaParamError> {
        check_text(name)?;
        self.entry_mut(index)?.children[0].values[0] = Value::Text(name.to_vec());
        Ok(())
    }

    /// Changes an existing body of the same type.
    pub fn set_value(
        &mut self,
        index: usize,
        value: MetaParamValue<'_>,
    ) -> Result<(), MetaParamError> {
        value.check_authored()?;
        if self.as_ref().get(index)?.value.code() != value.code() {
            return Err(MetaParamError::WrongType);
        }
        let entry = self.entry_mut(index)?;
        if let Some(scalar) = value.scalar() {
            entry.children[2].values[0] = scalar;
        } else if let Some((depth, target)) = value.reference() {
            let body = &mut entry.children[2];
            if let MetaParamValue::MatrixPuid { n_parts, .. } = value {
                if let Some(parts) = body.children.get_mut(1) {
                    parts.values[0] = Value::I32(n_parts);
                } else if n_parts != -1 {
                    body.children.push(matrix_parts(n_parts));
                }
            }
            let mut node = body;
            for _ in 0..depth {
                node = &mut node.children[0];
            }
            node.children[0].values[0] = Value::U32(target.code);
            node.children[1].values[0] = Value::U32(target.id);
        }
        Ok(())
    }

    /// Replaces one entry, including its name and type.
    pub fn replace(&mut self, index: usize, entry: &MetaParamEntry) -> Result<(), MetaParamError> {
        self.entry_mut(index)?.clone_from(&entry.entry);
        Ok(())
    }

    /// Inserts an entry at its index and creates an omitted parameter block when needed.
    pub fn insert(&mut self, index: usize, entry: &MetaParamEntry) -> Result<(), MetaParamError> {
        if index > self.as_ref().len() {
            return Err(MetaParamError::IndexOutOfBounds);
        }
        if let Some(at) = self.block {
            return self.fields[at]
                .as_mut()
                .insert_list_entry(index, entry.entry.clone())
                .map_err(|_| MetaParamError::InvalidBlock);
        }
        let mut count = leaf("count", Value::U64(1));
        count.type_id = entry.count_type;
        let mut block = branch("param", vec![count, entry.entry.clone()]);
        block.type_id = entry.block_type;
        let at = self
            .fields
            .iter()
            .position(|field| field.name == "delay")
            .unwrap_or(self.fields.len());
        self.fields.insert(at, block);
        self.block = Some(at);
        Ok(())
    }

    /// Removes one entry and updates the count.
    pub fn remove(&mut self, index: usize) -> Result<(), MetaParamError> {
        let at = self.block.ok_or(MetaParamError::IndexOutOfBounds)?;
        self.fields[at]
            .as_mut()
            .remove_list_entry(index)
            .map(|_| ())
            .map_err(|_| MetaParamError::IndexOutOfBounds)
    }
}

impl<'a> ElementRef<'a> {
    /// Reads the parameter block directly owned by this layout placement.
    pub fn layout_params(self) -> Result<LayoutParamsRef<'a>, MetaParamError> {
        placement(self.element)?;
        MetaParamsRef::from_fields(&self.element.children)
    }

    /// Reads the parameters of the indexed item in this EnemyGenerator action.
    pub fn generator_item_params(self, index: usize) -> Result<MetaParamsRef<'a>, MetaParamError> {
        let (list, item) = generator_item_position(self.element, index)?;
        MetaParamsRef::from_fields(&self.element.children[list].children[item].children)
    }
}

impl ElementMut<'_> {
    /// Edits the parameter block directly owned by this layout placement.
    pub fn layout_params_mut(&mut self) -> Result<LayoutParamsMut<'_>, MetaParamError> {
        placement(self.element)?;
        MetaParamsMut::from_fields(&mut self.element.children)
    }

    /// Edits the parameters of the indexed item in this EnemyGenerator action.
    pub fn generator_item_params_mut(
        &mut self,
        index: usize,
    ) -> Result<MetaParamsMut<'_>, MetaParamError> {
        let (list, item) = generator_item_position(self.element, index)?;
        MetaParamsMut::from_fields(&mut self.element.children[list].children[item].children)
    }
}

/// An owned parameter block that can be inspected and edited away from a scene task.
#[derive(Clone, Debug, PartialEq)]
pub struct MetaParamBlock {
    document: Document,
}

impl MetaParamBlock {
    /// Checks the count and bodies of a single archived parameter block.
    pub fn from_document(document: Document) -> Result<Self, MetaParamError> {
        if document.elements.len() != 1 || block_index(&document.elements)? != Some(0) {
            return Err(MetaParamError::InvalidBlock);
        }
        Ok(Self { document })
    }

    /// The full block in archive order.
    pub fn document(&self) -> &Document {
        &self.document
    }

    /// Reads the entries of this block.
    pub fn as_ref(&self) -> MetaParamsRef<'_> {
        MetaParamsRef {
            block: Some(&self.document.elements[0]),
        }
    }

    /// Edits the entries of this block.
    pub fn as_mut(&mut self) -> MetaParamsMut<'_> {
        MetaParamsMut {
            fields: &mut self.document.elements,
            block: Some(0),
        }
    }

    /// Checks that every unfamiliar body already occurs in a block written by the native archive.
    pub fn check_opaque_bodies(&self, source: &Self) -> Result<(), MetaParamError> {
        for item in self.as_ref().entries() {
            let item = item?;
            if let MetaParamValue::Other(code) = item.value {
                let mut found = false;
                for original in source.as_ref().entries() {
                    let original = original?;
                    if original.value.code() == code
                        && original.entry.children.get(2) == item.entry.children.get(2)
                    {
                        found = true;
                        break;
                    }
                }
                if !found {
                    return Err(MetaParamError::UnsupportedCode(code));
                }
            }
        }
        Ok(())
    }
}
