use std::error::Error;
use std::ffi::c_void;
use std::fmt;
use std::marker::PhantomData;
use std::mem::size_of;
use std::slice::from_raw_parts;
use std::str::from_utf8;

use nierbindings::abi::Abi;

use super::GraphicsBackend;
use crate::services::graphics::shader_bytecode_hash;

/// Pipeline stage of a shader handed to [`InitOptions::set_on_shader_create`](crate::InitOptions::set_on_shader_create).
#[repr(u32)]
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Abi)]
pub enum ShaderStage {
    Vertex = 0,
    Pixel = 1,
    Compute = 2,
}

impl ShaderStage {
    #[doc(hidden)]
    pub const fn from_raw(raw: u32) -> Option<Self> {
        match raw {
            0 => Some(Self::Vertex),
            1 => Some(Self::Pixel),
            2 => Some(Self::Compute),
            _ => None,
        }
    }
}

/// Reason [`ShaderCreate::override_bytecode`] rejected replacement bytecode.
#[repr(u32)]
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Abi)]
pub enum ShaderOverrideError {
    Empty = 1,
    TooLarge = 2,
    InvalidContainer = 3,
    StageMismatch = 4,
    UnsupportedFormat = 5,
    UnsupportedBindings = 6,
    InvalidChecksum = 7,
    Unavailable = 8,
}

impl ShaderOverrideError {
    #[doc(hidden)]
    pub const fn from_raw(raw: u32) -> Option<Self> {
        match raw {
            0 => None,
            1 => Some(Self::Empty),
            2 => Some(Self::TooLarge),
            3 => Some(Self::InvalidContainer),
            4 => Some(Self::StageMismatch),
            5 => Some(Self::UnsupportedFormat),
            6 => Some(Self::UnsupportedBindings),
            7 => Some(Self::InvalidChecksum),
            _ => Some(Self::Unavailable),
        }
    }
}

impl fmt::Display for ShaderOverrideError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => f.write_str("shader bytecode is empty"),
            Self::TooLarge => f.write_str("shader bytecode exceeds the size limit"),
            Self::InvalidContainer => f.write_str("invalid DXBC shader container"),
            Self::StageMismatch => f.write_str("shader bytecode stage does not match target stage"),
            Self::UnsupportedFormat => {
                f.write_str("shader bytecode format is not supported by the active backend")
            }
            Self::UnsupportedBindings => {
                f.write_str("shader declares resource slots outside the active root signature")
            }
            Self::InvalidChecksum => f.write_str("DXBC container checksum does not match bytecode"),
            Self::Unavailable => f.write_str("shader override sink is unavailable"),
        }
    }
}

impl Error for ShaderOverrideError {}

/// Host callback that validates and copies replacement shader bytecode before returning.
#[doc(hidden)]
pub type ShaderOverrideSink =
    extern "C" fn(ctx: *mut c_void, bytecode: *const u8, len: usize) -> u32;

/// Raw shader creation payload passed across the C ABI.
#[repr(C)]
#[non_exhaustive]
#[derive(Clone, Copy, Abi)]
pub struct ShaderCreateEvent {
    /// Byte size of this struct in the sender's ABI.
    pub size: u32,
    /// [`ShaderStage`] discriminant encoded as `u32`.
    pub stage: u32,
    /// [`GraphicsBackend`] discriminant encoded as `u32`.
    pub backend: u32,
    /// Non-zero when an earlier plugin already replaced the bytecode.
    pub overridden: u32,
    /// UTF-8 shader name without extension when known, or null.
    pub name: *const u8,
    /// Byte length of `name`.
    pub name_len: usize,
    /// Compiled bytecode currently about to be created.
    pub bytecode: *const u8,
    /// Byte length of `bytecode`.
    pub bytecode_len: usize,
    /// Initial compiled bytecode before any plugin override.
    pub source_bytecode: *const u8,
    /// Byte length of `source_bytecode`.
    pub source_bytecode_len: usize,
    #[doc(hidden)]
    pub set_bytecode: Option<ShaderOverrideSink>,
    #[doc(hidden)]
    pub set_bytecode_ctx: *mut c_void,
}

impl ShaderCreateEvent {
    #[doc(hidden)]
    #[allow(clippy::too_many_arguments)]
    pub const fn new(
        stage: ShaderStage,
        backend: GraphicsBackend,
        overridden: bool,
        name: *const u8,
        name_len: usize,
        bytecode: *const u8,
        bytecode_len: usize,
        source_bytecode: *const u8,
        source_bytecode_len: usize,
        set_bytecode: Option<ShaderOverrideSink>,
        set_bytecode_ctx: *mut c_void,
    ) -> Self {
        Self {
            size: size_of::<Self>() as u32,
            stage: stage as u32,
            backend: backend as u32,
            overridden: overridden as u32,
            name,
            name_len,
            bytecode,
            bytecode_len,
            source_bytecode,
            source_bytecode_len,
            set_bytecode,
            set_bytecode_ctx,
        }
    }
}

fn dxbc_header_checksum(bytes: &[u8]) -> Option<[u8; 16]> {
    if bytes.get(..4)? != b"DXBC" {
        return None;
    }
    bytes.get(4..20)?.try_into().ok()
}

/// Shader bytecode about to be created on D3D11 or D3D12, lent to
/// [`InitOptions::set_on_shader_create`](crate::InitOptions::set_on_shader_create) and valid only
/// during that call.
pub struct ShaderCreate<'a> {
    stage: ShaderStage,
    backend: GraphicsBackend,
    overridden: bool,
    name: Option<&'a str>,
    bytecode: &'a [u8],
    source_bytecode: &'a [u8],
    set_bytecode: Option<ShaderOverrideSink>,
    set_bytecode_ctx: *mut c_void,
    _marker: PhantomData<&'a mut ()>,
}

impl<'a> ShaderCreate<'a> {
    /// # Safety
    /// All non-null byte pointers in `event` must point to readable memory of their respective
    /// lengths for at least `'a`, and `set_bytecode_ctx` must remain valid for `'a`.
    pub(crate) unsafe fn from_raw(event: &'a ShaderCreateEvent) -> Option<Self> {
        let stage = ShaderStage::from_raw(event.stage)?;
        let backend = GraphicsBackend::from_raw(event.backend);
        let name = if !event.name.is_null()
            && event.name_len > 0
            && event.name_len <= isize::MAX as usize
        {
            // SAFETY: caller guarantees `name` covers `name_len` readable bytes for `'a`.
            from_utf8(unsafe { from_raw_parts(event.name, event.name_len) }).ok()
        } else {
            None
        };
        let bytecode = if !event.bytecode.is_null()
            && event.bytecode_len > 0
            && event.bytecode_len <= isize::MAX as usize
        {
            // SAFETY: caller guarantees `bytecode` covers `bytecode_len` readable bytes for `'a`.
            unsafe { from_raw_parts(event.bytecode, event.bytecode_len) }
        } else {
            &[]
        };
        let source_bytecode = if !event.source_bytecode.is_null()
            && event.source_bytecode_len > 0
            && event.source_bytecode_len <= isize::MAX as usize
        {
            // SAFETY: caller guarantees `source_bytecode` covers `source_bytecode_len` bytes for `'a`.
            unsafe { from_raw_parts(event.source_bytecode, event.source_bytecode_len) }
        } else {
            bytecode
        };
        Some(Self {
            stage,
            backend,
            overridden: event.overridden != 0,
            name,
            bytecode,
            source_bytecode,
            set_bytecode: event.set_bytecode,
            set_bytecode_ctx: event.set_bytecode_ctx,
            _marker: PhantomData,
        })
    }

    /// Pipeline stage of this shader.
    pub fn stage(&self) -> ShaderStage {
        self.stage
    }

    /// Active graphics backend creating this shader.
    pub fn backend(&self) -> GraphicsBackend {
        self.backend
    }

    /// Shader name without extension when known (library and blit shaders), or `None`.
    pub fn name(&self) -> Option<&str> {
        self.name
    }

    /// Bytecode handed to this callback (reflects an earlier plugin's override if any).
    pub fn bytecode(&self) -> &[u8] {
        self.bytecode
    }

    /// Initial bytecode before any plugin override.
    pub fn source_bytecode(&self) -> &[u8] {
        self.source_bytecode
    }

    /// DXBC header checksum (`bytes[4..20]`) of [`bytecode`](Self::bytecode), when valid DXBC.
    pub fn checksum(&self) -> Option<[u8; 16]> {
        dxbc_header_checksum(self.bytecode)
    }

    /// DXBC header checksum (`bytes[4..20]`) of [`source_bytecode`](Self::source_bytecode).
    pub fn source_checksum(&self) -> Option<[u8; 16]> {
        dxbc_header_checksum(self.source_bytecode)
    }

    /// 64-bit FNV-1a hash of [`bytecode`](Self::bytecode).
    pub fn bytecode_hash(&self) -> u64 {
        shader_bytecode_hash(self.bytecode)
    }

    /// 64-bit FNV-1a hash of [`source_bytecode`](Self::source_bytecode).
    pub fn source_bytecode_hash(&self) -> u64 {
        shader_bytecode_hash(self.source_bytecode)
    }

    /// Whether this shader has already been replaced by an earlier plugin or this callback.
    pub fn is_overridden(&self) -> bool {
        self.overridden
    }

    /// Validates and copies replacement bytecode into NAMS. Returns an error and leaves the shader
    /// unchanged if validation fails.
    pub fn override_bytecode(&mut self, bytecode: &[u8]) -> Result<(), ShaderOverrideError> {
        if bytecode.is_empty() {
            return Err(ShaderOverrideError::Empty);
        }
        let Some(sink) = self.set_bytecode else {
            return Err(ShaderOverrideError::Unavailable);
        };
        let status = sink(self.set_bytecode_ctx, bytecode.as_ptr(), bytecode.len());
        match ShaderOverrideError::from_raw(status) {
            None => {
                self.overridden = true;
                Ok(())
            }
            Some(err) => Err(err),
        }
    }
}
