//! Zero-copy DXBC shader container parser and reflection/disassembly reader.

#![forbid(unsafe_code)]

use std::fmt::Write as _;

use crate::gameext::bytes::Reader;

const DXBC_MAGIC: u32 = u32::from_le_bytes(*b"DXBC");
const DXBC_HEADER_SIZE: usize = 32;
const SIG_ELEM_SIZE: usize = 24;
const CBUFFER_DESC_SIZE: usize = 24;
const CSTR_CAP: usize = 256;
const _: () = assert!(size_of::<usize>() >= size_of::<u32>());

/// Shader pipeline stage encoded in `SHDR`/`SHEX`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DxbcStage {
    Pixel,
    Vertex,
    Geometry,
    Hull,
    Domain,
    Compute,
    Unknown(u16),
}

impl DxbcStage {
    /// Decodes a DXBC program type word (`word0 >> 16`).
    pub const fn from_raw(raw: u16) -> Self {
        match raw {
            0 => Self::Pixel,
            1 => Self::Vertex,
            2 => Self::Geometry,
            3 => Self::Hull,
            4 => Self::Domain,
            5 => Self::Compute,
            other => Self::Unknown(other),
        }
    }

    /// Short stage prefix used in shader profiles (`ps`, `vs`, `gs`, `hs`, `ds`, `cs`).
    pub const fn prefix(self) -> &'static str {
        match self {
            Self::Pixel => "ps",
            Self::Vertex => "vs",
            Self::Geometry => "gs",
            Self::Hull => "hs",
            Self::Domain => "ds",
            Self::Compute => "cs",
            Self::Unknown(_) => "sh",
        }
    }

    /// Human-readable shader stage label.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Pixel => "Pixel Shader",
            Self::Vertex => "Vertex Shader",
            Self::Geometry => "Geometry Shader",
            Self::Hull => "Hull Shader",
            Self::Domain => "Domain Shader",
            Self::Compute => "Compute Shader",
            Self::Unknown(_) => "Unknown Shader",
        }
    }
}

/// Borrowed FourCC chunk inside a [`DxbcView`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DxbcChunkRef<'a> {
    pub fourcc: [u8; 4],
    pub data: &'a [u8],
}

/// Decoded shader stage, Shader Model version, and token count from `SHDR`/`SHEX`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DxbcProgramInfo {
    pub stage: DxbcStage,
    pub major: u8,
    pub minor: u8,
    pub dword_count: u32,
}

/// Borrowed `ISGN`/`OSGN`/`PCSG` parameter element.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DxbcSigParam<'a> {
    pub semantic: &'a str,
    pub semantic_index: u32,
    pub system_value: u32,
    pub component_type: u32,
    pub register: u32,
    pub mask: u8,
    pub rw_mask: u8,
}

/// Borrowed `RDEF` bound resource entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DxbcResourceBinding<'a> {
    pub name: &'a str,
    pub input_type: u32,
    pub return_type: u32,
    pub dimension: u32,
    pub num_samples: u32,
    pub bind_point: u32,
    pub bind_count: u32,
    pub flags: u32,
}

/// Borrowed `RDEF` constant buffer descriptor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DxbcConstantBuffer<'a> {
    pub name: &'a str,
    pub size: u32,
    pub var_count: u32,
    pub var_offset: u32,
    pub flags: u32,
    pub cb_type: u32,
}

/// Borrowed `RDEF` constant buffer member variable.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DxbcVariable<'a> {
    pub name: &'a str,
    pub start_offset: u32,
    pub size: u32,
    pub flags: u32,
}

/// Decoded `STAT` shader statistics subset.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DxbcStats {
    pub instructions: u32,
    pub temp_registers: u32,
    pub float_ops: u32,
    pub int_ops: u32,
    pub uint_ops: u32,
    pub static_flow: u32,
    pub dynamic_flow: u32,
    pub texture_ops: u32,
    pub texture_loads: u32,
}

/// Zero-copy bounds-checked view over a DXBC shader container.
#[derive(Clone, Copy, Debug)]
pub struct DxbcView<'a> {
    bytes: &'a [u8],
    version: u32,
    chunk_count: usize,
}

impl<'a> DxbcView<'a> {
    /// Validates a DXBC header and chunk offset table over `bytes`.
    pub const fn parse(bytes: &'a [u8]) -> Option<Self> {
        if bytes.len() < DXBC_HEADER_SIZE {
            return None;
        }
        let r = Reader::new(bytes);
        let Some(magic) = r.u32_at(0) else {
            return None;
        };
        if magic != DXBC_MAGIC {
            return None;
        }
        let (Some(version), Some(total_size), Some(chunk_count)) =
            (r.u32_at(20), r.u32_at(24), r.u32_at(28))
        else {
            return None;
        };
        let total = total_size as usize;
        if total < DXBC_HEADER_SIZE || total > bytes.len() {
            return None;
        }
        let Some((bounded, _)) = bytes.split_at_checked(total) else {
            return None;
        };
        let count = chunk_count as usize;
        if !Reader::new(bounded).fits(DXBC_HEADER_SIZE, count, 4) {
            return None;
        }
        Some(Self {
            bytes: bounded,
            version,
            chunk_count: count,
        })
    }

    /// Underlying bounded DXBC bytes.
    pub const fn bytes(&self) -> &'a [u8] {
        self.bytes
    }

    /// Container format version word.
    pub const fn version(&self) -> u32 {
        self.version
    }

    /// 16-byte DXBC checksum stored in the container header.
    pub const fn checksum(&self) -> [u8; 16] {
        let mut out = [0u8; 16];
        let mut i = 0;
        while i < 16 {
            out[i] = self.bytes[4 + i];
            i += 1;
        }
        out
    }

    /// Number of FourCC chunks recorded in the container header.
    pub const fn chunk_count(&self) -> usize {
        self.chunk_count
    }

    /// Borrowed chunk at `index`, or `None` when out of bounds or truncated.
    pub const fn chunk(&self, index: usize) -> Option<DxbcChunkRef<'a>> {
        if index >= self.chunk_count {
            return None;
        }
        let r = Reader::new(self.bytes);
        let Some(offset) = r.u32_at(DXBC_HEADER_SIZE + index * 4) else {
            return None;
        };
        let start = offset as usize;
        let Some(tag_bytes) = r.bytes_at(start, 4) else {
            return None;
        };
        let Some(tag) = tag_bytes.first_chunk::<4>() else {
            return None;
        };
        let Some(size_at) = start.checked_add(4) else {
            return None;
        };
        let Some(size) = r.u32_at(size_at) else {
            return None;
        };
        let Some(data_at) = start.checked_add(8) else {
            return None;
        };
        let Some(data) = r.bytes_at(data_at, size as usize) else {
            return None;
        };
        Some(DxbcChunkRef { fourcc: *tag, data })
    }

    /// First chunk matching `fourcc`, if present.
    pub const fn find(&self, fourcc: &[u8; 4]) -> Option<&'a [u8]> {
        let wanted = u32::from_le_bytes(*fourcc);
        let mut i = 0;
        while i < self.chunk_count {
            if let Some(chunk) = self.chunk(i) {
                if u32::from_le_bytes(chunk.fourcc) == wanted {
                    return Some(chunk.data);
                }
            }
            i += 1;
        }
        None
    }

    /// Lazy iterator over all valid chunks in container order.
    pub fn chunks(&self) -> impl Iterator<Item = DxbcChunkRef<'a>> + 'a {
        let view = *self;
        (0..self.chunk_count).filter_map(move |i| view.chunk(i))
    }

    /// Program stage, Shader Model version, and token length from `SHEX` or `SHDR`.
    pub const fn program_info(&self) -> Option<DxbcProgramInfo> {
        let program = match self.find(b"SHEX") {
            Some(data) => data,
            None => match self.find(b"SHDR") {
                Some(data) => data,
                None => return None,
            },
        };
        let r = Reader::new(program);
        let (Some(ver_word), Some(dword_count)) = (r.u32_at(0), r.u32_at(4)) else {
            return None;
        };
        Some(DxbcProgramInfo {
            stage: DxbcStage::from_raw((ver_word >> 16) as u16),
            major: ((ver_word >> 4) & 0x0F) as u8,
            minor: (ver_word & 0x0F) as u8,
            dword_count,
        })
    }

    /// Compiler creator string stored in `RDEF`, if present.
    pub const fn creator(&self) -> Option<&'a str> {
        let Some(rdef) = self.find(b"RDEF") else {
            return None;
        };
        let r = Reader::new(rdef);
        let Some(off) = r.u32_at(24) else {
            return None;
        };
        r.cstr_until(off as usize, CSTR_CAP)
    }

    /// Decoded `STAT` shader statistics, if present.
    pub const fn stats(&self) -> Option<DxbcStats> {
        let Some(stat) = self.find(b"STAT") else {
            return None;
        };
        let r = Reader::new(stat);
        let (
            Some(instructions),
            Some(temp_registers),
            Some(float_ops),
            Some(int_ops),
            Some(uint_ops),
            Some(static_flow),
            Some(dynamic_flow),
            Some(texture_ops),
            Some(texture_loads),
        ) = (
            r.u32_at(0x00),
            r.u32_at(0x04),
            r.u32_at(0x10),
            r.u32_at(0x14),
            r.u32_at(0x18),
            r.u32_at(0x1C),
            r.u32_at(0x20),
            r.u32_at(0x38),
            r.u32_at(0x3C),
        )
        else {
            return None;
        };
        Some(DxbcStats {
            instructions,
            temp_registers,
            float_ops,
            int_ops,
            uint_ops,
            static_flow,
            dynamic_flow,
            texture_ops,
            texture_loads,
        })
    }

    /// Signature elements from `ISGN`, `OSGN`, or `PCSG`.
    pub fn signature(&self, fourcc: &[u8; 4]) -> Vec<DxbcSigParam<'a>> {
        let Some(sig) = self.find(fourcc) else {
            return Vec::new();
        };
        let r = Reader::new(sig);
        let Some(count) = r.u32_at(0).map(|n| n as usize) else {
            return Vec::new();
        };
        if !r.fits(8, count, SIG_ELEM_SIZE) {
            return Vec::new();
        }
        let mut out = Vec::with_capacity(count);
        for i in 0..count {
            let at = 8 + i * SIG_ELEM_SIZE;
            let (
                Some(name_off),
                Some(semantic_index),
                Some(system_value),
                Some(component_type),
                Some(register),
                Some(mask),
                Some(rw_mask),
            ) = (
                r.u32_at(at),
                r.u32_at(at + 4),
                r.u32_at(at + 8),
                r.u32_at(at + 12),
                r.u32_at(at + 16),
                r.u8_at(at + 20),
                r.u8_at(at + 21),
            )
            else {
                break;
            };
            let semantic = r.cstr_until(name_off as usize, CSTR_CAP).unwrap_or("");
            out.push(DxbcSigParam {
                semantic,
                semantic_index,
                system_value,
                component_type,
                register,
                mask,
                rw_mask,
            });
        }
        out
    }

    /// Bound resources parsed from `RDEF`.
    pub fn resources(&self) -> Vec<DxbcResourceBinding<'a>> {
        let Some(rdef) = self.find(b"RDEF") else {
            return Vec::new();
        };
        let r = Reader::new(rdef);
        let (Some(count), Some(offset), Some(target_ver)) =
            (r.u32_at(8), r.u32_at(12), r.u32_at(16))
        else {
            return Vec::new();
        };
        let major = (target_ver >> 8) & 0xFF;
        let minor = target_ver & 0xFF;
        let stride = if major > 5 || (major == 5 && minor >= 1) {
            40
        } else {
            32
        };
        let count = count as usize;
        let offset = offset as usize;
        if !r.fits(offset, count, stride) {
            return Vec::new();
        }
        let mut out = Vec::with_capacity(count);
        for i in 0..count {
            let at = offset + i * stride;
            let (
                Some(name_off),
                Some(input_type),
                Some(return_type),
                Some(dimension),
                Some(num_samples),
                Some(bind_point),
                Some(bind_count),
                Some(flags),
            ) = (
                r.u32_at(at),
                r.u32_at(at + 4),
                r.u32_at(at + 8),
                r.u32_at(at + 12),
                r.u32_at(at + 16),
                r.u32_at(at + 20),
                r.u32_at(at + 24),
                r.u32_at(at + 28),
            )
            else {
                break;
            };
            let name = r.cstr_until(name_off as usize, CSTR_CAP).unwrap_or("");
            out.push(DxbcResourceBinding {
                name,
                input_type,
                return_type,
                dimension,
                num_samples,
                bind_point,
                bind_count,
                flags,
            });
        }
        out
    }

    /// Constant buffer definitions parsed from `RDEF`.
    pub fn constant_buffers(&self) -> Vec<DxbcConstantBuffer<'a>> {
        let Some(rdef) = self.find(b"RDEF") else {
            return Vec::new();
        };
        let r = Reader::new(rdef);
        let (Some(count), Some(offset)) = (r.u32_at(0), r.u32_at(4)) else {
            return Vec::new();
        };
        let count = count as usize;
        let offset = offset as usize;
        if !r.fits(offset, count, CBUFFER_DESC_SIZE) {
            return Vec::new();
        }
        let mut out = Vec::with_capacity(count);
        for i in 0..count {
            let at = offset + i * CBUFFER_DESC_SIZE;
            let (
                Some(name_off),
                Some(var_count),
                Some(var_offset),
                Some(size),
                Some(flags),
                Some(cb_type),
            ) = (
                r.u32_at(at),
                r.u32_at(at + 4),
                r.u32_at(at + 8),
                r.u32_at(at + 12),
                r.u32_at(at + 16),
                r.u32_at(at + 20),
            )
            else {
                break;
            };
            let name = r.cstr_until(name_off as usize, CSTR_CAP).unwrap_or("");
            out.push(DxbcConstantBuffer {
                name,
                size,
                var_count,
                var_offset,
                flags,
                cb_type,
            });
        }
        out
    }

    /// Member variables for a constant buffer returned by [`Self::constant_buffers`].
    pub fn cbuffer_variables(&self, cbuffer: &DxbcConstantBuffer<'_>) -> Vec<DxbcVariable<'a>> {
        let Some(rdef) = self.find(b"RDEF") else {
            return Vec::new();
        };
        let r = Reader::new(rdef);
        let has_rd11 = r.bytes_at(28, 4) == Some(b"RD11".as_slice());
        let stride = if has_rd11 { 40 } else { 24 };
        let count = cbuffer.var_count as usize;
        let offset = cbuffer.var_offset as usize;
        if !r.fits(offset, count, stride) {
            return Vec::new();
        }
        let mut out = Vec::with_capacity(count);
        for i in 0..count {
            let at = offset + i * stride;
            let (Some(name_off), Some(start_offset), Some(size), Some(flags)) = (
                r.u32_at(at),
                r.u32_at(at + 4),
                r.u32_at(at + 8),
                r.u32_at(at + 12),
            )
            else {
                break;
            };
            let name = r.cstr_until(name_off as usize, CSTR_CAP).unwrap_or("");
            out.push(DxbcVariable {
                name,
                start_offset,
                size,
                flags,
            });
        }
        out
    }

    /// Formats a readable reflection and SM4/SM5 bytecode listing.
    pub fn format_listing(&self) -> String {
        let mut out = String::new();
        if let Some(info) = self.program_info() {
            let _ = writeln!(
                out,
                "// {} ({}_{}_{})",
                info.stage.name(),
                info.stage.prefix(),
                info.major,
                info.minor
            );
        }
        if let Some(creator) = self.creator()
            && !creator.is_empty()
        {
            let _ = writeln!(out, "// Generated by {creator}");
        }
        let digest = self.checksum();
        let _ = write!(out, "// Checksum: ");
        for byte in digest {
            let _ = write!(out, "{byte:02x}");
        }
        out.push('\n');
        let chunks: Vec<String> = self
            .chunks()
            .map(|c| format!("{}({}B)", String::from_utf8_lossy(&c.fourcc), c.data.len()))
            .collect();
        let _ = writeln!(out, "// Chunks: {}\n", chunks.join(", "));

        let cbuffers = self.constant_buffers();
        if !cbuffers.is_empty() {
            let _ = writeln!(out, "// Constant Buffers:");
            let mut vars_emitted = 0usize;
            for cb in &cbuffers {
                let _ = writeln!(out, "cbuffer {} {{ // {} bytes", cb.name, cb.size);
                for var in self.cbuffer_variables(cb) {
                    if vars_emitted >= 4096 {
                        let _ = writeln!(out, "    // ... variable listing cap reached");
                        break;
                    }
                    vars_emitted += 1;
                    let _ = writeln!(
                        out,
                        "    // offset={:<4} size={:<4} {}",
                        var.start_offset, var.size, var.name
                    );
                }
                let _ = writeln!(out, "}}");
            }
            out.push('\n');
        }

        let resources = self.resources();
        if !resources.is_empty() {
            let _ = writeln!(out, "// Resource Bindings:");
            let _ = writeln!(
                out,
                "// {:<28} {:<12} {:<12} {:<6} {}",
                "Name", "Type", "Dim", "Bind", "Count"
            );
            for res in &resources {
                let _ = writeln!(
                    out,
                    "// {:<28} {:<12} {:<12} {:<6} {}",
                    res.name,
                    resource_type_name(res.input_type),
                    resource_dim_name(res.dimension),
                    bind_register_name(res.input_type, res.bind_point),
                    res.bind_count
                );
            }
            out.push('\n');
        }

        for (title, tag) in [
            ("Input Signature", b"ISGN"),
            ("Output Signature", b"OSGN"),
            ("Patch Constant Signature", b"PCSG"),
        ] {
            let sig = self.signature(tag);
            if sig.is_empty() {
                continue;
            }
            let _ = writeln!(out, "// {title}:");
            for elem in &sig {
                let _ = writeln!(
                    out,
                    "//   {}{:<3} reg={:<2} mask={:<4} used={:<4} type={}",
                    elem.semantic,
                    elem.semantic_index,
                    elem.register,
                    format_mask(elem.mask),
                    format_mask(elem.rw_mask),
                    component_type_name(elem.component_type)
                );
            }
            out.push('\n');
        }

        if let Some(stats) = self.stats() {
            let _ = writeln!(
                out,
                "// Stats: {} instructions, {} temp regs, {} float, {} int, {} uint, {} tex, {} ld, {} static flow, {} dynamic flow\n",
                stats.instructions,
                stats.temp_registers,
                stats.float_ops,
                stats.int_ops,
                stats.uint_ops,
                stats.texture_ops,
                stats.texture_loads,
                stats.static_flow,
                stats.dynamic_flow
            );
        }

        if let Some(program) = self.find(b"SHEX").or_else(|| self.find(b"SHDR")) {
            disassemble_bytecode(program, &mut out);
        }
        out
    }
}

const fn resource_type_name(kind: u32) -> &'static str {
    match kind {
        0 => "cbuffer",
        1 => "tbuffer",
        2 => "texture",
        3 => "sampler",
        4 => "uav_rwtyped",
        5 => "structured",
        6 => "uav_rwstruct",
        7 => "byteaddress",
        8 => "uav_rwbyte",
        9 => "uav_append",
        10 => "uav_consume",
        11 => "uav_counter",
        _ => "unknown",
    }
}

const fn resource_dim_name(dim: u32) -> &'static str {
    match dim {
        0 => "na",
        1 => "buffer",
        2 => "1d",
        3 => "1darray",
        4 => "2d",
        5 => "2darray",
        6 => "2dms",
        7 => "2dmsarray",
        8 => "3d",
        9 => "cube",
        10 => "cubearray",
        _ => "other",
    }
}

fn bind_register_name(kind: u32, slot: u32) -> String {
    let prefix = match kind {
        0 => "cb",
        3 => "s",
        4 | 6 | 8 | 9 | 10 | 11 => "u",
        _ => "t",
    };
    format!("{prefix}{slot}")
}

const fn component_type_name(ty: u32) -> &'static str {
    match ty {
        1 => "uint",
        2 => "int",
        3 => "float",
        _ => "unknown",
    }
}

fn format_mask(mask: u8) -> String {
    let mut s = String::with_capacity(4);
    if mask & 1 != 0 {
        s.push('x');
    }
    if mask & 2 != 0 {
        s.push('y');
    }
    if mask & 4 != 0 {
        s.push('z');
    }
    if mask & 8 != 0 {
        s.push('w');
    }
    if s.is_empty() {
        s.push('-');
    }
    s
}

const fn opcode_name(op: u32) -> &'static str {
    match op {
        0 => "add",
        1 => "and",
        2 => "break",
        3 => "breakc",
        4 => "call",
        5 => "callc",
        6 => "case",
        7 => "continue",
        8 => "continuec",
        9 => "cut",
        10 => "default",
        11 => "deriv_rtx",
        12 => "deriv_rty",
        13 => "discard",
        14 => "div",
        15 => "dp2",
        16 => "dp3",
        17 => "dp4",
        18 => "else",
        19 => "emit",
        20 => "emitthencut",
        21 => "endif",
        22 => "endloop",
        23 => "endswitch",
        24 => "eq",
        25 => "exp",
        26 => "frc",
        27 => "ftoi",
        28 => "ftou",
        29 => "ge",
        30 => "iadd",
        31 => "if",
        32 => "ieq",
        33 => "ige",
        34 => "ilt",
        35 => "imad",
        36 => "imax",
        37 => "imin",
        38 => "imul",
        39 => "ine",
        40 => "ineg",
        41 => "ishl",
        42 => "ishr",
        43 => "itof",
        44 => "label",
        45 => "ld",
        46 => "ldms",
        47 => "log",
        48 => "loop",
        49 => "lt",
        50 => "mad",
        51 => "min",
        52 => "max",
        53 => "customdata",
        54 => "mov",
        55 => "movc",
        56 => "mul",
        57 => "ne",
        58 => "nop",
        59 => "not",
        60 => "or",
        61 => "resinfo",
        62 => "ret",
        63 => "retc",
        64 => "round_ne",
        65 => "round_ni",
        66 => "round_pi",
        67 => "round_z",
        68 => "rsq",
        69 => "sample",
        70 => "sample_c",
        71 => "sample_c_lz",
        72 => "sample_l",
        73 => "sample_d",
        74 => "sample_b",
        75 => "sqrt",
        76 => "switch",
        77 => "sincos",
        78 => "udiv",
        79 => "ult",
        80 => "uge",
        81 => "umul",
        82 => "umad",
        83 => "umax",
        84 => "umin",
        85 => "ushr",
        86 => "utof",
        87 => "xor",
        88 => "dcl_resource",
        89 => "dcl_constantbuffer",
        90 => "dcl_sampler",
        91 => "dcl_indexrange",
        92 => "dcl_gsoutputprimitive",
        93 => "dcl_gsinputprimitive",
        94 => "dcl_maxoutputvertexcount",
        95 => "dcl_input",
        96 => "dcl_input_sgv",
        97 => "dcl_input_siv",
        98 => "dcl_input_ps",
        99 => "dcl_input_ps_sgv",
        100 => "dcl_input_ps_siv",
        101 => "dcl_output",
        102 => "dcl_output_sgv",
        103 => "dcl_output_siv",
        104 => "dcl_temps",
        105 => "dcl_indexableTemp",
        106 => "dcl_globalFlags",
        108 => "lod",
        109 => "gather4",
        110 => "samplepos",
        111 => "sampleinfo",
        115 => "hs_decls",
        116 => "hs_control_point_phase",
        117 => "hs_fork_phase",
        118 => "hs_join_phase",
        134 => "deriv_rtx_coarse",
        135 => "deriv_rtx_fine",
        136 => "deriv_rty_coarse",
        137 => "deriv_rty_fine",
        138 => "gather4_c",
        139 => "gather4_po",
        140 => "gather4_po_c",
        141 => "rcp",
        142 => "f32tof16",
        143 => "f16tof32",
        147 => "dcl_uav_typed",
        148 => "dcl_uav_raw",
        149 => "dcl_uav_structured",
        150 => "dcl_thread_group",
        151 => "dcl_resource_raw",
        152 => "dcl_resource_structured",
        153 => "ld_uav_typed",
        154 => "store_uav_typed",
        155 => "ld_raw",
        156 => "store_raw",
        157 => "ld_structured",
        158 => "store_structured",
        159 => "atomic_and",
        160 => "atomic_or",
        161 => "atomic_xor",
        162 => "atomic_cmp_store",
        163 => "atomic_iadd",
        164 => "atomic_imax",
        165 => "atomic_imin",
        166 => "atomic_umax",
        167 => "atomic_umin",
        168 => "imm_atomic_alloc",
        169 => "imm_atomic_consume",
        177 => "sync",
        _ => "op",
    }
}

const fn operand_reg_prefix(kind: u32) -> &'static str {
    match kind {
        0 => "r",
        1 => "v",
        2 => "o",
        3 => "x",
        4 => "l",
        5 => "l64",
        6 => "s",
        7 => "t",
        8 => "cb",
        9 => "icb",
        10 => "label",
        11 => "vPrim",
        12 => "oDepth",
        13 => "null",
        14 => "rasterizer",
        15 => "oMask",
        16 => "m",
        30 => "u",
        31 => "g",
        32 => "vThreadID",
        33 => "vThreadGroupID",
        34 => "vThreadIDInGroup",
        35 => "vCoverage",
        36 => "vThreadIDInGroupFlattened",
        _ => "reg",
    }
}

fn format_swizzle(token: u32) -> String {
    let comps = token & 0x3;
    if comps == 0 {
        return String::new();
    }
    if comps == 1 {
        return ".x".to_owned();
    }
    let mode = (token >> 2) & 0x3;
    const XYZW: [char; 4] = ['x', 'y', 'z', 'w'];
    match mode {
        0 => {
            let mask = ((token >> 4) & 0xF) as u8;
            let mut s = String::from(".");
            for (bit, ch) in XYZW.iter().enumerate() {
                if mask & (1 << bit) != 0 {
                    s.push(*ch);
                }
            }
            s
        }
        1 => {
            let swiz = (token >> 4) & 0xFF;
            let mut s = String::from(".");
            for i in 0..4 {
                s.push(XYZW[((swiz >> (i * 2)) & 3) as usize]);
            }
            s
        }
        2 => {
            let lane = ((token >> 4) & 3) as usize;
            format!(".{}", XYZW[lane])
        }
        _ => String::new(),
    }
}

fn disassemble_bytecode(program: &[u8], out: &mut String) {
    let r = Reader::new(program);
    let (Some(ver), Some(total_words)) = (r.u32_at(0), r.u32_at(4)) else {
        return;
    };
    let stage = DxbcStage::from_raw((ver >> 16) as u16);
    let major = (ver >> 4) & 0xF;
    let minor = ver & 0xF;
    let _ = writeln!(out, "{}_{}_{}", stage.prefix(), major, minor);

    let max_words = (program.len() / 4).min(total_words as usize);
    let mut at = 2usize;
    let mut indent = 0usize;
    let mut emitted = 0usize;
    while at < max_words && emitted < 4096 {
        let Some(token) = r.u32_at(at * 4) else {
            break;
        };
        let op = token & 0x7FF;
        let len = if op == 53 {
            let Some(custom_len) = at
                .checked_add(1)
                .and_then(|w| w.checked_mul(4))
                .and_then(|off| r.u32_at(off))
            else {
                break;
            };
            let custom_len = custom_len as usize;
            if custom_len < 2 {
                break;
            }
            custom_len
        } else {
            ((token >> 24) & 0x7F) as usize
        };
        let Some(inst_end) = at.checked_add(len) else {
            break;
        };
        if len == 0 || inst_end > max_words {
            break;
        }
        if matches!(op, 18 | 21 | 22 | 23) {
            indent = indent.saturating_sub(1);
        }
        for _ in 0..indent {
            out.push_str("  ");
        }
        if op == 53 {
            let _ = writeln!(
                out,
                "dcl_immediateConstantBuffer {{ /* {} dwords */ }}",
                len.saturating_sub(2)
            );
        } else {
            let name = opcode_name(op);
            let sat = if op < 88 && (token & (1 << 13)) != 0 {
                "_sat"
            } else {
                ""
            };
            if name == "op" {
                let _ = write!(out, "op_{op}{sat}");
            } else {
                let _ = write!(out, "{name}{sat}");
            }
            if op == 104 {
                if at + 1 < inst_end
                    && let Some(n) = r.u32_at((at + 1) * 4)
                {
                    let _ = write!(out, " {n}");
                }
            } else {
                let mut cur = at + 1;
                let mut ext_flag = (token & (1 << 31)) != 0;
                while ext_flag && cur < inst_end {
                    let Some(ext) = r.u32_at(cur * 4) else {
                        break;
                    };
                    ext_flag = (ext & (1 << 31)) != 0;
                    cur += 1;
                }
                let mut first = true;
                while cur < inst_end {
                    let Some(op_tok) = r.u32_at(cur * 4) else {
                        break;
                    };
                    cur += 1;
                    let kind = (op_tok >> 12) & 0xFF;
                    let index_dim = (op_tok >> 20) & 0x3;
                    let mut op_ext = (op_tok & (1 << 31)) != 0;
                    let mut neg = false;
                    let mut abs = false;
                    while op_ext && cur < inst_end {
                        let Some(ext) = r.u32_at(cur * 4) else {
                            break;
                        };
                        if (ext & 0x3F) == 1 {
                            neg = (ext & (1 << 6)) != 0;
                            abs = (ext & (1 << 7)) != 0;
                        }
                        op_ext = (ext & (1 << 31)) != 0;
                        cur += 1;
                    }
                    if first {
                        out.push(' ');
                        first = false;
                    } else {
                        out.push_str(", ");
                    }
                    if neg {
                        out.push('-');
                    }
                    if abs {
                        out.push('|');
                    }
                    if kind == 4 {
                        let comps = if (op_tok & 0x3) == 1 { 1 } else { 4 };
                        out.push_str("l(");
                        for c in 0..comps {
                            if cur >= inst_end {
                                break;
                            }
                            if c > 0 {
                                out.push_str(", ");
                            }
                            if let Some(bits) = r.u32_at(cur * 4) {
                                let val = f32::from_bits(bits);
                                if val.is_finite()
                                    && (val == 0.0 || val.abs() >= 1e-6 && val.abs() < 1e7)
                                {
                                    let _ = write!(out, "{val:.6}");
                                } else {
                                    let _ = write!(out, "0x{bits:08x}");
                                }
                                cur += 1;
                            }
                        }
                        out.push(')');
                    } else {
                        out.push_str(operand_reg_prefix(kind));
                        for dim in 0..index_dim {
                            let rep = (op_tok >> (22 + dim * 3)) & 0x7;
                            match rep {
                                0 => {
                                    if cur < inst_end
                                        && let Some(idx) = r.u32_at(cur * 4)
                                    {
                                        if dim == 0 {
                                            let _ = write!(out, "{idx}");
                                        } else {
                                            let _ = write!(out, "[{idx}]");
                                        }
                                        cur += 1;
                                    }
                                }
                                1 => {
                                    if cur + 1 < inst_end
                                        && let (Some(lo), Some(hi)) =
                                            (r.u32_at(cur * 4), r.u32_at((cur + 1) * 4))
                                    {
                                        let _ = write!(
                                            out,
                                            "[0x{:x}]",
                                            (u64::from(hi) << 32) | u64::from(lo)
                                        );
                                        cur += 2;
                                    }
                                }
                                _ => {
                                    out.push_str("[rel]");
                                    cur = inst_end;
                                    break;
                                }
                            }
                        }
                        let swiz = format_swizzle(op_tok);
                        out.push_str(&swiz);
                    }
                    if abs {
                        out.push('|');
                    }
                }
            }
            out.push('\n');
        }
        if matches!(op, 18 | 31 | 48 | 76) {
            indent = indent.saturating_add(1).min(32);
        }
        at = inst_end;
        emitted += 1;
    }
    if at < max_words {
        let _ = writeln!(out, "// ... truncated ({at}/{max_words} dwords)");
    }
}
