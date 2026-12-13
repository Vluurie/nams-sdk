use crate::{
    HWND,
    bindings::{
        Hw::{
            DepthSurface::{cDepthSurfaceImpl, cDepthSurfaceRequest},
            Graphics::{
                RenderTargetTexConf, cComputeBufferSet, cComputeBufferSetDesc, cComputeContextDesc,
                cComputeContextManager, cGraphicsInitConfig, cTextureImpl,
            },
            RenderTarget::cRenderTargetImpl,
            Texture::Request::TextureLoadRequest,
            cGraphicContextDx11, cGraphicDeviceDx11, cGraphicDeviceWinBase, cHeapInfo,
        },
        cModel::cModelWork::{cConstantBufferImpl, cDisplayImpl},
    },
    gameext::hw::graphics::Freeable,
};

impl Freeable for cGraphicDeviceWinBase {}

impl cGraphicDeviceWinBase {
    /// The vtable slots are typed for the most derived class, which every instance of this base
    /// actually is.
    fn as_device(&mut self) -> *mut cGraphicDeviceDx11 {
        (self as *mut Self).cast()
    }

    /// This calls D3D11CreateDevice. The context is an out-parameter the callee fills in.
    pub fn init(
        &mut self,
        ctx: &mut Option<&mut cGraphicContextDx11>,
        display: &mut cDisplayImpl,
        window_handle: HWND,
        ais: &mut cGraphicsInitConfig,
    ) -> bool {
        unsafe {
            ((*self.vt).vInit)(
                self.as_device(),
                (ctx as *mut Option<&mut cGraphicContextDx11>).cast(),
                display,
                window_handle,
                ais,
            )
            .get()
        }
    }

    /// Creates a constant buffer initialized from `initial_data` of `size` bytes.
    pub fn create_buffer<T: Sized>(
        &mut self,
        const_buffer: &mut cConstantBufferImpl,
        initial_data: &mut T,
        size: u64,
    ) -> bool {
        if size_of::<T>() != size as usize {
            return false;
        }
        unsafe {
            ((*self.vt).vCreateBuffer)(
                self.as_device(),
                const_buffer,
                (initial_data as *mut T).cast(),
                size,
            )
            .get()
        }
    }

    /// Creates a 2D depth-stencil surface from `big`.
    pub fn create_texture_2d_with_depth_stencil(
        &mut self,
        depth_surface: &mut cDepthSurfaceImpl,
        big: &mut cDepthSurfaceRequest,
    ) -> bool {
        unsafe { ((*self.vt).vCreateDepthSurface)(self.as_device(), depth_surface, big).get() }
    }

    pub fn create_render_target(
        &mut self,
        rt: &mut cRenderTargetImpl,
        tex: &mut cTextureImpl,
        conf: &mut RenderTargetTexConf,
    ) -> bool {
        unsafe { ((*self.vt).vCreateRenderTargetTexture)(self.as_device(), rt, tex, conf) != 0 }
    }

    /// Creates a buffer plus its shader resource view and up to three unordered access views.
    pub fn create_compute_buffer_set(
        &mut self,
        p2: &mut cComputeBufferSet,
        p3: i64,
        p4: &cHeapInfo,
        p5: &mut cComputeBufferSetDesc,
    ) -> bool {
        unsafe {
            ((*self.vt).vCreateComputeBufferSet)(
                self.as_device(),
                p2,
                p3,
                p4 as *const cHeapInfo as *mut cHeapInfo,
                p5,
            )
            .get()
        }
    }

    /// Creates the compute context on the device context of the graphics context `desc` names and gives it to `manager` with as many zeroed records as `desc` asks for; false when `desc` is not enabled or names no graphics context, and panics when it asks for no records.
    pub fn init_compute_context(
        &mut self,
        manager: &mut cComputeContextManager,
        desc: &mut cComputeContextDesc,
    ) -> bool {
        unsafe { ((*self.vt).vCreateComputeContext)(self.as_device(), manager, desc).get() }
    }

    /// Uploads the DDS image of `request` into `texture` and fills in its description.
    pub fn build_content_texture_from_dds(
        &mut self,
        texture: &mut cTextureImpl,
        request: &mut TextureLoadRequest,
    ) -> bool {
        unsafe { ((*self.vt).vBuildContentTextureFromDds)(self.as_device(), texture, request) != 0 }
    }
}
