# `nierbindings::gameext::binary_files`

_Generated from the comments in the source._

## `nierbindings::gameext::binary_files::binary_xml`

Binary XML documents (`cXmlBinary`) read over a BXM buffer someone else owns.

Source: [binary_xml.rs](../../../../nams/nierbindings/src/gameext/binary_files/binary_xml.rs)

| Item | What it does |
| --- | --- |
| `struct XmlNode` | A node of a `BinaryXml` document: an index into its node table. A child index past the last child gives `XmlNode::NONE`, which has no children, name or value. |
| `struct XmlAttribute` | An attribute of a `BinaryXml` document: an index into its data table. `XmlAttribute::NONE` has no name or value. |
| `struct BinaryXml` | A binary XML document over a BXM buffer, which it only reads. Opening it checks the whole document once: every child range lies in the node table, every attribute range in the data table, and every name and value in the string pool, ended by a NUL. A node or attribute the document does not hold, such as `XmlNode::NONE`, has no name or text, and every number read from it is 0. |
| `fn BinaryXml::open(data: &'a [u8]) -> Option<Self>` | Opens the BXM document in `data`. `None` when the data is no BXM document, is shorter than its header says, or holds a table entry that points outside it. |
| `unsafe fn BinaryXml::from_raw(data: *const u8, len: usize) -> Option<Self>` | Opens the BXM document of `len` bytes at `data`, for a buffer that something else owns. `None` as for `Self::open`. Safety: `data` points to `len` readable bytes that stay valid and unchanged for `'a`. |
| `unsafe fn BinaryXml::from_header(data: *const u8) -> Option<Self>` | Opens the BXM document at `data` with the size its own header gives, for a buffer whose length nothing else records, such as a sub file of a loaded archive. `None` as for `Self::open`. Safety: `data` points to at least 4 readable bytes. When they are a BXM magic, `data` points to the whole document its header describes, which stays valid and unchanged for `'a`. |
| `const fn BinaryXml::root(&self) -> XmlNode` | The document's root node, the first entry of its node table. |
| `const fn BinaryXml::child_count(&self, node: XmlNode) -> i32` | The number of children of `node`, 0 for `XmlNode::NONE`. |
| `const fn BinaryXml::child(&self, node: XmlNode, index: i32) -> XmlNode` | The child at `index` of `node`; `XmlNode::NONE` when `index` is negative or not below the child count. |
| `const fn BinaryXml::child_named(&self, parent: XmlNode, name: &CStr) -> Option<XmlNode>` | The first child of `parent` whose element name is `name`, compared case-sensitively. |
| `fn BinaryXml::children_named(&self, parent: XmlNode, name: &CStr) -> impl Iterator<Item = XmlNode>` | The children of `parent` whose element name is `name`, compared case-sensitively, in document order. |
| `const fn BinaryXml::parent(&self, node: XmlNode) -> Option<XmlNode>` | The node that has `node` among its children, found by a search of the node table; `None` for the root. |
| `const fn BinaryXml::is_named(&self, node: XmlNode, name: &CStr) -> bool` | Whether the element name of `node` is `name`, compared case-sensitively. |
| `fn BinaryXml::name(&self, node: XmlNode) -> Cow<'a, str>` | The element name of `node`, cut to 255 bytes; empty for `XmlNode::NONE`. |
| `const fn BinaryXml::name_cstr(&self, node: XmlNode) -> Option<&'a CStr>` | The element name of `node` as it is stored in the document; `None` for `XmlNode::NONE`. |
| `const fn BinaryXml::value_cstr(&self, node: XmlNode) -> Option<&'a CStr>` | The text of `node` as it is stored in the document, empty when the node has none; `None` for `XmlNode::NONE`. |
| `fn BinaryXml::value_string(&self, node: XmlNode) -> Cow<'a, str>` | The text of `node`. |
| `fn BinaryXml::value_string_ansi(&self, node: XmlNode) -> Cow<'a, CStr>` | The text of `node` in the ANSI code page, for ANSI Windows calls: ASCII text as it is stored, other UTF-8 text converted, text that reads as Shift-JIS copied unchanged. Empty when the conversion fails. |
| `const fn BinaryXml::value_u8(&self, node: XmlNode) -> u8` | The text of `node` read as a decimal number with `strtoul`, cut to 8 bits. |
| `const fn BinaryXml::value_u16(&self, node: XmlNode) -> u16` | The text of `node` read as a decimal number with `strtoul`, cut to 16 bits. |
| `const fn BinaryXml::value_u32(&self, node: XmlNode) -> u32` | The text of `node` read as a decimal number with `strtoul`; 0 for `XmlNode::NONE`. |
| `const fn BinaryXml::value_u64(&self, node: XmlNode) -> u64` | The text of `node` read as a decimal number with `strtoull`. |
| `const fn BinaryXml::value_i8(&self, node: XmlNode) -> i8` | The text of `node` read as a decimal number with `atol`, cut to 8 bits. |
| `const fn BinaryXml::value_i16(&self, node: XmlNode) -> i16` | The text of `node` read as a decimal number with `atol`, cut to 16 bits. |
| `const fn BinaryXml::value_i32(&self, node: XmlNode) -> i32` | The text of `node` read as a decimal number with `atol`. |
| `fn BinaryXml::value_f32(&self, node: XmlNode) -> f32` | The text of `node` read as a number with `atof`, rounded to `f32`. |
| `fn BinaryXml::value_f64(&self, node: XmlNode) -> f64` | The text of `node` read as a number with `atof`. |
| `fn BinaryXml::value_float2(&self, node: XmlNode) -> [f32; 2]` | The first two space-separated numbers in the text of `node`, read with `atof`; 0 for each one the text ends before. |
| `fn BinaryXml::value_float3(&self, node: XmlNode) -> [f32; 3]` | The first three space-separated numbers in the text of `node`, read with `atof`; 0 for each one the text ends before. |
| `fn BinaryXml::value_float4(&self, node: XmlNode) -> cVec4` | The first four space-separated numbers in the text of `node`, read with `atof`; 0 for each one the text ends before. |
| `fn BinaryXml::value_float16(&self, node: XmlNode) -> [f32; 16]` | The first sixteen space-separated numbers in the text of `node`, read with `atof`; 0 for each one the text ends before. |
| `const fn BinaryXml::value_hex_u8(&self, node: XmlNode) -> u8` | The text of `node` read as a hexadecimal number with `strtoul`, cut to 8 bits. |
| `const fn BinaryXml::value_hex_u16(&self, node: XmlNode) -> u16` | The text of `node` read as a hexadecimal number with `strtoul`, cut to 16 bits. |
| `const fn BinaryXml::value_hex_u32(&self, node: XmlNode) -> u32` | The text of `node` read as a hexadecimal number with `strtoul`. |
| `const fn BinaryXml::value_hex_u64(&self, node: XmlNode) -> u64` | The text of `node` read as a hexadecimal number with `strtoull`. |
| `const fn BinaryXml::value_hex_i8(&self, node: XmlNode) -> i8` | The text of `node` read as a hexadecimal number with `strtol`, cut to 8 bits. |
| `const fn BinaryXml::value_hex_i16(&self, node: XmlNode) -> i16` | The text of `node` read as a hexadecimal number with `strtol`, cut to 16 bits. |
| `const fn BinaryXml::value_hex_i32(&self, node: XmlNode) -> i32` | The text of `node` read as a hexadecimal number with `strtol`. |
| `const fn BinaryXml::attribute_count(&self, node: XmlNode) -> i32` | The number of attributes of `node`. |
| `const fn BinaryXml::attribute(&self, node: XmlNode, name: &CStr) -> Option<XmlAttribute>` | The first attribute of `node` named `name`, compared ignoring ASCII case. |
| `const fn BinaryXml::attribute_at(&self, node: XmlNode, index: i32) -> Option<XmlAttribute>` | The attribute at `index` of `node`; `None` when `index` is negative or not below the attribute count. |
| `fn BinaryXml::attribute_name(&self, attr: XmlAttribute) -> Cow<'a, str>` | The name of `attr`. |
| `const fn BinaryXml::attribute_name_cstr(&self, attr: XmlAttribute) -> Option<&'a CStr>` | The name of `attr` as it is stored in the document; `None` for `XmlAttribute::NONE`. |
| `const fn BinaryXml::is_attribute_named(&self, attr: XmlAttribute, name: &CStr) -> bool` | Whether the name of `attr` is `name`, compared case-sensitively. |
| `const fn BinaryXml::attribute_cstr(&self, attr: XmlAttribute) -> Option<&'a CStr>` | The value of `attr` as it is stored in the document, empty when it has none; `None` for `XmlAttribute::NONE`. |
| `fn BinaryXml::attribute_string(&self, attr: XmlAttribute) -> Cow<'a, str>` | The value of `attr`. |
| `fn BinaryXml::attribute_string_ansi(&self, attr: XmlAttribute) -> Cow<'a, CStr>` | The value of `attr` in the ANSI code page, for ANSI Windows calls: ASCII text as it is stored, other UTF-8 text converted, text that reads as Shift-JIS copied unchanged. Empty when the conversion fails. |
| `const fn BinaryXml::attribute_u8(&self, attr: XmlAttribute) -> u8` | The value of `attr` read as a decimal number with `strtoul`, cut to 8 bits. |
| `const fn BinaryXml::attribute_u16(&self, attr: XmlAttribute) -> u16` | The value of `attr` read as a decimal number with `strtoul`, cut to 16 bits. |
| `const fn BinaryXml::attribute_u32(&self, attr: XmlAttribute) -> u32` | The value of `attr` read as a decimal number with `strtoul`. |
| `const fn BinaryXml::attribute_u64(&self, attr: XmlAttribute) -> u64` | The value of `attr` read as a decimal number with `strtoull`. |
| `const fn BinaryXml::attribute_i8(&self, attr: XmlAttribute) -> i8` | The value of `attr` read as a decimal number with `atol`, cut to 8 bits. |
| `const fn BinaryXml::attribute_i16(&self, attr: XmlAttribute) -> i16` | The value of `attr` read as a decimal number with `atol`, cut to 16 bits. |
| `const fn BinaryXml::attribute_i32(&self, attr: XmlAttribute) -> i32` | The value of `attr` read as a decimal number with `atol`. |
| `fn BinaryXml::attribute_f32(&self, attr: XmlAttribute) -> f32` | The value of `attr` read as a number with `atof`, rounded to `f32`. |
| `fn BinaryXml::attribute_f64(&self, attr: XmlAttribute) -> f64` | The value of `attr` read as a number with `atof`. |
| `fn BinaryXml::attribute_float2(&self, attr: XmlAttribute) -> [f32; 2]` | The first two space-separated numbers in the value of `attr`, read with `atof`; 0 for each one the value ends before. |
| `fn BinaryXml::attribute_float3(&self, attr: XmlAttribute) -> [f32; 3]` | The first three space-separated numbers in the value of `attr`, read with `atof`; 0 for each one the value ends before. |
| `fn BinaryXml::attribute_float4(&self, attr: XmlAttribute) -> cVec4` | The first four space-separated numbers in the value of `attr`, read with `atof`; 0 for each one the value ends before. |
| `fn BinaryXml::attribute_float16(&self, attr: XmlAttribute) -> [f32; 16]` | The first sixteen space-separated numbers in the value of `attr`, read with `atof`; 0 for each one the value ends before. |
| `const fn BinaryXml::attribute_hex_u8(&self, attr: XmlAttribute) -> u8` | The value of `attr` read as a hexadecimal number with `strtoul`, cut to 8 bits. |
| `const fn BinaryXml::attribute_hex_u16(&self, attr: XmlAttribute) -> u16` | The value of `attr` read as a hexadecimal number with `strtoul`, cut to 16 bits. |
| `const fn BinaryXml::attribute_hex_u32(&self, attr: XmlAttribute) -> u32` | The value of `attr` read as a hexadecimal number with `strtoul`. |
| `const fn BinaryXml::attribute_hex_u64(&self, attr: XmlAttribute) -> u64` | The value of `attr` read as a hexadecimal number with `strtoull`. |
| `const fn BinaryXml::attribute_hex_i8(&self, attr: XmlAttribute) -> i8` | The value of `attr` read as a hexadecimal number with `strtol`, cut to 8 bits. |
| `const fn BinaryXml::attribute_hex_i16(&self, attr: XmlAttribute) -> i16` | The value of `attr` read as a hexadecimal number with `strtol`, cut to 16 bits. |
| `const fn BinaryXml::attribute_hex_i32(&self, attr: XmlAttribute) -> i32` | The value of `attr` read as a hexadecimal number with `strtol`. |
| `const fn BinaryXml::attribute_i8_array(&self, attr: XmlAttribute, out: &mut [i8])` | Fills `out` with the space-separated numbers in the value of `attr`, read with `atol` and cut to 8 bits. Entries the value has no number for keep what they hold. |
| `const fn BinaryXml::attribute_i16_array(&self, attr: XmlAttribute, out: &mut [i16])` | Fills `out` with the space-separated numbers in the value of `attr`, read with `atol` and cut to 16 bits. Entries the value has no number for keep what they hold. |
| `const fn BinaryXml::attribute_u32_array(&self, attr: XmlAttribute, out: &mut [u32])` | Fills `out` with the space-separated numbers in the value of `attr`, read with `strtoul`. Entries the value has no number for keep what they hold. |
| `const fn BinaryXml::attribute_i32_array(&self, attr: XmlAttribute, out: &mut [i32])` | Fills `out` with the space-separated numbers in the value of `attr`, the first read with `strtoul`, the others with `atol`. Entries the value has no number for keep what they hold. |
| `fn BinaryXml::attribute_f32_array(&self, attr: XmlAttribute, out: &mut [f32])` | Fills `out` with the space-separated numbers in the value of `attr`, read with `atof`. Entries the value has no number for keep what they hold. |
| `fn BinaryXml::attribute_float3_array(&self, attr: XmlAttribute, out: &mut [[f32; 3]])` | Fills `out` with the space-separated numbers in the value of `attr`, read with `atof`, three to an entry. Numbers the value does not have keep what they hold. |
| `unsafe fn BinaryXml::read_into(&mut self, node: XmlNode, output: NonNull<cObject>)` | Fills the object at `output` from the children of `node` with `cBinaryXml::read`. Does nothing for a node the document does not hold. Safety: `output` points to a live object whose vtable is set to a class with reflection data; the graphics-settings file loader sets it on its target before this call. The reader calls that vtable, writes every member the reflection data names, past `size_of::<cObject>()`, and reads nested object members through their own vtables, which have to be set too. So `output` has to carry the provenance of the whole object, and nothing else may access the object during the call. |
| `unsafe fn cXmlBinary::initialize(&mut self, data: *mut ()) -> bool` | Points a document that its owner already constructed, such as the one inside a sound field, at the BXM buffer `data`. `false` when the data is no BXM document. Safety: `self` was built by the document's constructor. `data` points to a BXM buffer that stays valid and unchanged until the document is destroyed or initialized again. |

## `nierbindings::gameext::binary_files::bxm_parser`

The BXM file.

Source: [bxm_parser.rs](../../../../nams/nierbindings/src/gameext/binary_files/bxm_parser.rs)

| Item | What it does |
| --- | --- |
| `const BXM_MAGIC` |  |
| `const XML_MAGIC` |  |
| `struct BxmNode` |  |
| `fn BxmNode::new(name: impl Into<String>) -> Self` | An element named `name` with no text, attributes or children. |
| `fn BxmNode::with_attr(mut self, key: impl Into<String>, val: impl Into<String>) -> Self` | The element with the attribute `key`=`val` added after its others, even when an attribute `key` is already there. |
| `fn BxmNode::with_value(mut self, value: impl Into<String>) -> Self` | The element with its text replaced by `value`. |
| `fn BxmNode::push_child(&mut self, child: BxmNode)` | Adds `child` after the element's other children. |
| `fn BxmNode::get_attr(&self, key: &str) -> Option<&str>` | The value of the first attribute named `key`, `None` when the element has none. |
| `fn BxmNode::text(&self) -> Option<&str>` | The element's text, `None` when it is empty. |
| `fn BxmNode::child(&self, name: &str) -> Option<&BxmNode>` | The first child element named `name`, `None` when there is none. |
| `fn BxmNode::children_named<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a BxmNode>` | Every child element named `name`, in order. |
| `fn BxmNode::from_xml_str(xml: &str) -> Result<Self, BxmError>` | The first element of a text XML document after any `<?…?>` prolog and comments, its text trimmed and `&lt;` `&gt;` `&quot;` `&apos;` `&amp;` decoded, closing tag names not checked; `Err(XmlParse)` on a malformed tag or an element that is never closed. |
| `fn BxmNode::set_attr(&mut self, key: &str, value: impl Into<String>)` | Sets the first attribute named `key` to `value`, or adds it after the others when the element has none. |
| `fn BxmNode::to_bytes(&self) -> Vec<u8>` | The element tree as a BXM file: magic `BXM\0`, big-endian tables, every distinct string once in Shift-JIS, and 8-byte data entries once the strings pass 0xFFFE bytes. |
| `fn BxmNode::from_bytes(data: &[u8]) -> Result<Self, BxmError>` | Reads a BXM file (magic `BXM\0` or `XML\0`) into an element tree, strings decoded as UTF-8 or else Shift-JIS; `Err` when it is under 16 bytes, has another magic, holds no node or an entry pointing outside the file, or nests deeper than 256 levels. |
| `enum BxmError` |  |
| `unsafe fn read_bxm_buffer(ptr: *const u8) -> Option<&'static [u8]>` | Safety: `ptr` must point to a valid BXM buffer in game memory whose declared size (from its header) stays within the loaded resource. |
| `fn parse_bxm(buf: &[u8]) -> Result<BxmNode, BxmError>` | Reads a BXM file into a tree with `BinaryXml`, which checks the whole document first. |
| `fn write_bxm(root: &BxmNode) -> Vec<u8>` | Child blocks are contiguous and in depth-first order, as vanilla files lay them out, and a childless node stores the running cursor as its first child. A pool over 0xFFFE bytes makes the data entries 32-bit. An empty name points at an empty string in the pool, an empty value at no string. |
| `struct XmlWriter` | Indented UTF-8 XML writer. |
| `fn XmlWriter::new_with_indent(indent_char: char, indent_size: usize) -> Self` | Creates an indented writer using `indent_size` copies of `indent_char` per nesting level. |
| `fn XmlWriter::with_prefix(prefix: &str, indent_char: char, indent_size: usize) -> Self` | Creates an indented writer seeded with a prefix such as an XML declaration. |
| `fn XmlWriter::start(&mut self, name: &str, attrs: &[(&str, &str)])` | Writes an opening tag `<name ...>` and increases indentation. |
| `fn XmlWriter::empty(&mut self, name: &str, attrs: &[(&str, &str)])` | Writes a self-closing tag `<name .../>`. |
| `fn XmlWriter::text(&mut self, value: &str)` | Writes escaped element text inline. |
| `fn XmlWriter::end(&mut self, name: &str)` | Decreases indentation and writes the closing tag `</name>`. |
| `fn XmlWriter::into_string(self) -> String` | Consumes the writer and returns the formatted XML string. |

## `nierbindings::gameext::binary_files::bytes`

Little-endian reading and writing for the game's binary formats.

Source: [bytes.rs](../../../../nams/nierbindings/src/gameext/binary_files/bytes.rs)

| Item | What it does |
| --- | --- |
| `struct Reader` | Reads little-endian values from a buffer, either at an offset or by walking forward. Every read is bounds-checked and returns `None` past the end. |
| `const fn Reader::new(data: &'a [u8]) -> Self` | A reader at the first byte of `data`. |
| `const fn Reader::at(data: &'a [u8], pos: usize) -> Self` | A reader over `data` whose walking reads start at byte `pos`; a `pos` past the end is kept and every walking read then returns `None`. |
| `const fn Reader::pos(&self) -> usize` | The byte offset the next walking read starts at. |
| `const fn Reader::seek(&mut self, pos: usize) -> &mut Self` | Moves the read position to byte `pos`; a position past the end is kept and every walking read then returns `None`. |
| `const fn Reader::skip(&mut self, count: usize) -> &mut Self` | Moves the read position `count` bytes forward, stopping at `usize::MAX` instead of overflowing. |
| `const fn Reader::len(&self) -> usize` | The size of the whole buffer in bytes, whatever the read position. |
| `const fn Reader::is_empty(&self) -> bool` | True when the buffer holds no bytes at all, whatever the read position. |
| `const fn Reader::remaining(&self) -> usize` | The bytes from the read position to the end of the buffer, 0 when the position is past the end. |
| `const fn Reader::bytes_at(&self, at: usize, len: usize) -> Option<&'a [u8]>` | The `len` bytes starting at byte `at`, without moving the read position; `None` when they run past the end. |
| `const fn Reader::bytes(&mut self, len: usize) -> Option<&'a [u8]>` | The next `len` bytes, moving the read position past them; `None` without moving when they run past the end. |
| `const fn Reader::tag(&mut self) -> Option<[u8; 4]>` | The next 4 bytes as a four-character tag such as a file magic, moving the read position past them; `None` without moving when fewer than 4 are left. |
| `fn Reader::f32s(&mut self, count: usize) -> Option<Vec<f32>>` | The next `count` little-endian `f32` values, moving the read position past them; `None` when one runs past the end, with the position left after the last value that fit. |
| `fn Reader::u32s_at(&self, at: usize, count: usize) -> Option<Vec<u32>>` | `count` little-endian `u32` values one after the other from byte `at`, without moving the read position; `None` when one runs past the end. |
| `fn Reader::u32s(&mut self, count: usize) -> Option<Vec<u32>>` | The next `count` little-endian `u32` values, moving the read position past them; `None` when one runs past the end, with the position left after the last value that fit. |
| `fn Reader::u16s_at(&self, at: usize, count: usize) -> Option<Vec<u16>>` | `count` little-endian `u16` values one after the other from byte `at`, without moving the read position; `None` when one runs past the end. |
| `fn Reader::f32s_at(&self, at: usize, count: usize) -> Option<Vec<f32>>` | `count` little-endian `f32` values one after the other from byte `at`, without moving the read position; `None` when one runs past the end. |
| `const fn Reader::cstr_at(&self, at: usize, cap: usize) -> Option<&'a str>` | A NUL-terminated string, up to `cap` bytes. |
| `struct Writer` | Appends little-endian values to a growing buffer. |
| `fn Writer::new() -> Self` | A writer with nothing written yet. |
| `fn Writer::with_capacity(capacity: usize) -> Self` | A writer with nothing written yet and room reserved for `capacity` bytes. |
| `fn Writer::len(&self) -> usize` | The number of bytes written so far. |
| `fn Writer::is_empty(&self) -> bool` | True when nothing has been written yet. |
| `fn Writer::as_slice(&self) -> &[u8]` | The bytes written so far. |
| `fn Writer::finish(self) -> Vec<u8>` | Ends the writer and hands back the bytes written. |
| `fn Writer::bytes(&mut self, value: &[u8]) -> &mut Self` | Appends `value` as it is. |
| `fn Writer::f32s(&mut self, values: &[f32]) -> &mut Self` | Appends every value of `values` as a little-endian `f32`, in order. |
| `fn Writer::zeros(&mut self, count: usize) -> &mut Self` | Appends `count` zero bytes. |
| `fn Writer::cstr(&mut self, value: &str, cap: usize) -> &mut Self` | A string padded with NULs to exactly `cap` bytes, truncated if longer. |
| `fn Writer::align(&mut self, align: usize) -> &mut Self` | Pads to the next multiple of `align`. |
| `struct Patch` | Writes little-endian values at fixed offsets in an already-sized buffer, for formats whose layout is computed before the content is filled in. |
| `fn Patch::new(data: &'a mut [u8]) -> Self` | A patch that writes into `data` in place; the buffer never grows. |
| `fn Patch::len(&self) -> usize` | The size of the buffer in bytes. |
| `fn Patch::is_empty(&self) -> bool` | True when the buffer holds no bytes, so every write is dropped. |
| `fn Patch::bytes(&mut self, at: usize, value: &[u8]) -> &mut Self` | Copies `value` to byte `at`; writes nothing when it does not fit entirely before the end. |
| `fn Patch::f32s(&mut self, at: usize, values: &[f32]) -> &mut Self` | Writes `values` as little-endian `f32` values one after the other from byte `at`; a value that does not fit before the end is dropped, the ones before it are written. |
| `fn Patch::bool_u8(&mut self, at: usize, value: bool) -> &mut Self` | Writes `value` as one byte, 1 for true and 0 for false, at byte `at`; writes nothing past the end. |

## `nierbindings::gameext::binary_files::crilayla`

CRILAYLA compression.

Source: [crilayla.rs](../../../../nams/nierbindings/src/gameext/binary_files/crilayla.rs)

| Item | What it does |
| --- | --- |
| `const HEADER` | The magic and the two sizes a block starts with. |
| `const PREFIX` | How many bytes the unpacked data starts with that the block stores raw. |
| `fn is_compressed(data: &[u8]) -> bool` | True when `data` starts with the 8-byte magic `CRILAYLA` of a compressed block; nothing after the magic is checked. |
| `fn prefix_at(header: &[u8]) -> Option<usize>` | Where the block whose first `HEADER` bytes are `header` stores the raw `PREFIX` bytes. |
| `fn decompress(data: &[u8]) -> Result<Vec<u8>, String>` | Unpacks one CRILAYLA block: the first `0x100` bytes are stored raw at the end of the block, the rest is decoded back to front. |

## `nierbindings::gameext::binary_files::dat_parser`

The `.dat` archive.

Source: [dat_parser.rs](../../../../nams/nierbindings/src/gameext/binary_files/dat_parser.rs)

| Item | What it does |
| --- | --- |
| `struct DatArchive` | A read-only view of an archive in borrowed bytes; names, offsets and sizes are read from its tables in place. |
| `const fn DatArchive::parse(data: &'a [u8]) -> Option<Self>` | The archive in `data`; `None` when `data` is not one, one of its tables reaches past it, or a name is not UTF-8. |
| `fn DatArchive::read_tables(mut read: impl FnMut(usize) -> Option<Vec<u8>>) -> Option<Vec<u8>>` | The header and tables of the archive `read(len)` returns the first `len` bytes of, without the files: up to the name length first, then up to the end of the last table. |
| `fn DatArchive::extensions(head: &[u8]) -> Option<Vec<&str>>` | The extension of every file of the archive `head` starts, in table order; `None` when the extension table reaches past `head`. |
| `fn DatArchive::file_names(&self) -> impl ExactSizeIterator<Item = &'a str> + 'a` | The file names in table order. |
| `const fn DatArchive::file_bytes(&self, name: &str) -> Option<&'a [u8]>` | The first file named `name`, ASCII letters matching in either case. |
| `const fn DatArchive::wmb_bytes(&self) -> Option<&'a [u8]>` | The first file whose name ends in `.wmb`, ASCII letters matching in either case, as many bytes as the size table records; `None` when there is none or its data reaches past the archive. |
| `fn DatArchive::file_at(&self, offset: usize, depth: u32) -> Option<&'a [u8]>` | The file whose data starts `offset` bytes into the archive, as many bytes as the size table records; also inside the archives it holds, at most `depth` levels down. `None` when no file starts there. |
| `enum DatError` |  |
| `struct DatEntry` |  |
| `struct DatImage` | Owned, editable DAT image: parse -> mutate -> `DatImage::build`. |
| `const DEFAULT_DATA_ALIGN` |  |
| `fn DatImage::parse(data: &[u8]) -> Result<Self, DatError>` | Copies every file of a `.dat` archive with its name, keeps the archive's size and detects the alignment its files are laid out at (4, 16, 32, 2048 or 4096 bytes); `Err` when it is under 32 bytes, lacks the `DAT\0` magic, a table, name or file reaches past the end, a name is not UTF-8, or the file sizes add up to more than the archive. |
| `fn DatImage::build(&self) -> Result<Vec<u8>, DatError>` | Serialize back into a DAT image. |
| `fn DatImage::get(&self, name: &str) -> Option<&[u8]>` | The first file named `name`, ASCII letters matching in either case. |
| `fn DatImage::get_mut(&mut self, name: &str) -> Option<&mut Vec<u8>>` | The bytes of the first file named `name`, ASCII letters matching in either case, to change in place; `None` when there is none. |
| `fn DatImage::set(&mut self, name: &str, data: Vec<u8>)` | Replace the bytes of the first file named `name`, ASCII letters matching in either case, or append a new file. |
| `fn DatImage::find_suffix(&self, suffix: &str) -> Option<&DatEntry>` | The first file whose name ends with `suffix`, ASCII letters matching in either case; `None` when there is none. |
| `unsafe fn outfit_mesh_names(dat_bytes: &[u8]) -> Option<Vec<String>>` | The mesh group names of the `.wmb` in the archive. Safety: Every offset the archive's `.wmb` holds stays inside the `.wmb`. |
| `unsafe fn read_dat_buffer<'a>(ptr: *const u8) -> Option<&'a [u8]>` | Recovers the byte length of an in-memory DAT image from its own header tables and returns it as a slice that ends with its last file. Every table access is bounds checked and hard limits reject corrupted headers before a slice is formed. Safety: `ptr` is the start of a DAT image that stays alive and unchanged for `'a`, and the image's header tables describe its allocation: the tables and every file they list lie inside it. |

## `nierbindings::gameext::binary_files::dds`

DDS images, the pictures inside a texture bank.

Source: [dds.rs](../../../../nams/nierbindings/src/gameext/binary_files/dds.rs)

| Item | What it does |
| --- | --- |
| `enum DdsError` |  |
| `enum Dimension` |  |
| `struct Extension` | The extension's fields, from the image or from a bank entry's info block. |
| `const fn Extension::of_info(info: &WTBTextureInfo) -> Self` | The extension a texture bank entry's info block holds, laid out as in a DDS file: format, resource dimension, misc flags and array size. |
| `struct Subresource` | One mip of one array slice: the bytes D3D reads for it and its pitches. |
| `struct DdsImage` | A DDS image whose every subresource lies inside its bytes, at pitches D3D reads in full: `array_size` times `mip_levels` of them. Only `DdsImage::parse` makes one. |
| `const fn DdsImage::dimension(&self) -> Dimension` | Whether the image is a 1D, 2D or 3D texture; a cube map is 2D. |
| `const fn DdsImage::width(&self) -> u32` | The width of the largest mip in pixels. |
| `const fn DdsImage::height(&self) -> u32` | The height of the largest mip in pixels, 1 for a 1D texture. |
| `const fn DdsImage::depth(&self) -> u32` | The depth of the largest mip in pixels, 1 unless the image is a 3D texture. |
| `const fn DdsImage::mip_levels(&self) -> u32` | The number of mips in each array slice, at least 1: a header that gives 0 counts as 1. |
| `const fn DdsImage::array_size(&self) -> u32` | Six per cube. |
| `const fn DdsImage::is_cube(&self) -> bool` | True for a cube map, whose array size then counts six faces per cube. |
| `const fn DdsImage::format(&self) -> DXGI_FORMAT` | The DXGI pixel format, from the bank entry's or the image's extension when there is one, otherwise from the header's pixel-format block. |
| `fn DdsImage::subresources(&self) -> &[Subresource<'_>]` | Every mip of slice 0, then of slice 1, and so on. |
| `fn DdsImage::parse(image: &'a [u8], external: Option<Extension>) -> Result<Self, DdsError>` | `image` is the whole DDS file. `external` is the bank entry's extension when its flags ask for one; otherwise the image's own extension or header describes it. |
| `const fn srgb_variant(format: DXGI_FORMAT) -> DXGI_FORMAT` | The sRGB variant of `format`, for an image a bank entry flags as sRGB. |

## `nierbindings::gameext::binary_files::wem_info`

Source: [wem_info.rs](../../../../nams/nierbindings/src/gameext/binary_files/wem_info.rs)

| Item | What it does |
| --- | --- |
| `struct WemInfo` |  |
| `fn WemInfo::duration_ms(&self) -> f64` | The length of the sound in milliseconds, its sample count over its sample rate; 0 when the sample rate is 0. |
| `fn parse_wem(bytes: &[u8]) -> Option<WemInfo>` | Reads the `fmt ` chunk of a Wwise `.wem` (a RIFF/WAVE container). |
| `fn wem_format_tag(bytes: &[u8]) -> Option<u16>` | The format tag of a `.wem`'s `fmt ` chunk: 0xFFFF Vorbis, 0x0002 ADPCM, 0xFFFE PCM. |

## `nierbindings::gameext::binary_files::wmb_parser`

The WMB model file.

Source: [wmb_parser.rs](../../../../nams/nierbindings/src/gameext/binary_files/wmb_parser.rs)

| Item | What it does |
| --- | --- |
| `struct Wmb3Header` |  |
| `struct Bone` |  |
| `struct Mesh` |  |
| `struct MeshGroup` |  |
| `struct BoneSet` |  |
| `struct Material` |  |
| `struct GroupedMesh` |  |
| `struct MeshGroupInfo` |  |
| `struct VertexGroupHeader` |  |
| `struct ColTreeNode` |  |
| `struct WorldData` |  |
| `struct BoneIndexTranslateTable` |  |
| `struct MeshMaterial` |  |
| `struct Wmb3` |  |
| `unsafe fn Wmb3::triangle_count(data: *const u8) -> Option<u32>` | Triangle count of the whole file, read straight from the mesh table without parsing anything else. A full parse walks every bone, bone map and collision node, which is far too much work just to find out a model is too big to be worth reading. Safety: `data` must point at a WMB3 file. |
| `unsafe fn Wmb3::parse(data: *const u8) -> Option<Self>` | Reads the `.wmb` model at `data` in place, every table at the offset and count its header gives without bounds checks, so `data` must hold the whole file; `None` when `data` is null or does not start with `WMB3`, and a name that is no UTF-8 reads as empty. Safety: When non-null, `data` must point to a complete, immutable WMB3 buffer valid for `'a` with all header offsets and counts in bounds. |
| `fn Wmb3::mesh_group_names(&self) -> Vec<&str>` | The name of every mesh group, in file order; a name that is no UTF-8 is empty. |
| `fn Wmb3::bone_ids(&self) -> Vec<u16>` | The 16-bit id each bone entry starts with, for every bone in file order. |
| `fn Wmb3::material_names(&self) -> Vec<&str>` | The name of every material, in file order; a name that is no UTF-8 is empty. |
| `fn Wmb3::materials_of_mesh_group(&self, mesh_group_index: usize) -> Vec<u32>` | Materials the mesh group at `mesh_group_index` is drawn with, in the order the file lists them. A group can be split across several mesh group infos (one per LOD), so every entry pointing at the group contributes. |
| `fn Wmb3::mesh_group_index_by_name(&self, name: &str) -> Option<usize>` | Index of the mesh group called `name`, if the file has one. |
| `unsafe fn Wmb3::mesh_group_triangles(&self, data: *const u8, mesh_group_index: usize, lod_level: u32) -> Vec<[[f32; 3]; 3]>` | Triangles of the mesh group at `mesh_group_index`, in model space. Safety: `data` must be the same buffer this was parsed from. |

## `nierbindings::gameext::binary_files::wtb_parser`

The texture bank: WTB, WTA and WTP.

Source: [wtb_parser.rs](../../../../nams/nierbindings/src/gameext/binary_files/wtb_parser.rs)

| Item | What it does |
| --- | --- |
| `const WTB_MAGIC` |  |
| `enum WtbError` |  |
| `struct WtbView` | The table of a WTB or WTA over the bytes that hold it. Every read is checked against those bytes, so a header naming tables past their end reads nothing. |
| `fn WtbView::new(bytes: &'a [u8]) -> Result<Self, WtbError>` | The table in `bytes`, the whole file. Fails without the magic, or when a table or an info block does not fit for the header's texture count. |
| `fn WtbView::version(&self) -> i32` | The version in the header; from 3 on the info blocks lie in one array, before it behind a table of their offsets. |
| `fn WtbView::count(&self) -> u32` | The number of textures the header gives, at most 65536. |
| `fn WtbView::has_ids(&self) -> bool` | Whether the file has an id table. |
| `fn WtbView::flags(&self, index: u32) -> Option<u32>` | The `flags` bits of texture `index`, `None` when `index` is past the last texture. |
| `fn WtbView::id(&self, index: u32) -> Option<u32>` | The raw id-table entry of texture `index`; None when the file has no id table. The loader reads it only for textures whose flags carry `HAS_TEXTURE_ID`: see `Self::registered_id`. |
| `fn WtbView::registered_id(&self, index: u32) -> Option<u32>` | The id texture `index` registers under: its id-table entry when its flags carry `HAS_TEXTURE_ID`; a texture without the flag registers under no id. |
| `fn WtbView::image(&self, index: u32) -> Option<Range<usize>>` | Where the image of texture `index` lies in the payload. |
| `fn WtbView::info_value(&self, index: u32) -> Option<WTBTextureInfo>` | A copy of the info block of texture `index`; None when the file has none. |
| `struct WtbTexture` | One texture of a bank, its image taken from the payload. |
| `struct WtbArchive` | A bank's table, read from a slice that holds it. |
| `fn WtbArchive::parse(wtb: &'wtb [u8]) -> Result<Self, WtbError>` | Reads the table of a `.wtb` or `.wta`; `Err` when it is under 32 bytes, lacks the `WTB\0` magic, gives a negative or over-65536 texture count, or names a table or info block past the end. |
| `fn WtbArchive::view(&self) -> WtbView<'wtb>` | The bank's table, to read single entries from. |
| `fn WtbArchive::len(&self) -> u32` | The number of textures in the bank. |
| `fn WtbArchive::is_empty(&self) -> bool` | True when the bank holds no texture. |
| `fn WtbArchive::ids(&self) -> impl Iterator<Item = (u32, u32)> + '_` | Each texture that registers under an id, as its position and that id, in file order. |
| `fn WtbArchive::index_of_id(&self, id: u32) -> Option<u32>` | Position of the texture registered under `id`, for naming which entry of a bank a runtime texture came from. Of several, the first on the default variant list, which lookups prefer, else the first on the secondary one. |
| `fn WtbArchive::texture<'wtp>(&self, index: u32, wtp: &'wtp [u8]) -> Result<WtbTexture<'wtp>, WtbError>` | Texture `index`, its DDS bytes taken from `wtp` where the table says they lie. |

## `nierbindings::gameext::binary_files::yax`

Source: [yax.rs](../../../../nams/nierbindings/src/gameext/binary_files/yax.rs)

| Item | What it does |
| --- | --- |
| `enum YaxError` |  |
| `struct Yax` |  |
| `fn Yax::from_xml(xml_bytes: &[u8]) -> Result<Vec<u8>, YaxError>` | Converts UTF-8 text XML whose outer element is `<root>` into a `.yax` file: every element below it in depth-first order, named by the crc of its Shift-JIS name (an `UNKNOWN` element by its decimal `id` attribute), its trimmed text in Shift-JIS, other attributes dropped; `Err` when the bytes are no UTF-8, the XML cannot be read as `BxmNode::from_xml_str` reads it, or the outer element is not `<root>`. |
| `fn Yax::from_nodes(roots: &[YaxNodeRef<'_>]) -> Result<Vec<u8>, YaxError>` | Packs borrowed `.yax` elements directly using stack-buffered formatting. |
| `enum YaxValue` | Borrowed or inline stack value carried by a `YaxNodeRef`. |
| `struct YaxNodeRef` | Borrowed `.yax` element usable in `const` trees and on the stack. |
| `const fn YaxNodeRef::empty(tag: u32) -> Self` | An empty element with a precomputed tag. |
| `const fn YaxNodeRef::bytes(tag: u32, text: &'a [u8]) -> Self` | A leaf element with raw Shift-JIS bytes. |
| `const fn YaxNodeRef::ascii(tag: u32, text: &'a str) -> Self` | A leaf element with ASCII text. |
| `const fn YaxNodeRef::hex(tag: u32, value: u32) -> Self` | A leaf element formatted as a `0x`-prefixed hex integer. |
| `const fn YaxNodeRef::i32(tag: u32, value: i32) -> Self` | A leaf element formatted as a signed decimal integer. |
| `const fn YaxNodeRef::u32(tag: u32, value: u32) -> Self` | A leaf element formatted as an unsigned decimal integer. |
| `const fn YaxNodeRef::f32(tag: u32, value: f32) -> Self` | A leaf element formatted as a finite float. |
| `const fn YaxNodeRef::vec3(tag: u32, value: [f32; 3]) -> Self` | A leaf element formatted as three space-separated floats. |
| `const fn YaxNodeRef::bool(tag: u32, value: bool) -> Self` | A leaf element formatted as `1` or `0`. |
| `const fn YaxNodeRef::container(tag: u32, children: &'a [YaxNodeRef<'a>]) -> Self` | A branch element with empty text and borrowed child elements. |
| `struct YaxWriter` | Streaming `.yax` encoder that formats node values on the stack without intermediate trees. |
| `fn YaxWriter::new() -> Self` | Creates an empty `.yax` writer. |
| `fn YaxWriter::with_capacity(records: usize) -> Self` | Creates a `.yax` writer with preallocated record capacity. |
| `fn YaxWriter::push_empty(&mut self, depth: u8, tag: u32)` | Appends an element with no text at `depth`. |
| `fn YaxWriter::push_bytes(&mut self, depth: u8, tag: u32, text: &[u8])` | Appends an element with raw Shift-JIS bytes at `depth`. |
| `fn YaxWriter::push_str(&mut self, depth: u8, tag: u32, text: &str)` | Appends an element with Shift-JIS encoded text at `depth`. |
| `fn YaxWriter::push_hex(&mut self, depth: u8, tag: u32, value: u32)` | Appends a `0x`-prefixed hex integer element formatted on the stack. |
| `fn YaxWriter::push_i32(&mut self, depth: u8, tag: u32, value: i32)` | Appends a signed decimal integer element formatted on the stack. |
| `fn YaxWriter::push_u32(&mut self, depth: u8, tag: u32, value: u32)` | Appends an unsigned decimal integer element formatted on the stack. |
| `fn YaxWriter::push_f32(&mut self, depth: u8, tag: u32, value: f32) -> Result<(), YaxError>` | Appends a finite float element formatted on the stack. |
| `fn YaxWriter::push_vec3(&mut self, depth: u8, tag: u32, value: [f32; 3]) -> Result<(), YaxError>` | Appends three space-separated floats formatted on the stack. |
| `fn YaxWriter::push_bool(&mut self, depth: u8, tag: u32, value: bool)` | Appends a `1` or `0` boolean element. |
| `fn YaxWriter::push_value(&mut self, depth: u8, tag: u32, value: YaxValue<'_>) -> Result<(), YaxError>` | Appends a `YaxValue` element at `depth`. |
| `fn YaxWriter::push_node(&mut self, depth: u8, node: &YaxNodeRef<'_>) -> Result<(), YaxError>` | Appends a borrowed `YaxNodeRef` subtree starting at `depth`. |
| `fn YaxWriter::finish(self) -> Result<Vec<u8>, YaxError>` | Encodes the accumulated records and string pool into `.yax` bytes. |
| `struct YaxNode` | One element of a `.yax`, named by the crc of its name, with its text as stored. |
| `fn YaxNode::tag(name: &str) -> u32` | The tag of an element named `name`: the crc of its Shift-JIS bytes. |
| `const fn YaxNode::tag_ascii(name: &str) -> u32` | Compile-time tag crc for an ASCII element name. |
| `fn YaxNode::new(name: &str, text: impl Into<Vec<u8>>) -> Self` | An element named `name` with `text` and no children. |
| `const fn YaxNode::is_tag(&self, tag: u32) -> bool` | Whether this element has the precomputed `tag`. |
| `fn YaxNode::is(&self, name: &str) -> bool` | True when the element's tag is the crc of `name` in Shift-JIS, so when it is named `name`. |
| `fn YaxNode::child(&self, name: &str) -> Option<&YaxNode>` | Its first child named `name`. |
| `fn YaxNode::child_mut(&mut self, name: &str) -> Option<&mut YaxNode>` | Its first child named `name`, to change in place; `None` when it has none. |
| `fn YaxNode::text_str(&self) -> String` | Its text, decoded from the Shift-JIS a `.yax` stores it in. |
| `fn YaxNode::number(&self) -> Option<u32>` | Its text as a number: hex after `0x`, else decimal. |
| `struct YaxTree` | A `.yax` as the tree of its elements. |
| `const fn YaxTree::new(roots: Vec<YaxNode>) -> Self` | Builds a tree directly from its top-level elements. |
| `fn YaxTree::parse(yax: &[u8]) -> Result<Self, YaxError>` | Reads a `.yax` file into its tree of elements, each text kept as the stored Shift-JIS bytes up to its NUL; `Err(InvalidFile)` when it is under 4 bytes, its records reach past the end, a text starts outside the file, or an element sits more than one level below the one before it. |
| `fn YaxTree::parse_root_fields(yax: &[u8], tags: &[u32]) -> Result<Self, YaxError>` | Reads only the top-level values whose tag is in `tags`. |
| `fn YaxTree::from_xml(xml: &str) -> Result<Self, YaxError>` | The tree of `xml`, whose `<root>` holds the elements. |
| `fn YaxTree::root(&self, name: &str) -> Option<&YaxNode>` | Its first top-level element named `name`. |
| `fn YaxTree::root_mut(&mut self, name: &str) -> Option<&mut YaxNode>` | Its first top-level element named `name`, to change in place; `None` when there is none. |
| `fn YaxTree::to_yax(&self) -> Result<Vec<u8>, YaxError>` | Writes the tree as a `.yax` file, elements depth-first with their texts as stored and every distinct text once; `Err(InvalidFile)` when an element sits 256 or more levels deep or the file would pass 4 GiB. |
| `fn Yax::from_document(document: &Document) -> Result<Vec<u8>, YaxError>` | The `.yax` of a document: one record per element, named by the crc of its name, with its values as text tokens. |
| `fn Yax::document_to_xml(document: &Document) -> Result<String, YaxError>` | The XML of a document: every element under its own name, its values as the `.yax` holds them. |
| `fn convert_xml_to_yax(xml_file_path: &str, yax_file_path: &str) -> Result<(), YaxError>` | Reads the text XML file at `xml_file_path`, converts it as `Yax::from_xml` does and writes the `.yax` to `yax_file_path`, replacing any file there; `Err(Io)` when a file cannot be opened, read or written, and the conversion's errors as there, in which case nothing is written. |
