use crate::bindings::Hw::Graphics::{
    FilterGlobalWork, cGraphicsRenderContext, cSamplerStateHandle, cTargetTexture,
};
use crate::bindings::funcgen::Funcs::RenderBloomChain;
use crate::game_globals;
use crate::gameext::hw::graphics::graphics_context::{CB_TABLE_FILTER, ShaderStage};

/// Sampler the bloom passes read their source texture through.
const BLOOM_SAMPLER: usize = 0xf;

/// Constant buffer slots the FilterBloomBlur shader declares: cb1 holds the tap
/// offsets (`ParamBuffer`), cb2 the gaussian weights (`OffsetBuffer`).
const SLOT_OFFSETS: u32 = 1;
const SLOT_WEIGHTS: u32 = 2;

/// Direction a separable blur pass runs in. The two share one weight buffer and
/// differ only in which offset buffer they bind.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BlurAxis {
    Horizontal,
    Vertical,
}

impl cGraphicsRenderContext {
    /// Downsamples `source` one bloom chain step into `dest`.
    pub fn render_bloom_chain(&mut self, source: &mut cTargetTexture, dest: &mut cTargetTexture) {
        unsafe { RenderBloomChain(self, (source as *mut cTargetTexture).cast(), dest) };
    }
}

impl FilterGlobalWork {
    /// The sampler every bloom pass sources through.
    pub fn bloom_sampler(&mut self) -> &mut cSamplerStateHandle {
        &mut self.m_SamplerStates[BLOOM_SAMPLER]
    }

    /// Binds the gaussian kernel of `level` for a pass along `axis`. Both
    /// buffers are skipped individually when the slot holds none, matching the
    /// game's own guards.
    pub fn bind_bloom_kernel(
        &mut self,
        ctx: &mut cGraphicsRenderContext,
        level: usize,
        axis: BlurAxis,
    ) {
        let offsets = match axis {
            BlurAxis::Horizontal => self.m_CbBloomBlurOffsetsH[level].m_pBuffer.cast::<()>(),
            BlurAxis::Vertical => self.m_CbBloomBlurOffsetsV[level].m_pBuffer.cast::<()>(),
        };
        let weights = self.m_CbBloomBlurWeights[level].m_pBuffer.cast::<()>();

        bind_blur_kernel(ctx, offsets, weights);
    }
}

/// Binds an arbitrary pair of tap offset and gaussian weight buffers as the
/// blur kernel, for callers that supply their own instead of the game's.
pub fn bind_blur_kernel(ctx: &mut cGraphicsRenderContext, offsets: *mut (), weights: *mut ()) {
    let Some(gc) = ctx.graphic_context() else {
        return;
    };
    gc.set_constant_buffer(ShaderStage::Pixel, CB_TABLE_FILTER, SLOT_OFFSETS, offsets);
    gc.set_constant_buffer(ShaderStage::Pixel, CB_TABLE_FILTER, SLOT_WEIGHTS, weights);
}

/// One separable blur pass without binding a kernel, for callers that bound
/// their own beforehand.
pub fn blur_pass_with_bound_kernel(
    ctx: &mut cGraphicsRenderContext,
    axis: BlurAxis,
    source: &mut cTargetTexture,
    target: &mut cTargetTexture,
) {
    match axis {
        BlurAxis::Horizontal => {
            ctx.bind_single_target(target);
        }
        BlurAxis::Vertical => {
            ctx.bind_single_target_resolve(target);
        }
    }
    ctx.set_texture_srv(
        ShaderStage::Pixel,
        0,
        source,
        game_globals().g_FilterGlobalWork.bloom_sampler(),
    );
    ctx.draw_unit_quad();
}

/// One separable blur pass: binds the kernel for `level`/`axis` and the target
/// for that axis, then draws the full screen quad from `source` into `target`.
/// The blur shader itself is bound by the caller.
pub fn blur_pass(
    ctx: &mut cGraphicsRenderContext,
    level: usize,
    axis: BlurAxis,
    source: &mut cTargetTexture,
    target: &mut cTargetTexture,
) {
    game_globals()
        .g_FilterGlobalWork
        .bind_bloom_kernel(ctx, level, axis);
    blur_pass_with_bound_kernel(ctx, axis, source, target);
}
