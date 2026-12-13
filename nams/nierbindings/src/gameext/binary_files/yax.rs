use encoding_rs::SHIFT_JIS;
use std::collections::HashMap;
use std::fs::File;
use std::io::{BufReader, Read, Write};
use std::str;

use crate::gameext::bxm_parser::{BxmError, BxmNode, XmlWriter};
use crate::gameext::hap::document::{Document, Element, Value};
use crate::gameext::scenestate::{crc32, crc32_bytes};

#[derive(Debug)]
pub enum YaxError {
    Io(std::io::Error),
    XmlParse(BxmError),
    Utf8(str::Utf8Error),
    InvalidFile(&'static str),
}

impl From<std::io::Error> for YaxError {
    fn from(err: std::io::Error) -> Self {
        YaxError::Io(err)
    }
}
impl From<BxmError> for YaxError {
    fn from(err: BxmError) -> Self {
        YaxError::XmlParse(err)
    }
}
impl From<str::Utf8Error> for YaxError {
    fn from(err: str::Utf8Error) -> Self {
        YaxError::Utf8(err)
    }
}

pub struct Yax;

impl Yax {
    /// Converts UTF-8 text XML whose outer element is `<root>` into a `.yax` file: every element below it in depth-first order, named by the crc of its Shift-JIS name (an `UNKNOWN` element by its decimal `id` attribute), its trimmed text in Shift-JIS, other attributes dropped; `Err` when the bytes are no UTF-8, the XML cannot be read as [`BxmNode::from_xml_str`] reads it, or the outer element is not `<root>`.
    pub fn from_xml(xml_bytes: &[u8]) -> Result<Vec<u8>, YaxError> {
        let xml_str = str::from_utf8(xml_bytes)?;
        let root = BxmNode::from_xml_str(xml_str)?;
        if root.name != "root" {
            return Err(YaxError::InvalidFile("XML missing <root> element"));
        }

        let mut flat_nodes: Vec<InternalXmlNode> = Vec::new();
        for child in &root.children {
            add_node_to_list(child, 0, &mut flat_nodes);
        }
        let records: Vec<Record> = flat_nodes
            .iter()
            .map(|node| Record {
                depth: node.indentation,
                tag: node.tag_id,
                text: SHIFT_JIS.encode(node.value).0.into_owned(),
            })
            .collect();
        pack(&records)
    }

    /// Packs borrowed `.yax` elements directly using stack-buffered formatting.
    pub fn from_nodes(roots: &[YaxNodeRef<'_>]) -> Result<Vec<u8>, YaxError> {
        let mut writer = YaxWriter::new();
        for root in roots {
            writer.push_node(0, root)?;
        }
        writer.finish()
    }
}

/// Borrowed or inline stack value carried by a [`YaxNodeRef`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum YaxValue<'a> {
    Bytes(&'a [u8]),
    Hex(u32),
    I32(i32),
    U32(u32),
    F32(f32),
    Vec3([f32; 3]),
    Bool(bool),
}

/// Borrowed `.yax` element usable in `const` trees and on the stack.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct YaxNodeRef<'a> {
    pub tag: u32,
    pub text: YaxValue<'a>,
    pub children: &'a [YaxNodeRef<'a>],
}

impl<'a> YaxNodeRef<'a> {
    /// An empty element with a precomputed tag.
    pub const fn empty(tag: u32) -> Self {
        Self {
            tag,
            text: YaxValue::Bytes(b""),
            children: &[],
        }
    }

    /// A leaf element with raw Shift-JIS bytes.
    pub const fn bytes(tag: u32, text: &'a [u8]) -> Self {
        Self {
            tag,
            text: YaxValue::Bytes(text),
            children: &[],
        }
    }

    /// A leaf element with ASCII text.
    pub const fn ascii(tag: u32, text: &'a str) -> Self {
        Self::bytes(tag, text.as_bytes())
    }

    /// A leaf element formatted as a `0x`-prefixed hex integer.
    pub const fn hex(tag: u32, value: u32) -> Self {
        Self {
            tag,
            text: YaxValue::Hex(value),
            children: &[],
        }
    }

    /// A leaf element formatted as a signed decimal integer.
    pub const fn i32(tag: u32, value: i32) -> Self {
        Self {
            tag,
            text: YaxValue::I32(value),
            children: &[],
        }
    }

    /// A leaf element formatted as an unsigned decimal integer.
    pub const fn u32(tag: u32, value: u32) -> Self {
        Self {
            tag,
            text: YaxValue::U32(value),
            children: &[],
        }
    }

    /// A leaf element formatted as a finite float.
    pub const fn f32(tag: u32, value: f32) -> Self {
        Self {
            tag,
            text: YaxValue::F32(value),
            children: &[],
        }
    }

    /// A leaf element formatted as three space-separated floats.
    pub const fn vec3(tag: u32, value: [f32; 3]) -> Self {
        Self {
            tag,
            text: YaxValue::Vec3(value),
            children: &[],
        }
    }

    /// A leaf element formatted as `1` or `0`.
    pub const fn bool(tag: u32, value: bool) -> Self {
        Self {
            tag,
            text: YaxValue::Bool(value),
            children: &[],
        }
    }

    /// A branch element with empty text and borrowed child elements.
    pub const fn container(tag: u32, children: &'a [YaxNodeRef<'a>]) -> Self {
        Self {
            tag,
            text: YaxValue::Bytes(b""),
            children,
        }
    }
}

struct PackedRecord {
    depth: u8,
    tag: u32,
    pool_offset: Option<usize>,
}

struct PoolEntry {
    start: usize,
    len: usize,
    next: usize,
}

/// Streaming `.yax` encoder that formats node values on the stack without intermediate trees.
#[derive(Default)]
pub struct YaxWriter {
    records: Vec<PackedRecord>,
    pool: Vec<u8>,
    entries: Vec<PoolEntry>,
    by_crc: HashMap<u32, usize>,
}

impl YaxWriter {
    /// Creates an empty `.yax` writer.
    pub fn new() -> Self {
        Self::default()
    }

    /// Creates a `.yax` writer with preallocated record capacity.
    pub fn with_capacity(records: usize) -> Self {
        Self {
            records: Vec::with_capacity(records),
            pool: Vec::new(),
            entries: Vec::new(),
            by_crc: HashMap::new(),
        }
    }

    fn intern(&mut self, text: &[u8]) -> Option<usize> {
        if text.is_empty() {
            return None;
        }
        let crc = crc32_bytes(text);
        let head = self.by_crc.get(&crc).copied().unwrap_or(usize::MAX);
        let mut cursor = head;
        while cursor != usize::MAX {
            let entry = &self.entries[cursor];
            if entry.len == text.len() && &self.pool[entry.start..entry.start + entry.len] == text {
                return Some(entry.start);
            }
            cursor = entry.next;
        }
        let start = self.pool.len();
        self.pool.extend_from_slice(text);
        self.pool.push(0);
        let index = self.entries.len();
        self.entries.push(PoolEntry {
            start,
            len: text.len(),
            next: head,
        });
        self.by_crc.insert(crc, index);
        Some(start)
    }

    /// Appends an element with no text at `depth`.
    pub fn push_empty(&mut self, depth: u8, tag: u32) {
        self.records.push(PackedRecord {
            depth,
            tag,
            pool_offset: None,
        });
    }

    /// Appends an element with raw Shift-JIS bytes at `depth`.
    pub fn push_bytes(&mut self, depth: u8, tag: u32, text: &[u8]) {
        let pool_offset = self.intern(text);
        self.records.push(PackedRecord {
            depth,
            tag,
            pool_offset,
        });
    }

    /// Appends an element with Shift-JIS encoded text at `depth`.
    pub fn push_str(&mut self, depth: u8, tag: u32, text: &str) {
        let encoded = SHIFT_JIS.encode(text).0;
        self.push_bytes(depth, tag, &encoded);
    }

    /// Appends a `0x`-prefixed hex integer element formatted on the stack.
    pub fn push_hex(&mut self, depth: u8, tag: u32, value: u32) {
        let mut buf = [0u8; 10];
        let len = put_hex(&mut buf, 0, value as u64);
        self.push_bytes(depth, tag, &buf[..len]);
    }

    /// Appends a signed decimal integer element formatted on the stack.
    pub fn push_i32(&mut self, depth: u8, tag: u32, value: i32) {
        let mut buf = [0u8; 12];
        let len = put_decimal(&mut buf, 0, value as i64);
        self.push_bytes(depth, tag, &buf[..len]);
    }

    /// Appends an unsigned decimal integer element formatted on the stack.
    pub fn push_u32(&mut self, depth: u8, tag: u32, value: u32) {
        let mut buf = [0u8; 10];
        let len = put_decimal(&mut buf, 0, value as i64);
        self.push_bytes(depth, tag, &buf[..len]);
    }

    /// Appends a finite float element formatted on the stack.
    pub fn push_f32(&mut self, depth: u8, tag: u32, value: f32) -> Result<(), YaxError> {
        let mut buf = [0u8; FLOAT_TEXT];
        let len = put_f32(&mut buf, 0, value)?;
        self.push_bytes(depth, tag, &buf[..len]);
        Ok(())
    }

    /// Appends three space-separated floats formatted on the stack.
    pub fn push_vec3(&mut self, depth: u8, tag: u32, value: [f32; 3]) -> Result<(), YaxError> {
        let mut buf = [0u8; VEC3_TEXT];
        let mut len = put_f32(&mut buf, 0, value[0])?;
        len = put(&mut buf, len, b' ');
        len = put_f32(&mut buf, len, value[1])?;
        len = put(&mut buf, len, b' ');
        len = put_f32(&mut buf, len, value[2])?;
        self.push_bytes(depth, tag, &buf[..len]);
        Ok(())
    }

    /// Appends a `1` or `0` boolean element.
    pub fn push_bool(&mut self, depth: u8, tag: u32, value: bool) {
        self.push_bytes(depth, tag, if value { b"1" } else { b"0" });
    }

    /// Appends a [`YaxValue`] element at `depth`.
    pub fn push_value(&mut self, depth: u8, tag: u32, value: YaxValue<'_>) -> Result<(), YaxError> {
        match value {
            YaxValue::Bytes(bytes) => self.push_bytes(depth, tag, bytes),
            YaxValue::Hex(v) => self.push_hex(depth, tag, v),
            YaxValue::I32(v) => self.push_i32(depth, tag, v),
            YaxValue::U32(v) => self.push_u32(depth, tag, v),
            YaxValue::F32(v) => return self.push_f32(depth, tag, v),
            YaxValue::Vec3(v) => return self.push_vec3(depth, tag, v),
            YaxValue::Bool(v) => self.push_bool(depth, tag, v),
        }
        Ok(())
    }

    /// Appends a borrowed [`YaxNodeRef`] subtree starting at `depth`.
    pub fn push_node(&mut self, depth: u8, node: &YaxNodeRef<'_>) -> Result<(), YaxError> {
        self.push_value(depth, node.tag, node.text)?;
        if !node.children.is_empty() {
            let child_depth = depth
                .checked_add(1)
                .ok_or(YaxError::InvalidFile("elements nested too deep"))?;
            for child in node.children {
                self.push_node(child_depth, child)?;
            }
        }
        Ok(())
    }

    /// Encodes the accumulated records and string pool into `.yax` bytes.
    pub fn finish(self) -> Result<Vec<u8>, YaxError> {
        let count = u32::try_from(self.records.len())
            .map_err(|_| YaxError::InvalidFile("too many elements"))?;
        let base = 4usize
            .checked_add(
                self.records
                    .len()
                    .checked_mul(9)
                    .ok_or(YaxError::InvalidFile("too many elements"))?,
            )
            .ok_or(YaxError::InvalidFile("too many elements"))?;
        let total = base
            .checked_add(self.pool.len())
            .ok_or(YaxError::InvalidFile("texts too large"))?;
        let mut out = Vec::with_capacity(total);
        out.extend_from_slice(&count.to_le_bytes());
        for record in &self.records {
            let offset = match record.pool_offset {
                None => 0,
                Some(pool_start) => u32::try_from(base + pool_start)
                    .map_err(|_| YaxError::InvalidFile("texts too large"))?,
            };
            out.push(record.depth);
            out.extend_from_slice(&record.tag.to_le_bytes());
            out.extend_from_slice(&offset.to_le_bytes());
        }
        out.extend_from_slice(&self.pool);
        Ok(out)
    }
}

/// One element of a `.yax`, named by the crc of its name, with its text as stored.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct YaxNode {
    pub tag: u32,
    pub text: Vec<u8>,
    pub children: Vec<YaxNode>,
}

impl YaxNode {
    /// The tag of an element named `name`: the crc of its Shift-JIS bytes.
    pub fn tag(name: &str) -> u32 {
        crc32_bytes(&SHIFT_JIS.encode(name).0)
    }

    /// Compile-time tag crc for an ASCII element name.
    pub const fn tag_ascii(name: &str) -> u32 {
        crc32(name)
    }

    /// An element named `name` with `text` and no children.
    pub fn new(name: &str, text: impl Into<Vec<u8>>) -> Self {
        Self {
            tag: Self::tag(name),
            text: text.into(),
            children: Vec::new(),
        }
    }

    /// Whether this element has the precomputed `tag`.
    pub const fn is_tag(&self, tag: u32) -> bool {
        self.tag == tag
    }

    /// True when the element's tag is the crc of `name` in Shift-JIS, so when it is named `name`.
    pub fn is(&self, name: &str) -> bool {
        self.tag == Self::tag(name)
    }

    /// Its first child named `name`.
    pub fn child(&self, name: &str) -> Option<&YaxNode> {
        self.children.iter().find(|child| child.is(name))
    }

    /// Its first child named `name`, to change in place; `None` when it has none.
    pub fn child_mut(&mut self, name: &str) -> Option<&mut YaxNode> {
        self.children.iter_mut().find(|child| child.is(name))
    }

    /// Its text, decoded from the Shift-JIS a `.yax` stores it in.
    pub fn text_str(&self) -> String {
        SHIFT_JIS.decode(&self.text).0.into_owned()
    }

    /// Its text as a number: hex after `0x`, else decimal.
    pub fn number(&self) -> Option<u32> {
        let text = str::from_utf8(&self.text).ok()?.trim();
        match text.strip_prefix("0x").or_else(|| text.strip_prefix("0X")) {
            Some(hex) => u32::from_str_radix(hex, 16).ok(),
            None => text.parse().ok(),
        }
    }
}

/// A `.yax` as the tree of its elements.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct YaxTree {
    pub roots: Vec<YaxNode>,
}

impl YaxTree {
    /// Builds a tree directly from its top-level elements.
    pub const fn new(roots: Vec<YaxNode>) -> Self {
        Self { roots }
    }

    /// Reads a `.yax` file into its tree of elements, each text kept as the stored Shift-JIS bytes up to its NUL; `Err(InvalidFile)` when it is under 4 bytes, its records reach past the end, a text starts outside the file, or an element sits more than one level below the one before it.
    pub fn parse(yax: &[u8]) -> Result<Self, YaxError> {
        Self::parse_fields(yax, None)
    }

    /// Reads only the top-level values whose tag is in `tags`.
    pub fn parse_root_fields(yax: &[u8], tags: &[u32]) -> Result<Self, YaxError> {
        Self::parse_fields(yax, Some(tags))
    }

    fn parse_fields(yax: &[u8], root_tags: Option<&[u32]>) -> Result<Self, YaxError> {
        let read = |at: usize| {
            yax.get(at..at + 4)
                .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
        };
        let count = read(0).ok_or(YaxError::InvalidFile("no element count"))? as usize;
        if count > (yax.len() - 4) / 9 {
            return Err(YaxError::InvalidFile("elements cut short"));
        }
        let mut flat = Vec::with_capacity(root_tags.map_or(count, |tags| tags.len().min(count)));
        for index in 0..count {
            let at = 4 + index * 9;
            let (Some(&depth), Some(tag), Some(offset)) = (yax.get(at), read(at + 1), read(at + 5))
            else {
                return Err(YaxError::InvalidFile("elements cut short"));
            };
            if root_tags.is_some_and(|tags| depth != 0 || !tags.contains(&tag)) {
                continue;
            }
            let text = if offset == 0 {
                Vec::new()
            } else {
                let rest = yax
                    .get(offset as usize..)
                    .ok_or(YaxError::InvalidFile("text outside the file"))?;
                let end = rest.iter().position(|&byte| byte == 0).unwrap_or(rest.len());
                rest[..end].to_vec()
            };
            let node = YaxNode {
                tag,
                text,
                children: Vec::new(),
            };
            flat.push((depth, node));
        }
        let mut at = 0;
        let roots = nest(&mut flat, &mut at, 0);
        if at != flat.len() {
            return Err(YaxError::InvalidFile("an element nests deeper than below its parent"));
        }
        Ok(Self { roots })
    }

    /// The tree of `xml`, whose `<root>` holds the elements.
    pub fn from_xml(xml: &str) -> Result<Self, YaxError> {
        Self::parse(&Yax::from_xml(xml.as_bytes())?)
    }

    /// Its first top-level element named `name`.
    pub fn root(&self, name: &str) -> Option<&YaxNode> {
        self.roots.iter().find(|node| node.is(name))
    }

    /// Its first top-level element named `name`, to change in place; `None` when there is none.
    pub fn root_mut(&mut self, name: &str) -> Option<&mut YaxNode> {
        self.roots.iter_mut().find(|node| node.is(name))
    }

    /// Writes the tree as a `.yax` file, elements depth-first with their texts as stored and every distinct text once; `Err(InvalidFile)` when an element sits 256 or more levels deep or the file would pass 4 GiB.
    pub fn to_yax(&self) -> Result<Vec<u8>, YaxError> {
        let mut writer = YaxWriter::new();
        for root in &self.roots {
            push_tree_node(root, 0, &mut writer)?;
        }
        writer.finish()
    }
}

/// The elements of `flat` from `at` on that sit at `depth`, each with the deeper ones after it as
/// its children.
fn nest(flat: &mut [(u8, YaxNode)], at: &mut usize, depth: u8) -> Vec<YaxNode> {
    let mut nodes = Vec::new();
    while *at < flat.len() && flat[*at].0 == depth {
        let mut node = std::mem::take(&mut flat[*at].1);
        *at += 1;
        if let Some(deeper) = depth.checked_add(1) {
            node.children = nest(flat, at, deeper);
        }
        nodes.push(node);
    }
    nodes
}

fn push_tree_node(node: &YaxNode, depth: usize, writer: &mut YaxWriter) -> Result<(), YaxError> {
    let depth_byte =
        u8::try_from(depth).map_err(|_| YaxError::InvalidFile("elements nested too deep"))?;
    writer.push_bytes(depth_byte, node.tag, &node.text);
    for child in &node.children {
        push_tree_node(child, depth + 1, writer)?;
    }
    Ok(())
}

/// One element of a `.yax`: its depth, the crc of its name and its text.
struct Record {
    depth: u8,
    tag: u32,
    text: Vec<u8>,
}

/// The record count, the 9-byte records, then the texts, each stored once and ended by a NUL.
/// An element without text points at offset 0.
fn pack(records: &[Record]) -> Result<Vec<u8>, YaxError> {
    let count =
        u32::try_from(records.len()).map_err(|_| YaxError::InvalidFile("too many elements"))?;
    let base = 4 + records.len() * 9;
    let mut offsets: HashMap<&[u8], u32> = HashMap::new();
    let mut pool: Vec<u8> = Vec::new();
    let mut out = Vec::with_capacity(base);
    out.extend_from_slice(&count.to_le_bytes());
    for record in records {
        let offset = if record.text.is_empty() {
            0
        } else if let Some(&offset) = offsets.get(record.text.as_slice()) {
            offset
        } else {
            let offset = u32::try_from(base + pool.len())
                .map_err(|_| YaxError::InvalidFile("texts too large"))?;
            pool.extend_from_slice(&record.text);
            pool.push(0);
            offsets.insert(&record.text, offset);
            offset
        };
        out.push(record.depth);
        out.extend_from_slice(&record.tag.to_le_bytes());
        out.extend_from_slice(&offset.to_le_bytes());
    }
    out.extend_from_slice(&pool);
    Ok(out)
}

impl Yax {
    /// The `.yax` of a document: one record per element, named by the crc of its name, with its
    /// values as text tokens.
    pub fn from_document(document: &Document) -> Result<Vec<u8>, YaxError> {
        let mut records = Vec::new();
        for element in &document.elements {
            flatten(element, 0, &mut records)?;
        }
        pack(&records)
    }

    /// The XML of a document: every element under its own name, its values as the `.yax` holds
    /// them.
    pub fn document_to_xml(document: &Document) -> Result<String, YaxError> {
        let mut writer = XmlWriter::new_with_indent(' ', 4);
        writer.start("root", &[]);
        for element in &document.elements {
            write_element(element, &mut writer)?;
        }
        writer.end("root");
        Ok(writer.into_string())
    }
}

fn write_element(element: &Element, writer: &mut XmlWriter) -> Result<(), YaxError> {
    let name = element.name.as_str();
    writer.start(name, &[]);
    if !element.values.is_empty() {
        let bytes = values_text(&element.values)?;
        let (text, _, _) = SHIFT_JIS.decode(&bytes);
        writer.text(&text);
    }
    for child in &element.children {
        write_element(child, writer)?;
    }
    writer.end(name);
    Ok(())
}

/// The values as one `.yax` text: their tokens, separated by spaces.
fn values_text(values: &[Value]) -> Result<Vec<u8>, YaxError> {
    let mut text = Vec::new();
    for (index, value) in values.iter().enumerate() {
        if index > 0 {
            text.push(b' ');
        }
        push_token(value, &mut text)?;
    }
    Ok(text)
}

fn flatten(element: &Element, depth: usize, records: &mut Vec<Record>) -> Result<(), YaxError> {
    let depth_byte =
        u8::try_from(depth).map_err(|_| YaxError::InvalidFile("elements nested too deep"))?;
    records.push(Record {
        depth: depth_byte,
        tag: YaxNode::tag(&element.name),
        text: values_text(&element.values)?,
    });
    for child in &element.children {
        flatten(child, depth + 1, records)?;
    }
    Ok(())
}

/// Unsigned numbers in hex, signed ones in decimal, floats as the shortest decimal of their exact
/// `f64` value, bools as 0 or 1, and text bare when it is one word, otherwise quoted with `"` and
/// `\` escaped.
fn push_token(value: &Value, out: &mut Vec<u8>) -> Result<(), YaxError> {
    let float = match *value {
        Value::F64(v) => v,
        Value::F32(v) if v.is_infinite() => {
            if v < 0.0 {
                out.push(b'-');
            }
            out.extend_from_slice(F32_INFINITY);
            return Ok(());
        }
        Value::F32(v) => f64::from(v),
        Value::Text(ref text) if !readable_text(text) => {
            return Err(YaxError::InvalidFile("text with a NUL or a cut Shift-JIS character"));
        }
        // Every byte escaped, plus the two quotes.
        Value::Text(ref text) => {
            put_within(value, 2 * text.len() + 2, out);
            return Ok(());
        }
        // `-9223372036854775808`; hex takes at most 18.
        _ => {
            put_within(value, 20, out);
            return Ok(());
        }
    };
    if !float.is_finite() {
        return Err(YaxError::InvalidFile("float is NaN or an infinite f64"));
    }
    let mut text = [0u8; FLOAT_TEXT];
    let mut rest = &mut text[..];
    write!(rest, "{float}").map_err(|_| YaxError::InvalidFile("float longer than 63 characters"))?;
    let len = FLOAT_TEXT - rest.len();
    out.extend_from_slice(&text[..len]);
    Ok(())
}

/// The float reader takes at most 63 characters, without an exponent. Every finite `f32` fits.
const FLOAT_TEXT: usize = 63;

/// Maximum byte length of three formatted floats separated by spaces.
const VEC3_TEXT: usize = FLOAT_TEXT * 3 + 2;

/// `1` and 39 zeros: above every finite `f32`, so it narrows to infinity.
const F32_INFINITY: &[u8] = b"1000000000000000000000000000000000000000";

const fn put_bytes(out: &mut [u8], mut at: usize, bytes: &[u8]) -> usize {
    let mut index = 0;
    while index < bytes.len() {
        at = put(out, at, bytes[index]);
        index += 1;
    }
    at
}

fn put_f32(out: &mut [u8], at: usize, value: f32) -> Result<usize, YaxError> {
    if value.is_infinite() {
        let at = if value < 0.0 { put(out, at, b'-') } else { at };
        return Ok(put_bytes(out, at, F32_INFINITY));
    }
    if !value.is_finite() {
        return Err(YaxError::InvalidFile("float is NaN"));
    }
    let end = (at + FLOAT_TEXT).min(out.len());
    let mut rest = &mut out[at..end];
    let before = rest.len();
    write!(rest, "{value}")
        .map_err(|_| YaxError::InvalidFile("float longer than 63 characters"))?;
    Ok(at + (before - rest.len()))
}

/// Writes every value but a float into `room` bytes reserved at the end of `out`, then drops the
/// bytes left over.
fn put_within(value: &Value, room: usize, out: &mut Vec<u8>) {
    let start = out.len();
    out.resize(start + room, 0);
    let end = put_value(&mut out[start..], 0, value);
    out.truncate(start + end);
}

/// Writes every value but a float at `at`, and returns the position after it.
const fn put_value(out: &mut [u8], at: usize, value: &Value) -> usize {
    match value {
        Value::U64(v) => put_hex(out, at, *v),
        Value::U32(v) => put_hex(out, at, *v as u64),
        Value::U16(v) => put_hex(out, at, *v as u64),
        Value::U8(v) => put_hex(out, at, *v as u64),
        Value::I64(v) => put_decimal(out, at, *v),
        Value::I32(v) => put_decimal(out, at, *v as i64),
        Value::I16(v) => put_decimal(out, at, *v as i64),
        Value::I8(v) => put_decimal(out, at, *v as i64),
        Value::Bool(v) => put(out, at, if *v { b'1' } else { b'0' }),
        Value::Text(text) => put_text(out, at, text.as_slice()),
        Value::F64(_) | Value::F32(_) => at,
    }
}

/// Writes `byte` at `at` when `out` has room there, and returns the position after it.
const fn put(out: &mut [u8], at: usize, byte: u8) -> usize {
    if at < out.len() {
        out[at] = byte;
    }
    at + 1
}

const fn put_hex(out: &mut [u8], at: usize, value: u64) -> usize {
    let mut at = put(out, at, b'0');
    at = put(out, at, b'x');
    let mut shift = 60;
    let mut started = false;
    loop {
        let digit = ((value >> shift) & 0xf) as u8;
        if digit != 0 || started || shift == 0 {
            started = true;
            at = put(out, at, if digit < 10 { b'0' + digit } else { b'a' + digit - 10 });
        }
        if shift == 0 {
            return at;
        }
        shift -= 4;
    }
}

const fn put_decimal(out: &mut [u8], at: usize, value: i64) -> usize {
    let mut at = if value < 0 { put(out, at, b'-') } else { at };
    let magnitude = value.unsigned_abs();
    let mut divisor = 1u64;
    while magnitude / divisor >= 10 {
        divisor *= 10;
    }
    loop {
        at = put(out, at, b'0' + (magnitude / divisor % 10) as u8);
        if divisor == 1 {
            return at;
        }
        divisor /= 10;
    }
}

/// The first byte of a two-byte Shift-JIS character. The text reader copies the byte after it
/// unread, so that byte is never a space, a quote or an escape.
const fn is_lead_byte(byte: u8) -> bool {
    matches!(byte, 0x81..=0x9f | 0xe0..=0xef)
}

/// Text that reads back unchanged: no NUL, and every lead byte followed by a second byte.
const fn readable_text(text: &[u8]) -> bool {
    let mut index = 0;
    while index < text.len() {
        if text[index] == 0 {
            return false;
        }
        if is_lead_byte(text[index]) {
            index += 1;
            if index == text.len() || text[index] == 0 {
                return false;
            }
        }
        index += 1;
    }
    true
}

const fn put_text(out: &mut [u8], at: usize, text: &[u8]) -> usize {
    let mut bare = !text.is_empty();
    let mut index = 0;
    while index < text.len() {
        if is_lead_byte(text[index]) {
            index += 2;
            continue;
        }
        if matches!(text[index], b' ' | b'"' | b'\\') {
            bare = false;
        }
        index += 1;
    }
    let mut at = if bare { at } else { put(out, at, b'"') };
    index = 0;
    while index < text.len() {
        let byte = text[index];
        if is_lead_byte(byte) && index + 1 < text.len() {
            at = put(out, at, byte);
            at = put(out, at, text[index + 1]);
            index += 2;
            continue;
        }
        if !bare && matches!(byte, b'"' | b'\\') {
            at = put(out, at, b'\\');
        }
        at = put(out, at, byte);
        index += 1;
    }
    if bare { at } else { put(out, at, b'"') }
}

struct InternalXmlNode<'a> {
    indentation: u8,
    tag_id: u32,
    value: &'a str,
}

fn get_tag_id(node: &BxmNode) -> u32 {
    if node.name == "UNKNOWN"
        && let Some(id_str) = node.get_attr("id")
        && let Ok(id) = id_str.parse::<u32>()
    {
        return id;
    }
    YaxNode::tag(&node.name)
}

fn add_node_to_list<'a>(
    node: &'a BxmNode,
    indentation: u8,
    flat_nodes: &mut Vec<InternalXmlNode<'a>>,
) {
    let tag_id = get_tag_id(node);
    let node_text = node
        .value
        .trim_matches(|c: char| c.is_ascii_whitespace());

    flat_nodes.push(InternalXmlNode {
        indentation,
        tag_id,
        value: node_text,
    });

    for child in &node.children {
        add_node_to_list(child, indentation + 1, flat_nodes);
    }
}

/// Reads the text XML file at `xml_file_path`, converts it as [`Yax::from_xml`] does and writes the `.yax` to `yax_file_path`, replacing any file there; `Err(Io)` when a file cannot be opened, read or written, and the conversion's errors as there, in which case nothing is written.
pub fn convert_xml_to_yax(xml_file_path: &str, yax_file_path: &str) -> Result<(), YaxError> {
    let xml_file = File::open(xml_file_path)?;
    let mut reader = BufReader::new(xml_file);
    let mut xml_bytes = Vec::new();
    reader.read_to_end(&mut xml_bytes)?;

    let yax_bytes = Yax::from_xml(&xml_bytes)?;

    let mut yax_file = File::create(yax_file_path)?;
    yax_file.write_all(&yax_bytes)?;
    Ok(())
}
