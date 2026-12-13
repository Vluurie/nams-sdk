use std::ptr::null_mut;

use crate::bindings::Effect::Enlighten::Manager::EnlightenCubeMapSlot;
use crate::bindings::Hw::Graphics::{
    GraphicsShaderType, cComputeBufferHandle, cComputeBufferSetDesc, cSelectCubeTexManager,
};
use crate::bindings::Hw::cHeapInfo;
use crate::bindings::funcgen::Funcs::{
    CreateComputeShaderFromBlob, cComputeBufferHandle_Recreate,
    cSelectCubeTexManager_UploadCubeMapSlots,
};
use crate::{game_globals, zeroed_unchecked};

pub const CUBE_SLOT_STRIDE: u32 = 0x60;
pub const CUBE_OUTPUT_STRIDE: u32 = 0x20;

impl cComputeBufferSetDesc {
    /// Describes an immutable structured buffer of `element_count` elements of `element_stride` bytes that shaders read through a shader resource view, every other setting zero.
    pub fn structured_srv(element_stride: u32, element_count: u32) -> Self {
        let mut desc: Self = unsafe { zeroed_unchecked() };
        desc.m_eViewKind = GraphicsShaderType::D3D_SRV_DIMENSION_BUFFEREX;
        desc.m_nExtraViewFlags = 0;
        desc.m_eAccess = 1;
        desc.m_eStaging = 0;
        desc.m_nElementStride = element_stride;
        desc.m_nElementCount = element_count;
        desc.m_nCpuCopyAlignment = 0;
        desc.u8_0x20 = 0;
        desc
    }
}

impl cComputeBufferHandle {
    /// Destroys the buffer this handle owns and creates a new one as `desc` describes, filled from `initial_data`; false, with the handle left empty, without graphics, when an immutable buffer gets no data, for an unsupported view setting, or when creation fails.
    pub fn recreate(
        &mut self,
        initial_data: *mut (),
        heap: &mut cHeapInfo,
        desc: &mut cComputeBufferSetDesc,
    ) -> bool {
        unsafe { cComputeBufferHandle_Recreate(self, initial_data, heap, desc) != 0 }
    }
}

impl cSelectCubeTexManager {
    /// The global manager of the cube map selection compute pass, which writes one output entry per screen pixel.
    pub fn get() -> &'static mut Self {
        &mut game_globals().g_SelectCubeTexManager
    }

    /// The input ring buffer the next cube map slot upload replaces; panics when the ring index is past the three rings.
    pub fn next_input_ring(&mut self) -> &mut cComputeBufferHandle {
        let index = usize::try_from(self.m_uNextRingIndex).expect("cube input ring index");
        &mut self.m_CubeInputRing[index]
    }

    /// The game's upload: slot count comes from `m_aCubeMapCounts[m_iQualityLevel]`.
    pub fn upload_cube_map_slots(&mut self, slots: *mut EnlightenCubeMapSlot) {
        unsafe { cSelectCubeTexManager_UploadCubeMapSlots(self, slots) }
    }

    /// Creates the compute shader, three zeroed input rings of `slot_count` slots and one output
    /// entry per screen pixel.
    pub fn init_buffers(&mut self, blob: *mut (), size: u32, slot_count: u32) -> bool {
        let gg = game_globals();
        if unsafe { CreateComputeShaderFromBlob(&mut self.m_ComputeShader, blob, size) } == 0 {
            return false;
        }
        let mut desc = cComputeBufferSetDesc::structured_srv(CUBE_SLOT_STRIDE, slot_count);
        let mut zero: Vec<EnlightenCubeMapSlot> =
            vec![unsafe { zeroed_unchecked() }; slot_count as usize];
        for ring in self.m_CubeInputRing.iter_mut() {
            if !ring.recreate(zero.as_mut_ptr().cast(), &mut gg.g_GraphicBufferHeap, &mut desc) {
                return false;
            }
        }
        let (width, height) = match unsafe { gg.g_TargetTexture_Origin[0].m_pTexture.as_ref() } {
            Some(texture) => (texture.m_uWidth, texture.m_uHeight),
            None => (0, 0),
        };
        desc.m_nCpuCopyAlignment = 0;
        desc.u8_0x20 = 0;
        desc.m_nElementCount = height.wrapping_mul(width);
        desc.m_eAccess = 3;
        desc.m_eStaging = 0;
        desc.m_nExtraViewFlags = 0;
        desc.m_nElementStride = CUBE_OUTPUT_STRIDE;
        if !self
            .m_CubeOutput
            .recreate(null_mut(), &mut gg.g_GraphicGpuRwBufferHeap, &mut desc)
        {
            return false;
        }
        self.m_uNextRingIndex = 0;
        self.m_iRingIndex = 0;
        true
    }
}
