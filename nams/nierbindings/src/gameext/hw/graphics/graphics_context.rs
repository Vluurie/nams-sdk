use crate::bindings::Hw::cGraphicContextDx11;
use crate::bindings::Hw::Graphics::{
    cGfxConstantBufferBinding, cGfxResourceBinding, cVertexBufferHandle,
};
use crate::bindings::cModel::cModelWork::cVertexLayoutHandle;
use crate::{bindings::Hw::cGraphicContextWinBase, gameext::hw::graphics::Freeable};

impl Freeable for cGraphicContextWinBase {}

/// Shader stage a binding applies to. The device context tables are indexed by
/// this, not by a D3D11 stage enum.
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum ShaderStage {
    Vertex = 0,
    Pixel = 1,
}

/// Constant buffer table the render passes bind through. The graphics code
/// passes this as the second word of the binding triple.
pub const CB_TABLE_FILTER: u32 = 0xb8;

/// Constant buffer table the camera parameter buffer is bound through: the per frame camera
/// bind passes it as the second word for slot 13 on the vertex and the pixel stage.
pub const CB_TABLE_CAMERA: u32 = 0xc1;

impl cGraphicContextDx11 {
    /// Binds a constant buffer into `table`/`slot` of `stage`. Does nothing for
    /// a null buffer, matching how the game guards every one of these calls.
    pub fn set_constant_buffer(
        &mut self,
        stage: ShaderStage,
        table: u32,
        slot: u32,
        buffer: *mut (),
    ) {
        if buffer.is_null() {
            return;
        }
        let mut binding = cGfxConstantBufferBinding {
            stage: stage as u32,
            table,
            slot,
        };
        unsafe { ((*self.base.vt).vSetConstantBuffer)(self, &mut binding, buffer.cast()) };
    }

    /// Releases whatever shader resource view sits in `slot` of `stage`, so the
    /// texture can be bound as a render target in the next pass.
    pub fn clear_texture_srv(&mut self, stage: ShaderStage, slot: u32) {
        let mut binding = cGfxResourceBinding {
            table: stage as u32,
            slot,
        };
        unsafe {
            ((*self.base.vt).vGetResourceParam4)(self, (&raw mut binding).cast());
            ((*self.base.vt).vClearTextureSrv)(self, (&raw mut binding).cast());
        }
    }

    /// Binds a vertex buffer into `slot`. Returns the buffer's vertex count when
    /// the device accepted it, which the render context tracks for the draw.
    pub fn set_vertex_buffer(&mut self, slot: u32, handle: &cVertexBufferHandle) -> Option<u32> {
        let buffer = handle.m_pBuffer;
        if buffer.is_null() {
            return None;
        }
        unsafe {
            if ((*self.base.vt).vSetVertexBuffer)(self, slot, buffer.cast()) == 0 {
                return None;
            }
            Some((*buffer).m_nVertexCount)
        }
    }

    /// Binds the input layout a vertex buffer pair was authored for.
    pub fn set_input_layout(&mut self, handle: &cVertexLayoutHandle) {
        let layout = handle.m_pLayout;
        if layout.is_null() {
            return;
        }
        unsafe { ((*self.base.vt).vSetInputLayout)(self, layout.cast()) };
    }
}
