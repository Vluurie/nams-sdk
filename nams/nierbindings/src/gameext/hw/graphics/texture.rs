use std::mem::ManuallyDrop;
use std::ptr::{NonNull, from_ref, null_mut};

use windows::Win32::Graphics::Direct3D11::ID3D11Resource;

use crate::bindings::Hw::Graphics::RenderTargetTexConf;
use crate::bindings::Hw::Texture::Request::TextureDesc;
use crate::bindings::Hw::Texture::{WTBHeader, cTextureResource};
use crate::bindings::funcgen::Funcs::{
    CreateTextureResourceFromDesc, DxgiFormatBytesPerPixel, Hw_cTargetTexture_GetHeight,
    Hw_cTargetTexture_GetMipCount, Hw_cTargetTexture_GetWidth, Hw_cTexture_GetD3DResource,
    Hw_cTexture_ctor, cGraphics_CreateRenderTargetTex,
    cTargetSizeConstants_BuildTargetSizeConstants, load_or_get_texture_resources,
};
use crate::{
    DXGI_FORMAT,
    bindings::Hw::Graphics::{cTargetTexture, cTexture},
    game_globals, zeroed_unchecked,
};

impl cTexture {
    /// `Hw::cTexture::ctor` on uninitialised storage: vtable, no texture, owning.
    pub fn init(&mut self) {
        unsafe { Hw_cTexture_ctor(self) };
    }

    /// Frees the texture this holder owns, lets go of a borrowed one without freeing it, and leaves the holder empty and owning; the returned flag is not set by the call and means nothing.
    pub fn reset(&mut self) -> bool {
        // SAFETY: `self.vt` points to a valid `VT_cTexture` whose `vReset` takes `self`.
        unsafe { ((*self.vt).vReset)(self) };
        false
    }

    /// Whether the holder has no texture.
    pub fn is_empty(&mut self) -> bool {
        unsafe { ((*self.vt).vIsEmpty)(self) != 0 }
    }

    /// Empties the holder as [`Self::reset`] does, then creates a new texture from `desc` on the device, owned by the holder; false, leaving the holder empty, without graphics or when the device cannot create it.
    pub fn create_from_desc(&mut self, desc: &mut TextureDesc) -> bool {
        unsafe { CreateTextureResourceFromDesc(self, desc) != 0 }
    }

    /// Borrowed: the game hands out the raw pointer without AddRef, so the wrapper must not
    /// Release it. `clone()` the inner value to take a reference.
    pub fn d3d_resource(&mut self) -> Option<ManuallyDrop<ID3D11Resource>> {
        unsafe { Hw_cTexture_GetD3DResource(self) }.map(ManuallyDrop::new)
    }
}

/// Bytes per pixel of `format` from a partial table: 16 for RGBA32, 8 for RGBA16, 4 for RGBA8, BGRA8, R11G11B10, R32 float and R9G9B9E5, 2 for most RG8, 1 for most R8 and A8; 0 for every other format, the block-compressed ones, RGB32, RG32, RG16, R16 and R10G10B10A2 included.
pub fn dxgi_format_bytes_per_pixel(format: DXGI_FORMAT) -> i32 {
    unsafe { DxgiFormatBytesPerPixel(format) }
}

impl TextureDesc {
    /// A description for [`cTexture::create_from_desc`] holding these seven values, every other field zero.
    pub fn new(
        width: u32,
        height: u32,
        depth: u32,
        element_count: u32,
        format_index: u32,
        texture_kind: u32,
        bind_class: u32,
    ) -> Self {
        let mut desc: Self = unsafe { zeroed_unchecked() };
        desc.m_uWidth = width;
        desc.m_uHeight = height;
        desc.m_uDepth = depth;
        desc.m_uElementCount = element_count;
        desc.m_uFormatIndex = format_index;
        desc.m_uTextureKind = texture_kind;
        desc.m_uBindClass = bind_class;
        desc
    }
}

impl cTargetTexture {
    /// Whether the target is empty: true when it has no render target or no texture.
    pub fn v2(&self) -> bool {
        // SAFETY: `self.vt` points to a valid `VT_cTexture` whose `vIsEmpty` reads `self` without mutating it.
        unsafe { ((*self.vt).vIsEmpty)(from_ref::<cTexture>(self).cast_mut()) != 0 }
    }

    /// Width in pixels of the target's texture, 0 while it holds none.
    #[allow(deprecated)]
    pub fn width(&self) -> u32 {
        unsafe { Hw_cTargetTexture_GetWidth((self as *const Self).cast_mut()) }
    }

    /// Height in pixels of the target's texture, 0 while it holds none.
    #[allow(deprecated)]
    pub fn height(&self) -> u32 {
        unsafe { Hw_cTargetTexture_GetHeight((self as *const Self).cast_mut()) }
    }

    /// Mip levels of the target's texture, 0 while it holds none.
    #[allow(deprecated)]
    pub fn mip_count(&self) -> u32 {
        unsafe { Hw_cTargetTexture_GetMipCount((self as *const Self).cast_mut()) }
    }

    /// Rebuilds the target at `width` x `height` with `mip_levels` mips, 0 for the full chain.
    /// Keeps the format, the sample count setting and the global texture slot; the size constants
    /// of that slot take the new size. False when the target was never created or the device
    /// refuses it.
    pub fn rebuild(&mut self, width: u32, height: u32, mip_levels: u32) -> bool {
        let globals = &mut game_globals().g_GraphicsGlobals;
        let Some(graphics) = (unsafe { globals.m_pGraphics.as_mut() }) else {
            return false;
        };
        let Some(target) = (unsafe { self.render_target_0x18.as_mut() }) else {
            return false;
        };
        if !target.m_pOwnedBlock.is_null() {
            return false;
        }
        let display = &graphics.display.base;
        let (reference_width, reference_height) = match (
            target.m_bScaleWithDisplay != 0,
            target.m_bHalfResolution != 0,
        ) {
            (false, _) => (0, 0),
            (true, false) => (display.width as u32, display.height as u32),
            (true, true) => (
                (display.width as u32 as f32 * display.m_flRenderScale) as u32,
                (display.height as u32 as f32 * display.m_flRenderScale) as u32,
            ),
        };
        let mut conf: RenderTargetTexConf = unsafe { zeroed_unchecked() };
        conf.m_uWidth = width;
        conf.m_uHeight = height;
        conf.m_uMipLevels = mip_levels;
        conf.m_uScaleMode = target.m_uScaleMode;
        conf.m_bHalfResolution = target.m_bHalfResolution;
        conf.m_bScaleWithDisplay = target.m_bScaleWithDisplay;
        conf.m_uReferenceWidth = reference_width;
        conf.m_uReferenceHeight = reference_height;
        conf.m_bFollowGlobalMsaa = target.m_bFollowGlobalMsaa;
        conf.m_bNeedsUav = target.m_bNeedsUav;
        conf.m_iMsaaLevelIndex = if target.m_bNeedsUav != 0 {
            0
        } else if target.m_bFollowGlobalMsaa != 0 {
            graphics.m_iMsaaLevelIndex
        } else {
            target.m_iMsaaLevelIndex
        };
        conf.m_uFormatIndex = target.m_uFormatIndex as i32;
        conf.m_iSlotIndex = target.m_iSlotIndex;
        conf.m_pSharedTexture = target.m_pSharedTexture;
        conf.m_uCreateFlags = target.m_uCreateFlags;
        let index = target.m_iGlobalTextureIndex;
        let texture = target.m_pOwnTexture;
        if !unsafe { cGraphics_CreateRenderTargetTex(graphics, target, texture, &mut conf) }.get() {
            return false;
        }
        target.m_iGlobalTextureIndex = index;
        let Ok(slot) = usize::try_from(index) else {
            return true;
        };
        if index as u32 >= globals.m_uGlobalTextureCount || globals.m_pTargetSizeConstants.is_null()
        {
            return true;
        }
        unsafe {
            cTargetSizeConstants_BuildTargetSizeConstants(
                null_mut(),
                globals.m_pTargetSizeConstants.add(slot),
                width,
                height,
                target.m_uScaleMode,
            ) != 0
        }
    }
}

impl cTextureResource {
    /// Registers a wta/wtp texture bank with the texture resource manager and returns the
    /// shared resource. A bank already registered for the same data is reused.
    pub fn load_or_get(
        wta: *mut WTBHeader,
        wtp: *mut WTBHeader,
    ) -> Option<NonNull<cTextureResource>> {
        let mut resource: *mut cTextureResource = null_mut();
        if unsafe { load_or_get_texture_resources(&mut resource, wta, wtp) }.get() {
            NonNull::new(resource)
        } else {
            None
        }
    }
}
