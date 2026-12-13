//! Binary XML documents (`cXmlBinary`) read over a BXM buffer someone else owns.

#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

use std::borrow::Cow;
use std::cell::Cell;
use std::ffi::{CStr, CString};
use std::mem::MaybeUninit;
use std::ptr::{NonNull, null_mut};
use std::slice;

use encoding_rs::SHIFT_JIS;

use crate::bindings::Hw::cObject;
use crate::bindings::Managers::Parsing::Xml::{cXmlAttribute, cXmlNode};
use crate::bindings::Math::cVec4;
use crate::bindings::cModel::Behavior::cXmlBinary;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    cBinaryXml_read, cXmlBinary_Destructor, cXmlBinary_GetAttributeValueStringAnsi,
    cXmlBinary_GetNodeValueStringAnsi, cXmlBinary_Initialize, cXmlBinary_ctor,
};
use crate::c_str;

const MAGIC_SIZE: usize = 4;
const HEADER_SIZE: usize = 0x10;
const NODE_SIZE: usize = 8;
const CHILD_COUNT: usize = 0;
const FIRST_CHILD: usize = 2;
const ATTRIBUTE_COUNT: usize = 4;
const DATA_INDEX: usize = 6;
const DATA_SIZE: usize = 4;
const WIDE_DATA_SIZE: usize = 8;
const NARROW_POOL_LIMIT: u32 = 0xFFFE;
const NO_VALUE: usize = 0xFFFF;
const WIDE_NO_VALUE: u32 = 0x8000_0000;
const NAME_LENGTH: usize = 0xFF;
const MANTISSA_DIGITS: usize = 768;
const EXPONENT_LIMIT: i64 = 5200;
const SIGN_BIT: u64 = 1 << 63;
const INFINITY_BITS: u64 = 0x7FF0_0000_0000_0000;
const QUIET_NAN_BITS: u64 = 0x7FFF_FFFF_FFFF_FFFF;
const SIGNALING_NAN_BITS: u64 = 0x7FF0_0000_0000_0001;
const INDETERMINATE_BITS: u64 = 0xFFF8_0000_0000_0000;
const FRACTION_BITS: u64 = (1 << 52) - 1;

macro_rules! fill_fields {
    ($out:expr, $text:expr, |$field:ident| $first:expr, $rest:expr) => {{
        let text: &[u8] = $text;
        let out = $out;
        if !out.is_empty() {
            let $field = text;
            out[0] = $first;
            let mut at = 0;
            let mut index = 1;
            while index < out.len() {
                match next_field(text, at) {
                    Some(next) => at = next,
                    None => break,
                }
                let $field = tail(text, at);
                out[index] = $rest;
                index += 1;
            }
        }
    }};
    ($out:expr, $text:expr, |$field:ident| $each:expr) => {
        fill_fields!($out, $text, |$field| $each, $each)
    };
}

/// A node of a [`BinaryXml`] document: an index into its node table. A child index past the
/// last child gives [`XmlNode::NONE`], which has no children, name or value.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct XmlNode(i64);

impl XmlNode {
    pub const NONE: Self = Self(-1);

    const fn raw(self) -> cXmlNode {
        cXmlNode { index: self.0 }
    }
}

/// An attribute of a [`BinaryXml`] document: an index into its data table.
/// [`XmlAttribute::NONE`] has no name or value.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct XmlAttribute(i64);

impl XmlAttribute {
    pub const NONE: Self = Self(-1);

    const fn raw(self) -> cXmlAttribute {
        cXmlAttribute { index: self.0 }
    }
}

#[derive(Clone, Copy)]
struct Layout {
    node_count: usize,
    data_count: usize,
    wide: bool,
    data_table: usize,
    pool: usize,
    size: usize,
}

impl Layout {
    const fn read(header: &[u8]) -> Option<Self> {
        if !is_bxm(header) {
            return None;
        }
        let &[_, _, _, _, _, _, _, _, n0, n1, d0, d1, p0, p1, p2, p3, ..] = header else {
            return None;
        };
        let node_count = u16::from_be_bytes([n0, n1]) as usize;
        let data_count = u16::from_be_bytes([d0, d1]) as usize;
        let pool_size = u32::from_be_bytes([p0, p1, p2, p3]);
        let wide = pool_size > NARROW_POOL_LIMIT;
        let data_table = HEADER_SIZE + node_count * NODE_SIZE;
        let data_size = if wide { WIDE_DATA_SIZE } else { DATA_SIZE };
        let pool = data_table + data_count * data_size;
        Some(Self {
            node_count,
            data_count,
            wide,
            data_table,
            pool,
            size: pool + pool_size as usize,
        })
    }
}

/// A binary XML document over a BXM buffer, which it only reads. Opening it checks the whole
/// document once: every child range lies in the node table, every attribute range in the data
/// table, and every name and value in the string pool, ended by a NUL. A node or attribute the
/// document does not hold, such as [`XmlNode::NONE`], has no name or text, and every number read
/// from it is 0.
///
/// Numbers are read as the C function named on each getter reads them: leading white space, a
/// sign, then digits up to the first other character, clamped on overflow, then cut to the
/// getter's type. Names are byte strings; text getters that give a `str` decode the bytes as
/// UTF-8, borrowed from the document, or as Shift-JIS when they are no valid UTF-8.
pub struct BinaryXml<'a> {
    /// The game's reader over `bytes`, built on first use by the calls that need it.
    xml: Cell<Option<NonNull<cXmlBinary>>>,
    bytes: &'a [u8],
    layout: Layout,
}

impl<'a> BinaryXml<'a> {
    /// Opens the BXM document in `data`. `None` when the data is no BXM document, is shorter than
    /// its header says, or holds a table entry that points outside it.
    pub fn open(data: &'a [u8]) -> Option<Self> {
        let layout = Layout::read(data)?;
        let (bytes, _) = data.split_at_checked(layout.size)?;
        if !valid_document(bytes, &layout) {
            return None;
        }
        Some(Self {
            xml: Cell::new(None),
            bytes,
            layout,
        })
    }

    /// The game's reader over this document; `None` when it does not accept the document.
    #[allow(deprecated)]
    fn game_reader(&self) -> Option<NonNull<cXmlBinary>> {
        if let Some(xml) = self.xml.get() {
            return Some(xml);
        }
        let xml = NonNull::from(Box::leak(Box::<cXmlBinary>::new_uninit())).cast::<cXmlBinary>();
        // SAFETY: `xml` is a fresh allocation sized and aligned for `cXmlBinary`. The constructor
        // writes the vtable and every field and keeps no pointer to the object.
        unsafe { cXmlBinary_ctor(xml.as_ptr()) };
        // SAFETY: `xml` was just constructed. `Initialize` only reads the header of `bytes` and
        // stores pointers into it, and gets no heap; `bytes` outlives the document.
        let initialized = unsafe {
            cXmlBinary_Initialize(xml.as_ptr(), self.bytes.as_ptr().cast_mut().cast(), null_mut())
        };
        if !initialized.get() {
            // SAFETY: `xml` was built by `cXmlBinary_ctor` above and is never stored or reused.
            unsafe { cXmlBinary_Destructor(xml.as_ptr()) };
            // SAFETY: `xml` comes from `Box::leak` of a `Box<MaybeUninit<cXmlBinary>>` above.
            drop(unsafe { Box::from_raw(xml.as_ptr().cast::<MaybeUninit<cXmlBinary>>()) });
            return None;
        }
        self.xml.set(Some(xml));
        Some(xml)
    }

    /// Opens the BXM document of `len` bytes at `data`, for a buffer that something else owns.
    /// `None` as for [`Self::open`].
    ///
    /// # Safety
    /// `data` points to `len` readable bytes that stay valid and unchanged for `'a`.
    pub unsafe fn from_raw(data: *const u8, len: usize) -> Option<Self> {
        if data.is_null() {
            return None;
        }
        // SAFETY: the caller guarantees `len` readable bytes at `data`, unchanged for `'a`.
        let bytes = unsafe { slice::from_raw_parts(data, len) };
        Self::open(bytes)
    }

    /// Opens the BXM document at `data` with the size its own header gives, for a buffer whose
    /// length nothing else records, such as a sub file of a loaded archive. `None` as for
    /// [`Self::open`].
    ///
    /// # Safety
    /// `data` points to at least 4 readable bytes. When they are a BXM magic, `data` points to the
    /// whole document its header describes, which stays valid and unchanged for `'a`.
    pub unsafe fn from_header(data: *const u8) -> Option<Self> {
        if data.is_null() {
            return None;
        }
        // SAFETY: the caller guarantees 4 readable bytes at `data`.
        let magic = unsafe { slice::from_raw_parts(data, MAGIC_SIZE) };
        if !is_bxm(magic) {
            return None;
        }
        // SAFETY: with a BXM magic the caller guarantees the whole document, which begins with
        // its 16-byte header.
        let header = unsafe { slice::from_raw_parts(data, HEADER_SIZE) };
        let layout = Layout::read(header)?;
        // SAFETY: the caller guarantees the whole document, `layout.size` bytes as its header
        // gives, valid and unchanged for `'a`.
        unsafe { Self::from_raw(data, layout.size) }
    }

    const fn holds(&self, node: XmlNode) -> bool {
        node.0 >= 0 && (node.0 as usize) < self.layout.node_count
    }

    const fn field(&self, node: XmlNode, field: usize) -> Option<usize> {
        if !self.holds(node) {
            return None;
        }
        Some(node_field(self.bytes, node.0 as usize, field))
    }

    const fn data_name(&self, data: usize) -> Option<&'a CStr> {
        if data >= self.layout.data_count {
            return None;
        }
        pool_str(
            self.bytes,
            &self.layout,
            name_offset(self.bytes, &self.layout, data),
        )
    }

    const fn data_value(&self, data: usize) -> Option<&'a CStr> {
        if data >= self.layout.data_count {
            return None;
        }
        match value_offset(self.bytes, &self.layout, data) {
            Some(offset) => pool_str(self.bytes, &self.layout, offset),
            None => Some(c""),
        }
    }

    const fn node_text(&self, node: XmlNode) -> &'a [u8] {
        bytes_of(self.value_cstr(node))
    }

    const fn attribute_text(&self, attr: XmlAttribute) -> &'a [u8] {
        bytes_of(self.attribute_cstr(attr))
    }

    /// The document's root node, the first entry of its node table.
    pub const fn root(&self) -> XmlNode {
        XmlNode(0)
    }

    /// The number of children of `node`, 0 for [`XmlNode::NONE`].
    pub const fn child_count(&self, node: XmlNode) -> i32 {
        match self.field(node, CHILD_COUNT) {
            Some(count) => count as i32,
            None => 0,
        }
    }

    /// The child at `index` of `node`; [`XmlNode::NONE`] when `index` is negative or not below
    /// the child count.
    pub const fn child(&self, node: XmlNode, index: i32) -> XmlNode {
        let (Some(count), Some(first)) = (self.field(node, CHILD_COUNT), self.field(node, FIRST_CHILD))
        else {
            return XmlNode::NONE;
        };
        if index < 0 || index as usize >= count {
            return XmlNode::NONE;
        }
        XmlNode((first + index as usize) as i64)
    }

    /// The first child of `parent` whose element name is `name`, compared case-sensitively.
    pub const fn child_named(&self, parent: XmlNode, name: &CStr) -> Option<XmlNode> {
        let count = self.child_count(parent);
        let mut index = 0;
        while index < count {
            let child = self.child(parent, index);
            if self.is_named(child, name) {
                return Some(child);
            }
            index += 1;
        }
        None
    }

    /// The children of `parent` whose element name is `name`, compared case-sensitively, in
    /// document order.
    pub fn children_named(&self, parent: XmlNode, name: &CStr) -> impl Iterator<Item = XmlNode> {
        (0..self.child_count(parent))
            .map(move |index| self.child(parent, index))
            .filter(move |&child| self.is_named(child, name))
    }

    /// The node that has `node` among its children, found by a search of the node table;
    /// `None` for the root.
    pub const fn parent(&self, node: XmlNode) -> Option<XmlNode> {
        if !self.holds(node) {
            return None;
        }
        let index = node.0 as usize;
        let mut candidate = 0;
        while candidate < self.layout.node_count {
            let count = node_field(self.bytes, candidate, CHILD_COUNT);
            let first = node_field(self.bytes, candidate, FIRST_CHILD);
            if index >= first && index < first + count {
                return Some(XmlNode(candidate as i64));
            }
            candidate += 1;
        }
        None
    }

    /// Whether the element name of `node` is `name`, compared case-sensitively.
    pub const fn is_named(&self, node: XmlNode, name: &CStr) -> bool {
        match self.name_cstr(node) {
            Some(own) => same_bytes(own.to_bytes(), name.to_bytes()),
            None => false,
        }
    }

    /// The element name of `node`, cut to 255 bytes; empty for [`XmlNode::NONE`].
    pub fn name(&self, node: XmlNode) -> Cow<'a, str> {
        let name = bytes_of(self.name_cstr(node));
        let cut = &name[..name.len().min(NAME_LENGTH)];
        match std::str::from_utf8(cut) {
            Err(error) if std::str::from_utf8(name).is_ok() => decode(&cut[..error.valid_up_to()]),
            _ => decode(cut),
        }
    }

    /// The element name of `node` as it is stored in the document; `None` for
    /// [`XmlNode::NONE`].
    pub const fn name_cstr(&self, node: XmlNode) -> Option<&'a CStr> {
        match self.field(node, DATA_INDEX) {
            Some(data) => self.data_name(data),
            None => None,
        }
    }

    /// The text of `node` as it is stored in the document, empty when the node has none; `None`
    /// for [`XmlNode::NONE`].
    pub const fn value_cstr(&self, node: XmlNode) -> Option<&'a CStr> {
        match self.field(node, DATA_INDEX) {
            Some(data) => self.data_value(data),
            None => None,
        }
    }

    /// The text of `node`.
    pub fn value_string(&self, node: XmlNode) -> Cow<'a, str> {
        decode(self.node_text(node))
    }

    /// The text of `node` in the ANSI code page, for ANSI Windows calls: ASCII text as it is
    /// stored, other UTF-8 text converted, text that reads as Shift-JIS copied unchanged. Empty
    /// when the conversion fails.
    #[allow(deprecated)]
    pub fn value_string_ansi(&self, node: XmlNode) -> Cow<'a, CStr> {
        let Some(text) = self.value_cstr(node) else {
            return Cow::Borrowed(c"");
        };
        if text.to_bytes().is_ascii() {
            return Cow::Borrowed(text);
        }
        let Some(xml) = self.game_reader() else {
            return Cow::Borrowed(c"");
        };
        let xml = xml.as_ptr();
        copy_ansi(|buffer, size| {
            // SAFETY: `xml` was initialized over `bytes`, which `open` checked, so the lookup of
            // the node and its text stays inside the document. The call only reads
            // the document and writes at most `size` bytes to `buffer`.
            unsafe { cXmlBinary_GetNodeValueStringAnsi(xml, node.raw(), buffer, size) }
        })
    }

    /// The text of `node` read as a decimal number with `strtoul`, cut to 8 bits.
    pub const fn value_u8(&self, node: XmlNode) -> u8 {
        strtoul(self.node_text(node), 10) as u8
    }

    /// The text of `node` read as a decimal number with `strtoul`, cut to 16 bits.
    pub const fn value_u16(&self, node: XmlNode) -> u16 {
        strtoul(self.node_text(node), 10) as u16
    }

    /// The text of `node` read as a decimal number with `strtoul`; 0 for [`XmlNode::NONE`].
    pub const fn value_u32(&self, node: XmlNode) -> u32 {
        strtoul(self.node_text(node), 10)
    }

    /// The text of `node` read as a decimal number with `strtoull`.
    pub const fn value_u64(&self, node: XmlNode) -> u64 {
        strtoull(self.node_text(node), 10)
    }

    /// The text of `node` read as a decimal number with `atol`, cut to 8 bits.
    pub const fn value_i8(&self, node: XmlNode) -> i8 {
        strtol(self.node_text(node), 10) as i8
    }

    /// The text of `node` read as a decimal number with `atol`, cut to 16 bits.
    pub const fn value_i16(&self, node: XmlNode) -> i16 {
        strtol(self.node_text(node), 10) as i16
    }

    /// The text of `node` read as a decimal number with `atol`.
    pub const fn value_i32(&self, node: XmlNode) -> i32 {
        strtol(self.node_text(node), 10)
    }

    /// The text of `node` read as a number with `atof`, rounded to `f32`.
    pub fn value_f32(&self, node: XmlNode) -> f32 {
        atof(self.node_text(node)) as f32
    }

    /// The text of `node` read as a number with `atof`.
    pub fn value_f64(&self, node: XmlNode) -> f64 {
        atof(self.node_text(node))
    }

    /// The first two space-separated numbers in the text of `node`, read with `atof`; 0 for
    /// each one the text ends before.
    pub fn value_float2(&self, node: XmlNode) -> [f32; 2] {
        floats(self.node_text(node))
    }

    /// The first three space-separated numbers in the text of `node`, read with `atof`; 0 for
    /// each one the text ends before.
    pub fn value_float3(&self, node: XmlNode) -> [f32; 3] {
        floats(self.node_text(node))
    }

    /// The first four space-separated numbers in the text of `node`, read with `atof`; 0 for
    /// each one the text ends before.
    pub fn value_float4(&self, node: XmlNode) -> cVec4 {
        let [x, y, z, w]: [f32; 4] = floats(self.node_text(node));
        cVec4::new(x, y, z, w)
    }

    /// The first sixteen space-separated numbers in the text of `node`, read with `atof`; 0 for
    /// each one the text ends before.
    pub fn value_float16(&self, node: XmlNode) -> [f32; 16] {
        floats(self.node_text(node))
    }

    /// The text of `node` read as a hexadecimal number with `strtoul`, cut to 8 bits.
    pub const fn value_hex_u8(&self, node: XmlNode) -> u8 {
        strtoul(self.node_text(node), 16) as u8
    }

    /// The text of `node` read as a hexadecimal number with `strtoul`, cut to 16 bits.
    pub const fn value_hex_u16(&self, node: XmlNode) -> u16 {
        strtoul(self.node_text(node), 16) as u16
    }

    /// The text of `node` read as a hexadecimal number with `strtoul`.
    pub const fn value_hex_u32(&self, node: XmlNode) -> u32 {
        strtoul(self.node_text(node), 16)
    }

    /// The text of `node` read as a hexadecimal number with `strtoull`.
    pub const fn value_hex_u64(&self, node: XmlNode) -> u64 {
        strtoull(self.node_text(node), 16)
    }

    /// The text of `node` read as a hexadecimal number with `strtol`, cut to 8 bits.
    pub const fn value_hex_i8(&self, node: XmlNode) -> i8 {
        strtol(self.node_text(node), 16) as i8
    }

    /// The text of `node` read as a hexadecimal number with `strtol`, cut to 16 bits.
    pub const fn value_hex_i16(&self, node: XmlNode) -> i16 {
        strtol(self.node_text(node), 16) as i16
    }

    /// The text of `node` read as a hexadecimal number with `strtol`.
    pub const fn value_hex_i32(&self, node: XmlNode) -> i32 {
        strtol(self.node_text(node), 16)
    }

    /// The number of attributes of `node`.
    pub const fn attribute_count(&self, node: XmlNode) -> i32 {
        match self.field(node, ATTRIBUTE_COUNT) {
            Some(count) => count as i32,
            None => 0,
        }
    }

    /// The first attribute of `node` named `name`, compared ignoring ASCII case.
    pub const fn attribute(&self, node: XmlNode, name: &CStr) -> Option<XmlAttribute> {
        let count = self.attribute_count(node);
        let mut index = 0;
        while index < count {
            if let Some(attr) = self.attribute_at(node, index)
                && let Some(own) = self.attribute_name_cstr(attr)
                && own.to_bytes().eq_ignore_ascii_case(name.to_bytes())
            {
                return Some(attr);
            }
            index += 1;
        }
        None
    }

    /// The attribute at `index` of `node`; `None` when `index` is negative or not below the
    /// attribute count.
    pub const fn attribute_at(&self, node: XmlNode, index: i32) -> Option<XmlAttribute> {
        let (Some(count), Some(data)) = (
            self.field(node, ATTRIBUTE_COUNT),
            self.field(node, DATA_INDEX),
        ) else {
            return None;
        };
        if index < 0 || index as usize >= count {
            return None;
        }
        Some(XmlAttribute((data + 1 + index as usize) as i64))
    }

    /// The name of `attr`.
    pub fn attribute_name(&self, attr: XmlAttribute) -> Cow<'a, str> {
        decode(bytes_of(self.attribute_name_cstr(attr)))
    }

    /// The name of `attr` as it is stored in the document; `None` for [`XmlAttribute::NONE`].
    pub const fn attribute_name_cstr(&self, attr: XmlAttribute) -> Option<&'a CStr> {
        if attr.0 < 0 {
            return None;
        }
        self.data_name(attr.0 as usize)
    }

    /// Whether the name of `attr` is `name`, compared case-sensitively.
    pub const fn is_attribute_named(&self, attr: XmlAttribute, name: &CStr) -> bool {
        match self.attribute_name_cstr(attr) {
            Some(own) => same_bytes(own.to_bytes(), name.to_bytes()),
            None => false,
        }
    }

    /// The value of `attr` as it is stored in the document, empty when it has none; `None` for
    /// [`XmlAttribute::NONE`].
    pub const fn attribute_cstr(&self, attr: XmlAttribute) -> Option<&'a CStr> {
        if attr.0 < 0 {
            return None;
        }
        self.data_value(attr.0 as usize)
    }

    /// The value of `attr`.
    pub fn attribute_string(&self, attr: XmlAttribute) -> Cow<'a, str> {
        decode(self.attribute_text(attr))
    }

    /// The value of `attr` in the ANSI code page, for ANSI Windows calls: ASCII text as it is
    /// stored, other UTF-8 text converted, text that reads as Shift-JIS copied unchanged. Empty
    /// when the conversion fails.
    #[allow(deprecated)]
    pub fn attribute_string_ansi(&self, attr: XmlAttribute) -> Cow<'a, CStr> {
        let Some(text) = self.attribute_cstr(attr) else {
            return Cow::Borrowed(c"");
        };
        if text.to_bytes().is_ascii() {
            return Cow::Borrowed(text);
        }
        let Some(xml) = self.game_reader() else {
            return Cow::Borrowed(c"");
        };
        let xml = xml.as_ptr();
        copy_ansi(|buffer, size| {
            // SAFETY: `xml` was initialized over `bytes`, which `open` checked, and `attr` is an
            // entry of a node's attribute range, so the lookup of its text stays
            // inside the document. The call only reads the document and writes at most `size`
            // bytes to `buffer`.
            unsafe { cXmlBinary_GetAttributeValueStringAnsi(xml, attr.raw(), buffer, size) }
        })
    }

    /// The value of `attr` read as a decimal number with `strtoul`, cut to 8 bits.
    pub const fn attribute_u8(&self, attr: XmlAttribute) -> u8 {
        strtoul(self.attribute_text(attr), 10) as u8
    }

    /// The value of `attr` read as a decimal number with `strtoul`, cut to 16 bits.
    pub const fn attribute_u16(&self, attr: XmlAttribute) -> u16 {
        strtoul(self.attribute_text(attr), 10) as u16
    }

    /// The value of `attr` read as a decimal number with `strtoul`.
    pub const fn attribute_u32(&self, attr: XmlAttribute) -> u32 {
        strtoul(self.attribute_text(attr), 10)
    }

    /// The value of `attr` read as a decimal number with `strtoull`.
    pub const fn attribute_u64(&self, attr: XmlAttribute) -> u64 {
        strtoull(self.attribute_text(attr), 10)
    }

    /// The value of `attr` read as a decimal number with `atol`, cut to 8 bits.
    pub const fn attribute_i8(&self, attr: XmlAttribute) -> i8 {
        strtol(self.attribute_text(attr), 10) as i8
    }

    /// The value of `attr` read as a decimal number with `atol`, cut to 16 bits.
    pub const fn attribute_i16(&self, attr: XmlAttribute) -> i16 {
        strtol(self.attribute_text(attr), 10) as i16
    }

    /// The value of `attr` read as a decimal number with `atol`.
    pub const fn attribute_i32(&self, attr: XmlAttribute) -> i32 {
        strtol(self.attribute_text(attr), 10)
    }

    /// The value of `attr` read as a number with `atof`, rounded to `f32`.
    pub fn attribute_f32(&self, attr: XmlAttribute) -> f32 {
        atof(self.attribute_text(attr)) as f32
    }

    /// The value of `attr` read as a number with `atof`.
    pub fn attribute_f64(&self, attr: XmlAttribute) -> f64 {
        atof(self.attribute_text(attr))
    }

    /// The first two space-separated numbers in the value of `attr`, read with `atof`; 0 for
    /// each one the value ends before.
    pub fn attribute_float2(&self, attr: XmlAttribute) -> [f32; 2] {
        floats(self.attribute_text(attr))
    }

    /// The first three space-separated numbers in the value of `attr`, read with `atof`; 0 for
    /// each one the value ends before.
    pub fn attribute_float3(&self, attr: XmlAttribute) -> [f32; 3] {
        floats(self.attribute_text(attr))
    }

    /// The first four space-separated numbers in the value of `attr`, read with `atof`; 0 for
    /// each one the value ends before.
    pub fn attribute_float4(&self, attr: XmlAttribute) -> cVec4 {
        let [x, y, z, w]: [f32; 4] = floats(self.attribute_text(attr));
        cVec4::new(x, y, z, w)
    }

    /// The first sixteen space-separated numbers in the value of `attr`, read with `atof`; 0 for
    /// each one the value ends before.
    pub fn attribute_float16(&self, attr: XmlAttribute) -> [f32; 16] {
        floats(self.attribute_text(attr))
    }

    /// The value of `attr` read as a hexadecimal number with `strtoul`, cut to 8 bits.
    pub const fn attribute_hex_u8(&self, attr: XmlAttribute) -> u8 {
        strtoul(self.attribute_text(attr), 16) as u8
    }

    /// The value of `attr` read as a hexadecimal number with `strtoul`, cut to 16 bits.
    pub const fn attribute_hex_u16(&self, attr: XmlAttribute) -> u16 {
        strtoul(self.attribute_text(attr), 16) as u16
    }

    /// The value of `attr` read as a hexadecimal number with `strtoul`.
    pub const fn attribute_hex_u32(&self, attr: XmlAttribute) -> u32 {
        strtoul(self.attribute_text(attr), 16)
    }

    /// The value of `attr` read as a hexadecimal number with `strtoull`.
    pub const fn attribute_hex_u64(&self, attr: XmlAttribute) -> u64 {
        strtoull(self.attribute_text(attr), 16)
    }

    /// The value of `attr` read as a hexadecimal number with `strtol`, cut to 8 bits.
    pub const fn attribute_hex_i8(&self, attr: XmlAttribute) -> i8 {
        strtol(self.attribute_text(attr), 16) as i8
    }

    /// The value of `attr` read as a hexadecimal number with `strtol`, cut to 16 bits.
    pub const fn attribute_hex_i16(&self, attr: XmlAttribute) -> i16 {
        strtol(self.attribute_text(attr), 16) as i16
    }

    /// The value of `attr` read as a hexadecimal number with `strtol`.
    pub const fn attribute_hex_i32(&self, attr: XmlAttribute) -> i32 {
        strtol(self.attribute_text(attr), 16)
    }

    /// Fills `out` with the space-separated numbers in the value of `attr`, read with `atol`
    /// and cut to 8 bits. Entries the value has no number for keep what they hold.
    pub const fn attribute_i8_array(&self, attr: XmlAttribute, out: &mut [i8]) {
        if let Some(value) = self.attribute_cstr(attr) {
            fill_fields!(out, value.to_bytes(), |field| strtol(field, 10) as i8);
        }
    }

    /// Fills `out` with the space-separated numbers in the value of `attr`, read with `atol`
    /// and cut to 16 bits. Entries the value has no number for keep what they hold.
    pub const fn attribute_i16_array(&self, attr: XmlAttribute, out: &mut [i16]) {
        if let Some(value) = self.attribute_cstr(attr) {
            fill_fields!(out, value.to_bytes(), |field| strtol(field, 10) as i16);
        }
    }

    /// Fills `out` with the space-separated numbers in the value of `attr`, read with
    /// `strtoul`. Entries the value has no number for keep what they hold.
    pub const fn attribute_u32_array(&self, attr: XmlAttribute, out: &mut [u32]) {
        if let Some(value) = self.attribute_cstr(attr) {
            fill_fields!(out, value.to_bytes(), |field| strtoul(field, 10));
        }
    }

    /// Fills `out` with the space-separated numbers in the value of `attr`, the first read with
    /// `strtoul`, the others with `atol`. Entries the value has no number for keep what they
    /// hold.
    pub const fn attribute_i32_array(&self, attr: XmlAttribute, out: &mut [i32]) {
        if let Some(value) = self.attribute_cstr(attr) {
            fill_fields!(
                out,
                value.to_bytes(),
                |field| strtoul(field, 10) as i32,
                strtol(field, 10)
            );
        }
    }

    /// Fills `out` with the space-separated numbers in the value of `attr`, read with `atof`.
    /// Entries the value has no number for keep what they hold.
    pub fn attribute_f32_array(&self, attr: XmlAttribute, out: &mut [f32]) {
        if let Some(value) = self.attribute_cstr(attr) {
            fill_fields!(out, value.to_bytes(), |field| atof(field) as f32);
        }
    }

    /// Fills `out` with the space-separated numbers in the value of `attr`, read with `atof`,
    /// three to an entry. Numbers the value does not have keep what they hold.
    pub fn attribute_float3_array(&self, attr: XmlAttribute, out: &mut [[f32; 3]]) {
        if let Some(value) = self.attribute_cstr(attr) {
            fill_fields!(out.as_flattened_mut(), value.to_bytes(), |field| {
                atof(field) as f32
            });
        }
    }

    /// Fills the object at `output` from the children of `node` with `cBinaryXml::read`. Does
    /// nothing for a node the document does not hold.
    ///
    /// # Safety
    /// `output` points to a live object whose vtable is set to a class with reflection data;
    /// the graphics-settings file loader sets it on its target before this call. The reader
    /// calls that vtable, writes every member the reflection data names, past
    /// `size_of::<cObject>()`, and reads nested object members through their own vtables, which
    /// have to be set too. So `output` has to carry the provenance of the whole object, and
    /// nothing else may access the object during the call.
    #[allow(deprecated)]
    pub unsafe fn read_into(&mut self, node: XmlNode, output: NonNull<cObject>) {
        if !self.holds(node) {
            return;
        }
        let Some(xml) = self.game_reader() else {
            return;
        };
        // SAFETY: `xml` was initialized over `bytes`, which `open` checked. The reflection
        // reader only reads the document, and every lookup it makes from a node of this
        // document stays inside it. `output` is valid for the call as the caller guarantees.
        unsafe { cBinaryXml_read(xml.as_ptr(), node.raw(), output.as_ptr()) };
    }
}

impl Drop for BinaryXml<'_> {
    #[allow(deprecated)]
    fn drop(&mut self) {
        let Some(xml) = self.xml.get() else {
            return;
        };
        // SAFETY: `xml` was built by the constructor in `game_reader` and is not used after this
        // call. The destructor frees a parent table only when the document got a heap, which it
        // never gets, and clears three fields; it does not free `xml`.
        unsafe { cXmlBinary_Destructor(xml.as_ptr()) };
        // SAFETY: `xml` comes from `Box::leak` of a `Box<MaybeUninit<cXmlBinary>>` in
        // `game_reader` and is freed only here.
        drop(unsafe { Box::from_raw(xml.as_ptr().cast::<MaybeUninit<cXmlBinary>>()) });
    }
}

impl cXmlBinary {
    /// Points a document that its owner already constructed, such as the one inside a sound
    /// field, at the BXM buffer `data`. `false` when the data is no BXM document.
    ///
    /// # Safety
    /// `self` was built by the document's constructor. `data` points to a BXM buffer that stays
    /// valid and unchanged until the document is destroyed or initialized again.
    #[allow(deprecated)]
    pub unsafe fn initialize(&mut self, data: *mut ()) -> bool {
        // SAFETY: `self` is a constructed document and `data` a BXM buffer, as the caller
        // guarantees. `Initialize` only reads the buffer's header, stores pointers
        // into it, and gets no heap.
        unsafe { cXmlBinary_Initialize(self, data, null_mut()) }.get()
    }
}

fn copy_ansi<'a>(mut copy: impl FnMut(*mut c_str, u64) -> u64) -> Cow<'a, CStr> {
    let size = copy(null_mut(), 0);
    let Some(capacity) = usize::try_from(size)
        .ok()
        .and_then(|size| size.checked_add(1))
    else {
        return Cow::Borrowed(c"");
    };
    if size == 0 {
        return Cow::Borrowed(c"");
    }
    let mut buffer = vec![0u8; capacity];
    if copy(buffer.as_mut_ptr().cast(), size) == 0 {
        return Cow::Borrowed(c"");
    }
    let end = buffer.iter().position(|&byte| byte == 0).unwrap_or(capacity - 1);
    buffer.truncate(end + 1);
    CString::from_vec_with_nul(buffer).map_or(Cow::Borrowed(c""), Cow::Owned)
}

fn decode(text: &[u8]) -> Cow<'_, str> {
    match std::str::from_utf8(text) {
        Ok(text) => Cow::Borrowed(text),
        Err(_) => SHIFT_JIS.decode_without_bom_handling(text).0,
    }
}

const fn is_bxm(bytes: &[u8]) -> bool {
    matches!(bytes, [b'X', b'M', b'L', 0, ..] | [b'B', b'X', b'M', 0, ..])
}

const fn be16(bytes: &[u8], at: usize) -> usize {
    if at + 1 < bytes.len() {
        u16::from_be_bytes([bytes[at], bytes[at + 1]]) as usize
    } else {
        0
    }
}

const fn be32(bytes: &[u8], at: usize) -> u32 {
    if at + 3 < bytes.len() {
        u32::from_be_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]])
    } else {
        0
    }
}

const fn node_field(bytes: &[u8], node: usize, field: usize) -> usize {
    be16(bytes, HEADER_SIZE + node * NODE_SIZE + field)
}

const fn name_offset(bytes: &[u8], layout: &Layout, data: usize) -> usize {
    if layout.wide {
        be32(bytes, layout.data_table + data * WIDE_DATA_SIZE) as usize
    } else {
        be16(bytes, layout.data_table + data * DATA_SIZE)
    }
}

const fn value_offset(bytes: &[u8], layout: &Layout, data: usize) -> Option<usize> {
    if layout.wide {
        let offset = be32(bytes, layout.data_table + data * WIDE_DATA_SIZE + 4);
        if offset & WIDE_NO_VALUE != 0 {
            None
        } else {
            Some(offset as usize)
        }
    } else {
        let offset = be16(bytes, layout.data_table + data * DATA_SIZE + 2);
        if offset == NO_VALUE { None } else { Some(offset) }
    }
}

const fn pool_str<'a>(bytes: &'a [u8], layout: &Layout, offset: usize) -> Option<&'a CStr> {
    let Some(at) = layout.pool.checked_add(offset) else {
        return None;
    };
    match bytes.split_at_checked(at) {
        Some((_, text)) => match CStr::from_bytes_until_nul(text) {
            Ok(text) => Some(text),
            Err(_) => None,
        },
        None => None,
    }
}

const fn valid_document(bytes: &[u8], layout: &Layout) -> bool {
    let mut node = 0;
    while node < layout.node_count {
        let children = node_field(bytes, node, CHILD_COUNT);
        let first = node_field(bytes, node, FIRST_CHILD);
        let attributes = node_field(bytes, node, ATTRIBUTE_COUNT);
        let data = node_field(bytes, node, DATA_INDEX);
        if children != 0 && first + children > layout.node_count {
            return false;
        }
        if data + 1 + attributes > layout.data_count {
            return false;
        }
        let mut entry = data;
        while entry <= data + attributes {
            if pool_str(bytes, layout, name_offset(bytes, layout, entry)).is_none() {
                return false;
            }
            if let Some(offset) = value_offset(bytes, layout, entry)
                && pool_str(bytes, layout, offset).is_none()
            {
                return false;
            }
            entry += 1;
        }
        node += 1;
    }
    true
}

const fn bytes_of(text: Option<&CStr>) -> &[u8] {
    match text {
        Some(text) => text.to_bytes(),
        None => &[],
    }
}

const fn same_bytes(left: &[u8], right: &[u8]) -> bool {
    if left.len() != right.len() {
        return false;
    }
    let mut at = 0;
    while at < left.len() {
        if left[at] != right[at] {
            return false;
        }
        at += 1;
    }
    true
}

const fn byte(text: &[u8], at: usize) -> u8 {
    if at < text.len() { text[at] } else { 0 }
}

const fn tail(text: &[u8], at: usize) -> &[u8] {
    match text.split_at_checked(at) {
        Some((_, rest)) => rest,
        None => &[],
    }
}

const fn is_space(byte: u8) -> bool {
    matches!(byte, b' ' | b'\t' | b'\n' | 0x0B | 0x0C | b'\r')
}

const fn skip_spaces(text: &[u8], mut at: usize) -> usize {
    while is_space(byte(text, at)) {
        at += 1;
    }
    at
}

const fn next_field(text: &[u8], at: usize) -> Option<usize> {
    let mut at = at;
    while at < text.len() && text[at] != b' ' {
        at += 1;
    }
    if at >= text.len() {
        return None;
    }
    while at < text.len() && text[at] == b' ' {
        at += 1;
    }
    Some(at)
}

const fn digit_value(byte: u8) -> u8 {
    match byte {
        b'0'..=b'9' => byte - b'0',
        b'a'..=b'z' => byte - b'a' + 10,
        b'A'..=b'Z' => byte - b'A' + 10,
        _ => u8::MAX,
    }
}

const fn digit_at(text: &[u8], at: usize, largest: u8) -> Option<u8> {
    let digit = digit_value(byte(text, at));
    if digit <= largest { Some(digit) } else { None }
}

const fn parse_integer(text: &[u8], base: u64, signed: bool, max: u64) -> u64 {
    let mut at = skip_spaces(text, 0);
    let negative = byte(text, at) == b'-';
    if negative || byte(text, at) == b'+' {
        at += 1;
    }
    if base == 16 && byte(text, at) == b'0' && matches!(byte(text, at + 1), b'x' | b'X') {
        at += 2;
    }
    let limit = max / base;
    let last = max % base;
    let mut number = 0u64;
    let mut read = false;
    let mut overflow = false;
    loop {
        let digit = digit_value(byte(text, at)) as u64;
        if digit >= base {
            break;
        }
        read = true;
        if number < limit || (number == limit && digit <= last) {
            number = number * base + digit;
        } else {
            overflow = true;
        }
        at += 1;
    }
    if !read {
        return 0;
    }
    let signed_max = max >> 1;
    let out_of_range = if negative {
        number > signed_max + 1
    } else {
        number > signed_max
    };
    if overflow || (signed && out_of_range) {
        return if !signed {
            max
        } else if negative {
            signed_max + 1
        } else {
            signed_max
        };
    }
    if negative {
        number.wrapping_neg() & max
    } else {
        number
    }
}

const fn strtoul(text: &[u8], base: u64) -> u32 {
    parse_integer(text, base, false, u32::MAX as u64) as u32
}

const fn strtol(text: &[u8], base: u64) -> i32 {
    parse_integer(text, base, true, u32::MAX as u64) as u32 as i32
}

const fn strtoull(text: &[u8], base: u64) -> u64 {
    parse_integer(text, base, false, u64::MAX)
}

const fn match_word(text: &[u8], at: usize, word: &[u8]) -> (bool, usize) {
    let mut at = at;
    let mut index = 0;
    while index < word.len() {
        if !byte(text, at).eq_ignore_ascii_case(&word[index]) {
            return (false, at);
        }
        at += 1;
        index += 1;
    }
    (true, at)
}

fn floats<const N: usize>(text: &[u8]) -> [f32; N] {
    let mut values = [0.0; N];
    fill_fields!(&mut values[..], text, |field| atof(field) as f32);
    values
}

fn atof(text: &[u8]) -> f64 {
    let mut at = skip_spaces(text, 0);
    let negative = byte(text, at) == b'-';
    if negative || byte(text, at) == b'+' {
        at += 1;
    }
    let sign = if negative { SIGN_BIT } else { 0 };
    if matches!(byte(text, at), b'I' | b'i') {
        return if match_word(text, at, b"inf").0 {
            f64::from_bits(sign | INFINITY_BITS)
        } else {
            0.0
        };
    }
    if matches!(byte(text, at), b'N' | b'n') {
        return nan(text, at, sign);
    }
    let hex = byte(text, at) == b'0' && matches!(byte(text, at + 1), b'x' | b'X');
    if hex {
        at += 2;
    }
    let largest = if hex { 15 } else { 9 };
    let mut digits = [0u8; MANTISSA_DIGITS];
    let mut count = 0;
    let mut scale: i64 = 0;
    let mut found = false;
    while byte(text, at) == b'0' {
        found = true;
        at += 1;
    }
    while let Some(digit) = digit_at(text, at, largest) {
        found = true;
        if count < MANTISSA_DIGITS {
            digits[count] = digit;
            count += 1;
        }
        scale += 1;
        at += 1;
    }
    if byte(text, at) == b'.' {
        at += 1;
        if count == 0 {
            while byte(text, at) == b'0' {
                found = true;
                scale -= 1;
                at += 1;
            }
        }
        while let Some(digit) = digit_at(text, at, largest) {
            found = true;
            if count < MANTISSA_DIGITS {
                digits[count] = digit;
                count += 1;
            }
            at += 1;
        }
    }
    if !found {
        return if hex { f64::from_bits(sign) } else { 0.0 };
    }
    let exponent = exponent_at(text, at, hex);
    while count > 0 && digits[count - 1] == 0 {
        count -= 1;
    }
    if count == 0 {
        return f64::from_bits(sign);
    }
    let digit_bits = if hex { 4 } else { 1 };
    let exponent = if exponent.abs() > EXPONENT_LIMIT {
        exponent
    } else {
        exponent + digit_bits * scale
    };
    if exponent > EXPONENT_LIMIT {
        return f64::from_bits(sign | INFINITY_BITS);
    }
    if exponent < -EXPONENT_LIMIT {
        return f64::from_bits(sign);
    }
    if hex {
        hexadecimal(&digits[..count], exponent, sign)
    } else {
        decimal(&digits[..count], exponent, sign)
    }
}

fn nan(text: &[u8], at: usize, sign: u64) -> f64 {
    let (is_nan, at) = match_word(text, at, b"nan");
    if !is_nan {
        return 0.0;
    }
    if byte(text, at) == b'(' {
        let (is_signaling, at) = match_word(text, at + 1, b"snan)");
        if is_signaling {
            return f64::from_bits(sign | SIGNALING_NAN_BITS);
        }
        if match_word(text, at, b"ind)").0 {
            return f64::from_bits(INDETERMINATE_BITS);
        }
    }
    f64::from_bits(sign | QUIET_NAN_BITS)
}

fn exponent_at(text: &[u8], at: usize, hex: bool) -> i64 {
    let marker = byte(text, at);
    let has_exponent = if hex {
        matches!(marker, b'p' | b'P')
    } else {
        matches!(marker, b'e' | b'E')
    };
    if !has_exponent {
        return 0;
    }
    let mut at = at + 1;
    let negative = byte(text, at) == b'-';
    if negative || byte(text, at) == b'+' {
        at += 1;
    }
    let mut found = false;
    let mut value: i64 = 0;
    while let Some(digit) = digit_at(text, at, 9) {
        found = true;
        value = value * 10 + i64::from(digit);
        if value > EXPONENT_LIMIT {
            value = EXPONENT_LIMIT + 1;
            break;
        }
        at += 1;
    }
    match (found, negative) {
        (false, _) => 0,
        (true, true) => -value,
        (true, false) => value,
    }
}

fn decimal(digits: &[u8], exponent: i64, sign: u64) -> f64 {
    let mut text = [0u8; MANTISSA_DIGITS + 16];
    text[0] = b'0';
    text[1] = b'.';
    let mut length = 2;
    for &digit in digits {
        text[length] = b'0' + digit;
        length += 1;
    }
    text[length] = b'e';
    length += 1;
    if exponent < 0 {
        text[length] = b'-';
        length += 1;
    }
    let magnitude = exponent.unsigned_abs();
    let mut place = 1;
    while place * 10 <= magnitude {
        place *= 10;
    }
    while place != 0 {
        text[length] = b'0' + (magnitude / place % 10) as u8;
        length += 1;
        place /= 10;
    }
    let value = std::str::from_utf8(&text[..length])
        .ok()
        .and_then(|text| text.parse::<f64>().ok())
        .unwrap_or(0.0);
    f64::from_bits(value.to_bits() | sign)
}

fn hexadecimal(digits: &[u8], exponent: i64, sign: u64) -> f64 {
    let mut mantissa = 0u64;
    let mut exponent = exponent;
    let mut rest_nonzero = false;
    for &digit in digits {
        if mantissa >> 59 == 0 {
            mantissa = mantissa << 4 | u64::from(digit);
            exponent -= 4;
        } else {
            rest_nonzero |= digit != 0;
        }
    }
    assemble(mantissa, exponent, rest_nonzero, sign)
}

fn assemble(mantissa: u64, exponent: i64, rest_nonzero: bool, sign: u64) -> f64 {
    let top = i64::from(63 - mantissa.leading_zeros());
    let magnitude = top + exponent;
    if magnitude > 1023 {
        return f64::from_bits(sign | INFINITY_BITS);
    }
    let normal = magnitude >= -1022;
    let dropped = if normal { top - 52 } else { -1074 - exponent };
    let kept = if dropped <= 0 {
        mantissa << (-dropped) as u32
    } else if dropped > 64 {
        0
    } else {
        let wide = u128::from(mantissa);
        let kept = (wide >> dropped) as u64;
        let rest = wide & ((1u128 << dropped) - 1);
        let half = 1u128 << (dropped - 1);
        let round_up = rest > half || (rest == half && (rest_nonzero || kept & 1 == 1));
        kept + u64::from(round_up)
    };
    if !normal {
        return f64::from_bits(sign | kept);
    }
    let (kept, magnitude) = if kept >> 53 != 0 {
        (kept >> 1, magnitude + 1)
    } else {
        (kept, magnitude)
    };
    if magnitude > 1023 {
        return f64::from_bits(sign | INFINITY_BITS);
    }
    f64::from_bits(sign | (((magnitude + 1023) as u64) << 52) | (kept & FRACTION_BITS))
}
