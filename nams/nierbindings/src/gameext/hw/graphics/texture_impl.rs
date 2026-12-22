#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

use std::ptr::NonNull;

use windows::Win32::Graphics::Direct3D11::{
    D3D11_TEXTURE2D_DESC, ID3D11ShaderResourceView, ID3D11Texture2D,
};
use windows::Win32::Graphics::Dxgi::Common::{
    DXGI_FORMAT, DXGI_FORMAT_A8_UNORM, DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_FORMAT_B8G8R8A8_UNORM_SRGB,
    DXGI_FORMAT_BC1_UNORM, DXGI_FORMAT_BC1_UNORM_SRGB, DXGI_FORMAT_BC2_UNORM,
    DXGI_FORMAT_BC2_UNORM_SRGB, DXGI_FORMAT_BC3_UNORM, DXGI_FORMAT_BC3_UNORM_SRGB,
    DXGI_FORMAT_R8_UNORM, DXGI_FORMAT_R8G8B8A8_UNORM, DXGI_FORMAT_R8G8B8A8_UNORM_SRGB,
    DXGI_FORMAT_R11G11B10_FLOAT, DXGI_FORMAT_R16_FLOAT, DXGI_FORMAT_R16G16_FLOAT,
    DXGI_FORMAT_R16G16B16A16_FLOAT, DXGI_FORMAT_R32_FLOAT, DXGI_FORMAT_R32G32_FLOAT,
    DXGI_FORMAT_R32G32B32A32_FLOAT,
};
use windows::core::Interface;

use crate::bindings::GameGlobals;
use crate::bindings::Hw::Graphics::{
    cGraphicDeviceResources, cGraphicsGlobals, cTexture, cTextureImpl,
};
use crate::bindings::Hw::Texture::Request::{
    CreateTextureRequest, D3DViewDimension, DxgiFormat, MipLayoutEntry, NierFormatCategory,
};
use crate::bindings::Hw::Texture::cTextureViews;
use crate::bindings::Hw::cHeapInfo;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    Hw_cGraphicDeviceDx11_CreateTextureResources, Hw_cTexture_ctor,
    Hw_cTextureImpl_ReleaseResources, Hw_cTextureImpl_ctor, cTextureViews_dtor,
};
use crate::gameext::dds::{DdsImage, Dimension, srgb_variant};
use crate::zeroed_unchecked;

impl cTextureImpl {
    /// A texture object from the graphics work heap, constructed; None without graphics or when
    /// the heap is full.
    pub fn alloc_in_work_heap() -> Option<NonNull<Self>> {
        // SAFETY: only the field's address is taken; no reference to the globals is formed.
        let graphics =
            unsafe { (*GameGlobals::ptr()).g_GraphicsGlobals.as_ptr() as *const cGraphicsGlobals };
        // SAFETY: two pointers the graphics startup sets and its shutdown clears.
        let (device, heap) = unsafe { ((*graphics).m_pGraphics, (*graphics).m_pWorkHeap) };
        if device.is_null() {
            return None;
        }
        // SAFETY: the work heap lives as long as the graphics and locks itself.
        unsafe { Self::alloc_in(NonNull::new(heap)?) }
    }

    /// A texture object from `heap`, constructed; None when the heap is full.
    ///
    /// # Safety
    /// `heap` is a live heap that locks itself.
    unsafe fn alloc_in(heap: NonNull<cHeapInfo>) -> Option<NonNull<Self>> {
        // SAFETY: the caller's contract.
        let texture = unsafe { cHeapInfo::alloc_uninit::<Self>(heap) }?.cast();
        // SAFETY: storage for one texture object, only ours.
        unsafe { Self::construct(texture) };
        Some(texture)
    }

    /// Runs the constructor on storage for one texture object: vtables, no views, not
    /// recreatable.
    ///
    /// # Safety
    /// `this` is storage for one texture object that only this thread reaches.
    #[allow(deprecated)]
    pub unsafe fn construct(this: NonNull<Self>) {
        // SAFETY: the caller's contract; the constructor only writes the object's fields.
        unsafe { Hw_cTextureImpl_ctor(this.as_ptr()) };
    }

    /// Frees the CPU block and the views and clears the description; the object stays a
    /// constructed texture object.
    ///
    /// # Safety
    /// `this` is a constructed texture object whose views nothing draws with any more.
    #[allow(deprecated)]
    pub unsafe fn release_resources(this: NonNull<Self>) {
        // SAFETY: the caller's contract.
        unsafe { Hw_cTextureImpl_ReleaseResources(this.as_ptr()) };
    }

    /// Tears the texture object down and gives its memory back.
    ///
    /// # Safety
    /// `this` is a live texture object that nothing uses afterwards.
    pub unsafe fn delete(this: NonNull<Self>) {
        // SAFETY: the caller's contract; bit 0 makes the deleting destructor free the memory.
        unsafe {
            let free = (*(*this.as_ptr()).base.vt).vFree;
            free(this.as_ptr(), 1);
        }
    }

    /// Builds the D3D texture and view of `this` from `image` and fills in its description.
    /// False, with `this` left without views, when the views block does not allocate or D3D
    /// refuses the image.
    ///
    /// # Safety
    /// `this` is a constructed texture object without views, such as one from
    /// [`Self::alloc_in_work_heap`], that only this thread reaches, and `resources` are the
    /// graphics device's.
    #[allow(deprecated)]
    pub unsafe fn build_from_dds(
        this: NonNull<Self>,
        resources: NonNull<cGraphicDeviceResources>,
        image: &DdsImage<'_>,
        srgb: bool,
        format_class: u32,
    ) -> bool {
        let format = if srgb {
            srgb_variant(image.format())
        } else {
            image.format()
        };
        let mut table: Vec<MipLayoutEntry> = image
            .subresources()
            .iter()
            .map(|subresource| {
                // SAFETY: a plain entry; its three fields are set below.
                let mut entry: MipLayoutEntry = unsafe { zeroed_unchecked() };
                entry.data = subresource.data.as_ptr().cast_mut().cast();
                entry.row_pitch = subresource.row_pitch;
                entry.slice_pitch = subresource.slice_pitch;
                entry
            })
            .collect();
        // D3D reads one entry per mip of every array slice through the bare pointer.
        let expected = u64::from(image.mip_levels()).checked_mul(u64::from(image.array_size()));
        if u64::try_from(table.len()).ok() != expected {
            return false;
        }

        // SAFETY: the caller's contract; only the heap pointer is read.
        let Some(heap) = NonNull::new(unsafe { (*resources.as_ptr()).work_heap }) else {
            return false;
        };
        // SAFETY: the device's work heap, which locks itself.
        let Some(views) = (unsafe { cHeapInfo::alloc_uninit::<cTextureViews>(heap) }) else {
            return false;
        };
        let views = views.cast::<cTextureViews>();
        // SAFETY: storage for one views block; all zero holds no view.
        unsafe { views.as_ptr().write_bytes(0, 1) };

        // SAFETY: a plain request; every field is set below.
        let mut request: CreateTextureRequest = unsafe { zeroed_unchecked() };
        request.m_eViewDimension = match image.dimension() {
            Dimension::Texture1D => D3DViewDimension::VIEW_DIM_1D,
            Dimension::Texture2D => D3DViewDimension::VIEW_DIM_2D,
            Dimension::Texture3D => D3DViewDimension::VIEW_DIM_3D,
        };
        request.m_uWidth = u64::from(image.width());
        request.m_uHeight = u64::from(image.height());
        request.m_uDepth = u64::from(image.depth());
        request.m_uMipLevels = u64::from(image.mip_levels());
        request.m_uArraySize = u64::from(image.array_size());
        // SAFETY: any value is a valid format field.
        request.m_eFormat = unsafe { DxgiFormat::new_unchecked(format.0) };
        request.m_bIsCube = u32::from(image.is_cube());
        request.m_pSubresourceData = table.as_mut_ptr();

        // SAFETY: the table points into `image`, every subresource's bytes at the pitches D3D
        // reads them with; the view goes into our block, which nothing else reaches. The call
        // only creates a texture and a view on the device, which is made without the
        // single-threaded flag, and never uses the immediate context, so builds on several
        // threads at once are fine.
        let built = unsafe {
            Hw_cGraphicDeviceDx11_CreateTextureResources(
                resources.as_ptr(),
                views.as_ptr(),
                &raw mut (*views.as_ptr()).m_pSrv,
                &mut request,
            )
        } == 1;
        if !built {
            // SAFETY: our views block; the teardown releases what D3D put in and frees it.
            unsafe { cTextureViews_dtor(views.as_ptr()) };
            return false;
        }
        let this = this.as_ptr();
        // SAFETY: the caller's contract: a texture object only this thread reaches.
        unsafe {
            (*this).base.m_uWidth = image.width();
            (*this).base.m_uHeight = image.height();
            (*this).base.m_uMipLevels = image.mip_levels();
            (*this).base.m_bSrgb = i32::from(srgb);
            (*this).base.m_uFormatClass = format_class;
            (*this).base.m_eNierFormat = nier_category(format);
            (*this).base.m_iMsaaLevelIndex = 0;
            (*this).m_pViews = views.as_ptr();
        }
        true
    }
}

impl cTexture {
    /// An empty handle from the global heap, constructed; None when the heap is full.
    #[allow(deprecated)]
    pub fn alloc_in_global_heap() -> Option<NonNull<Self>> {
        let heap = global_heap()?;
        // SAFETY: the global heap lives for the process and locks itself.
        let handle = unsafe { cHeapInfo::alloc_uninit::<Self>(heap) }?.cast::<Self>();
        // SAFETY: storage for one handle, only ours; the constructor only writes its fields.
        unsafe { Hw_cTexture_ctor(handle.as_ptr()) };
        Some(handle)
    }

    /// A handle over `srv` and its texture, holding a reference to each, described by the
    /// texture's own description. None when the view has no 2D texture or the global heap is
    /// full. Freed by [`Self::free_from_srv`].
    pub fn from_srv(srv: &ID3D11ShaderResourceView, format_class: u32) -> Option<NonNull<Self>> {
        // SAFETY: a live view; the call adds a reference to its resource.
        let texture: ID3D11Texture2D = unsafe { srv.GetResource() }.ok()?.cast().ok()?;
        let mut desc = D3D11_TEXTURE2D_DESC::default();
        // SAFETY: a live texture writing its description into a local.
        unsafe { texture.GetDesc(&mut desc) };

        let heap = global_heap()?;
        // SAFETY: the global heap lives for the process and locks itself.
        let views = unsafe { cHeapInfo::alloc_uninit::<cTextureViews>(heap) }?.cast();
        // SAFETY: storage for one views block, only ours: zeroed, which holds no view, then
        // given the two references.
        unsafe {
            let views: *mut cTextureViews = views.as_ptr();
            views.write_bytes(0, 1);
            (*views).m_pTexture = Some(texture);
            (*views).m_pSrv = Some(srv.clone());
        }
        // SAFETY: as above.
        let Some(implementation) = (unsafe { cTextureImpl::alloc_in(heap) }) else {
            // SAFETY: our views block; the teardown releases both references and frees it.
            unsafe { cTextureViews_dtor(views.as_ptr()) };
            return None;
        };
        // SAFETY: our texture object, which nothing else reaches.
        unsafe {
            let implementation = implementation.as_ptr();
            (*implementation).base.m_uWidth = desc.Width;
            (*implementation).base.m_uHeight = desc.Height;
            (*implementation).base.m_uMipLevels = desc.MipLevels;
            (*implementation).base.m_uFormatClass = format_class;
            (*implementation).base.m_eNierFormat = nier_category(desc.Format);
            (*implementation).m_pViews = views.as_ptr();
        }
        let Some(handle) = Self::alloc_in_global_heap() else {
            // SAFETY: our texture object; its teardown releases the views block too.
            unsafe { cTextureImpl::delete(implementation) };
            return None;
        };
        // SAFETY: our handle, which nothing else reaches.
        unsafe { (*handle.as_ptr()).m_pTexture = implementation.as_ptr() };
        Some(handle)
    }

    /// Frees a handle [`Self::from_srv`] made: the texture object with its views block, which
    /// lets go of the view and its texture, then the handle.
    ///
    /// # Safety
    /// `this` came from [`Self::from_srv`], is freed once, and nothing draws with it any more.
    pub unsafe fn free_from_srv(this: NonNull<Self>) {
        let this = this.as_ptr();
        // SAFETY: the caller's contract: our handle and the texture object it holds.
        unsafe {
            if let Some(implementation) = NonNull::new((*this).m_pTexture) {
                cTextureImpl::delete(implementation);
            }
            cHeapInfo::free(this);
        }
    }

    /// The D3D view of the handle at `texture`, with a reference of its own; None while it has
    /// no texture object or no views.
    ///
    /// # Safety
    /// `texture` points to a live handle whose texture object and views stay alive for the call.
    pub unsafe fn srv_of(texture: NonNull<Self>) -> Option<ID3D11ShaderResourceView> {
        // SAFETY: the caller's contract; the pointers are read through their places.
        unsafe {
            let implementation = NonNull::new((*texture.as_ptr()).m_pTexture)?;
            let views = NonNull::new((*implementation.as_ptr()).m_pViews)?;
            (*views.as_ptr()).m_pSrv.clone()
        }
    }
}

/// The global heap, by its address alone.
fn global_heap() -> Option<NonNull<cHeapInfo>> {
    // SAFETY: only the field's address is taken; no reference to the globals is formed.
    NonNull::new(unsafe { (*GameGlobals::ptr()).g_GlobalHeap.as_ptr() })
}

/// The category a texture's description records for `format`.
const fn nier_category(format: DXGI_FORMAT) -> NierFormatCategory {
    match format {
        DXGI_FORMAT_R32G32B32A32_FLOAT => NierFormatCategory::NFC_RGBA32F,
        DXGI_FORMAT_R16G16B16A16_FLOAT => NierFormatCategory::NFC_RGBA16F,
        DXGI_FORMAT_R32G32_FLOAT => NierFormatCategory::NFC_RG32F,
        DXGI_FORMAT_R11G11B10_FLOAT => NierFormatCategory::NFC_R11G11B10F,
        DXGI_FORMAT_R8G8B8A8_UNORM
        | DXGI_FORMAT_R8G8B8A8_UNORM_SRGB
        | DXGI_FORMAT_B8G8R8A8_UNORM
        | DXGI_FORMAT_B8G8R8A8_UNORM_SRGB => NierFormatCategory::NFC_RGBA8,
        DXGI_FORMAT_R16G16_FLOAT => NierFormatCategory::NFC_RG16F,
        DXGI_FORMAT_R32_FLOAT => NierFormatCategory::NFC_R32F,
        DXGI_FORMAT_R16_FLOAT => NierFormatCategory::NFC_R16F,
        DXGI_FORMAT_R8_UNORM => NierFormatCategory::NFC_R8,
        DXGI_FORMAT_A8_UNORM => NierFormatCategory::NFC_A8,
        DXGI_FORMAT_BC1_UNORM | DXGI_FORMAT_BC1_UNORM_SRGB => NierFormatCategory::NFC_BC1,
        DXGI_FORMAT_BC2_UNORM | DXGI_FORMAT_BC2_UNORM_SRGB => NierFormatCategory::NFC_BC2,
        DXGI_FORMAT_BC3_UNORM | DXGI_FORMAT_BC3_UNORM_SRGB => NierFormatCategory::NFC_BC3,
        _ => NierFormatCategory::NFC_DEFAULT,
    }
}
