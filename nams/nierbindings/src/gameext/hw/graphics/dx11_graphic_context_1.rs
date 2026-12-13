//! `cGraphicContextDx11`, the D3D11 immediate context the render passes draw through, built on `cGraphicContextWinBase` and created by the graphics device together with the D3D11 device.

use std::mem::{ManuallyDrop, replace, size_of};
use std::ptr::with_exposed_provenance_mut;

use windows::Win32::Foundation::RECT;
use windows::Win32::Graphics::Direct3D11::{
    D3D11_BOX, D3D11_MAP, D3D11_MAPPED_SUBRESOURCE, D3D11_VIEWPORT, ID3D11DepthStencilView,
    ID3D11RenderTargetView, ID3D11Resource, ID3D11View,
};
use windows::core::Interface;

use crate::bindings::Hw::DepthSurface::{cDepthSurfaceImpl, cDepthSurfaceViews};
use crate::bindings::Hw::Graphics::{
    cBoundRenderTarget, cD3DBufferWrapper, cIndexBufferImpl, cRenderTargetBinding, cResolveRect,
};
use crate::bindings::Hw::RenderTarget::cRenderTargetImpl;
use crate::bindings::Hw::{cGraphicContextDx11, cGraphicContextWinBase, cVertexBufferImpl};
use crate::bindings::cModel::cModelWork::cDisplayImpl;
use crate::bindings::funcgen::Funcs::BlitTextureToRenderTarget;
use crate::{DXGI_FORMAT, VTClass, memfree};

/// Points `slot` at `value` the way the context's binding caches do: no reference is taken for
/// `value` and none is released for what `slot` held. The holder of the object keeps it alive.
pub fn set_cached_com<T: Interface>(slot: &mut Option<T>, value: Option<&T>) {
    let alias = value.map(com_alias);
    let _ = ManuallyDrop::new(replace(slot, alias));
}

/// A second handle to `object` that took no reference. Dropping it releases one reference.
pub fn com_alias<T: Interface>(object: &T) -> T {
    unsafe { T::from_raw(object.as_raw()) }
}

/// The resource behind `view`, holding the reference the view adds for it. `None` for a view
/// without one.
pub fn view_resource(view: &ID3D11View) -> Option<ID3D11Resource> {
    unsafe { view.GetResource() }.ok()
}

impl cGraphicContextDx11 {
    /// Points the object at the `cGraphicContextDx11` vtable.
    pub fn set_dx11_vtable(&mut self) {
        self.base.vt = with_exposed_provenance_mut(cGraphicContextDx11::vtable_address());
    }

    /// Points the object at the `cGraphicContextWinBase` vtable, as the destructor chain does
    /// before the memory is freed.
    pub fn set_win_base_vtable(&mut self) {
        self.base.vt = with_exposed_provenance_mut(cGraphicContextWinBase::vtable_address());
    }

    /// Gives the object's memory back to the heap. Nothing may touch the object afterwards.
    pub fn free_memory(&mut self) {
        unsafe { memfree(self, size_of::<Self>()) }
    }

    /// The depth surface bound last, `None` before one was bound.
    pub fn depth_target(&self) -> Option<&'static cDepthSurfaceImpl> {
        unsafe { self.m_pDepthTarget.as_ref() }
    }

    /// Draws `texture` into bound target `rt_index` through the blit shaders, for a copy between
    /// formats.
    pub fn blit_texture_to_render_target(
        &mut self,
        texture: &mut cRenderTargetImpl,
        rt_index: i32,
        rect: &mut cResolveRect,
        use_alt_ps: u8,
    ) -> i32 {
        let blit = self.m_pDeviceLink;
        unsafe { BlitTextureToRenderTarget(blit, self, texture, rt_index, rect, use_alt_ps) }
    }

    /// Maps subresource 0 of `resource` with `map_type` and no flags: the data pointer and the
    /// row pitch. `None` when the map fails or the context has no device context.
    pub fn d3d_map(
        &self,
        resource: Option<&ID3D11Resource>,
        map_type: D3D11_MAP,
    ) -> Option<(*mut (), u32)> {
        let ctx = self.d3d_device_ctx.as_ref()?;
        let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
        unsafe { ctx.Map(resource, 0, map_type, 0, Some(&raw mut mapped)) }.ok()?;
        Some((mapped.pData.cast(), mapped.RowPitch))
    }

    /// Unmaps subresource 0 of `resource`.
    pub fn d3d_unmap(&self, resource: Option<&ID3D11Resource>) {
        let Some(ctx) = self.d3d_device_ctx.as_ref() else {
            return;
        };
        unsafe { ctx.Unmap(resource, 0) };
    }

    /// Binds `views` as the colour targets and `depth` as the depth target. `None` binds no
    /// colour target.
    pub fn d3d_om_set_render_targets(
        &self,
        views: Option<&[Option<ID3D11RenderTargetView>]>,
        depth: Option<&ID3D11DepthStencilView>,
    ) {
        let Some(ctx) = self.d3d_device_ctx.as_ref() else {
            return;
        };
        unsafe { ctx.OMSetRenderTargets(views, depth) };
    }

    /// Fills the whole of `view` with the RGBA `color`; does nothing without a device context.
    pub fn d3d_clear_render_target_view(&self, view: &ID3D11RenderTargetView, color: &[f32; 4]) {
        let Some(ctx) = self.d3d_device_ctx.as_ref() else {
            return;
        };
        unsafe { ctx.ClearRenderTargetView(view, color) };
    }

    /// Clears `view` to `depth` and `stencil`, the D3D11 clear `flags` choosing which (1 depth, 2 stencil); does nothing without a device context.
    pub fn d3d_clear_depth_stencil_view(
        &self,
        view: Option<&ID3D11DepthStencilView>,
        flags: u32,
        depth: f32,
        stencil: u8,
    ) {
        let Some(ctx) = self.d3d_device_ctx.as_ref() else {
            return;
        };
        unsafe { ctx.ClearDepthStencilView(view, flags, depth, stencil) };
    }

    /// Resolves subresource 0 of the multisampled `src` into subresource 0 of `dst`.
    pub fn d3d_resolve_subresource(
        &self,
        dst: Option<&ID3D11Resource>,
        src: Option<&ID3D11Resource>,
        format: DXGI_FORMAT,
    ) {
        let Some(ctx) = self.d3d_device_ctx.as_ref() else {
            return;
        };
        unsafe { ctx.ResolveSubresource(dst, 0, src, 0, format) };
    }

    /// Copies `src_box` of subresource 0 of `src`, or all of it for `None`, to the origin of
    /// subresource 0 of `dst`.
    pub fn d3d_copy_subresource_region(
        &self,
        dst: Option<&ID3D11Resource>,
        src: Option<&ID3D11Resource>,
        src_box: Option<&D3D11_BOX>,
    ) {
        let Some(ctx) = self.d3d_device_ctx.as_ref() else {
            return;
        };
        let src_box = src_box.map(std::ptr::from_ref);
        unsafe { ctx.CopySubresourceRegion(dst, 0, 0, 0, 0, src, 0, src_box) };
    }

    /// Sets `viewport` as the only viewport.
    pub fn d3d_set_viewport(&self, viewport: D3D11_VIEWPORT) {
        let Some(ctx) = self.d3d_device_ctx.as_ref() else {
            return;
        };
        unsafe { ctx.RSSetViewports(Some(std::slice::from_ref(&viewport))) };
    }

    /// Sets `rect` as the only scissor rectangle.
    pub fn d3d_set_scissor_rect(&self, rect: RECT) {
        let Some(ctx) = self.d3d_device_ctx.as_ref() else {
            return;
        };
        unsafe { ctx.RSSetScissorRects(Some(std::slice::from_ref(&rect))) };
    }
}

impl cBoundRenderTarget {
    /// The target bound to the slot, `None` for an empty slot.
    pub fn target(&self) -> Option<&'static cRenderTargetImpl> {
        unsafe { self.m_pTarget.as_ref() }
    }

    /// The target the slot is resolved into when it is rebound, `None` for none.
    pub fn resolve_target(&self) -> Option<&'static cRenderTargetImpl> {
        unsafe { self.m_pResolveTarget.as_ref() }
    }
}

impl cRenderTargetBinding {
    /// The colour target of slot `slot`, `None` for an empty slot or one past the fourth.
    pub fn color_target(&self, slot: usize) -> Option<&'static cRenderTargetImpl> {
        let target = *self.m_Views.get(slot.checked_mul(2)?)?;
        unsafe { target.as_ref() }
    }

    /// The depth surface of the binding, `None` for none.
    pub fn depth_surface(&self) -> Option<&'static cDepthSurfaceImpl> {
        unsafe { self.m_pDepthView.as_ref() }
    }
}

impl cDisplayImpl {
    /// The render target of the display's swap chain, `None` before the display has one.
    pub fn active_target_mut(&mut self) -> Option<&mut cRenderTargetImpl> {
        let container = unsafe { self.active_target_container.as_mut() }?;
        Some(&mut container.c_render_target)
    }
}

impl cDepthSurfaceImpl {
    /// The depth texture and its depth-stencil view, `None` before they are created.
    pub fn surface_views(&self) -> Option<&'static cDepthSurfaceViews> {
        unsafe { self.m_pViews.as_ref() }
    }
}

impl cVertexBufferImpl {
    /// The device buffer holder, `None` before the buffer is created.
    pub fn buffer_wrapper(&self) -> Option<&'static cD3DBufferWrapper> {
        unsafe { self.p_graphic_buffer_0x20.as_ref() }
    }
}

impl cIndexBufferImpl {
    /// The device buffer holder, `None` before the buffer is created.
    pub fn buffer_wrapper(&self) -> Option<&'static cD3DBufferWrapper> {
        unsafe { self.m_pD3DBuffer.as_ref() }
    }
}
