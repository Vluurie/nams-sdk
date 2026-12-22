//! The BXM file.
//!
//! BXM is the engine's binary form of an XML document. The element tree is stored as a table of
//! nodes with their child and attribute counts, a table of name and value offsets, and a pool of
//! Shift-JIS strings. The engine reads the file in place and converts a value only when it is asked
//! for. Most small data files inside a `.dat` take this form, a phase table or a room's graphic
//! adjust areas among them. NAMS reads them from the loaded archives and writes new ones, as it
//! does for a sound area.
//!
//! ```text
//!   GAArea.bxm   <GAArea><Area><FilterName>…</FilterName>…
//!   BXM\0 header │ nodes │ name and value offsets │ strings
//! ```

use encoding_rs::SHIFT_JIS;
use std::collections::HashMap;
use std::ffi::CStr;

use crate::gameext::binary_xml::{BinaryXml, XmlNode};

pub const BXM_MAGIC: &[u8; 4] = b"BXM\0";
pub const XML_MAGIC: &[u8; 4] = b"XML\0";

const HEADER_SIZE: usize = 16;
const NODE_INFO_SIZE: usize = 8;
const DATA_OFFSET_SIZE: usize = 4;
const WIDE_DATA_OFFSET_SIZE: usize = 8;
/// A pool larger than this makes the data entries 8 bytes with 32-bit offsets.
const NARROW_POOL_LIMIT: u32 = 0xFFFE;
const NO_OFFSET: u16 = 0xFFFF;
const WIDE_NO_OFFSET: u32 = 0x8000_0000;
/// Deeper trees are refused; vanilla files nest a few levels.
const MAX_DEPTH: usize = 256;

#[derive(Debug, Clone)]
pub struct BxmNode {
    pub name: String,
    pub value: String,
    pub attributes: Vec<(String, String)>,
    pub children: Vec<BxmNode>,
}

impl BxmNode {
    /// An element named `name` with no text, attributes or children.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            value: String::new(),
            attributes: Vec::new(),
            children: Vec::new(),
        }
    }

    /// The element with the attribute `key`=`val` added after its others, even when an attribute `key` is already there.
    pub fn with_attr(mut self, key: impl Into<String>, val: impl Into<String>) -> Self {
        self.attributes.push((key.into(), val.into()));
        self
    }

    /// The element with its text replaced by `value`.
    pub fn with_value(mut self, value: impl Into<String>) -> Self {
        self.value = value.into();
        self
    }

    /// Adds `child` after the element's other children.
    pub fn push_child(&mut self, child: BxmNode) {
        self.children.push(child);
    }

    /// The value of the first attribute named `key`, `None` when the element has none.
    pub fn get_attr(&self, key: &str) -> Option<&str> {
        self.attributes
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.as_str())
    }

    /// The element's text, `None` when it is empty.
    pub fn text(&self) -> Option<&str> {
        if self.value.is_empty() {
            None
        } else {
            Some(self.value.as_str())
        }
    }

    /// The first child element named `name`, `None` when there is none.
    pub fn child(&self, name: &str) -> Option<&BxmNode> {
        self.children.iter().find(|c| c.name == name)
    }

    /// Every child element named `name`, in order.
    pub fn children_named<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a BxmNode> {
        self.children.iter().filter(move |c| c.name == name)
    }

    /// The first element of a text XML document after any `<?…?>` prolog and comments, its text trimmed and `&lt;` `&gt;` `&quot;` `&apos;` `&amp;` decoded, closing tag names not checked; `Err(XmlParse)` on a malformed tag or an element that is never closed.
    pub fn from_xml_str(xml: &str) -> Result<Self, BxmError> {
        parse_text_xml(xml)
    }

    /// Sets the first attribute named `key` to `value`, or adds it after the others when the element has none.
    pub fn set_attr(&mut self, key: &str, value: impl Into<String>) {
        if let Some((_, v)) = self.attributes.iter_mut().find(|(k, _)| k == key) {
            *v = value.into();
        } else {
            self.attributes.push((key.into(), value.into()));
        }
    }

    /// The element tree as a BXM file: magic `BXM\0`, big-endian tables, every distinct string once in Shift-JIS, and 8-byte data entries once the strings pass 0xFFFE bytes.
    pub fn to_bytes(&self) -> Vec<u8> {
        write_bxm(self)
    }

    /// Reads a BXM file (magic `BXM\0` or `XML\0`) into an element tree, strings decoded as UTF-8 or else Shift-JIS; `Err` when it is under 16 bytes, has another magic, holds no node or an entry pointing outside the file, or nests deeper than 256 levels.
    pub fn from_bytes(data: &[u8]) -> Result<Self, BxmError> {
        parse_bxm(data)
    }

    /// Formats the element tree as an indented UTF-8 XML document.
    pub fn to_xml(&self) -> String {
        let mut writer =
            XmlWriter::with_prefix("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n", ' ', 2);
        write_xml_node(self, &mut writer, 0);
        writer.into_string()
    }
}

fn write_xml_node(node: &BxmNode, writer: &mut XmlWriter, depth: usize) {
    if depth > MAX_DEPTH {
        return;
    }
    let attrs: Vec<(&str, &str)> = node
        .attributes
        .iter()
        .map(|(k, v)| (k.as_str(), v.as_str()))
        .collect();
    if node.children.is_empty() && node.value.is_empty() {
        writer.empty(&node.name, &attrs);
        return;
    }
    writer.start(&node.name, &attrs);
    if !node.value.is_empty() {
        writer.text(&node.value);
    }
    for child in &node.children {
        write_xml_node(child, writer, depth + 1);
    }
    writer.end(&node.name);
}

#[derive(Debug)]
pub enum BxmError {
    TooSmall,
    BadMagic,
    TruncatedBody,
    XmlParse(String),
    InvalidNodeIndex(usize),
    InvalidDataIndex(usize),
    InvalidStringOffset(usize),
    InvalidDataIndexAt {
        bad_index: usize,
        node_index: usize,
        node_name: String,
        node_child_count: u16,
        node_first_child: u16,
        node_attr_count: u16,
        node_data_index: u16,
        attr_offset: Option<usize>,
    },
}

impl std::fmt::Display for BxmError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BxmError::TooSmall => write!(f, "bxm buffer smaller than header"),
            BxmError::BadMagic => write!(f, "bxm magic != 'BXM\\0'"),
            BxmError::TruncatedBody => write!(f, "bxm body truncated"),
            BxmError::XmlParse(m) => write!(f, "xml parse: {m}"),
            BxmError::InvalidNodeIndex(i) => write!(f, "bxm node index {i} out of range"),
            BxmError::InvalidDataIndex(i) => write!(f, "bxm data index {i} out of range"),
            BxmError::InvalidStringOffset(o) => {
                write!(f, "bxm string offset {o} out of range")
            }
            BxmError::InvalidDataIndexAt {
                bad_index,
                node_index,
                node_name,
                node_child_count,
                node_first_child,
                node_attr_count,
                node_data_index,
                attr_offset,
            } => match attr_offset {
                Some(a) => write!(
                    f,
                    "bxm node #{node_index} '{node_name}' (cc={node_child_count}, fci={node_first_child}, ac={node_attr_count}, di={node_data_index}) tried to read attr #{a} at data_index {bad_index}, out of range"
                ),
                None => write!(
                    f,
                    "bxm node #{node_index} '{node_name}' (cc={node_child_count}, fci={node_first_child}, ac={node_attr_count}, di={node_data_index}) has data_index {bad_index} out of range"
                ),
            },
        }
    }
}

impl std::error::Error for BxmError {}

fn bxm_total_size(header: &[u8]) -> Option<usize> {
    if header.len() < HEADER_SIZE {
        return None;
    }
    if &header[..4] != BXM_MAGIC && &header[..4] != XML_MAGIC {
        return None;
    }
    let node_count = read_u16_be(&header[8..10]) as usize;
    let data_count = read_u16_be(&header[10..12]) as usize;
    let data_size = read_u32_be(&header[12..16]);
    let entry_size = if data_size > NARROW_POOL_LIMIT {
        WIDE_DATA_OFFSET_SIZE
    } else {
        DATA_OFFSET_SIZE
    };
    Some(HEADER_SIZE + node_count * NODE_INFO_SIZE + data_count * entry_size + data_size as usize)
}

/// # Safety
/// `ptr` must point to a valid BXM buffer in game memory whose declared size
/// (from its header) stays within the loaded resource.
pub unsafe fn read_bxm_buffer(ptr: *const u8) -> Option<&'static [u8]> {
    if ptr.is_null() {
        return None;
    }
    let header = unsafe { std::slice::from_raw_parts(ptr, HEADER_SIZE) };
    let total = bxm_total_size(header)?;
    Some(unsafe { std::slice::from_raw_parts(ptr, total) })
}

/// Reads a BXM file into a tree with [`BinaryXml`], which checks the whole document first.
pub fn parse_bxm(buf: &[u8]) -> Result<BxmNode, BxmError> {
    if buf.len() < HEADER_SIZE {
        return Err(BxmError::TooSmall);
    }
    if &buf[..4] != BXM_MAGIC && &buf[..4] != XML_MAGIC {
        return Err(BxmError::BadMagic);
    }
    let node_count = read_u16_be(&buf[8..10]) as usize;
    if node_count == 0 {
        return Err(BxmError::TruncatedBody);
    }
    let document = BinaryXml::open(buf).ok_or(BxmError::TruncatedBody)?;
    let mut budget = node_count;
    tree_of(&document, document.root(), 0, &mut budget)
}

/// `budget` is the number of nodes still allowed, so child ranges that overlap or loop cannot
/// build more nodes than the file holds.
fn tree_of(
    document: &BinaryXml<'_>,
    node: XmlNode,
    depth: usize,
    budget: &mut usize,
) -> Result<BxmNode, BxmError> {
    if depth > MAX_DEPTH || *budget == 0 {
        return Err(BxmError::InvalidNodeIndex(depth));
    }
    *budget -= 1;
    let attributes = (0..document.attribute_count(node))
        .filter_map(|index| document.attribute_at(node, index))
        .map(|attr| {
            (
                text_of(document.attribute_name_cstr(attr)),
                text_of(document.attribute_cstr(attr)),
            )
        })
        .collect();
    let children = (0..document.child_count(node))
        .map(|index| tree_of(document, document.child(node, index), depth + 1, budget))
        .collect::<Result<_, _>>()?;
    Ok(BxmNode {
        name: text_of(document.name_cstr(node)),
        value: text_of(document.value_cstr(node)),
        attributes,
        children,
    })
}

fn text_of(text: Option<&CStr>) -> String {
    let bytes = text.map_or(&[][..], CStr::to_bytes);
    match std::str::from_utf8(bytes) {
        Ok(text) => text.to_owned(),
        Err(_) => SHIFT_JIS.decode_without_bom_handling(bytes).0.into_owned(),
    }
}

/// Child blocks are contiguous and in depth-first order, as vanilla files lay them out, and a
/// childless node stores the running cursor as its first child. A pool over 0xFFFE bytes makes
/// the data entries 32-bit. An empty name points at an empty string in the pool, an empty value
/// at no string.
pub fn write_bxm(root: &BxmNode) -> Vec<u8> {
    fn count_nodes(node: &BxmNode) -> usize {
        1 + node.children.iter().map(count_nodes).sum::<usize>()
    }

    fn assign<'a>(
        node: &'a BxmNode,
        idx: usize,
        cursor: &mut usize,
        ordered: &mut [Option<&'a BxmNode>],
        layout: &mut [(u16, u16)],
    ) {
        ordered[idx] = Some(node);
        let first = *cursor;
        layout[idx] = (node.children.len() as u16, first as u16);
        *cursor += node.children.len();
        for (k, child) in node.children.iter().enumerate() {
            assign(child, first + k, cursor, ordered, layout);
        }
    }

    let node_count = count_nodes(root);
    let mut ordered: Vec<Option<&BxmNode>> = vec![None; node_count];
    let mut layout: Vec<(u16, u16)> = vec![(0, 0); node_count];
    let mut cursor = 1usize;
    assign(root, 0, &mut cursor, &mut ordered, &mut layout);

    let mut seen: HashMap<String, u32> = HashMap::new();
    let mut string_data: Vec<u8> = Vec::new();

    let intern = |s: &str, seen: &mut HashMap<String, u32>, string_data: &mut Vec<u8>| -> u32 {
        if let Some(&off) = seen.get(s) {
            return off;
        }
        let off = string_data.len() as u32;
        let (encoded, _, _) = SHIFT_JIS.encode(s);
        string_data.extend_from_slice(&encoded);
        string_data.push(0);
        seen.insert(s.to_string(), off);
        off
    };

    let mut data_offsets: Vec<(u32, Option<u32>)> = Vec::new();
    let mut node_data_index: Vec<usize> = Vec::with_capacity(node_count);

    for slot in &ordered {
        let node = slot.expect("every index assigned");
        node_data_index.push(data_offsets.len());
        let name_off = intern(&node.name, &mut seen, &mut string_data);
        let value_off = (!node.value.is_empty())
            .then(|| intern(&node.value, &mut seen, &mut string_data));
        data_offsets.push((name_off, value_off));
        for (k, v) in &node.attributes {
            let k_off = intern(k, &mut seen, &mut string_data);
            let v_off = (!v.is_empty()).then(|| intern(v, &mut seen, &mut string_data));
            data_offsets.push((k_off, v_off));
        }
    }

    let data_count = data_offsets.len();
    let data_size = string_data.len();
    let wide = data_size > NARROW_POOL_LIMIT as usize;
    let entry_size = if wide {
        WIDE_DATA_OFFSET_SIZE
    } else {
        DATA_OFFSET_SIZE
    };

    let total_size = HEADER_SIZE + node_count * NODE_INFO_SIZE + data_count * entry_size + data_size;

    let mut out = Vec::with_capacity(total_size);
    out.extend_from_slice(BXM_MAGIC);
    out.extend_from_slice(&0u32.to_be_bytes());
    out.extend_from_slice(&(node_count as u16).to_be_bytes());
    out.extend_from_slice(&(data_count as u16).to_be_bytes());
    out.extend_from_slice(&(data_size as u32).to_be_bytes());

    for i in 0..node_count {
        let node = ordered[i].expect("every index assigned");
        let (child_count, first_child_index) = layout[i];
        let attr_count = node.attributes.len() as u16;
        let data_index = node_data_index[i] as u16;
        out.extend_from_slice(&child_count.to_be_bytes());
        out.extend_from_slice(&first_child_index.to_be_bytes());
        out.extend_from_slice(&attr_count.to_be_bytes());
        out.extend_from_slice(&data_index.to_be_bytes());
    }

    for &(name, value) in &data_offsets {
        if wide {
            out.extend_from_slice(&name.to_be_bytes());
            out.extend_from_slice(&value.unwrap_or(WIDE_NO_OFFSET).to_be_bytes());
        } else {
            out.extend_from_slice(&(name as u16).to_be_bytes());
            out.extend_from_slice(&value.map_or(NO_OFFSET, |value| value as u16).to_be_bytes());
        }
    }

    out.extend_from_slice(&string_data);

    out
}

fn read_u16_be(b: &[u8]) -> u16 {
    u16::from_be_bytes([b[0], b[1]])
}

fn read_u32_be(b: &[u8]) -> u32 {
    u32::from_be_bytes([b[0], b[1], b[2], b[3]])
}

fn parse_text_xml(xml: &str) -> Result<BxmNode, BxmError> {
    let b = xml.as_bytes();
    let mut p = XmlParser { b, i: 0 };
    p.skip_prolog_and_ws();
    p.parse_element()
}

struct XmlParser<'a> {
    b: &'a [u8],
    i: usize,
}

impl XmlParser<'_> {
    fn peek(&self) -> Option<u8> {
        self.b.get(self.i).copied()
    }

    fn skip_ws(&mut self) {
        while let Some(c) = self.peek() {
            if c.is_ascii_whitespace() {
                self.i += 1;
            } else {
                break;
            }
        }
    }

    fn skip_prolog_and_ws(&mut self) {
        loop {
            self.skip_ws();
            if self.b[self.i..].starts_with(b"<?")
                && let Some(end) = find_bytes(self.b, self.i, b"?>")
            {
                self.i = end + 2;
                continue;
            }
            if self.b[self.i..].starts_with(b"<!--")
                && let Some(end) = find_bytes(self.b, self.i, b"-->")
            {
                self.i = end + 3;
                continue;
            }
            break;
        }
    }

    fn parse_element(&mut self) -> Result<BxmNode, BxmError> {
        if self.peek() != Some(b'<') {
            return Err(BxmError::XmlParse(format!("expected '<' at {}", self.i)));
        }
        self.i += 1;

        let name = self.read_name();
        let mut node = BxmNode::new(name);

        loop {
            self.skip_ws();
            match self.peek() {
                Some(b'/') => {
                    self.i += 1;
                    self.expect(b'>')?;
                    return Ok(node);
                }
                Some(b'>') => {
                    self.i += 1;
                    break;
                }
                Some(_) => {
                    let (k, v) = self.read_attribute()?;
                    node.attributes.push((k, v));
                }
                None => return Err(BxmError::XmlParse("unexpected eof in tag".into())),
            }
        }

        let mut text_acc = String::new();
        loop {
            match self.peek() {
                None => return Err(BxmError::XmlParse("unexpected eof in body".into())),
                Some(b'<') => {
                    if self.b[self.i..].starts_with(b"<!--")
                        && let Some(end) = find_bytes(self.b, self.i, b"-->")
                    {
                        self.i = end + 3;
                        continue;
                    }
                    if self.b[self.i..].starts_with(b"</") {
                        self.i += 2;
                        let _close = self.read_name();
                        self.skip_ws();
                        self.expect(b'>')?;
                        break;
                    }
                    let child = self.parse_element()?;
                    node.children.push(child);
                }
                Some(_) => {
                    let start = self.i;
                    while let Some(c) = self.peek() {
                        if c == b'<' {
                            break;
                        }
                        self.i += 1;
                    }
                    text_acc.push_str(&decode_xml_entities(&self.b[start..self.i]));
                }
            }
        }

        let trimmed = text_acc.trim_matches(|c: char| c.is_ascii_whitespace());
        if !trimmed.is_empty() {
            node.value = trimmed.to_string();
        }
        Ok(node)
    }

    fn read_name(&mut self) -> String {
        let start = self.i;
        while let Some(c) = self.peek() {
            if c.is_ascii_whitespace() || c == b'>' || c == b'/' || c == b'=' {
                break;
            }
            self.i += 1;
        }
        String::from_utf8_lossy(&self.b[start..self.i]).into_owned()
    }

    fn read_attribute(&mut self) -> Result<(String, String), BxmError> {
        let name = self.read_name();
        self.skip_ws();
        self.expect(b'=')?;
        self.skip_ws();
        let quote = self
            .peek()
            .ok_or_else(|| BxmError::XmlParse("eof before attr value".into()))?;
        if quote != b'"' && quote != b'\'' {
            return Err(BxmError::XmlParse(format!(
                "expected quote at {} got '{}'",
                self.i, quote as char
            )));
        }
        self.i += 1;
        let start = self.i;
        while let Some(c) = self.peek() {
            if c == quote {
                break;
            }
            self.i += 1;
        }
        let val = decode_xml_entities(&self.b[start..self.i]);
        self.expect(quote)?;
        Ok((name, val))
    }

    fn expect(&mut self, c: u8) -> Result<(), BxmError> {
        if self.peek() == Some(c) {
            self.i += 1;
            Ok(())
        } else {
            Err(BxmError::XmlParse(format!(
                "expected '{}' at {}",
                c as char, self.i
            )))
        }
    }
}

fn find_bytes(b: &[u8], from: usize, needle: &[u8]) -> Option<usize> {
    if needle.is_empty() || from > b.len() {
        return None;
    }
    let mut i = from;
    while i + needle.len() <= b.len() {
        if &b[i..i + needle.len()] == needle {
            return Some(i);
        }
        i += 1;
    }
    None
}

fn decode_xml_entities(bytes: &[u8]) -> String {
    let s = String::from_utf8_lossy(bytes);
    if !s.contains('&') {
        return s.into_owned();
    }
    s.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&amp;", "&")
}

/// Indented UTF-8 XML writer.
pub struct XmlWriter {
    out: String,
    indent_char: char,
    indent_size: usize,
    depth: usize,
    should_line_break: bool,
}

impl XmlWriter {
    /// Creates an indented writer using `indent_size` copies of `indent_char` per nesting level.
    pub fn new_with_indent(indent_char: char, indent_size: usize) -> Self {
        Self {
            out: String::new(),
            indent_char,
            indent_size,
            depth: 0,
            should_line_break: false,
        }
    }

    /// Creates an indented writer seeded with a prefix such as an XML declaration.
    pub fn with_prefix(prefix: &str, indent_char: char, indent_size: usize) -> Self {
        let mut out = String::with_capacity(4096);
        out.push_str(prefix);
        Self {
            out,
            indent_char,
            indent_size,
            depth: 0,
            should_line_break: false,
        }
    }

    /// Writes an opening tag `<name ...>` and increases indentation.
    pub fn start(&mut self, name: &str, attrs: &[(&str, &str)]) {
        self.write_indent();
        self.write_open(name, attrs);
        self.out.push('>');
        self.depth += 1;
        self.should_line_break = true;
    }

    /// Writes a self-closing tag `<name .../>`.
    pub fn empty(&mut self, name: &str, attrs: &[(&str, &str)]) {
        self.write_indent();
        self.write_open(name, attrs);
        self.out.push_str("/>");
        self.should_line_break = true;
    }

    /// Writes escaped element text inline.
    pub fn text(&mut self, value: &str) {
        push_escaped_xml(&mut self.out, value);
        self.should_line_break = false;
    }

    /// Decreases indentation and writes the closing tag `</name>`.
    pub fn end(&mut self, name: &str) {
        self.depth = self.depth.saturating_sub(1);
        self.write_indent();
        self.out.push_str("</");
        self.out.push_str(name);
        self.out.push('>');
        self.should_line_break = true;
    }

    /// Consumes the writer and returns the formatted XML string.
    pub fn into_string(self) -> String {
        self.out
    }

    fn write_indent(&mut self) {
        if self.should_line_break {
            self.out.push('\n');
            for _ in 0..self.depth * self.indent_size {
                self.out.push(self.indent_char);
            }
        }
    }

    fn write_open(&mut self, name: &str, attrs: &[(&str, &str)]) {
        self.out.push('<');
        self.out.push_str(name);
        for &(k, v) in attrs {
            self.out.push(' ');
            self.out.push_str(k);
            self.out.push_str("=\"");
            push_escaped_xml(&mut self.out, v);
            self.out.push('"');
        }
    }
}

fn push_escaped_xml(out: &mut String, value: &str) {
    if !value
        .bytes()
        .any(|b| matches!(b, b'&' | b'<' | b'>' | b'"' | b'\''))
    {
        out.push_str(value);
        return;
    }
    for ch in value.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            other => out.push(other),
        }
    }
}
