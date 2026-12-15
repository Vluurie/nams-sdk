//! The DirectX 11 graphics device `cGraphicDeviceDx11`, its device level resources `cGraphicDeviceResources` and the buffer, view, shader and blit blocks they allocate from the work heap.

use std::ffi::{CStr, CString, c_char};
use std::ptr::{NonNull, null_mut};

use windows::Win32::Graphics::Direct3D11::{
    D3D11_BUFFER_DESC, D3D11_SHADER_RESOURCE_VIEW_DESC, D3D11_SUBRESOURCE_DATA,
    D3D11_TEXTURE2D_DESC, ID3D11ClassLinkage, ID3D11Texture2D,
};
use windows::Win32::System::WindowsProgramming::WritePrivateProfileStructA;
use windows::core::PCSTR;

#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    GetNieRSavePath, Hw_cGraphicDeviceDx11_dtor,
    Hw_cGraphicDeviceResources_BuildContentTextureFromDds,
    Hw_cGraphicDeviceResources_CreateInputLayout, Hw_cGraphicDeviceResources_CreatePixelShader,
    Hw_cGraphicDeviceResources_CreateRwBuffer, Hw_cGraphicDeviceResources_CreateTextureResource,
    Hw_cGraphicDeviceResources_CreateTextureWithSrv,
    Hw_cGraphicDeviceResources_CreateVertexBufferResource,
    Hw_cGraphicDeviceResources_CreateVertexBufferWithData,
    Hw_cGraphicDeviceResources_CreateVertexShader, Hw_cGraphicDeviceResources_InitBlitResources,
    PrivateVideoCardArray_dtor, ReleaseBlitResources, cD3DBufferWrapper_Release,
    cTextureViews_dtor,
};
use crate::bindings::Hw::Graphics::{
    GraphicsVBConfig, PrivateVideoCardArray, cBlitShaderBlobs, cD3DBufferWrapper, cDXGIOutput,
    cGraphicDeviceResources, cIndexBufferImpl, cRwBufferDesc, cShaderBytecodeDesc, cShaderObject,
    cTextureImpl, cVertexBufferResourceDesc, cVertexElementDesc,
};
use crate::bindings::Hw::Texture::Request::{TextureDesc, TextureLoadRequest};
use crate::bindings::Hw::Texture::cTextureViews;
use crate::bindings::Hw::{
    cGfxBlitResources, cGraphicDeviceDx11, cHeapInfo, cVertexBufferImpl, cVertexLayoutImpl,
};
use crate::gameext::heap::EngineArray;
use crate::{ID3D11Buffer, ID3D11ComputeShader, ID3D11ShaderResourceView, memfree};

impl cGraphicDeviceDx11 {
    /// Runs the destructor; the storage stays allocated.
    pub fn destruct(&mut self) {
        unsafe { Hw_cGraphicDeviceDx11_dtor(self) }
    }

    /// Gives the storage of a destructed device back to its heap. The device is not usable
    /// afterwards.
    pub fn free_storage(&mut self) {
        unsafe { memfree(self, size_of::<Self>()) }
    }

    /// Tears down every card of the card list, last one first, and gives the list back to the
    /// heap it came from.
    pub fn free_gpu_array(&mut self) {
        let first = self.gpu_array;
        if first.is_null() {
            return;
        }
        unsafe {
            let count = EngineArray::<8>::count(first) as usize;
            for index in (0..count).rev() {
                PrivateVideoCardArray_dtor(first.add(index));
            }
            EngineArray::<8>::release(first);
        }
        self.gpu_array = null_mut();
    }
}

impl PrivateVideoCardArray {
    /// Output `index` of this card, `None` for an index outside its list.
    pub fn monitor(&self, index: i32) -> Option<&cDXGIOutput> {
        let index = usize::try_from(index).ok()?;
        let count = usize::try_from(self.monitor_count_0x110).ok()?;
        if self.monitor_array_0x108.is_null() || index >= count {
            return None;
        }
        unsafe { self.monitor_array_0x108.add(index).as_ref() }
    }
}

/// The save folder, ending in a separator; `None` when it cannot be resolved.
pub fn nier_save_dir() -> Option<CString> {
    let mut dir = [0 as c_char; 0x104];
    if !unsafe { GetNieRSavePath(dir.as_mut_ptr().cast(), 0x104) }.get() {
        return None;
    }
    let bytes: Vec<u8> = dir.iter().take_while(|&&c| c != 0).map(|&c| c as u8).collect();
    CString::new(bytes).ok()
}

/// Writes the first `size` bytes of `value` with a checksum into `key` of `section` of the ini
/// file `file`. False when the write fails or `size` exceeds `T`.
pub fn write_private_profile_struct<T>(
    section: &CStr,
    key: &CStr,
    value: &T,
    size: u32,
    file: &CStr,
) -> bool {
    if size as usize > size_of::<T>() {
        return false;
    }
    // SAFETY: `section`, `key`, and `file` are NUL-terminated C strings and `size <= size_of::<T>()`.
    unsafe {
        WritePrivateProfileStructA(
            PCSTR(section.as_ptr().cast()),
            PCSTR(key.as_ptr().cast()),
            Some((value as *const T).cast()),
            size,
            PCSTR(file.as_ptr().cast()),
        )
        .is_ok()
    }
}

/// The description `texture` was created with.
pub fn texture2d_desc(texture: &ID3D11Texture2D) -> D3D11_TEXTURE2D_DESC {
    let mut desc = D3D11_TEXTURE2D_DESC::default();
    unsafe { texture.GetDesc(&mut desc) };
    desc
}

impl cGraphicDeviceResources {
    fn alloc_block<T>(&self, size: usize) -> Option<NonNull<T>> {
        let heap = NonNull::new(self.work_heap)?;
        unsafe { cHeapInfo::alloc_raw(heap, size, 0) }.map(NonNull::cast)
    }

    /// A buffer block from the work heap with no buffer, format or views; `None` when the heap
    /// is full.
    pub fn alloc_buffer_wrapper(&self) -> Option<&'static mut cD3DBufferWrapper> {
        let wrapper = self.alloc_block::<cD3DBufferWrapper>(0x20)?;
        unsafe {
            wrapper.as_ptr().write_bytes(0, 1);
            Some(&mut *wrapper.as_ptr())
        }
    }

    /// A texture views block from the work heap holding no view; `None` when the heap is full.
    pub fn alloc_texture_views(&self) -> Option<&'static mut cTextureViews> {
        let views = self.alloc_block::<cTextureViews>(0x98)?;
        unsafe {
            views.as_ptr().write_bytes(0, 1);
            Some(&mut *views.as_ptr())
        }
    }

    /// Creates a buffer into `out`. False when the device refuses it or there is no device.
    pub fn create_d3d_buffer(
        &self,
        desc: &D3D11_BUFFER_DESC,
        initial_data: Option<&D3D11_SUBRESOURCE_DATA>,
        out: &mut ID3D11Buffer,
    ) -> bool {
        let Some(device) = self.d3d11_device.as_ref() else {
            return false;
        };
        unsafe {
            device.CreateBuffer(
                desc,
                initial_data.map(std::ptr::from_ref),
                Some(std::ptr::from_mut(out)),
            )
        }
        .is_ok()
    }

    /// Creates a shader resource view of `texture` into `out`. False when the device refuses it
    /// or there is no device.
    pub fn create_d3d_shader_resource_view(
        &self,
        texture: &ID3D11Texture2D,
        desc: &D3D11_SHADER_RESOURCE_VIEW_DESC,
        out: &mut ID3D11ShaderResourceView,
    ) -> bool {
        let Some(device) = self.d3d11_device.as_ref() else {
            return false;
        };
        unsafe {
            device.CreateShaderResourceView(
                texture,
                Some(std::ptr::from_ref(desc)),
                Some(std::ptr::from_mut(out)),
            )
        }
        .is_ok()
    }

    /// Creates a compute shader from `bytecode` into `out`, without class linkage. False when
    /// the device refuses it or there is no device.
    pub fn create_d3d_compute_shader(&self, bytecode: &[u8], out: &mut ID3D11ComputeShader) -> bool {
        let Some(device) = self.d3d11_device.as_ref() else {
            return false;
        };
        unsafe {
            device.CreateComputeShader(
                bytecode,
                None::<&ID3D11ClassLinkage>,
                Some(std::ptr::from_mut(out)),
            )
        }
        .is_ok()
    }

    /// Creates the texture and shader resource view `config` describes into `texture`.
    pub fn create_texture_with_srv(
        &mut self,
        texture: &mut cTextureImpl,
        config: &mut GraphicsVBConfig,
    ) -> bool {
        unsafe { Hw_cGraphicDeviceResources_CreateTextureWithSrv(self, texture, config) }.get()
    }

    /// Creates the texture and the views `desc` asks for into `texture`.
    pub fn create_texture_resource(
        &mut self,
        texture: &mut cTextureImpl,
        desc: &mut TextureDesc,
    ) -> bool {
        unsafe { Hw_cGraphicDeviceResources_CreateTextureResource(self, texture, desc) }.get()
    }

    /// Creates the vertex buffer of `buffer` from `source`.
    pub fn create_vertex_buffer_resource(
        &mut self,
        buffer: &mut cVertexBufferImpl,
        source: &mut cVertexBufferResourceDesc,
    ) -> bool {
        unsafe { Hw_cGraphicDeviceResources_CreateVertexBufferResource(self, buffer, source) }
            .get()
    }

    /// Creates an immutable vertex buffer for `buffer` holding `vertex_count` vertices of
    /// stream `stream` of `layout`, filled from `vertex_data`.
    pub fn create_vertex_buffer_with_data(
        &mut self,
        buffer: &mut cVertexBufferImpl,
        vertex_data: *mut (),
        layout: &mut cVertexLayoutImpl,
        stream: u32,
        vertex_count: u32,
    ) -> bool {
        unsafe {
            Hw_cGraphicDeviceResources_CreateVertexBufferWithData(
                self,
                buffer,
                vertex_data,
                layout,
                stream,
                vertex_count,
            )
        }
        .get()
    }

    /// Creates an index buffer with the shader resource and unordered access views `desc` asks
    /// for into `buffer`.
    pub fn create_rw_buffer(&mut self, buffer: &mut cIndexBufferImpl, desc: &mut cRwBufferDesc) -> bool {
        unsafe { Hw_cGraphicDeviceResources_CreateRwBuffer(self, buffer, desc) }.get()
    }

    /// Creates the device input layout of `layout` from `elements`, matched against the input
    /// signature of `vertex_shader`.
    pub fn create_input_layout(
        &mut self,
        layout: &mut cVertexLayoutImpl,
        elements: &mut [cVertexElementDesc],
        vertex_shader: &mut cShaderObject,
    ) -> bool {
        let Ok(count) = u32::try_from(elements.len()) else {
            return false;
        };
        unsafe {
            Hw_cGraphicDeviceResources_CreateInputLayout(
                self,
                layout,
                elements.as_mut_ptr(),
                count,
                vertex_shader,
            )
        }
        .get()
    }

    /// Creates the vertex shader `desc` holds the bytecode of into `shader`.
    pub fn create_vertex_shader(
        &mut self,
        shader: &mut cShaderObject,
        desc: &mut cShaderBytecodeDesc,
    ) -> bool {
        unsafe { Hw_cGraphicDeviceResources_CreateVertexShader(self, shader, desc) }.get()
    }

    /// Creates the pixel shader of the `byte_size` bytes at `bytecode` into `shader`.
    pub fn create_pixel_shader(
        &mut self,
        shader: &mut cShaderObject,
        bytecode: *mut (),
        byte_size: u64,
    ) -> bool {
        unsafe { Hw_cGraphicDeviceResources_CreatePixelShader(self, shader, bytecode, byte_size) }
            .get()
    }

    /// Creates the quad, shaders, input layout and constant buffer of `blit` from `blobs`.
    pub fn init_blit_resources(
        &mut self,
        blit: &mut cGfxBlitResources,
        blobs: &mut cBlitShaderBlobs,
    ) -> bool {
        unsafe { Hw_cGraphicDeviceResources_InitBlitResources(self, blit, blobs) }.get()
    }

    /// Builds `texture` from the DDS image of `request`; 1 on success, 0 otherwise.
    #[allow(deprecated)]
    pub fn build_content_texture_from_dds(
        &mut self,
        texture: &mut cTextureImpl,
        request: &mut TextureLoadRequest,
    ) -> i32 {
        unsafe { Hw_cGraphicDeviceResources_BuildContentTextureFromDds(self, texture, request) }
    }
}

impl cGfxBlitResources {
    /// Releases every device object of the set.
    pub fn release(&mut self) {
        unsafe { ReleaseBlitResources(self) }
    }
}

impl cD3DBufferWrapper {
    /// Releases the buffer and its views and gives the block back to its heap.
    pub fn release(&mut self) {
        unsafe { cD3DBufferWrapper_Release(self) };
    }
}

impl cTextureViews {
    /// Releases every view and the texture and gives the block back to its heap.
    pub fn destroy(&mut self) {
        unsafe { cTextureViews_dtor(self) };
    }
}
