//! `cComputeContextDx11`, the Direct3D 11 compute context built on `cComputeContextWinBase`, holds the device context compute work is recorded on and is owned by the compute context manager.

use std::ffi::c_void;
use std::mem::{ManuallyDrop, size_of};
use std::ptr::with_exposed_provenance_mut;

use windows::Win32::Graphics::Direct3D11::{D3D11_MAP_READ, D3D11_MAPPED_SUBRESOURCE};
use windows::core::Interface;

use crate::bindings::Hw::ComputeContext::cComputeContextDx11;
use crate::bindings::Hw::Graphics::cTextureImpl;
use crate::bindings::Hw::RenderTarget::cRenderTargetImpl;
use crate::bindings::Hw::cComputeContextWinBase;
use crate::{
    ID3D11Buffer, ID3D11UnorderedAccessView, ID3D11View, VTClass, game_globals, memfree,
};

/// The render target of the display the frame is presented on, `None` before the display has one.
pub fn active_display_target() -> Option<&'static cRenderTargetImpl> {
    let graphics = unsafe { game_globals().g_GraphicsGlobals.m_pGraphics.as_ref() }?;
    let container = unsafe { graphics.display.active_target_container.as_ref() }?;
    Some(&container.c_render_target)
}

/// The view as an unordered access view, `None` for no view or a view of another kind.
pub fn as_unordered_access_view(view: &ID3D11View) -> ID3D11UnorderedAccessView {
    view.as_ref().and_then(|view| view.cast().ok())
}

impl cRenderTargetImpl {
    /// The texture the target created for itself, `None` for a target without one.
    pub fn own_texture(&self) -> Option<&'static cTextureImpl> {
        unsafe { self.m_pOwnTexture.as_ref() }
    }
}

impl cComputeContextDx11 {
    /// Releases the device context and clears the pointer to it.
    pub fn release_device_context(&mut self) {
        drop(self.d3d_device_ctx.take());
    }

    /// Clears the pointer to the device context without releasing it.
    pub fn forget_device_context(&mut self) {
        let _ = ManuallyDrop::new(self.d3d_device_ctx.take());
    }

    /// Points the object at the `cComputeContextWinBase` vtable, as the destructor chain does
    /// before the memory is freed.
    pub fn set_base_vtable(&mut self) {
        self.vt = with_exposed_provenance_mut(cComputeContextWinBase::vtable_address());
    }

    /// Gives the object's memory back to the heap. Nothing may touch the object afterwards.
    pub fn free_memory(&mut self) {
        unsafe { memfree(self, size_of::<Self>()) }
    }

    /// Fills every element of `view` with `values`.
    pub fn clear_unordered_access_view_uint(
        &mut self,
        view: &ID3D11UnorderedAccessView,
        values: &[u32; 4],
    ) {
        let Some(ctx) = self.d3d_device_ctx.as_ref() else {
            return;
        };
        unsafe { ctx.ClearUnorderedAccessViewUint(view.as_ref(), values) };
    }

    /// Maps subresource 0 of `buffer` for reading, without flags. `None` when the map fails.
    pub fn map_read(&mut self, buffer: &ID3D11Buffer) -> Option<*mut c_void> {
        let ctx = self.d3d_device_ctx.as_ref()?;
        let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
        unsafe { ctx.Map(buffer.as_deref(), 0, D3D11_MAP_READ, 0, Some(&raw mut mapped)) }.ok()?;
        Some(mapped.pData)
    }

    /// Unmaps subresource 0 of `buffer`.
    pub fn unmap(&mut self, buffer: &ID3D11Buffer) {
        let Some(ctx) = self.d3d_device_ctx.as_ref() else {
            return;
        };
        unsafe { ctx.Unmap(buffer.as_deref(), 0) };
    }

    /// Binds `buffer` to compute constant buffer slot `slot`; `None` unbinds the slot.
    pub fn cs_set_constant_buffer(&mut self, slot: u32, buffer: &ID3D11Buffer) {
        let Some(ctx) = self.d3d_device_ctx.as_ref() else {
            return;
        };
        unsafe { ctx.CSSetConstantBuffers(slot, Some(std::slice::from_ref(buffer))) };
    }
}
