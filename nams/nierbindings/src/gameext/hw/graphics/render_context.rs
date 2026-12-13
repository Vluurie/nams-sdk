use crate::bindings::Hw::cGraphicContextDx11;
use crate::bindings::Hw::Graphics::{
    DepthSurfaceContainer, cBlendStateHandle, cConstantBufferSlot, cDepthStencilStateHandle,
    cGraphicsRenderContext, cRenderTargetRequest, cSamplerStateHandle,
    cTargetTexture, cTexture,
};
use crate::bindings::Hw::cRasterizerStateHandle;
use crate::bindings::cModel::cModelWork::ShaderStruct2;
use crate::bindings::funcgen::Funcs::{
    DrawTexturedQuadWithViewport, cGraphicsRenderContext_BindCameraConstantBufferToStage,
    cGraphicsRenderContext_BindConstantBuffer, cGraphicsRenderContext_BindRenderTarget,
    cGraphicsRenderContext_BindSingleRenderTargetWithDepth, cGraphicsRenderContext_ClearTextureSrv,
    cGraphicsRenderContext_CopyDepthToTexture, cGraphicsRenderContext_DrawPrimitives,
    cGraphicsRenderContext_SetBlendState, cGraphicsRenderContext_SetDepthStencilState,
    cGraphicsRenderContext_SetRasterizerState, cGraphicsRenderContext_SetShaderPair,
    cGraphicsRenderContext_SetTextureSrv, cRenderTargetRequest_Ctor,
    cRenderTargetRequest_SetTarget,
};
use crate::game_globals;
use crate::gameext::hw::graphics::constant_buffer::ConstantBufferSlotExt;
use crate::gameext::hw::graphics::graphics_context::ShaderStage;
use crate::zeroed_unchecked;
use std::ptr::null_mut;

/// Primitive mode the full screen quad passes draw with.
pub const TOPOLOGY_QUAD: u32 = 4;

/// One full screen textured quad draw through a chosen viewport.
pub struct TexturedQuadDraw<'a> {
    pub source: &'a mut cTargetTexture,
    pub constant_buffer: &'a mut cConstantBufferSlot,
    /// x, y, width, height.
    pub viewport: [f32; 4],
    pub blend_mode: i32,
    pub direct_blend_index: bool,
    pub clamp_sampler: bool,
    pub shader_variant: u32,
    pub depth_state: bool,
    pub flipped_quad: bool,
    pub alternate_raster_state: bool,
}

#[allow(deprecated)]
impl cRenderTargetRequest {
    /// The game's constructor: the four colour slots, the depth surface and the flags cleared,
    /// the slice count one.
    pub fn new() -> Self {
        let mut request: Self = unsafe { zeroed_unchecked() };
        unsafe { cRenderTargetRequest_Ctor(&mut request) };
        request
    }

    /// Puts `texture` into colour slot `index` at `mip_level`. `resolve` makes the slot its own
    /// resolve target: when the slot is later rebound to another texture, the device resolves the
    /// multisampled texture into its single sample copy. False for an index past the fourth slot,
    /// with nothing written.
    pub fn set_target(
        &mut self,
        index: i32,
        texture: &mut cTargetTexture,
        resolve: bool,
        mip_level: i32,
    ) -> bool {
        unsafe {
            cRenderTargetRequest_SetTarget(self, index, texture, resolve as i32, mip_level) != 0
        }
    }

    /// The depth surface the pass draws against. The holder's address goes into the request, as
    /// the vanilla passes do, and the binder reads the surface pointer out of it.
    pub fn set_depth(&mut self, depth: &mut DepthSurfaceContainer) {
        self.m_pDepthSurface = (depth as *mut DepthSurfaceContainer).cast();
    }

    /// No colour target at all: the device binds only the depth view and takes the viewport size
    /// from the depth surface. The bind fails without a depth surface.
    pub fn set_depth_only(&mut self) {
        self.m_bDepthReadOnly = 1;
    }
}

impl Default for cRenderTargetRequest {
    fn default() -> Self {
        Self::new()
    }
}

#[allow(deprecated)]
impl cGraphicsRenderContext {
    /// The device context this render context submits through, if it has one.
    pub fn graphic_context(&mut self) -> Option<&mut cGraphicContextDx11> {
        unsafe { self.m_pSubmitInterface.as_mut()?.m_pGraphicContext.as_mut() }
    }

    /// Binds `target` as the only colour target, without depth, resolve or slice.
    pub fn bind_single_target(&mut self, target: &mut cTargetTexture) -> bool {
        let mut request: cRenderTargetRequest = unsafe { zeroed_unchecked() };
        request.m_Targets[0].m_pTexture = target;
        unsafe { cGraphicsRenderContext_BindRenderTarget(self, &mut request, 1) != 0 }
    }

    /// Binds `target` as the only colour target with resolve enabled and slice count one,
    /// at mip level zero and without depth.
    pub fn bind_single_target_resolve(&mut self, target: &mut cTargetTexture) {
        const NO_DEPTH_READ_ONLY: i32 = 0;
        const SET_FULL_VIEWPORT: i32 = 1;
        const CONSTANT_BUFFER_INDEX: u32 = 0;
        const MIP_LEVEL: u32 = 0;
        unsafe {
            cGraphicsRenderContext_BindSingleRenderTargetWithDepth(
                self,
                target,
                null_mut(),
                NO_DEPTH_READ_ONLY,
                SET_FULL_VIEWPORT,
                CONSTANT_BUFFER_INDEX,
                MIP_LEVEL,
            );
        }
    }

    /// Turns the request into the device binding and sets the targets. The colour slots and the
    /// depth surface must agree in size, and a depth only request must carry a depth surface.
    /// `full_viewport` is the binder's third argument, true in the vanilla passes.
    pub fn bind_render_target(
        &mut self,
        request: &mut cRenderTargetRequest,
        full_viewport: bool,
    ) -> bool {
        unsafe { cGraphicsRenderContext_BindRenderTarget(self, request, full_viewport as i32) != 0 }
    }

    /// Copies the depth buffer bound right now into the surface `depth` holds, a subresource
    /// copy that needs equal sample counts. False without a submit interface, without a surface
    /// in the holder, or when the device copy fails.
    pub fn copy_depth_to_texture(&mut self, depth: &mut DepthSurfaceContainer) -> bool {
        unsafe {
            cGraphicsRenderContext_CopyDepthToTexture(
                self,
                (depth as *mut DepthSurfaceContainer).cast(),
            ) != 0
        }
    }

    /// `None` passes a null handle.
    pub fn set_blend_state(&mut self, state: Option<&mut cBlendStateHandle>) -> bool {
        let state = state.map_or(null_mut(), |state| state as *mut cBlendStateHandle);
        unsafe { cGraphicsRenderContext_SetBlendState(self, state) != 0 }
    }

    /// Binds the depth-stencil state `state` holds for the next draws, skipping the bind when it is already bound; false without a submit interface, when `state` holds none, or when the graphics context refuses it.
    pub fn set_depth_stencil_state(&mut self, state: &mut cDepthStencilStateHandle) -> bool {
        unsafe { cGraphicsRenderContext_SetDepthStencilState(self, state) != 0 }
    }

    /// Binds the rasterizer state `state` holds for the next draws, skipping the bind when it is already bound; false without a submit interface, when `state` holds none, or when the graphics context refuses it.
    pub fn set_rasterizer_state(&mut self, state: &mut cRasterizerStateHandle) -> bool {
        unsafe { cGraphicsRenderContext_SetRasterizerState(self, state) != 0 }
    }

    /// Binds the constant buffer of camera `camera_index` to `stage`.
    pub fn bind_camera_constant_buffer(&mut self, stage: ShaderStage, camera_index: i32) {
        unsafe {
            cGraphicsRenderContext_BindCameraConstantBufferToStage(
                self,
                stage as u32,
                camera_index,
            )
        }
    }

    /// Binds the buffer `slot_holder` holds into `slot` of `stage`, with `table` as the middle
    /// word of the device's binding triple. Nothing happens, and false comes back, for an empty
    /// holder, a slot of 14 or more, or no device context.
    pub fn bind_constant_buffer(
        &mut self,
        stage: ShaderStage,
        table: u32,
        slot: u32,
        slot_holder: &mut impl ConstantBufferSlotExt,
    ) -> bool {
        unsafe {
            cGraphicsRenderContext_BindConstantBuffer(
                self,
                stage as u32,
                table,
                slot,
                slot_holder.as_raw(),
            ) != 0
        }
    }

    /// Clears the shader resource view in `slot` of `stage`.
    pub fn clear_texture_srv(&mut self, stage: ShaderStage, slot: u32) {
        unsafe { cGraphicsRenderContext_ClearTextureSrv(self, stage as u32, slot) }
    }

    /// Sets the vertex shader and then the pixel shader of `shaders` for the next draws; false without a submit interface or vertex shader, or when the graphics context refuses either, the vertex shader staying set when only the pixel one fails.
    pub fn set_shader_pair(&mut self, shaders: &mut ShaderStruct2) -> bool {
        unsafe { cGraphicsRenderContext_SetShaderPair(self, shaders) != 0 }
    }

    /// Binds `texture` with `sampler` into `slot` of `stage` for the next draws; false without a submit interface, when either holds nothing, while the texture is mapped, for some texture and sampler combinations, or when the graphics context refuses the texture or the sampler.
    pub fn set_texture_srv(
        &mut self,
        stage: ShaderStage,
        slot: u32,
        texture: &mut cTexture,
        sampler: &mut cSamplerStateHandle,
    ) -> bool {
        unsafe {
            cGraphicsRenderContext_SetTextureSrv(self, stage as u32, slot, texture, sampler, -1)
                .get()
        }
    }

    /// Binds the unit quad's position and uv buffers plus the matching input
    /// layout, and tracks the vertex count the draw needs.
    pub fn bind_unit_quad(&mut self) {
        let gg = game_globals();
        let (pos, uv, layout) = (
            &gg.g_UnitQuadPos,
            &gg.g_UnitQuadUv,
            &gg.g_VertexLayoutPrimitiveTextured,
        );
        let Some(gc) = self.graphic_context() else {
            return;
        };
        if let Some(count) = gc.set_vertex_buffer(0, pos) {
            self.m_uVertexCount = count;
        }
        let Some(gc) = self.graphic_context() else {
            return;
        };
        gc.set_vertex_buffer(1, uv);
        gc.set_input_layout(layout);
    }

    /// Draws the unit quad with whatever shader and bindings are current.
    pub fn draw_unit_quad(&mut self) {
        self.bind_unit_quad();
        unsafe { cGraphicsRenderContext_DrawPrimitives(self, TOPOLOGY_QUAD) };
    }

    /// Draws one full screen textured quad through the given viewport, then
    /// restores the viewport to the full size of the bound target.
    pub fn draw_textured_quad(&mut self, draw: TexturedQuadDraw) {
        unsafe {
            DrawTexturedQuadWithViewport(
                self,
                draw.source,
                draw.constant_buffer,
                draw.viewport[0],
                draw.viewport[1],
                draw.viewport[2],
                draw.viewport[3],
                draw.blend_mode,
                draw.direct_blend_index as i32,
                draw.clamp_sampler as i32,
                draw.shader_variant,
                draw.depth_state as i32,
                draw.flipped_quad as i32,
                draw.alternate_raster_state as i32,
            );
        }
    }
}
