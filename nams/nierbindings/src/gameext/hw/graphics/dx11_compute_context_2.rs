//! `cComputeContextDx11`, the compute side of the D3D11 immediate context, built on `cComputeContextWinBase` and held by the compute context manager.

use std::ptr::from_ref;
use std::sync::atomic::{AtomicI32, Ordering};

use windows::Win32::Graphics::Direct3D11::ID3D11DeviceContext;

use crate::bindings::Effect::cIndirectArgsBuffer;
use crate::bindings::Hw::ComputeContext::cComputeContextDx11;
use crate::bindings::Hw::Graphics::{
    cComputeContextRecord, cComputeDispatchFence, cComputeDispatchIndirectParams,
    cComputeDispatchParams,
};
use crate::{ID3D11Buffer, ID3D11ComputeShader, ID3D11ShaderResourceView, ID3D11UnorderedAccessView};

/// Initial count of an unordered access view bind that keeps the counter the view already has.
pub const KEEP_UAV_COUNT: u32 = u32::MAX;

impl cComputeContextDx11 {
    fn d3d_context(&self) -> Option<&ID3D11DeviceContext> {
        self.d3d_device_ctx.as_ref()
    }

    /// Binds `view` to compute slot `slot`; `None` unbinds the slot.
    pub fn cs_set_shader_resource(&mut self, slot: u32, view: &ID3D11ShaderResourceView) {
        let Some(ctx) = self.d3d_context() else { return };
        unsafe { ctx.CSSetShaderResources(slot, Some(std::slice::from_ref(view))) };
    }

    /// Binds `view` to compute slot `slot` with `initial_count`; `None` unbinds the slot.
    pub fn cs_set_unordered_access_view(
        &mut self,
        slot: u32,
        view: &ID3D11UnorderedAccessView,
        initial_count: u32,
    ) {
        let Some(ctx) = self.d3d_context() else { return };
        unsafe {
            ctx.CSSetUnorderedAccessViews(slot, 1, Some(from_ref(view)), Some(&raw const initial_count))
        };
    }

    /// Sets the compute shader without class instances; `None` unbinds it.
    pub fn cs_set_shader(&mut self, shader: &ID3D11ComputeShader) {
        let Some(ctx) = self.d3d_context() else { return };
        unsafe { ctx.CSSetShader(shader.as_ref(), None) };
    }

    /// Overwrites the whole of `buffer` from `data`, subresource 0, depth pitch 0.
    pub fn update_subresource(&mut self, buffer: &ID3D11Buffer, data: *mut (), row_pitch: u32) {
        let Some(ctx) = self.d3d_context() else { return };
        unsafe { ctx.UpdateSubresource(buffer.as_deref(), 0, None, data.cast_const().cast(), row_pitch, 0) };
    }

    /// Runs the bound compute shader with `x` × `y` × `z` thread groups; does nothing without a device context.
    pub fn dispatch(&mut self, x: u32, y: u32, z: u32) {
        let Some(ctx) = self.d3d_context() else { return };
        unsafe { ctx.Dispatch(x, y, z) };
    }

    /// Dispatches with the group counts read from `args` at byte `offset`.
    pub fn dispatch_indirect(&mut self, args: &ID3D11Buffer, offset: u32) {
        let Some(ctx) = self.d3d_context() else { return };
        unsafe { ctx.DispatchIndirect(args.as_ref(), offset) };
    }

    /// Copies the whole of `src` into `dst` on the GPU; does nothing without a device context.
    pub fn copy_buffer(&mut self, dst: &ID3D11Buffer, src: &ID3D11Buffer) {
        let Some(ctx) = self.d3d_context() else { return };
        unsafe { ctx.CopyResource(dst.as_deref(), src.as_deref()) };
    }

    /// Writes the hidden counter of `src` into `dst` at byte `dst_offset`.
    pub fn copy_structure_count(
        &mut self,
        dst: &ID3D11Buffer,
        dst_offset: u32,
        src: &ID3D11UnorderedAccessView,
    ) {
        let Some(ctx) = self.d3d_context() else { return };
        unsafe { ctx.CopyStructureCount(dst.as_ref(), dst_offset, src.as_ref()) };
    }

    /// Sends the commands queued on the device context to the GPU; does nothing without one.
    pub fn flush(&mut self) {
        let Some(ctx) = self.d3d_context() else { return };
        unsafe { ctx.Flush() };
    }
}

impl cComputeContextRecord {
    /// The indirect argument buffer of a record tagged 2.
    pub fn uav_resource(&self) -> Option<&'static cIndirectArgsBuffer> {
        unsafe { self.m_pUavResource.as_ref() }
    }
}

impl cComputeDispatchParams {
    /// The fence a dispatch with these parameters marks busy once it is issued, `None` when there is none.
    pub fn fence(&self) -> Option<&'static mut cComputeDispatchFence> {
        unsafe { self.m_pFence.as_mut() }
    }
}

impl cComputeDispatchIndirectParams {
    /// The fence an indirect dispatch with these parameters marks busy once it is issued, `None` when there is none.
    pub fn fence(&self) -> Option<&'static mut cComputeDispatchFence> {
        unsafe { self.m_pFence.as_mut() }
    }

    /// The indirect argument buffer the group counts are read from.
    pub fn args(&self) -> Option<&'static cIndirectArgsBuffer> {
        unsafe { self.m_pArgs.as_ref() }
    }
}

impl cComputeDispatchFence {
    /// Sets the busy word to 1, then the second word to 0, each with a locked exchange.
    pub fn set_busy(&mut self) {
        unsafe { AtomicI32::from_ptr(&raw mut self.m_iBusy) }.swap(1, Ordering::SeqCst);
        unsafe { AtomicI32::from_ptr(&raw mut self.u4_0x4) }.swap(0, Ordering::SeqCst);
    }
}
