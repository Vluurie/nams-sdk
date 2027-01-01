# `nierbindings::gameext::binary_files`

_Generated from the comments in the source._

## `nierbindings::gameext::binary_files::binary_xml`

Binary XML documents (`cXmlBinary`) read over a BXM buffer someone else owns.

Source: [binary_xml.rs](../../../../nams/nierbindings/src/gameext/binary_files/binary_xml.rs)

| Item | What it does |
| --- | --- |
| `struct XmlNode` | A node of a `BinaryXml` document: an index into its node table. A child index past the last child gives `XmlNode::NONE`, which has no children, name or value. |
| `const fn XmlNode::from_raw(raw: cXmlNode) -> Self` | Wraps a raw `cXmlNode` index. |
| `const fn XmlNode::raw(self) -> cXmlNode` | Returns the raw `cXmlNode` index. |
| `struct XmlAttribute` | An attribute of a `BinaryXml` document: an index into its data table. `XmlAttribute::NONE` has no name or value. |
| `struct cXmlBinary` |  |
| `struct BinaryXml` | A binary XML document over a BXM buffer, which it only reads. Opening it checks the whole document once: every child range lies in the node table, every attribute range in the data table, and every name and value in the string pool, ended by a NUL. A node or attribute the document does not hold, such as `XmlNode::NONE`, has no name or text, and every number read from it is 0. |
| `fn BinaryXml::open(data: &'a [u8]) -> Option<Self>` | Opens the BXM document in `data`. `None` when the data is no BXM document, is shorter than its header says, or holds a table entry that points outside it. |
| `unsafe fn BinaryXml::from_raw(data: *const u8, len: usize) -> Option<Self>` | Opens the BXM document of `len` bytes at `data`, for a buffer that something else owns. `None` as for `Self::open`. Safety: `data` points to `len` readable bytes that stay valid and unchanged for `'a`. |
| `unsafe fn BinaryXml::from_header(data: *const u8) -> Option<Self>` | Opens the BXM document at `data` with the size its own header gives, for a buffer whose length nothing else records, such as a sub file of a loaded archive. `None` as for `Self::open`. Safety: `data` points to at least 4 readable bytes. When they are a BXM magic, `data` points to the whole document its header describes, which stays valid and unchanged for `'a`. |
| `unsafe fn BinaryXml::from_cxml(xml: &'a cXmlBinary) -> Option<Self>` | Opens the BXM document referenced by an initialized `cXmlBinary`. Safety: `xml.bxm_data` must be null or point to a complete BXM buffer valid and unchanged for `'a`. |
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
| `const fn BinaryXml::attribute_u8_array(&self, attr: XmlAttribute, out: &mut [u8])` | Fills `out` with the space-separated numbers in the value of `attr`, read with `strtoul` and cut to 8 bits. Entries the value has no number for keep what they hold. |
| `const fn BinaryXml::attribute_u16_array(&self, attr: XmlAttribute, out: &mut [u16])` | Fills `out` with the space-separated numbers in the value of `attr`, read with `strtoul` and cut to 16 bits. Entries the value has no number for keep what they hold. |
| `const fn BinaryXml::attribute_i8_array(&self, attr: XmlAttribute, out: &mut [i8])` | Fills `out` with the space-separated numbers in the value of `attr`, read with `atol` and cut to 8 bits. Entries the value has no number for keep what they hold. |
| `const fn BinaryXml::attribute_i16_array(&self, attr: XmlAttribute, out: &mut [i16])` | Fills `out` with the space-separated numbers in the value of `attr`, read with `atol` and cut to 16 bits. Entries the value has no number for keep what they hold. |
| `const fn BinaryXml::attribute_u32_array(&self, attr: XmlAttribute, out: &mut [u32])` | Fills `out` with the space-separated numbers in the value of `attr`, read with `strtoul`. Entries the value has no number for keep what they hold. |
| `const fn BinaryXml::attribute_i32_array(&self, attr: XmlAttribute, out: &mut [i32])` | Fills `out` with the space-separated numbers in the value of `attr`, the first read with `strtoul`, the others with `atol`. Entries the value has no number for keep what they hold. |
| `fn BinaryXml::attribute_f32_array(&self, attr: XmlAttribute, out: &mut [f32])` | Fills `out` with the space-separated numbers in the value of `attr`, read with `atof`. Entries the value has no number for keep what they hold. |
| `fn BinaryXml::attribute_float3_array(&self, attr: XmlAttribute, out: &mut [[f32; 3]])` | Fills `out` with the space-separated numbers in the value of `attr`, read with `atof`, three to an entry. Numbers the value does not have keep what they hold. |
| `const fn BinaryXml::empty() -> Self` |  |
| `const fn BinaryXml::clear(&mut self)` |  |
| `unsafe fn BinaryXml::as_binary_xml(&self) -> Option<BinaryXml<'_>>` | Opens the BXM buffer stored in this `cXmlBinary`. Safety: `data` must be null or point to a complete, immutable BXM document. |
| `unsafe fn BinaryXml::initialize(&mut self, data: *mut ()) -> bool` | Points this `cXmlBinary` at the BXM buffer `data`. `false` when the data is no BXM document. Safety: `data` must be null or point to a complete BXM buffer that outlives this `cXmlBinary`. |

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
| `fn BxmNode::to_xml(&self) -> String` | Formats the element tree as an indented UTF-8 XML document. |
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

Little-endian reading and writing for NieR:Automata binary formats.

Source: [bytes.rs](../../../../nams/nierbindings/src/gameext/binary_files/bytes.rs)

| Item | What it does |
| --- | --- |
| `struct Reader` | Reads little-endian values from a buffer, either at an offset or by walking forward. Every read is bounds-checked and returns `None` past the end. |
| `const fn Reader::new(data: &'a [u8]) -> Self` | A reader at the first byte of `data`. |
| `const fn Reader::at(data: &'a [u8], pos: usize) -> Self` | A reader over `data` whose walking reads start at byte `pos`; a `pos` past the end is kept and every walking read then returns `None`. |
| `const fn Reader::pos(&self) -> usize` | The byte offset the next walking read starts at. |
| `const fn Reader::seek(&mut self, pos: usize) -> &mut Self` | Moves the read position to byte `pos`; a position past the end is kept and every walking read then returns `None`. |
| `const fn Reader::skip(&mut self, count: usize) -> &mut Self` | Moves the read position `count` bytes forward, stopping at `usize::MAX` instead of overflowing. |
| `const fn Reader::skip_checked(&mut self, count: usize) -> Option<()>` | Advances by `count` bytes when all `count` bytes remain; returns `None` without moving otherwise. |
| `const fn Reader::len(&self) -> usize` | The size of the whole buffer in bytes, whatever the read position. |
| `const fn Reader::is_empty(&self) -> bool` | True when the buffer holds no bytes at all, whatever the read position. |
| `const fn Reader::remaining(&self) -> usize` | The bytes from the read position to the end of the buffer, 0 when the position is past the end. |
| `const fn Reader::f16_at(&self, at: usize) -> Option<f32>` | Reads a 16-bit IEEE-754 half-precision float at byte `at` and converts it to `f32`. |
| `const fn Reader::array_at<const N: usize>(&self, at: usize) -> Option<[u8; N]>` | Reads a fixed `N`-byte array starting at byte `at`; `None` when it runs past the end. |
| `const fn Reader::bytes_at(&self, at: usize, len: usize) -> Option<&'a [u8]>` | The `len` bytes starting at byte `at`, without moving the read position; `None` when they run past the end. |
| `const fn Reader::bytes(&mut self, len: usize) -> Option<&'a [u8]>` | The next `len` bytes, moving the read position past them; `None` without moving when they run past the end. |
| `const fn Reader::tag(&mut self) -> Option<[u8; 4]>` | The next 4 bytes as a four-character tag such as a file magic, moving the read position past them; `None` without moving when fewer than 4 are left. |
| `const fn Reader::fits(&self, at: usize, count: usize, stride: usize) -> bool` | Whether `count` records of `stride` bytes starting at `at` fit inside the buffer without overflow. |
| `fn Reader::f32s(&mut self, count: usize) -> Option<Vec<f32>>` | The next `count` little-endian `f32` values, moving the read position past them; `None` when one runs past the end, leaving the position unchanged. |
| `fn Reader::u32s_at(&self, at: usize, count: usize) -> Option<Vec<u32>>` | `count` little-endian `u32` values one after the other from byte `at`, without moving the read position; `None` when one runs past the end. |
| `fn Reader::u32s(&mut self, count: usize) -> Option<Vec<u32>>` | The next `count` little-endian `u32` values, moving the read position past them; `None` when one runs past the end, leaving the position unchanged. |
| `fn Reader::u16s_at(&self, at: usize, count: usize) -> Option<Vec<u16>>` | `count` little-endian `u16` values one after the other from byte `at`, without moving the read position; `None` when one runs past the end. |
| `fn Reader::f32s_at(&self, at: usize, count: usize) -> Option<Vec<f32>>` | `count` little-endian `f32` values one after the other from byte `at`, without moving the read position; `None` when one runs past the end. |
| `const fn Reader::cstr_at(&self, at: usize, cap: usize) -> Option<&'a str>` | A NUL-terminated string, up to `cap` bytes. |
| `const fn Reader::cstr_until(&self, at: usize, max_len: usize) -> Option<&'a str>` | A NUL-terminated UTF-8 string starting at `at`, stopping at NUL, `max_len` bytes, or EOF. |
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
| `fn Writer::align(&mut self, align: usize) -> &mut Self` | Pads to the next multiple of `align` (no-op when `align <= 1`). |
| `struct Patch` | Writes little-endian values at fixed offsets in an already-sized buffer, for formats whose layout is computed before the content is filled in. |
| `fn Patch::new(data: &'a mut [u8]) -> Self` | A patch that writes into `data` in place; the buffer never grows. |
| `fn Patch::len(&self) -> usize` | The size of the buffer in bytes. |
| `fn Patch::is_empty(&self) -> bool` | True when the buffer holds no bytes, so every write is dropped. |
| `fn Patch::bytes(&mut self, at: usize, value: &[u8]) -> &mut Self` | Copies `value` to byte `at`; writes nothing when it does not fit entirely before the end. |
| `fn Patch::f32s(&mut self, at: usize, values: &[f32]) -> &mut Self` | Writes `values` as little-endian `f32` values one after the other from byte `at`; a value that does not fit before the end is dropped, the ones before it are written. |
| `fn Patch::bool_u8(&mut self, at: usize, value: bool) -> &mut Self` | Writes `value` as one byte, 1 for true and 0 for false, at byte `at`; writes nothing past the end. |
| `const fn eq_bytes(a: &[u8], b: &[u8]) -> bool` | Compares two byte slices for equality in `const` contexts. |
| `const fn msb_bit_get(words: &[u32], bit: usize) -> bool` | Reads bit `bit` in MSB-first order from 32-bit `words`; `false` when out of bounds. |
| `const fn msb_bit_set(words: &mut [u32], bit: usize, value: bool) -> bool` | Sets or clears bit `bit` in MSB-first order inside 32-bit `words`; `false` when out of bounds. |
| `const fn lsb_byte_bit_get(bytes: &[u8], bit: usize) -> bool` | Reads bit `bit` in LSB-first order from `bytes`; `false` when out of bounds. |
| `const fn lsb_byte_bit_set(bytes: &mut [u8], bit: usize, value: bool) -> bool` | Sets or clears bit `bit` in LSB-first order inside `bytes`; `false` when out of bounds. |
| `const fn f16_to_f32(bits: u16) -> f32` | Converts an IEEE-754 binary16 bit pattern to `f32`. |
| `fn decode_utf16_le(bytes: &[u8]) -> String` | Decodes little-endian UTF-16 code units from `bytes` up to the first NUL unit. |
| `fn decode_text_bytes(bytes: &[u8]) -> (String, &'static str)` | Decodes text bytes by detecting UTF-8/UTF-16 BOMs, BOM-less UTF-16, strict UTF-8, or Shift-JIS. |

## `nierbindings::gameext::binary_files::cha_parser`

Binary `.cha` chapter table view.

Source: [cha_parser.rs](../../../../nams/nierbindings/src/gameext/binary_files/cha_parser.rs)

| Item | What it does |
| --- | --- |
| `const CHA_CHAR_2B` | Playable character bitmask flags in a chapter entry. |
| `const CHA_CHAR_9S` | Playable character bitmask flag for 9S. |
| `const CHA_CHAR_A2` | Playable character bitmask flag for A2. |
| `enum ChaRoute` | Story route tag stored on a chapter entry. |
| `const fn ChaRoute::from_raw(raw: u8) -> Self` | Decodes a raw chapter route byte into a `ChaRoute`. |
| `const fn ChaRoute::label(self) -> &'static str` | Short display label for known route variants. |
| `struct ChaEntryRef` | Zero-copy view of one chapter record inside a `ChaView`. |
| `const fn ChaEntryRef::name_bytes(&self) -> &'a [u8]` | Raw fixed-width name byte slice. |
| `const fn ChaEntryRef::name(&self) -> Option<&'a str>` | NUL-terminated chapter name when valid UTF-8. |
| `struct ChaView` | Zero-copy bounds-checked view over a `.cha` chapter table. |
| `const fn ChaView::parse(bytes: &'a [u8]) -> Option<Self>` | Validates a `.cha` header and entry table bounds over `bytes`; `None` on bad magic or truncation. |
| `const fn ChaView::version(&self) -> f32` | Format version float from the header. |
| `const fn ChaView::data_offset(&self) -> usize` | Byte offset where entry records begin. |
| `const fn ChaView::entry_stride(&self) -> usize` | Byte stride between consecutive entry records. |
| `const fn ChaView::len(&self) -> usize` | Number of chapter records in the table. |
| `const fn ChaView::is_empty(&self) -> bool` | True when the table holds no records. |
| `const fn ChaView::get(&self, index: usize) -> Option<ChaEntryRef<'a>>` | Decodes chapter record `index`, or `None` when out of bounds. |
| `fn ChaView::entries(&self) -> impl Iterator<Item = ChaEntryRef<'a>> + 'a` | Lazy iterator over all chapter records in table order. |

## `nierbindings::gameext::binary_files::col_parser`

Zero-copy reader for `.col` world and object collision files (`COL2`).

Source: [col_parser.rs](../../../../nams/nierbindings/src/gameext/binary_files/col_parser.rs)

| Item | What it does |
| --- | --- |
| `enum ColShapeType` | Collision primitive shape class carried by a mesh record. |
| `const fn ColShapeType::from_raw(raw: u32) -> Self` | Converts a raw shape type code into a typed variant. |
| `const fn ColShapeType::label(self) -> &'static str` | Short display label for this shape class. |
| `struct ColMeshRef` | One collision mesh header record inside a `COL2` buffer. |
| `struct ColBatchRef` | One triangle batch header inside a batched or flat triangle collision mesh. |
| `const fn ColBatchRef::triangle_count(self) -> u32` | Number of triangles represented by `index_count`. |
| `struct ColTreeNodeRef` | One spatial BVH node inside a `COL2` collision tree. |
| `struct ColStats` | Aggregate primitive counts summed across every bounded mesh in a `.col` file. |
| `struct ColView` | Borrowed zero-copy view over a `.col` (`COL2`) buffer. |
| `const fn ColView::parse(bytes: &'a [u8]) -> Option<Self>` | Validates a `COL2` header and returns a bounded zero-copy view. |
| `const fn ColView::bytes(&self) -> &'a [u8]` | Underlying borrowed `.col` bytes. |
| `const fn ColView::version(&self) -> u32` | Header version word. |
| `const fn ColView::name_count(&self) -> usize` | Bounded number of collision part names. |
| `const fn ColView::mesh_count(&self) -> usize` | Bounded number of collision mesh records. |
| `const fn ColView::bone_map_count(&self) -> u32` | Bone map count recorded in the header. |
| `const fn ColView::bone_map2_count(&self) -> u32` | Secondary bone map count recorded in the header. |
| `const fn ColView::bone_map_offset(&self) -> usize` | Bone map byte offset recorded in the header. |
| `const fn ColView::bone_map2_offset(&self) -> usize` | Secondary bone map byte offset recorded in the header. |
| `const fn ColView::mesh_map_count(&self) -> usize` | Bounded number of root mesh-map entries. |
| `const fn ColView::tree_node_count(&self) -> usize` | Bounded number of spatial collision tree nodes. |
| `const fn ColView::name(&self, index: usize) -> Option<&'a str>` | Borrowed collision part name at `index`, or `None` when out of bounds. |
| `fn ColView::names(&self) -> impl ExactSizeIterator<Item = &'a str> + 'a` | Lazy iterator over all bounded part names. |
| `const fn ColView::mesh(&self, index: usize) -> Option<ColMeshRef>` | Reads collision mesh record `index`, or `None` when out of bounds. |
| `fn ColView::meshes(&self) -> impl ExactSizeIterator<Item = ColMeshRef> + 'a` | Lazy iterator over all bounded collision mesh records. |
| `const fn ColView::mesh_batch(&self, mesh: ColMeshRef, batch_index: usize) -> Option<ColBatchRef>` | Reads triangle batch `batch_index` of collision mesh `mesh_index`. |
| `const fn ColView::mesh_vertex_triangle_counts(&self, mesh: ColMeshRef) -> (u64, u64)` | Sums vertices and triangles across all triangle batches of `mesh`. |
| `const fn ColView::stats(&self) -> ColStats` | Sums primitive counts across every bounded mesh in the file. |
| `const fn ColView::tree_node(&self, index: usize) -> Option<ColTreeNodeRef>` | Reads collision tree node `index`, or `None` when out of bounds. |
| `fn ColView::tree_nodes(&self) -> impl ExactSizeIterator<Item = ColTreeNodeRef> + 'a` | Lazy iterator over all bounded collision tree nodes. |
| `const fn ColView::mesh_map_entry(&self, index: usize) -> Option<u16>` | Reads root mesh-map segment index `index`, or `None` when out of bounds. |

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
| `struct DatEntryMeta` | Directory metadata and borrowed bytes for one file inside a `DatArchive`. |
| `struct DatArchive` | A read-only view of an archive in borrowed bytes; names, offsets and sizes are read from its tables in place. |
| `const fn DatArchive::parse(data: &'a [u8]) -> Option<Self>` | The archive in `data`; `None` when `data` is not one, one of its tables reaches past it, or a name is not UTF-8. |
| `fn DatArchive::read_tables(mut read: impl FnMut(usize) -> Option<Vec<u8>>) -> Option<Vec<u8>>` | The header and tables of the archive `read(len)` returns the first `len` bytes of, without the files: up to the name length first, then up to the end of the last table. |
| `fn DatArchive::extensions(head: &[u8]) -> Option<Vec<&str>>` | The extension of every file of the archive `head` starts, in table order; `None` when the extension table reaches past `head`. |
| `fn DatArchive::file_names(&self) -> impl ExactSizeIterator<Item = &'a str> + 'a` | The file names in table order. |
| `fn DatArchive::entries(&self) -> impl ExactSizeIterator<Item = DatEntryMeta<'a>> + 'a` | Directory entries with name, offset, size and bounded bytes in table order. |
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

## `nierbindings::gameext::binary_files::drp_parser`

Binary `.drp` drop and quest reward table view.

Source: [drp_parser.rs](../../../../nams/nierbindings/src/gameext/binary_files/drp_parser.rs)

| Item | What it does |
| --- | --- |
| `enum DrpKind` | Table subtype encoded in the 4-byte `.drp` file magic. |
| `const fn DrpKind::from_magic(magic: [u8; 4]) -> Option<Self>` | Decodes a `.drp` magic tag into a `DrpKind`. |
| `const fn DrpKind::tag(self) -> &'static str` | Four-character ASCII tag without trailing NUL. |
| `const fn DrpKind::label(self) -> &'static str` | Human-readable table label. |
| `struct DrpRewardEntry` | Weighted reward entry `(value, weight)` in a `.drp` entry pool. |
| `struct DrpRewardSet` | Reward pool slice and roll counts embedded inside every `.drp` row. |
| `enum DrpRow` | Decoded row record from a `DrpView`. |
| `const fn DrpRow::reward(&self) -> DrpRewardSet` | Reward pool descriptor attached to this row. |
| `struct DrpView` | Zero-copy bounds-checked view over a `.drp` drop or reward table. |
| `const fn DrpView::parse(bytes: &'a [u8]) -> Option<Self>` | Validates a `.drp` header and both table spans over `bytes`; `None` on bad magic or truncation. |
| `const fn DrpView::kind(&self) -> DrpKind` | Table subtype identified by the header magic. |
| `const fn DrpView::version(&self) -> f32` | File format version float at `+0x04`. |
| `const fn DrpView::row_count(&self) -> usize` | Number of rows in the primary lookup table. |
| `const fn DrpView::row_size(&self) -> usize` | Byte stride of each primary row. |
| `const fn DrpView::entry_count(&self) -> usize` | Number of reward entries in the flat entry pool. |
| `const fn DrpView::entry_size(&self) -> usize` | Byte stride of each reward entry. |
| `const fn DrpView::row(&self, index: usize) -> Option<DrpRow>` | Reads row `index`, or `None` when out of bounds. |
| `fn DrpView::rows(&self) -> impl Iterator<Item = DrpRow> + 'a` | Lazy iterator over all decoded rows in table order. |
| `const fn DrpView::entry(&self, index: usize) -> Option<DrpRewardEntry>` | Reads reward entry `index` from the flat pool, or `None` when out of bounds. |
| `fn DrpView::entries(&self) -> impl Iterator<Item = DrpRewardEntry> + 'a` | Lazy iterator over every reward entry in the flat pool. |
| `fn DrpView::reward_items(&self, set: DrpRewardSet) -> impl Iterator<Item = DrpRewardEntry> + 'a` | Item reward entries referenced by `set`. |
| `fn DrpView::reward_gold(&self, set: DrpRewardSet) -> impl Iterator<Item = DrpRewardEntry> + 'a` | Gold reward entries referenced by `set`. |
| `fn DrpView::reward_exp(&self, set: DrpRewardSet) -> impl Iterator<Item = DrpRewardEntry> + 'a` | Experience reward entries referenced by `set`. |

## `nierbindings::gameext::binary_files::dxbc_parser`

Zero-copy DXBC shader container parser and reflection/disassembly reader.

Source: [dxbc_parser.rs](../../../../nams/nierbindings/src/gameext/binary_files/dxbc_parser.rs)

| Item | What it does |
| --- | --- |
| `enum DxbcStage` | Shader pipeline stage encoded in `SHDR`/`SHEX`. |
| `const fn DxbcStage::from_raw(raw: u16) -> Self` | Decodes a DXBC program type word (`word0 >> 16`). |
| `const fn DxbcStage::prefix(self) -> &'static str` | Short stage prefix used in shader profiles (`ps`, `vs`, `gs`, `hs`, `ds`, `cs`). |
| `const fn DxbcStage::name(self) -> &'static str` | Human-readable shader stage label. |
| `struct DxbcChunkRef` | Borrowed FourCC chunk inside a `DxbcView`. |
| `struct DxbcProgramInfo` | Decoded shader stage, Shader Model version, and token count from `SHDR`/`SHEX`. |
| `struct DxbcSigParam` | Borrowed `ISGN`/`OSGN`/`PCSG` parameter element. |
| `struct DxbcResourceBinding` | Borrowed `RDEF` bound resource entry. |
| `struct DxbcConstantBuffer` | Borrowed `RDEF` constant buffer descriptor. |
| `struct DxbcVariable` | Borrowed `RDEF` constant buffer member variable. |
| `struct DxbcStats` | Decoded `STAT` shader statistics subset. |
| `struct DxbcView` | Zero-copy bounds-checked view over a DXBC shader container. |
| `const fn DxbcView::parse(bytes: &'a [u8]) -> Option<Self>` | Validates a DXBC header and chunk offset table over `bytes`. |
| `const fn DxbcView::bytes(&self) -> &'a [u8]` | Underlying bounded DXBC bytes. |
| `const fn DxbcView::version(&self) -> u32` | Container format version word. |
| `const fn DxbcView::checksum(&self) -> [u8; 16]` | 16-byte DXBC checksum stored in the container header. |
| `const fn DxbcView::chunk_count(&self) -> usize` | Number of FourCC chunks recorded in the container header. |
| `const fn DxbcView::chunk(&self, index: usize) -> Option<DxbcChunkRef<'a>>` | Borrowed chunk at `index`, or `None` when out of bounds or truncated. |
| `const fn DxbcView::find(&self, fourcc: &[u8; 4]) -> Option<&'a [u8]>` | First chunk matching `fourcc`, if present. |
| `fn DxbcView::chunks(&self) -> impl Iterator<Item = DxbcChunkRef<'a>> + 'a` | Lazy iterator over all valid chunks in container order. |
| `const fn DxbcView::program_info(&self) -> Option<DxbcProgramInfo>` | Program stage, Shader Model version, and token length from `SHEX` or `SHDR`. |
| `const fn DxbcView::creator(&self) -> Option<&'a str>` | Compiler creator string stored in `RDEF`, if present. |
| `const fn DxbcView::stats(&self) -> Option<DxbcStats>` | Decoded `STAT` shader statistics, if present. |
| `fn DxbcView::signature(&self, fourcc: &[u8; 4]) -> Vec<DxbcSigParam<'a>>` | Signature elements from `ISGN`, `OSGN`, or `PCSG`. |
| `fn DxbcView::resources(&self) -> Vec<DxbcResourceBinding<'a>>` | Bound resources parsed from `RDEF`. |
| `fn DxbcView::constant_buffers(&self) -> Vec<DxbcConstantBuffer<'a>>` | Constant buffer definitions parsed from `RDEF`. |
| `fn DxbcView::cbuffer_variables(&self, cbuffer: &DxbcConstantBuffer<'_>) -> Vec<DxbcVariable<'a>>` | Member variables for a constant buffer returned by `Self::constant_buffers`. |
| `fn DxbcView::format_listing(&self) -> String` | Formats a readable reflection and SM4/SM5 bytecode listing. |

## `nierbindings::gameext::binary_files::enl_meta_parser`

Zero-copy Enlighten `.enlMeta` scene metadata parser.

Source: [enl_meta_parser.rs](../../../../nams/nierbindings/src/gameext/binary_files/enl_meta_parser.rs)

| Item | What it does |
| --- | --- |
| `const ENL_META_MAGIC` | Magic word stored at byte 0 of `.enlMeta` files. |
| `struct EnlInstanceRef` | Borrowed instance record inside an `EnlMetaView`. |
| `struct EnlSystemRef` | Borrowed radiosity system record inside an `EnlMetaView`. |
| `struct EnlNamedRef` | Borrowed GUID + name record for geometries, meshes, probe sets, or cubemaps. |
| `struct EnlLightRef` | Baked light record inside an `EnlMetaView`. |
| `struct EnlMetaView` | Zero-copy bounds-checked view over an `.enlMeta` byte slice. |
| `const fn EnlMetaView::parse(bytes: &'a [u8]) -> Option<Self>` | Validates header magic, version, and all 10 table bounds over `bytes`. |
| `const fn EnlMetaView::version(&self) -> i32` | Format version stored in header (`1`). |
| `const fn EnlMetaView::blob_size(&self) -> u32` | Declared payload size stored in header. |
| `const fn EnlMetaView::instance_count(&self) -> usize` | Number of instances in the metadata file. |
| `const fn EnlMetaView::system_count(&self) -> usize` | Number of radiosity systems in the metadata file. |
| `const fn EnlMetaView::geometry_count(&self) -> usize` | Number of geometries in the metadata file. |
| `const fn EnlMetaView::mesh_count(&self) -> usize` | Number of source meshes in the metadata file. |
| `const fn EnlMetaView::probe_set_count(&self) -> usize` | Number of probe sets in the metadata file. |
| `const fn EnlMetaView::cube_map_count(&self) -> usize` | Number of cubemaps in the metadata file. |
| `const fn EnlMetaView::spot_light_count(&self) -> usize` | Number of spot lights in the metadata file. |
| `const fn EnlMetaView::point_light_count(&self) -> usize` | Number of point lights in the metadata file. |
| `const fn EnlMetaView::directional_light_count(&self) -> usize` | Number of directional lights in the metadata file. |
| `const fn EnlMetaView::environment_light_count(&self) -> usize` | Number of environment lights in the metadata file. |
| `const fn EnlMetaView::instance(&self, index: usize) -> Option<EnlInstanceRef>` | Reads instance `index`, or `None` when out of bounds. |
| `const fn EnlMetaView::system(&self, index: usize) -> Option<EnlSystemRef<'a>>` | Reads system `index`, or `None` when out of bounds. |
| `const fn EnlMetaView::geometry(&self, index: usize) -> Option<EnlNamedRef<'a>>` | Reads geometry `index`, or `None` when out of bounds. |
| `const fn EnlMetaView::mesh(&self, index: usize) -> Option<EnlNamedRef<'a>>` | Reads mesh `index`, or `None` when out of bounds. |
| `const fn EnlMetaView::probe_set(&self, index: usize) -> Option<EnlNamedRef<'a>>` | Reads probe set `index`, or `None` when out of bounds. |
| `const fn EnlMetaView::cube_map(&self, index: usize) -> Option<EnlNamedRef<'a>>` | Reads cubemap `index`, or `None` when out of bounds. |
| `const fn EnlMetaView::spot_light(&self, index: usize) -> Option<EnlLightRef>` | Reads spot light `index`, or `None` when out of bounds. |
| `const fn EnlMetaView::point_light(&self, index: usize) -> Option<EnlLightRef>` | Reads point light `index`, or `None` when out of bounds. |
| `const fn EnlMetaView::directional_light(&self, index: usize) -> Option<EnlLightRef>` | Reads directional light `index`, or `None` when out of bounds. |
| `const fn EnlMetaView::environment_light(&self, index: usize) -> Option<EnlLightRef>` | Reads environment light `index`, or `None` when out of bounds. |
| `fn EnlMetaView::systems(&self) -> impl Iterator<Item = EnlSystemRef<'a>> + 'a` | Lazy iterator over all radiosity systems. |
| `fn EnlMetaView::geometries(&self) -> impl Iterator<Item = EnlNamedRef<'a>> + 'a` | Lazy iterator over all geometries. |
| `fn EnlMetaView::meshes(&self) -> impl Iterator<Item = EnlNamedRef<'a>> + 'a` | Lazy iterator over all source meshes. |
| `fn EnlMetaView::probe_sets(&self) -> impl Iterator<Item = EnlNamedRef<'a>> + 'a` | Lazy iterator over all probe sets. |
| `fn EnlMetaView::cube_maps(&self) -> impl Iterator<Item = EnlNamedRef<'a>> + 'a` | Lazy iterator over all cubemaps. |
| `fn EnlMetaView::instances(&self) -> impl Iterator<Item = EnlInstanceRef> + 'a` | Lazy iterator over all instances. |

## `nierbindings::gameext::binary_files::lay_parser`

Zero-copy reader for `.lay` grid object layout files (`LAY\0`).

Source: [lay_parser.rs](../../../../nams/nierbindings/src/gameext/binary_files/lay_parser.rs)

| Item | What it does |
| --- | --- |
| `struct LayPrefixEntry` | One object prefix entry declaring a two-letter category and numeric suffix. |
| `fn LayPrefixEntry::object_name(self) -> String` | Formats the two-letter prefix and four-digit hex suffix into an object name. |
| `struct LayElementRef` | One placed object record inside a `.lay` file. |
| `fn LayElementRef::is_hap(&self) -> bool` | Whether the element name carries the script-driven `hap` marker. |
| `const fn LayElementRef::has_user_slot(&self, slot: usize) -> bool` | Whether layout user slot `slot` is enabled in `user_slot_bits`. |
| `fn LayElementRef::user_slots(&self) -> impl Iterator<Item = usize> + '_` | Iterates enabled user slot indices in ascending order. |
| `struct LayInstanceTransform` | One grid-relative instance transform stored after the layout elements. |
| `struct LayView` | Borrowed zero-copy view over a `.lay` (`LAY\0`) buffer. |
| `const fn LayView::parse(bytes: &'a [u8]) -> Option<Self>` | Validates a `LAY\0` header and returns a bounded zero-copy view. |
| `const fn LayView::bytes(&self) -> &'a [u8]` | Underlying borrowed `.lay` bytes. |
| `const fn LayView::version(&self) -> u32` | Header version word. |
| `const fn LayView::prefix_count(&self) -> usize` | Bounded number of prefix entries in the file. |
| `const fn LayView::element_count(&self) -> usize` | Bounded number of placement elements in the file. |
| `const fn LayView::instance_transform_count(&self) -> usize` | Bounded number of instanced transforms in the file. |
| `const fn LayView::prefix_entry(&self, index: usize) -> Option<LayPrefixEntry>` | Reads prefix entry `index`, or `None` when out of bounds. |
| `fn LayView::prefix_entries(&self) -> impl ExactSizeIterator<Item = LayPrefixEntry> + 'a` | Lazy iterator over all bounded prefix entries. |
| `const fn LayView::element(&self, index: usize) -> Option<LayElementRef<'a>>` | Reads placement element `index`, or `None` when out of bounds. |
| `fn LayView::elements(&self) -> impl ExactSizeIterator<Item = LayElementRef<'a>> + 'a` | Lazy iterator over all bounded placement elements. |
| `const fn LayView::instance_transform(&self, index: usize) -> Option<LayInstanceTransform>` | Reads instance transform `index`, or `None` when out of bounds. |
| `fn LayView::instance_transforms(&self) -> impl ExactSizeIterator<Item = LayInstanceTransform> + 'a` | Lazy iterator over all bounded instance transforms. |

## `nierbindings::gameext::binary_files::ptd_parser`

Binary `.ptd` Korean particle batchim classification table view.

Source: [ptd_parser.rs](../../../../nams/nierbindings/src/gameext/binary_files/ptd_parser.rs)

| Item | What it does |
| --- | --- |
| `enum PtdBatchimClass` | Korean batchim class used to select postpositional particles. |
| `const fn PtdBatchimClass::from_raw(raw: u32) -> Self` | Decodes the raw batchim class integer. |
| `const fn PtdBatchimClass::raw(self) -> u32` | Raw numeric value stored in the file. |
| `const fn PtdBatchimClass::label(self) -> &'static str` | Human-readable label for known classes. |
| `struct PtdEntryView` | Zero-copy view of one length-prefixed UTF-16LE particle entry in a `PtdView`. |
| `const fn PtdEntryView::text_bytes(&self) -> &'a [u8]` | Raw UTF-16LE byte slice (including any trailing NUL unit). |
| `const fn PtdEntryView::utf16_units(&self) -> u32` | Declared UTF-16 code unit count (including trailing NUL). |
| `const fn PtdEntryView::first_code_unit(&self) -> Option<u16>` | First UTF-16 code unit of the entry, if present. |
| `const fn PtdEntryView::batchim_class(&self) -> PtdBatchimClass` | Batchim class attached to this character or suffix. |
| `fn PtdEntryView::text(&self) -> String` | Entry text decoded as UTF-8 up to the first NUL unit. |
| `struct PtdEntries` | Lazy iterator over borrowed `PtdEntryView` records in table order. |
| `const fn PtdEntries::next_entry(&mut self) -> Option<PtdEntryView<'a>>` | Advances to the next validated entry; `None` at end or on truncation. |
| `struct PtdView` | Zero-copy read-only view of a `.ptd` particle classification file over borrowed bytes. |
| `const fn PtdView::parse(bytes: &'a [u8]) -> Option<Self>` | Validates the header and both variable-length UTF-16LE tables in `bytes`; `None` on bad magic or truncation. |
| `const fn PtdView::char_count(&self) -> usize` | Number of single-character entries in Table 1. |
| `const fn PtdView::suffix_count(&self) -> usize` | Number of suffix-string entries in Table 2. |
| `const fn PtdView::char_entries(&self) -> PtdEntries<'a>` | Lazy iterator over Table 1 single-character entries. |
| `const fn PtdView::suffix_entries(&self) -> PtdEntries<'a>` | Lazy iterator over Table 2 suffix-string entries. |

## `nierbindings::gameext::binary_files::qch_parser`

Binary `.qch` quest-to-chapter availability table view.

Source: [qch_parser.rs](../../../../nams/nierbindings/src/gameext/binary_files/qch_parser.rs)

| Item | What it does |
| --- | --- |
| `const QCH_CHAPTER_SLOTS` | Number of per-chapter availability entries stored on each quest record. |
| `enum QchRouteKind` | Playable route availability tag stored per chapter on a quest record. |
| `const fn QchRouteKind::from_raw(raw: u8) -> Self` | Decodes a raw chapter availability byte into a `QchRouteKind`. |
| `const fn QchRouteKind::label(self) -> &'static str` | Short display label for known availability variants. |
| `struct QchEntryRef` | Zero-copy view of one quest record inside a `QchView`. |
| `const fn QchEntryRef::chapter_routes(&self) -> &'a [u8]` | Raw per-chapter availability byte slice indexed by chapter index. |
| `const fn QchEntryRef::route_for_chapter(&self, chapter_index: usize) -> Option<QchRouteKind>` | Availability classification for `chapter_index`, or `None` when out of range. |
| `fn QchEntryRef::active_chapters(&self) -> impl Iterator<Item = (usize, QchRouteKind)> + 'a` | Lazy iterator over all chapter indices where this quest has non-zero availability. |
| `struct QchView` | Zero-copy bounds-checked view over a `.qch` quest-to-chapter table. |
| `const fn QchView::parse(bytes: &'a [u8]) -> Option<Self>` | Validates a `.qch` header and entry table bounds over `bytes`; `None` on bad magic or truncation. |
| `const fn QchView::version(&self) -> f32` | Format version float from the header. |
| `const fn QchView::data_offset(&self) -> usize` | Byte offset where entry records begin. |
| `const fn QchView::entry_stride(&self) -> usize` | Byte stride between consecutive entry records. |
| `const fn QchView::len(&self) -> usize` | Number of quest records in the table. |
| `const fn QchView::is_empty(&self) -> bool` | True when the table holds no records. |
| `const fn QchView::get(&self, index: usize) -> Option<QchEntryRef<'a>>` | Decodes quest record `index`, or `None` when out of bounds. |
| `fn QchView::entries(&self) -> impl Iterator<Item = QchEntryRef<'a>> + 'a` | Lazy iterator over all quest records in table order. |

## `nierbindings::gameext::binary_files::que_parser`

Binary `.que` quest stage condition table view.

Source: [que_parser.rs](../../../../nams/nierbindings/src/gameext/binary_files/que_parser.rs)

| Item | What it does |
| --- | --- |
| `enum QueDisplayType` | Display classification of a quest stage condition entry. |
| `const fn QueDisplayType::from_raw(raw: u8) -> Self` | Decodes the raw display-type byte at entry offset `+0x14`. |
| `const fn QueDisplayType::label(self) -> &'static str` | Human-readable label for known display kinds. |
| `struct QueEntry` | One quest stage condition record decoded from a `QueView`. |
| `struct QueView` | Zero-copy bounds-checked view over a `.que` quest condition table. |
| `const fn QueView::parse(bytes: &'a [u8]) -> Option<Self>` | Validates a `.que` header and entry table bounds over `bytes`; `None` on bad magic or truncation. |
| `const fn QueView::version(&self) -> f32` | Format version float at `+0x04`. |
| `const fn QueView::entry_stride(&self) -> usize` | Byte stride of each condition record. |
| `const fn QueView::len(&self) -> usize` | Number of condition records in the table. |
| `const fn QueView::is_empty(&self) -> bool` | True when the table holds no condition records. |
| `const fn QueView::entry(&self, index: usize) -> Option<QueEntry>` | Reads condition record `index`, or `None` when out of bounds. |
| `fn QueView::entries(&self) -> impl Iterator<Item = QueEntry> + 'a` | Lazy iterator over all condition records in file order. |

## `nierbindings::gameext::binary_files::smd_parser`

Cutscene subtitle `.smd` UTF-16LE table view.

Source: [smd_parser.rs](../../../../nams/nierbindings/src/gameext/binary_files/smd_parser.rs)

| Item | What it does |
| --- | --- |
| `struct SmdEntryView` | Zero-copy view of one subtitle record inside an `SmdView`. |
| `const fn SmdEntryView::id_bytes(&self) -> &'a [u8]` | Raw UTF-16LE bytes of the fixed-width identifier field. |
| `const fn SmdEntryView::subtitle_id(&self) -> i32` | Subtitle identifier stored with the record. |
| `const fn SmdEntryView::text_bytes(&self) -> &'a [u8]` | Raw UTF-16LE bytes of the fixed-width text field. |
| `fn SmdEntryView::id(&self) -> String` | Identifier decoded as UTF-8 up to the first NUL unit. |
| `fn SmdEntryView::text(&self) -> String` | Subtitle text decoded as UTF-8 up to the first NUL unit. |
| `struct SmdView` | Zero-copy read-only view of an `.smd` subtitle table over borrowed bytes. |
| `const fn SmdView::parse(bytes: &'a [u8]) -> Option<Self>` | Validates the table header and record span over `bytes`; `None` when truncated. |
| `const fn SmdView::len(&self) -> usize` | Number of subtitle records in the table. |
| `const fn SmdView::is_empty(&self) -> bool` | True when the table holds no records. |
| `const fn SmdView::get(&self, index: usize) -> Option<SmdEntryView<'a>>` | Borrowed view of record `index`, or `None` when out of bounds. |
| `fn SmdView::entries(&self) -> impl ExactSizeIterator<Item = SmdEntryView<'a>> + 'a` | Lazy iterator over every record in table order. |

## `nierbindings::gameext::binary_files::tmd_parser`

Localized `.tmd` UTF-16LE string table view.

Source: [tmd_parser.rs](../../../../nams/nierbindings/src/gameext/binary_files/tmd_parser.rs)

| Item | What it does |
| --- | --- |
| `struct TmdEntryView` | Zero-copy view of one key-value text record inside a `TmdView`. |
| `const fn TmdEntryView::id_bytes(&self) -> &'a [u8]` | Raw UTF-16LE bytes of the entry identifier. |
| `const fn TmdEntryView::text_bytes(&self) -> &'a [u8]` | Raw UTF-16LE bytes of the localized string. |
| `fn TmdEntryView::id(&self) -> String` | Entry identifier decoded as UTF-8 up to the first NUL unit. |
| `fn TmdEntryView::text(&self) -> String` | Localized string decoded as UTF-8 up to the first NUL unit. |
| `struct TmdEntries` | Lazy iterator over borrowed `TmdEntryView` records in file order. |
| `const fn TmdEntries::next_entry(&mut self) -> Option<TmdEntryView<'a>>` | Advances to the next validated entry in table order; `None` at end or on truncation. |
| `struct TmdView` | Zero-copy read-only view of a `.tmd` string table over borrowed bytes. |
| `const fn TmdView::parse(bytes: &'a [u8]) -> Option<Self>` | Validates every entry span in `bytes` without allocating; `None` when truncated. |
| `const fn TmdView::len(&self) -> usize` | Number of text entries in the table. |
| `const fn TmdView::is_empty(&self) -> bool` | True when the table holds no entries. |
| `const fn TmdView::entries(&self) -> TmdEntries<'a>` | Lazy iterator over all entries in table order. |

## `nierbindings::gameext::binary_files::usm_parser`

Zero-copy CRI Sofdec2 `.usm` container and `@UTF` table parser.

Source: [usm_parser.rs](../../../../nams/nierbindings/src/gameext/binary_files/usm_parser.rs)

| Item | What it does |
| --- | --- |
| `const USM_CHUNK_HEADER_SIZE` | Fixed byte length of a `.usm` chunk header. |
| `const MAGIC_CRID` | Container header chunk FourCC (`CRID`). |
| `const MAGIC_SFV` | Video stream chunk FourCC (`@SFV`). |
| `const MAGIC_SFA` | Audio stream chunk FourCC (`@SFA`). |
| `const MAGIC_ALP` | Alpha stream chunk FourCC (`@ALP`). |
| `const MAGIC_SBT` | Subtitle stream chunk FourCC (`@SBT`). |
| `const MAGIC_UTF` | `@UTF` metadata table FourCC. |
| `enum UtfFieldType` | Column value type stored inside a CRI `@UTF` table. |
| `const fn UtfFieldType::from_raw(raw: u8) -> Option<Self>` | Converts a low-nibble `@UTF` type tag into a `UtfFieldType`. |
| `const fn UtfFieldType::byte_width(self) -> usize` | Encoded byte width of this field type in a `@UTF` schema constant or row. |
| `enum UsmChunkType` | Payload category of a `.usm` chunk. |
| `const fn UsmChunkType::from_raw(raw: u8) -> Self` | Converts a raw chunk data-type byte to a `UsmChunkType`. |
| `const fn UsmChunkType::raw(self) -> u8` | Raw chunk data-type byte. |
| `const fn UsmChunkType::as_str(self) -> &'static str` | Display label for this chunk type. |
| `struct UsmChunkHeader` | Parsed 32-byte header of a `.usm` chunk. |
| `const fn UsmChunkHeader::parse(bytes: &[u8]) -> Option<Self>` | Parses a 32-byte `.usm` chunk header from the start of `bytes`. |
| `const fn UsmChunkHeader::total_size(&self) -> Option<usize>` | Total byte span of the chunk including its 8-byte FourCC and size prefix. |
| `const fn UsmChunkHeader::remaining_after_header(&self) -> usize` | Remaining bytes in the chunk after the 32-byte header. |
| `const fn UsmChunkHeader::extra_header_len(&self) -> usize` | Extra header bytes between the fixed 32-byte header and payload start. |
| `const fn UsmChunkHeader::payload_len(&self) -> Option<usize>` | Unpadded payload length in bytes, or `None` when header spans are inconsistent. |
| `const fn UsmChunkHeader::tail_skip_len(&self) -> Option<usize>` | Trailing padding bytes to skip after reading `Self::payload_len` bytes. |
| `const fn UsmChunkHeader::is_elementary_stream(&self) -> bool` | Whether this chunk carries elementary stream payload (`@SFV`, `@SFA`, `@ALP`, `@SBT`). |
| `struct UsmChunkView` | Zero-copy view of one chunk inside a `UsmView`. |
| `const fn UsmChunkView::as_utf_table(&self) -> Option<UtfTableView<'a>>` | Parses the chunk's payload as a `@UTF` metadata table when present and valid. |
| `const fn UsmChunkView::section_end_marker(&self) -> Option<&'a str>` | Reads the section-end marker string from a `SectionEnd` chunk. |
| `struct UsmView` | Zero-copy view over a `.usm` buffer or prefix. |
| `const fn UsmView::parse(bytes: &'a [u8]) -> Option<Self>` | Validates a `.usm` buffer starting with a `CRID` chunk header. |
| `const fn UsmView::as_bytes(&self) -> &'a [u8]` | Underlying `.usm` byte slice. |
| `const fn UsmView::chunks(&self) -> UsmChunkIter<'a>` | Lazy iterator over chunks contained in the buffer. |
| `struct UsmChunkIter` | Iterator over `UsmChunkView` entries in a `UsmView`. |
| `enum UtfValueRef` | Borrowed cell value decoded from a `@UTF` table. |
| `const fn UtfValueRef::as_u64(self) -> Option<u64>` | Non-negative integer value widened to `u64`, or `None` for non-integers or negatives. |
| `const fn UtfValueRef::as_u32(self) -> Option<u32>` | Non-negative integer value narrowed to `u32`, or `None` when out of range. |
| `const fn UtfValueRef::as_str(self) -> Option<&'a str>` | String slice when this cell holds a string value. |
| `const fn UtfValueRef::as_blob(self) -> Option<&'a [u8]>` | Raw byte slice when this cell holds a binary blob value. |
| `struct UtfColumnRef` | Column schema entry inside a `UtfTableView`. |
| `const fn UtfColumnRef::is_per_row(&self) -> bool` | Whether this column stores a value per row. |
| `const fn UtfColumnRef::is_constant(&self) -> bool` | Whether this column stores one constant value in the schema header. |
| `struct UtfTableView` | Zero-copy view over a CRI `@UTF` metadata table. |
| `const fn UtfTableView::parse(bytes: &'a [u8]) -> Option<Self>` | Validates a `@UTF` table header, column schema, and row bounds over `bytes`. |
| `const fn UtfTableView::name(&self) -> &'a str` | Table name from the `@UTF` string pool. |
| `const fn UtfTableView::column_count(&self) -> usize` | Number of columns defined in this table. |
| `const fn UtfTableView::row_count(&self) -> usize` | Number of rows stored in this table. |
| `const fn UtfTableView::column(&self, index: usize) -> Option<UtfColumnRef<'a>>` | Column definition at `index`, or `None` when out of bounds. |
| `const fn UtfTableView::find_column(&self, col_name: &str) -> Option<UtfColumnRef<'a>>` | Finds the first column whose name matches `col_name`. |
| `const fn UtfTableView::columns(&self) -> UtfColumnIter<'a>` | Lazy iterator over all column definitions in order. |
| `const fn UtfTableView::row(&self, row_index: usize) -> Option<UtfRowRef<'a>>` | Row view at `row_index`, or `None` when out of bounds. |
| `fn UtfTableView::rows(&self) -> impl Iterator<Item = UtfRowRef<'a>> + 'a` | Lazy iterator over all rows in the table. |
| `struct UtfColumnIter` | Iterator over `UtfColumnRef` entries in a `UtfTableView`. |
| `struct UtfRowRef` | Zero-copy view of one row inside a `UtfTableView`. |
| `const fn UtfRowRef::index(&self) -> usize` | Zero-based index of this row within its table. |
| `const fn UtfRowRef::cell(&self, col: UtfColumnRef<'a>) -> Option<UtfValueRef<'a>>` | Reads the value for `col` in this row. |
| `const fn UtfRowRef::get(&self, col_name: &str) -> Option<UtfValueRef<'a>>` | Reads the value of the named column in this row. |
| `fn UtfRowRef::cells(&self) -> impl Iterator<Item = (UtfColumnRef<'a>, UtfValueRef<'a>)> + 'a` | Lazy iterator over `(column, value)` pairs for this row. |
| `const fn video_codec_name(code: u32) -> Option<&'static str>` | Canonical display name for a Sofdec2 video codec id. |
| `const fn video_codec_extension(code: u32) -> &'static str` | Elementary stream file extension for a Sofdec2 video codec id. |
| `const fn audio_codec_name(code: u32) -> Option<&'static str>` | Canonical display name for a Sofdec2 audio codec id. |
| `const fn audio_codec_extension(code: u32) -> &'static str` | Elementary stream file extension for a Sofdec2 audio codec id. |
| `const fn alpha_type_name(code: u32) -> Option<&'static str>` | Canonical display name for a Sofdec2 alpha mode id. |
| `const fn color_space_name(code: u32) -> Option<&'static str>` | Canonical display name for a Sofdec2 color space id. |

## `nierbindings::gameext::binary_files::wai_parser`

Zero-copy Wwise `.wai` audio index parser (`WwiseInfo`, `WwiseStreamInfo`, `WwiseVoiceInfo`).

Source: [wai_parser.rs](../../../../nams/nierbindings/src/gameext/binary_files/wai_parser.rs)

| Item | What it does |
| --- | --- |
| `const fn wai_language_name(hash: u32) -> Option<&'static str>` | Resolves a Wwise language FNV-1 hash to its canonical folder name. |
| `enum WaiKind` | Kind of `.wai` table stored in a `WaiView`. |
| `struct WaiDirectoryRef` | Directory partition entry inside a stream-index `.wai`. |
| `struct WaiStreamEntry` | `.wsp` stream entry inside a stream-index `.wai`. |
| `struct WaiEventEntry` | Wwise event entry inside an event-table `.wai` (`WwiseInfo.wai`). |
| `struct WaiView` | Zero-copy bounds-checked view over a `.wai` audio table. |
| `const fn WaiView::parse(bytes: &'a [u8]) -> Option<Self>` | Validates a `.wai` header and table spans over `bytes`. |
| `const fn WaiView::kind(&self) -> WaiKind` | Which `.wai` table layout this view holds. |
| `const fn WaiView::directory_count(&self) -> usize` | Number of directory entries (non-zero for stream-index `.wai`). |
| `const fn WaiView::wsp_name_count(&self) -> usize` | Number of `.wsp` base-name entries (non-zero for stream-index `.wai`). |
| `const fn WaiView::language_count(&self) -> usize` | Number of languages stored per record (non-zero for voice-durations `.wai`). |
| `const fn WaiView::entry_count(&self) -> usize` | Number of event, stream, or voice-duration records. |
| `const fn WaiView::language_hash(&self, index: usize) -> Option<u32>` | Wwise FNV-1 language hash at `index` when `Self::kind` is `WaiKind::VoiceDurations`. |
| `const fn WaiView::voice_hash(&self, entry_index: usize) -> Option<u32>` | Voice event hash at `entry_index` when `Self::kind` is `WaiKind::VoiceDurations`. |
| `const fn WaiView::voice_duration(&self, entry_index: usize, lang_index: usize) -> Option<f32>` | Voice duration in seconds for `entry_index` and `lang_index`. |
| `fn WaiView::voice_entries(&self) -> impl Iterator<Item = (usize, u32)> + 'a` | Lazy iterator over `(entry_index, hash)` pairs in a voice-durations `.wai`. |
| `const fn WaiView::directory(&self, index: usize) -> Option<WaiDirectoryRef<'a>>` | Directory entry `index` of a stream-index `.wai`. |
| `const fn WaiView::wsp_name(&self, index: usize) -> Option<&'a str>` | `.wsp` base name `index` of a stream-index `.wai`. |
| `const fn WaiView::event(&self, index: usize) -> Option<WaiEventEntry>` | Event entry `index` when `Self::kind` is `WaiKind::EventTable`. |
| `const fn WaiView::stream(&self, index: usize) -> Option<WaiStreamEntry>` | Stream entry `index` when `Self::kind` is `WaiKind::StreamIndex`. |
| `fn WaiView::wsp_filename(&self, entry: &WaiStreamEntry) -> Option<String>` | Formats the `.wsp` filename (without directory) for a stream entry. |
| `fn WaiView::stream_directory_name(&self, entry_index: usize) -> Option<&'a str>` | Directory name owning stream entry `entry_index`, if matched. |
| `fn WaiView::events(&self) -> impl Iterator<Item = WaiEventEntry> + 'a` | Lazy iterator over all event entries. |
| `fn WaiView::streams(&self) -> impl Iterator<Item = (usize, WaiStreamEntry)> + 'a` | Lazy iterator over all stream entries with their indices. |

## `nierbindings::gameext::binary_files::wem_info`

Binary `.wem` RIFF/WAVE header, waveform envelope, and PCM conversion helpers.

Source: [wem_info.rs](../../../../nams/nierbindings/src/gameext/binary_files/wem_info.rs)

| Item | What it does |
| --- | --- |
| `struct WemInfo` | Metadata decoded from a `.wem` RIFF `fmt ` chunk. |
| `fn WemInfo::duration_ms(&self) -> f64` | Length of the sound in milliseconds; `0.0` when sample rate is zero. |
| `const fn parse_wem(bytes: &[u8]) -> Option<WemInfo>` | Reads the `fmt ` chunk of a Wwise `.wem` container. |
| `const fn wem_format_tag(bytes: &[u8]) -> Option<u16>` | Reads the format tag from a `.wem` `fmt ` chunk (`0xFFFF` Vorbis, `0x0002` ADPCM, `0xFFFE`/`0x0001` PCM). |
| `fn check_playable_wem(bytes: &[u8]) -> Result<WemInfo, &'static str>` | Checks that a `.wem` can be handed to the sound engine, and says what is wrong if it cannot. |
| `fn encode_pcm_wav(channels: u16, sample_rate: u32, pcm_i16_le: &[u8]) -> Option<Vec<u8>>` | Wraps interleaved 16-bit signed little-endian PCM bytes in a standard RIFF `.wav` container. |
| `fn pcm_wem_to_wav(wem_bytes: &[u8]) -> Result<Vec<u8>, &'static str>` | Converts a PCM `.wem` (`0x0001` or `0xFFFE`) buffer into a standard 16-bit PCM `.wav`. |
| `fn wav_to_pcm_wem(wav_bytes: &[u8]) -> Result<Vec<u8>, &'static str>` | Converts a standard PCM or IEEE float `.wav` buffer into a Wwise 16-bit PCM `.wem` (`0xFFFE`). |
| `fn wem_waveform_peaks(bytes: &[u8], bins: usize) -> Option<Vec<f32>>` | Computes `bins` normalized (`0.0..=1.0`) waveform peaks from a PCM or Wwise Vorbis `.wem` buffer. |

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
| `struct Wmb3LodRef` | Borrowed view of one LOD entry inside a `Wmb3View`. |
| `struct Wmb3MaterialRef` | Borrowed view of one material record inside a `Wmb3View`. |
| `struct Wmb3TextureSlotRef` | Borrowed view of one material texture slot inside a `Wmb3View`. |
| `struct Wmb3RenderTriangle` | Decoded render triangle with positions, normals, UVs, material index, and mesh group index from a `Wmb3View`. |
| `struct Wmb3View` | Zero-copy bounds-checked view over a WMB3 byte slice with no unsafe pointer dereferences. |
| `const fn Wmb3View::parse(bytes: &'a [u8]) -> Option<Self>` | Validates a WMB3 header and table bounds over `bytes`; `None` when the magic is missing or the header is truncated. |
| `const fn Wmb3View::bytes(&self) -> &'a [u8]` | Underlying borrowed WMB3 bytes. |
| `const fn Wmb3View::version(&self) -> u32` | Header version word. |
| `const fn Wmb3View::flags(&self) -> u32` | Header flags word. |
| `const fn Wmb3View::bone_count(&self) -> u32` | Bone count recorded in the header. |
| `const fn Wmb3View::boneset_count(&self) -> u32` | Bone set count recorded in the header. |
| `const fn Wmb3View::vertex_group_count(&self) -> usize` | Bounded number of vertex group headers inside the buffer. |
| `const fn Wmb3View::mesh_count(&self) -> u32` | Mesh count recorded in the header. |
| `const fn Wmb3View::col_tree_nodes_count(&self) -> u32` | Collision tree node count recorded in the header. |
| `const fn Wmb3View::mesh_group_count(&self) -> usize` | Bounded number of mesh group records inside the buffer. |
| `const fn Wmb3View::lod_count(&self) -> usize` | Bounded number of LOD records inside the buffer. |
| `const fn Wmb3View::material_count(&self) -> usize` | Bounded number of material records inside the buffer. |
| `const fn Wmb3View::total_vertices_and_triangles(&self) -> (u64, u64)` | Sums vertex and triangle counts across all bounded vertex group headers. |
| `const fn Wmb3View::mesh_group_name(&self, index: usize) -> Option<&'a str>` | Borrowed name of mesh group `index`, or `None` when out of bounds. |
| `fn Wmb3View::mesh_group_names(&self) -> impl ExactSizeIterator<Item = &'a str> + 'a` | Lazy iterator over borrowed mesh group names in file order. |
| `const fn Wmb3View::lod(&self, index: usize) -> Option<Wmb3LodRef<'a>>` | Borrowed LOD record `index`, or `None` when out of bounds. |
| `fn Wmb3View::lods(&self) -> impl ExactSizeIterator<Item = Wmb3LodRef<'a>> + 'a` | Lazy iterator over borrowed LOD records in file order. |
| `const fn Wmb3View::material(&self, index: usize) -> Option<Wmb3MaterialRef<'a>>` | Borrowed material record `index`, or `None` when out of bounds. |
| `fn Wmb3View::materials(&self) -> impl ExactSizeIterator<Item = Wmb3MaterialRef<'a>> + 'a` | Lazy iterator over borrowed material records in file order. |
| `fn Wmb3View::material_textures(&self, index: usize) -> impl Iterator<Item = Wmb3TextureSlotRef<'a>> + '_` | Texture sampler bindings `(sampler, texture_id)` of material `index`. |
| `fn Wmb3View::material_albedo_texture_id(&self, index: usize) -> Option<u32>` | Best diffuse/albedo texture ID for material `index`, if present. |
| `fn Wmb3View::lod_mesh_group_indices(&self, lod_index: usize) -> Vec<u32>` | Returns deduplicated mesh group indices referenced by LOD entry `lod_index` in first-seen order. |
| `fn Wmb3View::extract_lod_index_triangles(&self, lod_index: usize, max_triangles: usize) -> Vec<Wmb3RenderTriangle>` | Extracts bounds-checked render triangles for LOD entry `lod_index`, capped at `max_triangles`. |
| `fn Wmb3View::extract_lod_triangles(&self, lod_level: u32, max_triangles: usize) -> Vec<Wmb3RenderTriangle>` | Extracts bounds-checked render triangles for `lod_level` (or the lowest available LOD), capped at `max_triangles`. |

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
