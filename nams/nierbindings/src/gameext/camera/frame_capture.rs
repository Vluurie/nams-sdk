//! Screen capture into the full-frame capture texture.

use std::cell::RefCell;

use windows::Win32::Graphics::Direct3D11::{ID3D11Device, ID3D11DeviceContext, ID3D11Texture2D};

use crate::bindings::Hw::Graphics::{cGraphicsRenderContext, cTargetTexture};
use crate::bindings::funcgen::Funcs::cGraphicsRenderContext_CaptureScreenToTexture;
use crate::game_globals;
use crate::gameext::texture_preview::{self, TexturePreview};

thread_local! {
    static PRESENTATION_TEXTURE: RefCell<Option<ID3D11Texture2D>> = const { RefCell::new(None) };
}

/// The texture set on this thread by an enclosing `with_presentation_texture`, `None` outside one.
pub fn presentation_texture() -> Option<ID3D11Texture2D> {
    PRESENTATION_TEXTURE.with(|texture| texture.borrow().clone())
}

struct PresentationScope(Option<ID3D11Texture2D>);

impl Drop for PresentationScope {
    fn drop(&mut self) {
        PRESENTATION_TEXTURE.with(|texture| texture.replace(self.0.take()));
    }
}

/// Runs `draw` with `texture` as this thread's presentation texture and puts the previous one back afterwards, also when `draw` panics.
pub fn with_presentation_texture<R>(texture: &ID3D11Texture2D, draw: impl FnOnce() -> R) -> R {
    let previous = PRESENTATION_TEXTURE.with(|current| current.replace(Some(texture.clone())));
    let _scope = PresentationScope(previous);
    draw()
}

impl cGraphicsRenderContext {
    /// Copies the current render target into `target`, scaled through a scratch texture when the sizes differ, where `keep_previous` adds a second draw of the scaled copy with blend mode 1; does nothing before the fullscreen quad exists.
    pub fn capture_screen_to(&mut self, target: &mut cTargetTexture, keep_previous: bool) {
        unsafe {
            cGraphicsRenderContext_CaptureScreenToTexture(self, target, keep_previous as i32)
        };
    }
}

/// The render context of the graphics globals, through which screen captures and texture draws are issued to the D3D11 context.
pub fn render_context() -> &'static mut cGraphicsRenderContext {
    &mut game_globals().g_GraphicsGlobals.m_RenderContext
}

/// Copies the current render target into the global capture texture with `capture_screen_to`; does nothing while this thread has a presentation texture set.
pub fn capture_screen_to_full(ctx: &mut cGraphicsRenderContext) {
    if presentation_texture().is_some() {
        return;
    }
    ctx.capture_screen_to(&mut game_globals().g_CapturedTexture_Full, false);
}

/// Reads back the top mip of this thread's presentation texture, or else of the global capture texture `capture_screen_to_full` writes, as RGBA pixels; `None` when there is no texture, it is empty or its format is not supported.
pub fn captured_full_rgba(
    device: &ID3D11Device,
    context: &ID3D11DeviceContext,
) -> Option<TexturePreview> {
    if let Some(texture) = presentation_texture() {
        return texture_preview::full(device, context, &texture);
    }
    let texture = game_globals().g_CapturedTexture_Full.d3d_texture()?;
    texture_preview::full(device, context, &texture)
}
