//! The state objects, queries and secondary display targets `cGraphicDeviceDx11` creates through its `cGraphicDeviceResources`, and the video cards it enumerated at start-up.

use std::ptr::{NonNull, copy_nonoverlapping};
use std::slice;

use windows::Win32::Graphics::Direct3D11::{
    D3D11_COMPARISON_FUNC, D3D11_CULL_MODE, D3D11_DEPTH_STENCIL_DESC, D3D11_QUERY_DESC,
    D3D11_RASTERIZER_DESC, D3D11_STENCIL_OP,
};
use windows::Win32::Graphics::Dxgi::DXGI_PRESENT;
use windows::core::Interface;

use crate::bindings::Effect::{cIndirectArgsBuffer, cIndirectArgsDesc};
use crate::bindings::Hw::BlendState::cBlendStateImpl;
use crate::bindings::Hw::DepthStencilState::cDepthStencilStateImpl;
use crate::bindings::Hw::Graphics::{
    PrivateVideoCardArray, RenderTargetImplContainer, cBlendStateDesc, cDepthStencilStateDesc,
    cGraphicDeviceResources, cOcclusionQueryImpl, cOffscreenTargetSize, cRasterizerStateDesc,
    cSamplerStateDesc, cSamplerStateImpl, cSecondaryDisplayTarget, cSecondaryWindowDesc,
};
use crate::bindings::Hw::RasterizeState::cRasterizeStateImpl;
use crate::bindings::Hw::{cGraphicDeviceDx11, cHeapInfo};
use crate::bindings::cModel::cModelWork::cConstantBufferImpl;
use crate::bindings::funcgen::Funcs::{
    DestroyRenderTargetContainer, Hw_cGraphicDeviceResources_CreateBlendState,
    Hw_cGraphicDeviceResources_CreateConstantBufferStorage,
    Hw_cGraphicDeviceResources_CreateIndirectArgsBuffer,
    Hw_cGraphicDeviceResources_CreateOffscreenRenderTarget,
    Hw_cGraphicDeviceResources_CreateSamplerState,
};
use crate::{
    HWND, ID3D11DepthStencilState, ID3D11Query, ID3D11RasterizerState, game_globals, memfree,
};

impl cGraphicDeviceDx11 {
    /// Every enumerated video card; empty before the enumeration.
    pub fn video_cards(&self) -> &[PrivateVideoCardArray] {
        let Ok(count) = usize::try_from(self.gpu_count) else {
            return &[];
        };
        if self.gpu_array.is_null() {
            return &[];
        }
        unsafe { slice::from_raw_parts(self.gpu_array, count) }
    }

    /// Every enumerated video card, writable; empty before the enumeration.
    pub fn video_cards_mut(&mut self) -> &mut [PrivateVideoCardArray] {
        let Ok(count) = usize::try_from(self.gpu_count) else {
            return &mut [];
        };
        if self.gpu_array.is_null() {
            return &mut [];
        }
        unsafe { slice::from_raw_parts_mut(self.gpu_array, count) }
    }
}

impl cGraphicDeviceResources {
    /// An empty eight byte block from the work heap that holds one device object; `None` when
    /// the heap is full.
    pub fn alloc_device_object_slot<T: Interface>(&self) -> Option<&'static mut Option<T>> {
        let heap = NonNull::new(self.work_heap)?;
        let slot = unsafe { cHeapInfo::alloc_raw(heap, 8, 0) }?.cast::<Option<T>>();
        unsafe {
            slot.as_ptr().write(None);
            Some(&mut *slot.as_ptr())
        }
    }

    /// Creates a rasterizer state into `out`. False when the device refuses it or there is no
    /// device.
    pub fn create_d3d_rasterizer_state(
        &self,
        desc: &D3D11_RASTERIZER_DESC,
        out: &mut ID3D11RasterizerState,
    ) -> bool {
        let Some(device) = self.d3d11_device.as_ref() else {
            return false;
        };
        unsafe { device.CreateRasterizerState(desc, Some(std::ptr::from_mut(out))) }.is_ok()
    }

    /// Creates a depth stencil state into `out`. False when the device refuses it or there is
    /// no device.
    pub fn create_d3d_depth_stencil_state(
        &self,
        desc: &D3D11_DEPTH_STENCIL_DESC,
        out: &mut ID3D11DepthStencilState,
    ) -> bool {
        let Some(device) = self.d3d11_device.as_ref() else {
            return false;
        };
        unsafe { device.CreateDepthStencilState(desc, Some(std::ptr::from_mut(out))) }.is_ok()
    }

    /// Creates a query into `out`. False when the device refuses it or there is no device.
    pub fn create_d3d_query(&self, desc: &D3D11_QUERY_DESC, out: &mut ID3D11Query) -> bool {
        let Some(device) = self.d3d11_device.as_ref() else {
            return false;
        };
        unsafe { device.CreateQuery(desc, Some(std::ptr::from_mut(out))) }.is_ok()
    }

    /// Creates the device buffer of `buffer` with room for `slice_count` slices of
    /// `byte_size` bytes, rounded up to 16.
    pub fn create_constant_buffer_storage(
        &mut self,
        buffer: &mut cConstantBufferImpl,
        byte_size: u32,
        slice_count: i32,
    ) -> bool {
        unsafe {
            Hw_cGraphicDeviceResources_CreateConstantBufferStorage(
                self,
                buffer,
                byte_size,
                slice_count,
            )
        }
        .get()
    }

    /// Creates the buffer and views of `buffer` from `desc`.
    pub fn create_indirect_args_buffer(
        &mut self,
        buffer: &mut cIndirectArgsBuffer,
        heap: &mut cHeapInfo,
        desc: &mut cIndirectArgsDesc,
    ) -> bool {
        unsafe { Hw_cGraphicDeviceResources_CreateIndirectArgsBuffer(self, buffer, heap, desc) }
            .get()
    }

    /// Creates the device blend state of `state` from `desc`.
    pub fn create_blend_state(
        &mut self,
        state: &mut cBlendStateImpl,
        desc: &mut cBlendStateDesc,
    ) -> bool {
        unsafe { Hw_cGraphicDeviceResources_CreateBlendState(self, state, desc) }.get()
    }

    /// Creates the device sampler state of `state` from `desc`.
    pub fn create_sampler_state(
        &mut self,
        state: &mut cSamplerStateImpl,
        desc: &mut cSamplerStateDesc,
    ) -> bool {
        unsafe { Hw_cGraphicDeviceResources_CreateSamplerState(self, state, desc) }.get()
    }

    /// Builds a new swap chain and render target container for `target` on `hwnd` at `size`.
    /// The container it replaces is left to the caller.
    pub fn create_offscreen_render_target(
        &mut self,
        target: &mut cSecondaryDisplayTarget,
        hwnd: HWND,
        size: &mut cOffscreenTargetSize,
    ) -> bool {
        unsafe { Hw_cGraphicDeviceResources_CreateOffscreenRenderTarget(self, target, hwnd, size) }
            .get()
    }
}

/// Releases the device object in `slot` and gives the block back to its heap.
pub fn free_device_object_slot<T: Interface>(slot: &'static mut Option<T>) {
    *slot = None;
    unsafe { memfree(slot, 8) }
}

/// The D3D11 cull mode for a cull mode index; `None` outside the table.
pub fn d3d11_cull_mode(index: u32) -> Option<D3D11_CULL_MODE> {
    let table: &[i32; 3] = &game_globals().g_CullModeToD3D11;
    let mode = *table.get(usize::try_from(index).ok()?)?;
    Some(D3D11_CULL_MODE(mode))
}

/// The D3D11 comparison function for a comparison index; `None` outside the table.
pub fn d3d11_comparison_func(index: u32) -> Option<D3D11_COMPARISON_FUNC> {
    let table: &[i32; 8] = &game_globals().g_ComparisonFuncToD3D11;
    let func = *table.get(usize::try_from(index).ok()?)?;
    Some(D3D11_COMPARISON_FUNC(func))
}

/// The D3D11 stencil operation for a stencil operation index, read from the comparison table
/// like the depth stencil state creation does; `None` outside the table.
pub fn d3d11_stencil_op(index: u32) -> Option<D3D11_STENCIL_OP> {
    let table: &[i32; 8] = &game_globals().g_ComparisonFuncToD3D11;
    let op = *table.get(usize::try_from(index).ok()?)?;
    Some(D3D11_STENCIL_OP(op))
}

impl cRasterizeStateImpl {
    /// Keeps a copy of `desc` as the cache key and takes `state`, which then belongs to this
    /// object.
    pub fn attach_device_state(
        &mut self,
        desc: &cRasterizerStateDesc,
        state: &'static mut ID3D11RasterizerState,
    ) {
        unsafe { copy_nonoverlapping(desc, &mut self.m_Desc, 1) };
        self.m_ppDeviceState = state;
    }
}

impl cDepthStencilStateImpl {
    /// Keeps a copy of `desc` as the cache key and takes `state`, which then belongs to this
    /// object.
    pub fn attach_device_state(
        &mut self,
        desc: &cDepthStencilStateDesc,
        state: &'static mut ID3D11DepthStencilState,
    ) {
        unsafe { copy_nonoverlapping(desc, &mut self.m_Desc, 1) };
        self.m_ppDeviceState = state;
    }
}

impl cOcclusionQueryImpl {
    /// Takes `query`, which then belongs to this object.
    pub fn attach_device_query(&mut self, query: &'static mut ID3D11Query) {
        self.m_ppDeviceQuery = query;
    }
}

impl cSecondaryDisplayTarget {
    /// The swap chain and render target the target presents through, `None` before they exist.
    pub fn target_container(&self) -> Option<&'static mut RenderTargetImplContainer> {
        unsafe { self.m_pTargetContainer.as_mut() }
    }

    /// The window the target presents into, `None` without one.
    pub fn window_desc(&self) -> Option<&'static cSecondaryWindowDesc> {
        unsafe { self.m_pWindowDesc.as_ref() }
    }
}

impl RenderTargetImplContainer {
    /// Presents the swap chain, synchronised to the vertical blank unless vsync is off. Nothing
    /// without a swap chain.
    pub fn present_swap_chain(&self) {
        let Some(swap_chain) = self.swapchain.as_ref() else {
            return;
        };
        let sync_interval = u32::from(self.m_bVsyncDisabled == 0);
        let _ = unsafe { swap_chain.Present(sync_interval, DXGI_PRESENT(0)) };
    }
}

/// Releases the swap chain and render target of `container` and gives the container back to
/// its heap.
pub fn destroy_render_target_container(container: &'static mut RenderTargetImplContainer) {
    unsafe { DestroyRenderTargetContainer(container) };
}
