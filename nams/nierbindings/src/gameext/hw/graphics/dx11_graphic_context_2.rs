//! D3D11 graphics context.

use std::ffi::c_void;
use std::ptr::{copy_nonoverlapping, null_mut};
use std::sync::atomic::{AtomicI32, Ordering};

use windows::Win32::Graphics::Direct3D::D3D_PRIMITIVE_TOPOLOGY;
use windows::Win32::Graphics::Direct3D11::{
    D3D11_MAP_WRITE_DISCARD, D3D11_MAPPED_SUBRESOURCE, ID3D11BlendState, ID3D11Buffer,
    ID3D11DepthStencilState, ID3D11DepthStencilView, ID3D11DeviceContext, ID3D11Query,
    ID3D11RasterizerState, ID3D11RenderTargetView, ID3D11UnorderedAccessView,
};
use windows::core::Interface;

use crate::bindings::Effect::{cIndirectArgsBuffer, cIndirectArgsViews};
use crate::bindings::Hw::BlendState::cBlendStateImpl;
use crate::bindings::Hw::DepthStencilState::cDepthStencilStateImpl;
use crate::bindings::Hw::Graphics::{
    cComputeBufferResources, cComputeBufferSet, cComputeContextRecord, cIndexBufferImpl,
    cOcclusionQueryImpl, cSamplerStateImpl, cTextureImpl,
};
use crate::bindings::Hw::RasterizeState::cRasterizeStateImpl;
use crate::bindings::Hw::RenderTarget::cRenderTargetImpl;
use crate::bindings::Hw::Texture::{cRenderTargetViews, cTextureViews};
use crate::bindings::Hw::{cGraphicContextDx11, cVertexBufferImpl};
use crate::bindings::cModel::cModelWork::cConstantBufferImpl;
use crate::game_globals;

/// Address of a device object as the bind tables store it, null for none. Takes no reference.
pub fn com_raw<T: Interface>(object: &Option<T>) -> *mut () {
    object
        .as_ref()
        .map_or(null_mut(), |object| object.as_raw().cast())
}

/// Topology entry `prim_type` of the primitive table, `None` past its end.
pub fn primitive_topology_entry(prim_type: u32) -> Option<u32> {
    game_globals()
        .g_PrimitiveTopologyTable
        .get(prim_type as usize)
        .copied()
}

/// Patch list topology entry for `control_points`, `None` past the end of the table.
pub fn patch_topology_entry(control_points: u32) -> Option<u32> {
    game_globals()
        .g_PatchTopologyTable
        .get(control_points as usize)
        .copied()
}

impl cConstantBufferImpl {
    /// The device buffer, `None` while the buffer has no storage for it.
    pub fn device_buffer(&self) -> Option<&'static Option<ID3D11Buffer>> {
        unsafe { self.m_ppD3DBuffer.as_ref() }
    }
}

impl cBlendStateImpl {
    /// The device blend state, `None` while the state has no storage for it.
    pub fn device_state(&self) -> Option<&'static Option<ID3D11BlendState>> {
        unsafe { self.m_ppDeviceState.as_ref() }
    }
}

impl cRasterizeStateImpl {
    /// The device rasterizer state, `None` while the state has no storage for it.
    pub fn device_state(&self) -> Option<&'static Option<ID3D11RasterizerState>> {
        unsafe { self.m_ppDeviceState.as_ref() }
    }
}

impl cDepthStencilStateImpl {
    /// The device depth stencil state, `None` while the state has no storage for it.
    pub fn device_state(&self) -> Option<&'static Option<ID3D11DepthStencilState>> {
        unsafe { self.m_ppDeviceState.as_ref() }
    }
}

impl cSamplerStateImpl {
    /// Address of the device sampler state, `None` while the state has no storage for it.
    pub fn device_state(&self) -> Option<*mut ()> {
        unsafe { self.m_ppDeviceState.as_ref() }.copied()
    }
}

impl cOcclusionQueryImpl {
    /// The device query, `None` while the query has no storage for it.
    pub fn device_query(&self) -> Option<&'static Option<ID3D11Query>> {
        unsafe { self.m_ppDeviceQuery.as_ref() }
    }
}

impl cComputeBufferSet {
    /// The device objects of the set, `None` before they are created.
    pub fn resources(&self) -> Option<&'static cComputeBufferResources> {
        unsafe { self.m_pResources.as_ref() }
    }

    /// Clears a pending CPU copy upload. True when this call cleared it.
    pub fn take_cpu_copy_dirty(&mut self) -> bool {
        let flag = unsafe { AtomicI32::from_ptr(&raw mut self.m_bCpuCopyDirty) };
        if flag.load(Ordering::SeqCst) == 0 {
            return false;
        }
        loop {
            if flag
                .compare_exchange(1, 0, Ordering::SeqCst, Ordering::SeqCst)
                .is_ok()
            {
                return true;
            }
            if flag.load(Ordering::SeqCst) == 0 {
                return false;
            }
        }
    }
}

impl cComputeContextRecord {
    /// The buffer set of a record tagged 1.
    pub fn buffer_set(&self) -> Option<&'static cComputeBufferSet> {
        unsafe { self.m_pBufferSet.as_ref() }
    }

    /// The vertex buffer of a record tagged 3.
    pub fn vertex_buffer(&self) -> Option<&'static cVertexBufferImpl> {
        unsafe { self.m_pVertexBuffer.as_ref() }
    }

    /// The index buffer of a record tagged 4.
    pub fn index_buffer(&self) -> Option<&'static cIndexBufferImpl> {
        unsafe { self.m_pIndexBuffer.as_ref() }
    }

    /// The texture of a record tagged 5.
    pub fn texture(&self) -> Option<&'static cTextureImpl> {
        unsafe { self.m_pTexture.as_ref() }
    }
}

impl cIndirectArgsBuffer {
    /// The device views of the buffer, `None` before they are created.
    pub fn views(&self) -> Option<&'static cIndirectArgsViews> {
        unsafe { self.m_pViews.as_ref() }
    }
}

impl cTextureImpl {
    /// The device texture and its views, `None` before they are created.
    pub fn texture_views(&self) -> Option<&'static cTextureViews> {
        unsafe { self.m_pViews.as_ref() }
    }
}

impl cRenderTargetImpl {
    /// The device textures and views of the target, `None` before they are created.
    pub fn target_views(&self) -> Option<&'static cRenderTargetViews> {
        unsafe { self.m_pTextureRel.as_ref() }
    }
}

impl cGraphicContextDx11 {
    fn device_context(&self) -> Option<&ID3D11DeviceContext> {
        self.d3d_device_ctx.as_ref()
    }

    /// Sets how the next draws assemble their vertices, `topology` being a `D3D_PRIMITIVE_TOPOLOGY` value (4 is a triangle list); does nothing without a device context.
    pub fn ia_set_primitive_topology(&mut self, topology: u32) {
        let Some(ctx) = self.device_context() else {
            return;
        };
        unsafe { ctx.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY(topology as i32)) };
    }

    /// Draws `vertex_count` vertices of the bound vertex buffers from `start_vertex` on; does nothing without a device context.
    pub fn draw(&mut self, vertex_count: u32, start_vertex: u32) {
        let Some(ctx) = self.device_context() else {
            return;
        };
        unsafe { ctx.Draw(vertex_count, start_vertex) };
    }

    /// Draws `index_count` indices of the bound index buffer from `start_index` on, `base_vertex` added to each; does nothing without a device context.
    pub fn draw_indexed(&mut self, index_count: u32, start_index: u32, base_vertex: i32) {
        let Some(ctx) = self.device_context() else {
            return;
        };
        unsafe { ctx.DrawIndexed(index_count, start_index, base_vertex) };
    }

    /// Draws `instance_count` instances, numbered from `start_instance`, of `vertex_count` vertices from `start_vertex` on; does nothing without a device context.
    pub fn draw_instanced(
        &mut self,
        vertex_count: u32,
        instance_count: u32,
        start_vertex: u32,
        start_instance: u32,
    ) {
        let Some(ctx) = self.device_context() else {
            return;
        };
        unsafe { ctx.DrawInstanced(vertex_count, instance_count, start_vertex, start_instance) };
    }

    /// Draws `instance_count` instances, numbered from `start_instance`, of `index_count` indices from `start_index` on, `base_vertex` added to each index; does nothing without a device context.
    pub fn draw_indexed_instanced(
        &mut self,
        index_count: u32,
        instance_count: u32,
        start_index: u32,
        base_vertex: i32,
        start_instance: u32,
    ) {
        let Some(ctx) = self.device_context() else {
            return;
        };
        unsafe {
            ctx.DrawIndexedInstanced(
                index_count,
                instance_count,
                start_index,
                base_vertex,
                start_instance,
            )
        };
    }

    /// Draws with the counts read from `args` at byte `offset`.
    pub fn draw_instanced_indirect(&mut self, args: &Option<ID3D11Buffer>, offset: u32) {
        let Some(ctx) = self.device_context() else {
            return;
        };
        unsafe { ctx.DrawInstancedIndirect(args.as_ref(), offset) };
    }

    /// Draws indexed with the counts read from `args` at byte `offset`.
    pub fn draw_indexed_instanced_indirect(&mut self, args: &Option<ID3D11Buffer>, offset: u32) {
        let Some(ctx) = self.device_context() else {
            return;
        };
        unsafe { ctx.DrawIndexedInstancedIndirect(args.as_ref(), offset) };
    }

    /// Replaces the whole contents of `buffer` with `data`. False when the buffer cannot be mapped.
    pub fn write_discard(&mut self, buffer: &ID3D11Buffer, data: &[u8]) -> bool {
        let Some(ctx) = self.device_context() else {
            return false;
        };
        let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
        if unsafe { ctx.Map(buffer, 0, D3D11_MAP_WRITE_DISCARD, 0, Some(&mut mapped)) }.is_err() {
            return false;
        }
        unsafe {
            copy_nonoverlapping(data.as_ptr(), mapped.pData.cast::<u8>(), data.len());
            ctx.Unmap(buffer, 0);
        }
        true
    }

    /// Uploads the CPU copy of a compute buffer into its device buffer.
    pub fn upload_cpu_copy(&mut self, resources: &cComputeBufferResources, row_pitch: u32) {
        let (Some(ctx), Some(buffer)) = (self.device_context(), &resources.m_pBuffer) else {
            return;
        };
        let data = resources.m_pCpuCopy.cast_const().cast::<c_void>();
        unsafe { ctx.UpdateSubresource(buffer, 0, None, data, row_pitch, 0) };
    }

    /// Binds the colour views, the depth view and the unordered access views from `uav_start`
    /// up to `uav_count`.
    pub fn om_set_render_targets_and_uavs(
        &mut self,
        rtvs: &[Option<ID3D11RenderTargetView>],
        dsv: &Option<ID3D11DepthStencilView>,
        uav_start: u32,
        uav_count: u32,
        uavs: &[Option<ID3D11UnorderedAccessView>; 8],
        initial_counts: &[u32; 8],
    ) {
        let Some(ctx) = self.device_context() else {
            return;
        };
        unsafe {
            ctx.OMSetRenderTargetsAndUnorderedAccessViews(
                Some(rtvs),
                dsv.as_ref(),
                uav_start,
                uav_count.wrapping_sub(uav_start),
                Some(uavs.as_ptr().wrapping_add(uav_start as usize)),
                Some(initial_counts.as_ptr().wrapping_add(uav_start as usize)),
            )
        };
    }

    /// Fills every element of `view` with `values`; does nothing without a device context.
    pub fn clear_uav_uint(&mut self, view: &Option<ID3D11UnorderedAccessView>, values: [u32; 4]) {
        let Some(ctx) = self.device_context() else {
            return;
        };
        unsafe { ctx.ClearUnorderedAccessViewUint(view.as_ref(), &values) };
    }

    /// Binds `state` with the stored blend factor.
    pub fn om_set_blend_state(&mut self, state: &Option<ID3D11BlendState>, sample_mask: u32) {
        let factor = self.m_vBlendFactor.to_array();
        let Some(ctx) = self.device_context() else {
            return;
        };
        unsafe { ctx.OMSetBlendState(state.as_ref(), Some(&factor), sample_mask) };
    }

    /// Binds `state` as the rasterizer state, `None` restoring the Direct3D 11 default; does nothing without a device context.
    pub fn rs_set_state(&mut self, state: &Option<ID3D11RasterizerState>) {
        let Some(ctx) = self.device_context() else {
            return;
        };
        unsafe { ctx.RSSetState(state.as_ref()) };
    }

    /// Binds `state` as the depth-stencil state with stencil reference `stencil_ref`, `None` restoring the Direct3D 11 default; does nothing without a device context.
    pub fn om_set_depth_stencil_state(
        &mut self,
        state: &Option<ID3D11DepthStencilState>,
        stencil_ref: u32,
    ) {
        let Some(ctx) = self.device_context() else {
            return;
        };
        unsafe { ctx.OMSetDepthStencilState(state.as_ref(), stencil_ref) };
    }

    /// Starts collecting the data of `query` on the GPU; does nothing without a device context.
    pub fn begin_query(&mut self, query: &ID3D11Query) {
        let Some(ctx) = self.device_context() else {
            return;
        };
        unsafe { ctx.Begin(query) };
    }

    /// Stops collecting the data of `query`, which becomes readable once the GPU gets there; does nothing without a device context.
    pub fn end_query(&mut self, query: &ID3D11Query) {
        let Some(ctx) = self.device_context() else {
            return;
        };
        unsafe { ctx.End(query) };
    }

    /// Sends the commands queued on the device context to the GPU; does nothing without one.
    pub fn flush(&mut self) {
        let Some(ctx) = self.device_context() else {
            return;
        };
        unsafe { ctx.Flush() };
    }
}
