use std::ffi::c_void;
use std::marker::PhantomData;
use std::mem::{ManuallyDrop, MaybeUninit, offset_of, size_of, transmute};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::ptr::{copy_nonoverlapping, null_mut, read_unaligned};

use nierbindings::abi::Abi;
use nierbindings::game_globals;
use windows::Win32::Graphics::Direct3D12::{
    D3D12_CPU_DESCRIPTOR_HANDLE, D3D12_RESOURCE_STATES, ID3D12CommandQueue, ID3D12Device,
    ID3D12GraphicsCommandList, ID3D12Resource,
};
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT;
use windows::Win32::Graphics::Dxgi::IDXGISwapChain3;

use super::render::{PassAt, PassPoint, RenderPassError};
use crate::abi::has_game_base;
use crate::events::GraphicsBackend;
use crate::plugin::plugin_name;

pub const GRAPHICS_SUPPRESS_RT_SUN_SHADOWS: u64 = 1 << 0;
pub const GRAPHICS_SUPPRESS_RTAO: u64 = 1 << 1;
pub const GRAPHICS_SUPPRESS_RT_WATER_REFLECTIONS: u64 = 1 << 2;
pub const GRAPHICS_SUPPRESS_UPSCALER: u64 = 1 << 3;
pub const GRAPHICS_SUPPRESS_SHADOW_MAPS: u64 = 1 << 4;
pub const GRAPHICS_SUPPRESS_MAIN_OPAQUE_DRAWS: u64 = 1 << 5;
pub const GRAPHICS_SUPPRESS_SSAO: u64 = 1 << 6;
pub const GRAPHICS_SUPPRESS_VOLUMETRIC_LIGHT: u64 = 1 << 7;
pub const GRAPHICS_SUPPRESS_MOTION_BLUR: u64 = 1 << 8;
pub const GRAPHICS_SUPPRESS_BLOOM: u64 = 1 << 9;
pub const GRAPHICS_SUPPRESS_TONEMAP: u64 = 1 << 10;
pub const GRAPHICS_SUPPRESS_SUBSURFACE: u64 = 1 << 11;
pub const GRAPHICS_SUPPRESS_DOF: u64 = 1 << 12;
pub const GRAPHICS_SUPPRESS_FXAA: u64 = 1 << 13;
pub const GRAPHICS_SUPPRESS_MSAA: u64 = 1 << 14;
pub const GRAPHICS_SUPPRESS_SMAA: u64 = 1 << 15;

pub const GRAPHICS_PIPELINE_KEEP_VELOCITY_PASS: u32 = 1 << 0;
pub const GRAPHICS_PIPELINE_FORCE_GBUFFER: u32 = 1 << 1;
pub const GRAPHICS_PIPELINE_USE_UPSCALED_OUTPUT: u32 = 1 << 2;

pub const GRAPHICS_CULL_DISABLE_CAMERA: u32 = 1 << 0;
pub const GRAPHICS_CULL_DISABLE_MANUAL: u32 = 1 << 1;
pub const GRAPHICS_CULL_FORCE_HQ_SHADOW_MESHES: u32 = 1 << 2;
pub const GRAPHICS_CULL_FORCE_ALL_SHADOW_CASTERS: u32 = 1 << 3;

pub const GRAPHICS_RT_SCENE_KEEP_TLAS: u32 = 1 << 0;
pub const GRAPHICS_RT_SCENE_CAPTURE_MAIN_PASS: u32 = 1 << 1;
pub const GRAPHICS_RT_SCENE_INCLUDE_NON_OPAQUE: u32 = 1 << 2;

pub const GRAPHICS_JITTER_MODE_DEFAULT: u32 = 0;
pub const GRAPHICS_JITTER_MODE_PLUGIN: u32 = 1;
pub const GRAPHICS_JITTER_MODE_DISABLED: u32 = 2;

pub const RT_INSTANCE_FLAG_OPAQUE: u32 = 1 << 0;
pub const RT_INSTANCE_FLAG_SKINNED: u32 = 1 << 1;
pub const RT_INSTANCE_FLAG_NON_OPAQUE: u32 = 1 << 2;
pub const RT_INSTANCE_FLAG_NORMAL_IS_TANGENT: u32 = 1 << 3;
pub const RT_INSTANCE_MAX_TEXTURES: usize = 4;

pub const D3D12_DRAW_CALLBACK_MATCH_PIXEL_SHADER: u32 = 1 << 0;
pub const D3D12_DRAW_CALLBACK_MATCH_VERTEX_SHADER: u32 = 1 << 1;
pub const D3D12_DRAW_CALLBACK_MATCH_SOURCE_HASH: u32 = 1 << 2;
pub const D3D12_DRAW_CALLBACK_ALLOW_COMMAND_LIST: u32 = 1 << 3;

const FNV1A_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
const FNV1A_PRIME: u64 = 0x0000_0100_0000_01b3;

pub const fn shader_bytecode_hash(bytes: &[u8]) -> u64 {
    let mut hash = FNV1A_OFFSET;
    let mut i = 0;
    while i < bytes.len() {
        hash ^= bytes[i] as u64;
        hash = hash.wrapping_mul(FNV1A_PRIME);
        i += 1;
    }
    hash
}

pub const fn material_name_hash(name: &str) -> u64 {
    if name.is_empty() {
        return 0;
    }
    shader_bytecode_hash(name.as_bytes())
}

/// Identifies a frame render target exposed to D3D12 pass callbacks.
#[repr(u32)]
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Abi)]
pub enum FrameTargetId {
    SceneColor = 0,
    SceneDepth = 1,
    LinearDepth = 2,
    Velocity = 3,
    ShadowMask = 4,
    AmbientOcclusion = 5,
    Bloom = 6,
    UpscaledScene = 7,
    BackBuffer = 8,
    UiTarget = 9,
    ShadowAtlas = 10,
    GBufferNormal = 11,
    GBufferMaterial = 12,
    DlssMotion = 13,
    DlssDepth = 14,
    DlssReactive = 15,
    SwapChainBackBuffer = 16,
    BackBufferHdr = 17,
    SceneColorPrevious = 18,
    SceneColorSpare = 19,
    CapturedCommon = 20,
    CapturedPreEffects = 21,
    SubsurfaceSkin = 22,
    HiZ = 23,
    GBufferMisc = 24,
    Bloom0 = 25,
    SaoHalf0 = 26,
    SaoHalf1 = 27,
}

impl FrameTargetId {
    pub const COUNT: usize = 28;

    pub const fn from_raw(raw: u32) -> Option<Self> {
        match raw {
            0 => Some(Self::SceneColor),
            1 => Some(Self::SceneDepth),
            2 => Some(Self::LinearDepth),
            3 => Some(Self::Velocity),
            4 => Some(Self::ShadowMask),
            5 => Some(Self::AmbientOcclusion),
            6 => Some(Self::Bloom),
            7 => Some(Self::UpscaledScene),
            8 => Some(Self::BackBuffer),
            9 => Some(Self::UiTarget),
            10 => Some(Self::ShadowAtlas),
            11 => Some(Self::GBufferNormal),
            12 => Some(Self::GBufferMaterial),
            13 => Some(Self::DlssMotion),
            14 => Some(Self::DlssDepth),
            15 => Some(Self::DlssReactive),
            16 => Some(Self::SwapChainBackBuffer),
            17 => Some(Self::BackBufferHdr),
            18 => Some(Self::SceneColorPrevious),
            19 => Some(Self::SceneColorSpare),
            20 => Some(Self::CapturedCommon),
            21 => Some(Self::CapturedPreEffects),
            22 => Some(Self::SubsurfaceSkin),
            23 => Some(Self::HiZ),
            24 => Some(Self::GBufferMisc),
            25 => Some(Self::Bloom0),
            26 => Some(Self::SaoHalf0),
            27 => Some(Self::SaoHalf1),
            _ => None,
        }
    }
}

/// Raw D3D12 render target description passed across the C ABI.
#[repr(C)]
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Abi)]
pub struct D3d12TargetInfo {
    pub size: u32,
    pub width: u32,
    pub height: u32,
    pub dxgi_format: i32,
    pub sample_count: u32,
    pub current_state: i32,
    pub resource: *mut c_void,
    pub srv_cpu: usize,
    pub rtv_cpu: usize,
    pub dsv_cpu: usize,
    pub uav_cpu: usize,
}

impl D3d12TargetInfo {
    #[doc(hidden)]
    #[allow(clippy::too_many_arguments)]
    pub const fn new(
        width: u32,
        height: u32,
        dxgi_format: i32,
        sample_count: u32,
        current_state: i32,
        resource: *mut c_void,
        srv_cpu: usize,
        rtv_cpu: usize,
        dsv_cpu: usize,
        uav_cpu: usize,
    ) -> Self {
        Self {
            size: size_of::<Self>() as u32,
            width,
            height,
            dxgi_format,
            sample_count,
            current_state,
            resource,
            srv_cpu,
            rtv_cpu,
            dsv_cpu,
            uav_cpu,
        }
    }
}

impl Default for D3d12TargetInfo {
    fn default() -> Self {
        Self {
            size: size_of::<Self>() as u32,
            width: 0,
            height: 0,
            dxgi_format: 0,
            sample_count: 1,
            current_state: 0,
            resource: null_mut(),
            srv_cpu: 0,
            rtv_cpu: 0,
            dsv_cpu: 0,
            uav_cpu: 0,
        }
    }
}

/// Borrowed view of a D3D12 frame target valid for the duration of a pass callback.
pub struct D3d12TargetView<'a> {
    info: D3d12TargetInfo,
    resource: ManuallyDrop<Option<ID3D12Resource>>,
    _life: PhantomData<&'a *const ()>,
}

impl D3d12TargetView<'_> {
    fn from_info(info: D3d12TargetInfo) -> Self {
        // SAFETY: `Option<ID3D12Resource>` is a transparent nullable COM pointer; `ManuallyDrop`
        // prevents releasing a reference owned by the host.
        let resource = unsafe {
            ManuallyDrop::new(transmute::<*mut c_void, Option<ID3D12Resource>>(
                info.resource,
            ))
        };
        Self {
            info,
            resource,
            _life: PhantomData,
        }
    }

    pub fn resource(&self) -> Option<&ID3D12Resource> {
        self.resource.as_ref()
    }

    pub const fn dimensions(&self) -> (u32, u32) {
        (self.info.width, self.info.height)
    }

    pub const fn format(&self) -> DXGI_FORMAT {
        DXGI_FORMAT(self.info.dxgi_format)
    }

    pub const fn sample_count(&self) -> u32 {
        self.info.sample_count
    }

    pub const fn state(&self) -> D3D12_RESOURCE_STATES {
        D3D12_RESOURCE_STATES(self.info.current_state)
    }

    pub const fn srv_handle(&self) -> Option<D3D12_CPU_DESCRIPTOR_HANDLE> {
        if self.info.srv_cpu != 0 {
            Some(D3D12_CPU_DESCRIPTOR_HANDLE {
                ptr: self.info.srv_cpu,
            })
        } else {
            None
        }
    }

    pub const fn rtv_handle(&self) -> Option<D3D12_CPU_DESCRIPTOR_HANDLE> {
        if self.info.rtv_cpu != 0 {
            Some(D3D12_CPU_DESCRIPTOR_HANDLE {
                ptr: self.info.rtv_cpu,
            })
        } else {
            None
        }
    }

    pub const fn dsv_handle(&self) -> Option<D3D12_CPU_DESCRIPTOR_HANDLE> {
        if self.info.dsv_cpu != 0 {
            Some(D3D12_CPU_DESCRIPTOR_HANDLE {
                ptr: self.info.dsv_cpu,
            })
        } else {
            None
        }
    }

    pub const fn uav_handle(&self) -> Option<D3D12_CPU_DESCRIPTOR_HANDLE> {
        if self.info.uav_cpu != 0 {
            Some(D3D12_CPU_DESCRIPTOR_HANDLE {
                ptr: self.info.uav_cpu,
            })
        } else {
            None
        }
    }
}

/// Raw DXR top-level acceleration structure metadata passed across the C ABI.
#[repr(C)]
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Abi)]
pub struct D3d12TlasInfo {
    pub size: u32,
    pub instance_count: u32,
    pub rigid_instances: u32,
    pub skinned_instances: u32,
    pub gpu_address: u64,
    pub resource: *mut c_void,
    pub srv_cpu: usize,
    pub frame_index: u64,
}

impl D3d12TlasInfo {
    #[doc(hidden)]
    #[allow(clippy::too_many_arguments)]
    pub const fn new(
        instance_count: u32,
        rigid_instances: u32,
        skinned_instances: u32,
        gpu_address: u64,
        resource: *mut c_void,
        srv_cpu: usize,
        frame_index: u64,
    ) -> Self {
        Self {
            size: size_of::<Self>() as u32,
            instance_count,
            rigid_instances,
            skinned_instances,
            gpu_address,
            resource,
            srv_cpu,
            frame_index,
        }
    }
}

impl Default for D3d12TlasInfo {
    fn default() -> Self {
        Self {
            size: size_of::<Self>() as u32,
            instance_count: 0,
            rigid_instances: 0,
            skinned_instances: 0,
            gpu_address: 0,
            resource: null_mut(),
            srv_cpu: 0,
            frame_index: 0,
        }
    }
}

/// Borrowed view of the active DXR top-level acceleration structure.
pub struct D3d12TlasView<'a> {
    info: D3d12TlasInfo,
    resource: ManuallyDrop<Option<ID3D12Resource>>,
    _life: PhantomData<&'a *const ()>,
}

impl D3d12TlasView<'_> {
    fn from_info(info: D3d12TlasInfo) -> Self {
        // SAFETY: `Option<ID3D12Resource>` is a transparent nullable COM pointer; `ManuallyDrop`
        // prevents releasing a reference owned by the host.
        let resource = unsafe {
            ManuallyDrop::new(transmute::<*mut c_void, Option<ID3D12Resource>>(
                info.resource,
            ))
        };
        Self {
            info,
            resource,
            _life: PhantomData,
        }
    }

    pub fn resource(&self) -> Option<&ID3D12Resource> {
        self.resource.as_ref()
    }

    pub const fn gpu_address(&self) -> u64 {
        self.info.gpu_address
    }

    pub const fn instance_count(&self) -> u32 {
        self.info.instance_count
    }

    pub const fn rigid_instances(&self) -> u32 {
        self.info.rigid_instances
    }

    pub const fn skinned_instances(&self) -> u32 {
        self.info.skinned_instances
    }

    pub const fn frame_index(&self) -> u64 {
        self.info.frame_index
    }

    pub const fn srv_handle(&self) -> Option<D3D12_CPU_DESCRIPTOR_HANDLE> {
        if self.info.srv_cpu != 0 {
            Some(D3D12_CPU_DESCRIPTOR_HANDLE {
                ptr: self.info.srv_cpu,
            })
        } else {
            None
        }
    }
}

/// Bound texture metadata attached to a DXR TLAS instance.
#[repr(C)]
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Abi)]
pub struct D3d12RtTextureInfo {
    pub slot: u32,
    pub texture_id: u32,
    pub dxgi_format: i32,
    pub width: u32,
    pub height: u32,
    pub _pad: u32,
    pub resource: *mut c_void,
    pub srv_cpu: usize,
}

impl D3d12RtTextureInfo {
    #[doc(hidden)]
    #[allow(clippy::too_many_arguments)]
    pub const fn new(
        slot: u32,
        texture_id: u32,
        dxgi_format: i32,
        width: u32,
        height: u32,
        resource: *mut c_void,
        srv_cpu: usize,
    ) -> Self {
        Self {
            slot,
            texture_id,
            dxgi_format,
            width,
            height,
            _pad: 0,
            resource,
            srv_cpu,
        }
    }

    pub const fn format(&self) -> DXGI_FORMAT {
        DXGI_FORMAT(self.dxgi_format)
    }

    pub const fn srv_handle(&self) -> Option<D3D12_CPU_DESCRIPTOR_HANDLE> {
        if self.srv_cpu != 0 {
            Some(D3D12_CPU_DESCRIPTOR_HANDLE { ptr: self.srv_cpu })
        } else {
            None
        }
    }
}

impl Default for D3d12RtTextureInfo {
    fn default() -> Self {
        Self {
            slot: 0,
            texture_id: 0,
            dxgi_format: 0,
            width: 0,
            height: 0,
            _pad: 0,
            resource: null_mut(),
            srv_cpu: 0,
        }
    }
}

/// Per-instance metadata matching the active DXR TLAS ordering.
#[repr(C)]
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Abi)]
pub struct D3d12RtInstanceInfo {
    pub size: u32,
    pub instance_id: u32,
    pub instance_mask: u32,
    pub flags: u32,
    pub vertex_gpu_va: u64,
    pub vertex_stride: u32,
    pub vertex_count: u32,
    pub index_gpu_va: u64,
    pub index_format: i32,
    pub index_count: u32,
    pub transform: [f32; 12],
    pub vertex_shader_hash: u64,
    pub material_shader_hash: u64,
    pub uv_gpu_va: u64,
    pub uv_stride: u32,
    pub uv_format: i32,
    pub normal_gpu_va: u64,
    pub normal_stride: u32,
    pub normal_format: i32,
    pub material_flags: u32,
    pub material_blend_kind: i32,
    pub texture_count: u32,
    pub _mat_pad: u32,
    pub textures: [D3d12RtTextureInfo; RT_INSTANCE_MAX_TEXTURES],
}

impl D3d12RtInstanceInfo {
    #[doc(hidden)]
    #[allow(clippy::too_many_arguments)]
    pub const fn new(
        instance_id: u32,
        instance_mask: u32,
        flags: u32,
        vertex_gpu_va: u64,
        vertex_stride: u32,
        vertex_count: u32,
        index_gpu_va: u64,
        index_format: i32,
        index_count: u32,
        transform: [f32; 12],
        vertex_shader_hash: u64,
    ) -> Self {
        Self {
            size: size_of::<Self>() as u32,
            instance_id,
            instance_mask,
            flags,
            vertex_gpu_va,
            vertex_stride,
            vertex_count,
            index_gpu_va,
            index_format,
            index_count,
            transform,
            vertex_shader_hash,
            material_shader_hash: 0,
            uv_gpu_va: 0,
            uv_stride: 0,
            uv_format: 0,
            normal_gpu_va: 0,
            normal_stride: 0,
            normal_format: 0,
            material_flags: 0,
            material_blend_kind: 0,
            texture_count: 0,
            _mat_pad: 0,
            textures: [D3d12RtTextureInfo {
                slot: 0,
                texture_id: 0,
                dxgi_format: 0,
                width: 0,
                height: 0,
                _pad: 0,
                resource: null_mut(),
                srv_cpu: 0,
            }; RT_INSTANCE_MAX_TEXTURES],
        }
    }

    #[doc(hidden)]
    #[allow(clippy::too_many_arguments)]
    pub const fn with_material(
        mut self,
        material_shader_hash: u64,
        uv_gpu_va: u64,
        uv_stride: u32,
        uv_format: i32,
        normal_gpu_va: u64,
        normal_stride: u32,
        normal_format: i32,
        material_flags: u32,
        material_blend_kind: i32,
        texture_count: u32,
        textures: [D3d12RtTextureInfo; RT_INSTANCE_MAX_TEXTURES],
    ) -> Self {
        self.material_shader_hash = material_shader_hash;
        self.uv_gpu_va = uv_gpu_va;
        self.uv_stride = uv_stride;
        self.uv_format = uv_format;
        self.normal_gpu_va = normal_gpu_va;
        self.normal_stride = normal_stride;
        self.normal_format = normal_format;
        self.material_flags = material_flags;
        self.material_blend_kind = material_blend_kind;
        self.texture_count = texture_count;
        self.textures = textures;
        self
    }

    pub fn textures(&self) -> &[D3d12RtTextureInfo] {
        let base = offset_of!(Self, textures);
        let reported = self.size as usize;
        if reported < base {
            return &[];
        }
        let fits = (reported - base) / size_of::<D3d12RtTextureInfo>();
        let count = (self.texture_count as usize)
            .min(RT_INSTANCE_MAX_TEXTURES)
            .min(fits);
        &self.textures[..count]
    }
}

impl Default for D3d12RtInstanceInfo {
    fn default() -> Self {
        Self::new(0, 0, 0, 0, 0, 0, 0, 0, 0, [0.0; 12], 0)
    }
}

/// Action returned by a D3D12 per-draw callback.
#[repr(u32)]
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Abi)]
pub enum D3d12DrawAction {
    Continue = 0,
    Skip = 1,
}

impl D3d12DrawAction {
    pub const fn from_raw(raw: u32) -> Self {
        match raw {
            1 => Self::Skip,
            _ => Self::Continue,
        }
    }
}

/// Filter describing which D3D12 draws trigger a registered draw callback.
#[repr(C)]
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Abi)]
pub struct D3d12DrawCallbackDesc {
    pub size: u32,
    pub flags: u32,
    pub pixel_shader_hash: u64,
    pub vertex_shader_hash: u64,
}

impl Default for D3d12DrawCallbackDesc {
    fn default() -> Self {
        Self::new()
    }
}

impl D3d12DrawCallbackDesc {
    pub const fn new() -> Self {
        Self {
            size: size_of::<Self>() as u32,
            flags: 0,
            pixel_shader_hash: 0,
            vertex_shader_hash: 0,
        }
    }

    pub const fn match_pixel_shader(mut self, hash: u64) -> Self {
        self.flags |= D3D12_DRAW_CALLBACK_MATCH_PIXEL_SHADER;
        self.pixel_shader_hash = hash;
        self
    }

    pub const fn match_vertex_shader(mut self, hash: u64) -> Self {
        self.flags |= D3D12_DRAW_CALLBACK_MATCH_VERTEX_SHADER;
        self.vertex_shader_hash = hash;
        self
    }

    pub const fn match_source_hash(mut self) -> Self {
        self.flags |= D3D12_DRAW_CALLBACK_MATCH_SOURCE_HASH;
        self
    }

    pub const fn allow_command_list(mut self) -> Self {
        self.flags |= D3D12_DRAW_CALLBACK_ALLOW_COMMAND_LIST;
        self
    }
}

/// Raw D3D12 draw context passed to shader-matched per-draw callbacks.
#[repr(C)]
#[non_exhaustive]
#[derive(Clone, Copy, Abi)]
pub struct D3d12DrawContext {
    pub size: u32,
    pub indexed: u32,
    pub index_or_vertex_count: u32,
    pub instance_count: u32,
    pub start_index_or_vertex: u32,
    pub base_vertex: i32,
    pub start_instance: u32,
    pub topology: u32,
    pub vertex_shader_hash: u64,
    pub vertex_shader_source_hash: u64,
    pub pixel_shader_hash: u64,
    pub pixel_shader_source_hash: u64,
    pub frame_index: u64,
    pub device: *mut c_void,
    pub command_list: *mut c_void,
    pub host_ctx: *mut c_void,
    pub set_srv: Option<
        extern "C" fn(host_ctx: *mut c_void, stage: u32, slot: u32, srv_cpu: usize) -> bool,
    >,
    pub set_cbv_gpu: Option<
        extern "C" fn(
            host_ctx: *mut c_void,
            stage: u32,
            slot: u32,
            gpu_address: u64,
            size_bytes: u32,
        ) -> bool,
    >,
    pub set_cbv_data: Option<
        extern "C" fn(
            host_ctx: *mut c_void,
            stage: u32,
            slot: u32,
            data: *const u8,
            len: usize,
        ) -> bool,
    >,
    pub set_sampler: Option<
        extern "C" fn(host_ctx: *mut c_void, stage: u32, slot: u32, sampler_cpu: usize) -> bool,
    >,
    pub get_cbv_gpu: Option<
        extern "C" fn(
            host_ctx: *mut c_void,
            stage: u32,
            slot: u32,
            out_gpu: *mut u64,
            out_size: *mut u32,
        ) -> bool,
    >,
    pub read_cbv: Option<
        extern "C" fn(
            host_ctx: *mut c_void,
            stage: u32,
            slot: u32,
            out: *mut u8,
            capacity: usize,
        ) -> usize,
    >,
    pub get_srv: Option<
        extern "C" fn(
            host_ctx: *mut c_void,
            stage: u32,
            slot: u32,
            out: *mut D3d12TargetInfo,
        ) -> bool,
    >,
}

impl D3d12DrawContext {
    #[doc(hidden)]
    #[allow(clippy::too_many_arguments)]
    pub const fn new(
        indexed: u32,
        index_or_vertex_count: u32,
        instance_count: u32,
        start_index_or_vertex: u32,
        base_vertex: i32,
        start_instance: u32,
        topology: u32,
        vertex_shader_hash: u64,
        vertex_shader_source_hash: u64,
        pixel_shader_hash: u64,
        pixel_shader_source_hash: u64,
        frame_index: u64,
        device: *mut c_void,
        command_list: *mut c_void,
        host_ctx: *mut c_void,
        set_srv: extern "C" fn(host_ctx: *mut c_void, stage: u32, slot: u32, srv_cpu: usize) -> bool,
        set_cbv_gpu: extern "C" fn(
            host_ctx: *mut c_void,
            stage: u32,
            slot: u32,
            gpu_address: u64,
            size_bytes: u32,
        ) -> bool,
        set_cbv_data: extern "C" fn(
            host_ctx: *mut c_void,
            stage: u32,
            slot: u32,
            data: *const u8,
            len: usize,
        ) -> bool,
        set_sampler: extern "C" fn(
            host_ctx: *mut c_void,
            stage: u32,
            slot: u32,
            sampler_cpu: usize,
        ) -> bool,
        get_cbv_gpu: extern "C" fn(
            host_ctx: *mut c_void,
            stage: u32,
            slot: u32,
            out_gpu: *mut u64,
            out_size: *mut u32,
        ) -> bool,
        read_cbv: extern "C" fn(
            host_ctx: *mut c_void,
            stage: u32,
            slot: u32,
            out: *mut u8,
            capacity: usize,
        ) -> usize,
        get_srv: extern "C" fn(
            host_ctx: *mut c_void,
            stage: u32,
            slot: u32,
            out: *mut D3d12TargetInfo,
        ) -> bool,
    ) -> Self {
        Self {
            size: size_of::<Self>() as u32,
            indexed,
            index_or_vertex_count,
            instance_count,
            start_index_or_vertex,
            base_vertex,
            start_instance,
            topology,
            vertex_shader_hash,
            vertex_shader_source_hash,
            pixel_shader_hash,
            pixel_shader_source_hash,
            frame_index,
            device,
            command_list,
            host_ctx,
            set_srv: Some(set_srv),
            set_cbv_gpu: Some(set_cbv_gpu),
            set_cbv_data: Some(set_cbv_data),
            set_sampler: Some(set_sampler),
            get_cbv_gpu: Some(get_cbv_gpu),
            read_cbv: Some(read_cbv),
            get_srv: Some(get_srv),
        }
    }
}

/// C-ABI callback invoked inside the D3D12 recorder for draws matching a filter.
pub type D3d12DrawCallback = extern "C" fn(ctx: *const D3d12DrawContext, user: *mut c_void) -> u32;

/// Borrowed safe wrapper around [`D3d12DrawContext`].
pub struct D3d12DrawView<'a> {
    raw: D3d12DrawContext,
    device: ManuallyDrop<Option<ID3D12Device>>,
    command_list: ManuallyDrop<Option<ID3D12GraphicsCommandList>>,
    _life: PhantomData<&'a *const ()>,
}

impl D3d12DrawView<'_> {
    /// # Safety
    /// `raw` must point to a readable [`D3d12DrawContext`] whose COM pointers and `host_ctx` stay
    /// valid for `'a`.
    pub(crate) unsafe fn from_raw(raw: *const D3d12DrawContext) -> Option<Self> {
        if raw.is_null() {
            return None;
        }
        // SAFETY: caller guarantees `raw` points to a readable header starting with `size: u32`.
        let reported = unsafe { read_unaligned(raw.cast::<u32>()) } as usize;
        if reported < size_of::<u32>() || reported % size_of::<usize>() != 0 {
            return None;
        }
        let copy_len = reported.min(size_of::<D3d12DrawContext>());
        let mut copy = MaybeUninit::<D3d12DrawContext>::zeroed();
        // SAFETY: `copy_len` is bounded by both `reported` and `size_of::<D3d12DrawContext>()`;
        // all callback slots are `Option<extern "C" fn>`, so zeroed tail fields are valid.
        let raw = unsafe {
            copy_nonoverlapping(raw.cast::<u8>(), copy.as_mut_ptr().cast::<u8>(), copy_len);
            copy.assume_init()
        };
        // SAFETY: `Option<I*>` is a transparent nullable COM pointer; `ManuallyDrop` keeps
        // ownership with the host.
        let (device, command_list) = unsafe {
            (
                ManuallyDrop::new(transmute::<*mut c_void, Option<ID3D12Device>>(raw.device)),
                ManuallyDrop::new(transmute::<*mut c_void, Option<ID3D12GraphicsCommandList>>(
                    raw.command_list,
                )),
            )
        };
        Some(Self {
            raw,
            device,
            command_list,
            _life: PhantomData,
        })
    }

    pub fn device(&self) -> Option<&ID3D12Device> {
        self.device.as_ref()
    }

    pub fn command_list(&self) -> Option<&ID3D12GraphicsCommandList> {
        self.command_list.as_ref()
    }

    pub const fn is_indexed(&self) -> bool {
        self.raw.indexed != 0
    }

    pub const fn index_or_vertex_count(&self) -> u32 {
        self.raw.index_or_vertex_count
    }

    pub const fn instance_count(&self) -> u32 {
        self.raw.instance_count
    }

    pub const fn start_index_or_vertex(&self) -> u32 {
        self.raw.start_index_or_vertex
    }

    pub const fn base_vertex(&self) -> i32 {
        self.raw.base_vertex
    }

    pub const fn start_instance(&self) -> u32 {
        self.raw.start_instance
    }

    pub const fn topology(&self) -> u32 {
        self.raw.topology
    }

    pub const fn vertex_shader_hash(&self) -> u64 {
        self.raw.vertex_shader_hash
    }

    pub const fn vertex_shader_source_hash(&self) -> u64 {
        self.raw.vertex_shader_source_hash
    }

    pub const fn pixel_shader_hash(&self) -> u64 {
        self.raw.pixel_shader_hash
    }

    pub const fn pixel_shader_source_hash(&self) -> u64 {
        self.raw.pixel_shader_source_hash
    }

    pub const fn frame_index(&self) -> u64 {
        self.raw.frame_index
    }

    /// # Safety
    /// `srv` must be a live non-shader-visible CPU descriptor handle valid through draw completion.
    pub unsafe fn set_vertex_srv(&self, slot: u32, srv: D3D12_CPU_DESCRIPTOR_HANDLE) -> bool {
        let Some(set_srv) = self.raw.set_srv else {
            return false;
        };
        set_srv(self.raw.host_ctx, 0, slot, srv.ptr)
    }

    /// # Safety
    /// `srv` must be a live non-shader-visible CPU descriptor handle valid through draw completion.
    pub unsafe fn set_pixel_srv(&self, slot: u32, srv: D3D12_CPU_DESCRIPTOR_HANDLE) -> bool {
        let Some(set_srv) = self.raw.set_srv else {
            return false;
        };
        set_srv(self.raw.host_ctx, 1, slot, srv.ptr)
    }

    pub fn clear_srv(&self, stage: u32, slot: u32) -> bool {
        let Some(set_srv) = self.raw.set_srv else {
            return false;
        };
        set_srv(self.raw.host_ctx, stage, slot, 0)
    }

    pub fn set_vertex_cbv_gpu(&self, slot: u32, gpu_address: u64, size_bytes: u32) -> bool {
        let Some(set_cbv_gpu) = self.raw.set_cbv_gpu else {
            return false;
        };
        set_cbv_gpu(self.raw.host_ctx, 0, slot, gpu_address, size_bytes)
    }

    pub fn set_pixel_cbv_gpu(&self, slot: u32, gpu_address: u64, size_bytes: u32) -> bool {
        let Some(set_cbv_gpu) = self.raw.set_cbv_gpu else {
            return false;
        };
        set_cbv_gpu(self.raw.host_ctx, 1, slot, gpu_address, size_bytes)
    }

    pub fn set_vertex_cbv_data(&self, slot: u32, data: &[u8]) -> bool {
        let Some(set_cbv_data) = self.raw.set_cbv_data else {
            return false;
        };
        set_cbv_data(self.raw.host_ctx, 0, slot, data.as_ptr(), data.len())
    }

    pub fn set_pixel_cbv_data(&self, slot: u32, data: &[u8]) -> bool {
        let Some(set_cbv_data) = self.raw.set_cbv_data else {
            return false;
        };
        set_cbv_data(self.raw.host_ctx, 1, slot, data.as_ptr(), data.len())
    }

    /// # Safety
    /// `sampler` must be a live non-shader-visible CPU descriptor handle valid through draw completion.
    pub unsafe fn set_vertex_sampler(
        &self,
        slot: u32,
        sampler: D3D12_CPU_DESCRIPTOR_HANDLE,
    ) -> bool {
        let Some(set_sampler) = self.raw.set_sampler else {
            return false;
        };
        set_sampler(self.raw.host_ctx, 0, slot, sampler.ptr)
    }

    /// # Safety
    /// `sampler` must be a live non-shader-visible CPU descriptor handle valid through draw completion.
    pub unsafe fn set_pixel_sampler(
        &self,
        slot: u32,
        sampler: D3D12_CPU_DESCRIPTOR_HANDLE,
    ) -> bool {
        let Some(set_sampler) = self.raw.set_sampler else {
            return false;
        };
        set_sampler(self.raw.host_ctx, 1, slot, sampler.ptr)
    }

    pub fn clear_sampler(&self, stage: u32, slot: u32) -> bool {
        let Some(set_sampler) = self.raw.set_sampler else {
            return false;
        };
        set_sampler(self.raw.host_ctx, stage, slot, 0)
    }

    pub fn vertex_cbv_gpu(&self, slot: u32) -> Option<(u64, u32)> {
        self.cbv_gpu(0, slot)
    }

    pub fn pixel_cbv_gpu(&self, slot: u32) -> Option<(u64, u32)> {
        self.cbv_gpu(1, slot)
    }

    pub fn cbv_gpu(&self, stage: u32, slot: u32) -> Option<(u64, u32)> {
        let get_cbv_gpu = self.raw.get_cbv_gpu?;
        let mut gpu = 0u64;
        let mut size = 0u32;
        get_cbv_gpu(self.raw.host_ctx, stage, slot, &mut gpu, &mut size).then_some((gpu, size))
    }

    pub fn read_vertex_cbv(&self, slot: u32, out: &mut [u8]) -> usize {
        self.read_cbv(0, slot, out)
    }

    pub fn read_pixel_cbv(&self, slot: u32, out: &mut [u8]) -> usize {
        self.read_cbv(1, slot, out)
    }

    pub fn read_cbv(&self, stage: u32, slot: u32, out: &mut [u8]) -> usize {
        let Some(read_cbv) = self.raw.read_cbv else {
            return 0;
        };
        read_cbv(self.raw.host_ctx, stage, slot, out.as_mut_ptr(), out.len())
    }

    pub fn vertex_srv(&self, slot: u32) -> Option<D3d12TargetView<'_>> {
        self.srv(0, slot)
    }

    pub fn pixel_srv(&self, slot: u32) -> Option<D3d12TargetView<'_>> {
        self.srv(1, slot)
    }

    pub fn srv(&self, stage: u32, slot: u32) -> Option<D3d12TargetView<'_>> {
        let get_srv = self.raw.get_srv?;
        let mut info = D3d12TargetInfo::default();
        if get_srv(self.raw.host_ctx, stage, slot, &mut info) {
            Some(D3d12TargetView::from_info(info))
        } else {
            None
        }
    }
}

/// RAII handle for a registered D3D12 draw callback. Dropping unregisters it.
#[must_use = "dropping a D3d12DrawCallbackHandle unregisters it; call keep() to leave it registered"]
#[derive(Debug)]
pub struct D3d12DrawCallbackHandle {
    id: u32,
    unregister: extern "C" fn(owner: *const u8, owner_len: usize, id: u32) -> bool,
}

impl D3d12DrawCallbackHandle {
    pub const fn id(&self) -> u32 {
        self.id
    }

    pub fn keep(self) {
        let _ = ManuallyDrop::new(self);
    }
}

impl Drop for D3d12DrawCallbackHandle {
    fn drop(&mut self) {
        let owner = plugin_name();
        (self.unregister)(owner.as_ptr(), owner.len(), self.id);
    }
}

/// Raw D3D12 pass execution context passed to plugin callbacks inside the recorder.
#[repr(C)]
#[non_exhaustive]
#[derive(Clone, Copy, Abi)]
pub struct D3d12PassContext {
    pub size: u32,
    pub layer: u8,
    pub slot: u8,
    pub point: u8,
    pub _pad: u8,
    pub render_width: u32,
    pub render_height: u32,
    pub display_width: u32,
    pub display_height: u32,
    pub frame_index: u64,
    pub device: *mut c_void,
    pub queue: *mut c_void,
    pub command_list: *mut c_void,
    pub swap_chain: *mut c_void,
    pub host_ctx: *mut c_void,
    pub get_target:
        Option<extern "C" fn(host_ctx: *mut c_void, id: u32, out: *mut D3d12TargetInfo) -> bool>,
    pub transition_target: Option<extern "C" fn(host_ctx: *mut c_void, id: u32, state: i32) -> bool>,
    pub flush_barriers: Option<extern "C" fn(host_ctx: *mut c_void)>,
    pub uav_barrier: Option<extern "C" fn(host_ctx: *mut c_void, id: u32) -> bool>,
    pub get_tlas: Option<extern "C" fn(host_ctx: *mut c_void, out: *mut D3d12TlasInfo) -> bool>,
    pub build_tlas: Option<extern "C" fn(host_ctx: *mut c_void) -> bool>,
    pub get_rt_instances: Option<
        extern "C" fn(
            host_ctx: *mut c_void,
            out: *mut D3d12RtInstanceInfo,
            capacity: usize,
            elem_size: u32,
        ) -> usize,
    >,
    pub back_buffer_index: u32,
    pub swap_chain_format: i32,
    pub swap_chain_color_space: i32,
    pub _pad2: u32,
}

impl D3d12PassContext {
    #[doc(hidden)]
    #[allow(clippy::too_many_arguments)]
    pub const fn new(
        layer: u8,
        slot: u8,
        point: u8,
        render_width: u32,
        render_height: u32,
        display_width: u32,
        display_height: u32,
        frame_index: u64,
        device: *mut c_void,
        queue: *mut c_void,
        command_list: *mut c_void,
        swap_chain: *mut c_void,
        host_ctx: *mut c_void,
        get_target: extern "C" fn(host_ctx: *mut c_void, id: u32, out: *mut D3d12TargetInfo) -> bool,
        transition_target: extern "C" fn(host_ctx: *mut c_void, id: u32, state: i32) -> bool,
        flush_barriers: extern "C" fn(host_ctx: *mut c_void),
        uav_barrier: extern "C" fn(host_ctx: *mut c_void, id: u32) -> bool,
        get_tlas: extern "C" fn(host_ctx: *mut c_void, out: *mut D3d12TlasInfo) -> bool,
        build_tlas: extern "C" fn(host_ctx: *mut c_void) -> bool,
        get_rt_instances: extern "C" fn(
            host_ctx: *mut c_void,
            out: *mut D3d12RtInstanceInfo,
            capacity: usize,
            elem_size: u32,
        ) -> usize,
        back_buffer_index: u32,
        swap_chain_format: i32,
        swap_chain_color_space: i32,
    ) -> Self {
        Self {
            size: size_of::<Self>() as u32,
            layer,
            slot,
            point,
            _pad: 0,
            render_width,
            render_height,
            display_width,
            display_height,
            frame_index,
            device,
            queue,
            command_list,
            swap_chain,
            host_ctx,
            get_target: Some(get_target),
            transition_target: Some(transition_target),
            flush_barriers: Some(flush_barriers),
            uav_barrier: Some(uav_barrier),
            get_tlas: Some(get_tlas),
            build_tlas: Some(build_tlas),
            get_rt_instances: Some(get_rt_instances),
            back_buffer_index,
            swap_chain_format,
            swap_chain_color_space,
            _pad2: 0,
        }
    }
}

/// C-ABI callback invoked inside the D3D12 command recorder at a registered order-table slot.
pub type D3d12PassCallback = extern "C" fn(ctx: *const D3d12PassContext, user: *mut c_void);

/// Borrowed safe wrapper around [`D3d12PassContext`].
pub struct D3d12PassView<'a> {
    raw: D3d12PassContext,
    device: ManuallyDrop<Option<ID3D12Device>>,
    queue: ManuallyDrop<Option<ID3D12CommandQueue>>,
    command_list: ManuallyDrop<Option<ID3D12GraphicsCommandList>>,
    swap_chain: ManuallyDrop<Option<IDXGISwapChain3>>,
    _life: PhantomData<&'a *const ()>,
}

impl D3d12PassView<'_> {
    /// # Safety
    /// `raw` must point to a readable [`D3d12PassContext`] whose COM pointers and `host_ctx` stay
    /// valid for `'a`.
    pub(crate) unsafe fn from_raw(raw: *const D3d12PassContext) -> Option<Self> {
        if raw.is_null() {
            return None;
        }
        // SAFETY: caller guarantees `raw` points to a readable header starting with `size: u32`.
        let reported = unsafe { read_unaligned(raw.cast::<u32>()) } as usize;
        if reported < size_of::<u32>() || reported % size_of::<usize>() != 0 {
            return None;
        }
        let copy_len = reported.min(size_of::<D3d12PassContext>());
        let mut copy = MaybeUninit::<D3d12PassContext>::zeroed();
        // SAFETY: `copy_len` is bounded by both `reported` and `size_of::<D3d12PassContext>()`;
        // all callback slots are `Option<extern "C" fn>`, so zeroed tail fields are valid.
        let raw = unsafe {
            copy_nonoverlapping(raw.cast::<u8>(), copy.as_mut_ptr().cast::<u8>(), copy_len);
            copy.assume_init()
        };
        // SAFETY: `Option<I*>` is a transparent nullable COM pointer; `ManuallyDrop` keeps
        // ownership with the host.
        let (device, queue, command_list, swap_chain) = unsafe {
            (
                ManuallyDrop::new(transmute::<*mut c_void, Option<ID3D12Device>>(raw.device)),
                ManuallyDrop::new(transmute::<*mut c_void, Option<ID3D12CommandQueue>>(
                    raw.queue,
                )),
                ManuallyDrop::new(transmute::<*mut c_void, Option<ID3D12GraphicsCommandList>>(
                    raw.command_list,
                )),
                ManuallyDrop::new(transmute::<*mut c_void, Option<IDXGISwapChain3>>(
                    raw.swap_chain,
                )),
            )
        };
        Some(Self {
            raw,
            device,
            queue,
            command_list,
            swap_chain,
            _life: PhantomData,
        })
    }

    pub fn device(&self) -> Option<&ID3D12Device> {
        self.device.as_ref()
    }

    pub fn queue(&self) -> Option<&ID3D12CommandQueue> {
        self.queue.as_ref()
    }

    pub fn command_list(&self) -> Option<&ID3D12GraphicsCommandList> {
        self.command_list.as_ref()
    }

    pub fn swap_chain(&self) -> Option<&IDXGISwapChain3> {
        self.swap_chain.as_ref()
    }

    pub const fn back_buffer_index(&self) -> u32 {
        self.raw.back_buffer_index
    }

    pub const fn swap_chain_format(&self) -> DXGI_FORMAT {
        DXGI_FORMAT(self.raw.swap_chain_format)
    }

    pub const fn swap_chain_color_space(&self) -> i32 {
        self.raw.swap_chain_color_space
    }

    pub const fn layer(&self) -> u8 {
        self.raw.layer
    }

    pub const fn slot(&self) -> u8 {
        self.raw.slot
    }

    pub const fn point(&self) -> PassPoint {
        match self.raw.point {
            0 => PassPoint::BeforeDraws,
            _ => PassPoint::AfterDraws,
        }
    }

    pub const fn render_size(&self) -> (u32, u32) {
        (self.raw.render_width, self.raw.render_height)
    }

    pub const fn display_size(&self) -> (u32, u32) {
        (self.raw.display_width, self.raw.display_height)
    }

    pub const fn frame_index(&self) -> u64 {
        self.raw.frame_index
    }

    pub fn target(&self, id: FrameTargetId) -> Option<D3d12TargetView<'_>> {
        let get_target = self.raw.get_target?;
        let mut info = D3d12TargetInfo::default();
        if get_target(self.raw.host_ctx, id as u32, &mut info) {
            Some(D3d12TargetView::from_info(info))
        } else {
            None
        }
    }

    pub fn transition_target(&self, id: FrameTargetId, state: D3D12_RESOURCE_STATES) -> bool {
        let Some(transition_target) = self.raw.transition_target else {
            return false;
        };
        transition_target(self.raw.host_ctx, id as u32, state.0)
    }

    pub fn flush_barriers(&self) {
        if let Some(flush_barriers) = self.raw.flush_barriers {
            flush_barriers(self.raw.host_ctx);
        }
    }

    pub fn uav_barrier(&self, target: Option<FrameTargetId>) -> bool {
        let Some(uav_barrier) = self.raw.uav_barrier else {
            return false;
        };
        uav_barrier(self.raw.host_ctx, target.map_or(u32::MAX, |id| id as u32))
    }

    pub fn tlas(&self) -> Option<D3d12TlasView<'_>> {
        let get_tlas = self.raw.get_tlas?;
        let mut info = D3d12TlasInfo::default();
        if get_tlas(self.raw.host_ctx, &mut info) {
            Some(D3d12TlasView::from_info(info))
        } else {
            None
        }
    }

    pub fn build_tlas(&self) -> bool {
        let Some(build_tlas) = self.raw.build_tlas else {
            return false;
        };
        build_tlas(self.raw.host_ctx)
    }

    pub fn rt_instance_count(&self) -> usize {
        let Some(get_rt_instances) = self.raw.get_rt_instances else {
            return 0;
        };
        get_rt_instances(
            self.raw.host_ctx,
            null_mut(),
            0,
            size_of::<D3d12RtInstanceInfo>() as u32,
        )
    }

    pub fn rt_instances(&self, out: &mut [D3d12RtInstanceInfo]) -> usize {
        let Some(get_rt_instances) = self.raw.get_rt_instances else {
            return 0;
        };
        get_rt_instances(
            self.raw.host_ctx,
            out.as_mut_ptr(),
            out.len(),
            size_of::<D3d12RtInstanceInfo>() as u32,
        )
    }
}

/// Runtime pass, pipeline, culling, RT scene, scaling, and jitter overrides requested by a plugin.
#[repr(C)]
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Abi)]
pub struct GraphicsOverrideDesc {
    pub size: u32,
    pub pipeline_flags: u32,
    pub suppress_flags: u64,
    pub culling_flags: u32,
    pub rt_scene_flags: u32,
    pub render_scale: f32,
    pub display_scale: f32,
    pub mip_bias: f32,
    pub rt_cull_margin: f32,
    pub jitter_mode: u32,
    pub _pad: u32,
}

impl Default for GraphicsOverrideDesc {
    fn default() -> Self {
        Self::new()
    }
}

impl GraphicsOverrideDesc {
    pub const fn new() -> Self {
        Self {
            size: size_of::<Self>() as u32,
            pipeline_flags: 0,
            suppress_flags: 0,
            culling_flags: 0,
            rt_scene_flags: 0,
            render_scale: 0.0,
            display_scale: 0.0,
            mip_bias: 0.0,
            rt_cull_margin: 0.0,
            jitter_mode: GRAPHICS_JITTER_MODE_DEFAULT,
            _pad: 0,
        }
    }

    pub const fn pipeline(mut self, flags: u32) -> Self {
        self.pipeline_flags = flags;
        self
    }

    pub const fn suppress(mut self, flags: u64) -> Self {
        self.suppress_flags = flags;
        self
    }

    pub const fn culling(mut self, flags: u32) -> Self {
        self.culling_flags = flags;
        self
    }

    pub const fn rt_scene(mut self, flags: u32) -> Self {
        self.rt_scene_flags = flags;
        self
    }

    pub const fn render_scale(mut self, scale: f32) -> Self {
        self.render_scale = scale;
        self
    }

    pub const fn display_scale(mut self, scale: f32) -> Self {
        self.display_scale = scale;
        self
    }

    pub const fn mip_bias(mut self, bias: f32) -> Self {
        self.mip_bias = bias;
        self
    }

    pub const fn rt_cull_margin(mut self, margin: f32) -> Self {
        self.rt_cull_margin = margin;
        self
    }

    pub const fn jitter_mode(mut self, mode: u32) -> Self {
        self.jitter_mode = mode;
        self
    }
}

/// Per-frame unjittered camera matrices, jitter offset, and dimensions.
#[repr(C)]
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Abi)]
pub struct FrameCameraInfo {
    pub size: u32,
    pub valid: u32,
    pub frame_index: u64,
    pub view: [[f32; 4]; 4],
    pub projection: [[f32; 4]; 4],
    pub view_projection: [[f32; 4]; 4],
    pub prev_view_projection: [[f32; 4]; 4],
    pub view_inverse: [[f32; 4]; 4],
    pub near_plane: f32,
    pub far_plane: f32,
    pub fov_y: f32,
    pub jitter_x: f32,
    pub jitter_y: f32,
    pub delta_ms: f32,
    pub camera_cut: u32,
    pub render_width: u32,
    pub render_height: u32,
    pub display_width: u32,
    pub display_height: u32,
    pub _pad: u32,
}

impl Default for FrameCameraInfo {
    fn default() -> Self {
        Self {
            size: size_of::<Self>() as u32,
            valid: 0,
            frame_index: 0,
            view: [[0.0; 4]; 4],
            projection: [[0.0; 4]; 4],
            view_projection: [[0.0; 4]; 4],
            prev_view_projection: [[0.0; 4]; 4],
            view_inverse: [[0.0; 4]; 4],
            near_plane: 0.0,
            far_plane: 0.0,
            fov_y: 0.0,
            jitter_x: 0.0,
            jitter_y: 0.0,
            delta_ms: 0.0,
            camera_cut: 0,
            render_width: 0,
            render_height: 0,
            display_width: 0,
            display_height: 0,
            _pad: 0,
        }
    }
}

impl FrameCameraInfo {
    #[doc(hidden)]
    #[allow(clippy::too_many_arguments)]
    pub const fn new(
        valid: u32,
        frame_index: u64,
        view: [[f32; 4]; 4],
        projection: [[f32; 4]; 4],
        view_projection: [[f32; 4]; 4],
        prev_view_projection: [[f32; 4]; 4],
        view_inverse: [[f32; 4]; 4],
        near_plane: f32,
        far_plane: f32,
        fov_y: f32,
        jitter_x: f32,
        jitter_y: f32,
        delta_ms: f32,
        camera_cut: u32,
        render_width: u32,
        render_height: u32,
        display_width: u32,
        display_height: u32,
    ) -> Self {
        Self {
            size: size_of::<Self>() as u32,
            valid,
            frame_index,
            view,
            projection,
            view_projection,
            prev_view_projection,
            view_inverse,
            near_plane,
            far_plane,
            fov_y,
            jitter_x,
            jitter_y,
            delta_ms,
            camera_cut,
            render_width,
            render_height,
            display_width,
            display_height,
            _pad: 0,
        }
    }
}

/// Active graphics backend capabilities and feature state.
#[repr(C)]
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Abi)]
pub struct GraphicsCapabilities {
    pub size: u32,
    pub backend: u32,
    pub dxr_supported: u32,
    pub enhanced_barriers: u32,
    pub hdr_active: u32,
    pub dlss_active: u32,
    pub fsr_active: u32,
    pub rt_shadows_active: u32,
    pub rtao_active: u32,
    pub rt_water_active: u32,
    pub render_width: u32,
    pub render_height: u32,
    pub display_width: u32,
    pub display_height: u32,
    pub render_scale: f32,
    pub scene_render_scale: f32,
}

impl Default for GraphicsCapabilities {
    fn default() -> Self {
        Self {
            size: size_of::<Self>() as u32,
            backend: 0,
            dxr_supported: 0,
            enhanced_barriers: 0,
            hdr_active: 0,
            dlss_active: 0,
            fsr_active: 0,
            rt_shadows_active: 0,
            rtao_active: 0,
            rt_water_active: 0,
            render_width: 0,
            render_height: 0,
            display_width: 0,
            display_height: 0,
            render_scale: 0.0,
            scene_render_scale: 0.0,
        }
    }
}

impl GraphicsCapabilities {
    #[doc(hidden)]
    #[allow(clippy::too_many_arguments)]
    pub const fn new(
        backend: u32,
        dxr_supported: u32,
        enhanced_barriers: u32,
        hdr_active: u32,
        dlss_active: u32,
        fsr_active: u32,
        rt_shadows_active: u32,
        rtao_active: u32,
        rt_water_active: u32,
        render_width: u32,
        render_height: u32,
        display_width: u32,
        display_height: u32,
        render_scale: f32,
        scene_render_scale: f32,
    ) -> Self {
        Self {
            size: size_of::<Self>() as u32,
            backend,
            dxr_supported,
            enhanced_barriers,
            hdr_active,
            dlss_active,
            fsr_active,
            rt_shadows_active,
            rtao_active,
            rt_water_active,
            render_width,
            render_height,
            display_width,
            display_height,
            render_scale,
            scene_render_scale,
        }
    }

    pub const fn backend(&self) -> GraphicsBackend {
        GraphicsBackend::from_raw(self.backend)
    }
}

/// RAII handle for a registered D3D12 render pass. Dropping unregisters the pass.
#[must_use = "dropping a D3d12RenderPass unregisters it; call keep() to leave it registered"]
#[derive(Debug)]
pub struct D3d12RenderPass {
    id: u32,
    unregister: extern "C" fn(owner: *const u8, owner_len: usize, id: u32) -> bool,
}

impl D3d12RenderPass {
    pub const fn id(&self) -> u32 {
        self.id
    }

    pub fn keep(self) {
        let _ = ManuallyDrop::new(self);
    }
}

impl Drop for D3d12RenderPass {
    fn drop(&mut self) {
        let owner = plugin_name();
        (self.unregister)(owner.as_ptr(), owner.len(), self.id);
    }
}

/// RAII handle for runtime graphics overrides. Dropping restores NAMS defaults.
#[must_use = "dropping a GraphicsOverride releases it; call keep() to hold it for the session"]
#[derive(Debug)]
pub struct GraphicsOverride {
    id: u32,
    update: extern "C" fn(
        owner: *const u8,
        owner_len: usize,
        id: u32,
        desc: *const GraphicsOverrideDesc,
    ) -> bool,
    release: extern "C" fn(owner: *const u8, owner_len: usize, id: u32) -> bool,
}

impl GraphicsOverride {
    pub const fn id(&self) -> u32 {
        self.id
    }

    pub fn update(&self, desc: &GraphicsOverrideDesc) -> bool {
        let owner = plugin_name();
        (self.update)(owner.as_ptr(), owner.len(), self.id, desc)
    }

    pub fn keep(self) {
        let _ = ManuallyDrop::new(self);
    }
}

impl Drop for GraphicsOverride {
    fn drop(&mut self) {
        let owner = plugin_name();
        (self.release)(owner.as_ptr(), owner.len(), self.id);
    }
}

/// Versioned D3D12, DXR, camera, jitter, and pass-override service.
#[repr(C)]
#[derive(Clone, Abi)]
pub struct GraphicsApi {
    #[doc(hidden)]
    pub size: u32,
    #[doc(hidden)]
    pub capabilities: extern "C" fn(out: *mut GraphicsCapabilities) -> bool,
    #[doc(hidden)]
    pub register_d3d12_pass: extern "C" fn(
        owner: *const u8,
        owner_len: usize,
        layer: u8,
        sort_order: u8,
        prim_type: u8,
        z_order: u32,
        callback: D3d12PassCallback,
        release: extern "C" fn(user: *mut c_void),
        user: *mut c_void,
    ) -> u32,
    #[doc(hidden)]
    pub unregister_d3d12_pass: extern "C" fn(owner: *const u8, owner_len: usize, id: u32) -> bool,
    #[doc(hidden)]
    pub acquire_override: extern "C" fn(
        owner: *const u8,
        owner_len: usize,
        desc: *const GraphicsOverrideDesc,
    ) -> u32,
    #[doc(hidden)]
    pub update_override: extern "C" fn(
        owner: *const u8,
        owner_len: usize,
        id: u32,
        desc: *const GraphicsOverrideDesc,
    ) -> bool,
    #[doc(hidden)]
    pub release_override: extern "C" fn(owner: *const u8, owner_len: usize, id: u32) -> bool,
    #[doc(hidden)]
    pub frame_camera: extern "C" fn(out: *mut FrameCameraInfo) -> bool,
    #[doc(hidden)]
    pub set_jitter: extern "C" fn(
        owner: *const u8,
        owner_len: usize,
        jitter_x_px: f32,
        jitter_y_px: f32,
        reset_history: u32,
    ) -> bool,
    #[doc(hidden)]
    pub register_d3d12_draw_callback: Option<
        extern "C" fn(
            owner: *const u8,
            owner_len: usize,
            desc: *const D3d12DrawCallbackDesc,
            callback: D3d12DrawCallback,
            release: Option<extern "C" fn(user: *mut c_void)>,
            user: *mut c_void,
        ) -> u32,
    >,
    #[doc(hidden)]
    pub unregister_d3d12_draw_callback:
        Option<extern "C" fn(owner: *const u8, owner_len: usize, id: u32) -> bool>,
}

extern "C" fn run_d3d12_draw<F: Fn(&D3d12DrawView<'_>) -> D3d12DrawAction>(
    ctx: *const D3d12DrawContext,
    user: *mut c_void,
) -> u32 {
    catch_unwind(AssertUnwindSafe(|| {
        if user.is_null() {
            return D3d12DrawAction::Continue as u32;
        }
        // SAFETY: host guarantees `ctx` is valid for the duration of this call.
        let Some(view) = (unsafe { D3d12DrawView::from_raw(ctx) }) else {
            return D3d12DrawAction::Continue as u32;
        };
        // SAFETY: `user` was created via `Box::into_raw(Box::new(callback))` in `add_d3d12_draw_callback`.
        let callback = unsafe { &*user.cast::<F>() };
        callback(&view) as u32
    }))
    .unwrap_or(D3d12DrawAction::Continue as u32)
}

extern "C" fn run_d3d12<F: Fn(&D3d12PassView<'_>)>(
    ctx: *const D3d12PassContext,
    user: *mut c_void,
) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        if user.is_null() {
            return;
        }
        // SAFETY: host guarantees `ctx` is valid for the duration of this call.
        let Some(view) = (unsafe { D3d12PassView::from_raw(ctx) }) else {
            return;
        };
        // SAFETY: `user` was created via `Box::into_raw(Box::new(callback))` in `add_d3d12_pass_on_layer`.
        let callback = unsafe { &*user.cast::<F>() };
        callback(&view);
    }));
}

extern "C" fn release_d3d12<F>(user: *mut c_void) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        if user.is_null() {
            return;
        }
        // SAFETY: `user` is dropped once when the host finishes retiring the pass.
        drop(unsafe { Box::from_raw(user.cast::<F>()) });
    }));
}

impl GraphicsApi {
    pub const LAST_SLOT: u8 = 0x7f;
    pub const ORDER_LIMIT: u32 = 0x10_0000;
    pub const MAX_PASSES: usize = 64;
    pub const MAIN_LAYER: u8 = 1;

    pub fn capabilities(&self) -> Option<GraphicsCapabilities> {
        if has_game_base() && game_globals().g_GraphicsGlobals.m_pGraphics.is_null() {
            return None;
        }
        let mut out = GraphicsCapabilities::default();
        (self.capabilities)(&mut out).then_some(out)
    }

    pub fn add_d3d12_pass<F: Fn(&D3d12PassView<'_>) + Send + Sync + 'static>(
        &self,
        at: PassAt,
        callback: F,
    ) -> Result<D3d12RenderPass, RenderPassError> {
        self.add_d3d12_pass_on_layer(Self::MAIN_LAYER, at, 0, callback)
    }

    pub fn add_d3d12_pass_ordered<F: Fn(&D3d12PassView<'_>) + Send + Sync + 'static>(
        &self,
        at: PassAt,
        order: u32,
        callback: F,
    ) -> Result<D3d12RenderPass, RenderPassError> {
        self.add_d3d12_pass_on_layer(Self::MAIN_LAYER, at, order, callback)
    }

    pub fn add_d3d12_pass_on_layer<F: Fn(&D3d12PassView<'_>) + Send + Sync + 'static>(
        &self,
        layer: u8,
        at: PassAt,
        order: u32,
        callback: F,
    ) -> Result<D3d12RenderPass, RenderPassError> {
        let (slot, point) = at.slot();
        if layer > 1 || slot > Self::LAST_SLOT {
            return Err(RenderPassError::SlotOutOfRange);
        }
        if order >= Self::ORDER_LIMIT {
            return Err(RenderPassError::OrderOutOfRange);
        }
        let owner = plugin_name();
        let user = Box::into_raw(Box::new(callback)).cast::<c_void>();
        let id = (self.register_d3d12_pass)(
            owner.as_ptr(),
            owner.len(),
            layer,
            slot,
            point as u8,
            order,
            run_d3d12::<F>,
            release_d3d12::<F>,
            user,
        );
        if id == 0 {
            release_d3d12::<F>(user);
            return Err(RenderPassError::TooManyPasses);
        }
        Ok(D3d12RenderPass {
            id,
            unregister: self.unregister_d3d12_pass,
        })
    }

    pub fn acquire_override(&self, desc: &GraphicsOverrideDesc) -> Option<GraphicsOverride> {
        let owner = plugin_name();
        let id = (self.acquire_override)(owner.as_ptr(), owner.len(), desc);
        (id != 0).then_some(GraphicsOverride {
            id,
            update: self.update_override,
            release: self.release_override,
        })
    }

    pub fn frame_camera(&self) -> Option<FrameCameraInfo> {
        let mut out = FrameCameraInfo::default();
        (self.frame_camera)(&mut out).then_some(out)
    }

    pub fn set_jitter(&self, jitter_x_px: f32, jitter_y_px: f32, reset_history: bool) -> bool {
        let owner = plugin_name();
        (self.set_jitter)(
            owner.as_ptr(),
            owner.len(),
            jitter_x_px,
            jitter_y_px,
            u32::from(reset_history),
        )
    }

    pub fn add_d3d12_draw_callback<
        F: Fn(&D3d12DrawView<'_>) -> D3d12DrawAction + Send + Sync + 'static,
    >(
        &self,
        desc: &D3d12DrawCallbackDesc,
        callback: F,
    ) -> Option<D3d12DrawCallbackHandle> {
        if desc.flags
            & (D3D12_DRAW_CALLBACK_MATCH_PIXEL_SHADER | D3D12_DRAW_CALLBACK_MATCH_VERTEX_SHADER)
            == 0
        {
            return None;
        }
        let register = self.register_d3d12_draw_callback?;
        let unregister = self.unregister_d3d12_draw_callback?;
        let owner = plugin_name();
        let user = Box::into_raw(Box::new(callback)).cast::<c_void>();
        let id = register(
            owner.as_ptr(),
            owner.len(),
            desc,
            run_d3d12_draw::<F>,
            Some(release_d3d12::<F>),
            user,
        );
        if id == 0 {
            release_d3d12::<F>(user);
            return None;
        }
        Some(D3d12DrawCallbackHandle { id, unregister })
    }
}
