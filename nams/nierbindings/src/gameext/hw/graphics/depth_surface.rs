use crate::bindings::Hw::DepthSurface::cDepthSurfaceImpl;
use crate::bindings::Hw::Graphics::DepthSurfaceContainer;
use crate::bindings::funcgen::Funcs::CreateFixedSizeDepthSurface;
use crate::gameext::hw::graphics::Freeable;

impl Freeable for cDepthSurfaceImpl {}

impl DepthSurfaceContainer {
    /// Creates a depth surface of `width` by `height` with the sample count of `msaa_index` and
    /// puts it into the holder, which then owns it; a surface the holder owned before is freed
    /// first. `stencil_format` picks the combined depth stencil format over the depth only one,
    /// `stencil_mode` is kept on the surface for later binds. False when the device refuses the
    /// surface; the holder is then empty.
    pub fn create_fixed_size(
        &mut self,
        width: u32,
        height: u32,
        msaa_index: i32,
        stencil_format: bool,
        stencil_mode: u32,
    ) -> bool {
        #[allow(deprecated)]
        unsafe {
            CreateFixedSizeDepthSurface(
                self,
                width,
                height,
                msaa_index,
                stencil_format as u32,
                stencil_mode,
                0,
            )
            .get()
        }
    }

    /// The held surface, `None` while the holder is empty.
    pub fn surface(&mut self) -> Option<&mut cDepthSurfaceImpl> {
        unsafe { self.m_pSurface.as_mut() }
    }
}
