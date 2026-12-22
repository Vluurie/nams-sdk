//! `TEX ` — EffectTextureInfoData.
//!
//! Which texture the particles draw with, and how it is sampled.
//!
//! `tex_id` indexes the registrations in `effect/resource.bxm`. The ids under
//! its `<core>` block are loaded for the whole game; anything under a room
//! block only exists while that room is loaded.

use crate::gameext::bytes::{Patch, Reader};
use crate::gameext::est::{Entry, byte_array, f32_array};

#[derive(Debug, Clone, Copy)]
pub struct EffectTextureInfoData {
    pub time_rate: f32,
    /// The `<texture>` id from `resource.bxm`, resolving to `{id}.wta`.
    /// Ids 251..=265 mean "no texture"; anything below 1000 indexes the
    /// registry.
    pub tex_id: u16,
    /// Second texture, bound when bit 27 of `PART`'s first flag word is set.
    pub mask_tex_id: u16,
    pub pos_ofsset: f32,
    pub alpha_near: f32,
    pub alpha_far: f32,
    /// 0.0 left, 1.0 right, 0.5 balanced.
    pub tex_cx: f32,
    /// 0.0 below camera, 1.0 above, 0.5 balanced.
    pub tex_cy: f32,
    pub anm_spd: i16,
    /// Which texture inside the `.wta`, for atlases. Also the first frame the
    /// animation plays.
    pub anm_start: u8,
    /// 0 falls back to the frame count the registry reports for the texture.
    pub anm_end: u8,
    /// Wrap/clamp bits, the high nibble for texture 1 and the next for
    /// texture 2.
    pub anm_flag: u32,
    pub anm_rnd: u8,
    pub blend_type: u8,
    pub mask_ptn_no: u8,
    pub anm_start_frame: u8,
    pub sim_rate: f32,
    pub prim_type: i16,
    /// Checked against 9 before the second texture is bound.
    pub shd_type: u8,
    pub shd_type_sub: u8,
    /// RGBA.
    pub shd_col0: [f32; 4],
    /// RGBA.
    pub shd_col1: [f32; 4],
    pub shd_param: i8,
    pub anm_spd_rnd: u8,
    pub smooth_alpha_curve_min: i8,
    pub smooth_alpha_curve_max: i8,
    pub soft_pt_rate: f32,
    pub tone_curve_alpha: f32,
    pub soft_pt_decay: f32,
    pub alpha_near_lod: f32,
    pub alpha_far_lod: f32,
    pub tone_curve_color: f32,
    pub luminance_rate: f32,
    pub monochrome_rate: f32,
    pub mask_anm_spd: i16,
    pub mask_anm_end: u8,
    pub mask_start_frame: u8,
    pub mask_anm_rnd: u8,
    pub mask_anm_spd_rnd: u8,
    pub flag: u16,
    pub shader_variation_flag: u32,
    pub projection_rate: f32,
    pub sim_rate_decay: f32,
    pub mosaic_rate: f32,
    pub mosaic_rate_mask: f32,
    pub fresnel_rate: f32,
    pub cube_rate: f32,
    pub cube_id: u16,
    pub cube_no: u8,
    pub color_luminance: i8,
    pub shadow_rate: f32,
    pub tone_curve_color_decay: f32,
    pub tone_curve_alpha_decay: f32,
    pub tangent_fresnel_rate: f32,
    pub u_0xac: [u8; 4],
}

impl Default for EffectTextureInfoData {
    fn default() -> Self {
        Self {
            time_rate: 1.0,
            tex_id: 0,
            mask_tex_id: 0,
            pos_ofsset: 0.0,
            alpha_near: 0.0,
            alpha_far: 0.0,
            tex_cx: 0.5,
            tex_cy: 0.5,
            anm_spd: 100,
            anm_start: 0,
            anm_end: 1,
            anm_flag: 0,
            anm_rnd: 0,
            blend_type: 0,
            mask_ptn_no: 0,
            anm_start_frame: 0,
            sim_rate: 1.0,
            prim_type: 0,
            shd_type: 0,
            shd_type_sub: 0,
            shd_col0: [0.0; 4],
            shd_col1: [0.0; 4],
            shd_param: 0,
            anm_spd_rnd: 0,
            smooth_alpha_curve_min: 0,
            smooth_alpha_curve_max: 100,
            soft_pt_rate: 1.0,
            tone_curve_alpha: 1.0,
            soft_pt_decay: 1.0,
            alpha_near_lod: 0.0,
            alpha_far_lod: 0.0,
            tone_curve_color: 1.0,
            luminance_rate: 0.0,
            monochrome_rate: 1.0,
            mask_anm_spd: 100,
            mask_anm_end: 1,
            mask_start_frame: 0,
            mask_anm_rnd: 0,
            mask_anm_spd_rnd: 0,
            flag: 0,
            shader_variation_flag: 0,
            projection_rate: 1.0,
            sim_rate_decay: 1.0,
            mosaic_rate: 1.0,
            mosaic_rate_mask: 1.0,
            fresnel_rate: 0.0,
            cube_rate: 1.0,
            cube_id: 0,
            cube_no: 0,
            color_luminance: 0,
            shadow_rate: 1.0,
            tone_curve_color_decay: 1.0,
            tone_curve_alpha_decay: 1.0,
            tangent_fresnel_rate: 0.0,
            u_0xac: [0; 4],
        }
    }
}

impl Entry for EffectTextureInfoData {
    const SIZE: usize = 0xb0;
    const SLOT: usize = 3;

    fn write(&self, out: &mut Patch<'_>) {
        out.f32(0x00, self.time_rate)
            .u16(0x04, self.tex_id)
            .u16(0x06, self.mask_tex_id)
            .f32(0x08, self.pos_ofsset)
            .f32(0x0c, self.alpha_near)
            .f32(0x10, self.alpha_far)
            .f32(0x14, self.tex_cx)
            .f32(0x18, self.tex_cy)
            .i16(0x1c, self.anm_spd)
            .u8(0x1e, self.anm_start)
            .u8(0x1f, self.anm_end)
            .u32(0x20, self.anm_flag)
            .u8(0x24, self.anm_rnd)
            .u8(0x25, self.blend_type)
            .u8(0x26, self.mask_ptn_no)
            .u8(0x27, self.anm_start_frame)
            .f32(0x28, self.sim_rate)
            .i16(0x2c, self.prim_type)
            .u8(0x2e, self.shd_type)
            .u8(0x2f, self.shd_type_sub)
            .f32s(0x30, &self.shd_col0)
            .f32s(0x40, &self.shd_col1)
            .i8(0x50, self.shd_param)
            .u8(0x51, self.anm_spd_rnd)
            .i8(0x52, self.smooth_alpha_curve_min)
            .i8(0x53, self.smooth_alpha_curve_max)
            .f32(0x54, self.soft_pt_rate)
            .f32(0x58, self.tone_curve_alpha)
            .f32(0x5c, self.soft_pt_decay)
            .f32(0x60, self.alpha_near_lod)
            .f32(0x64, self.alpha_far_lod)
            .f32(0x68, self.tone_curve_color)
            .f32(0x6c, self.luminance_rate)
            .f32(0x70, self.monochrome_rate)
            .i16(0x74, self.mask_anm_spd)
            .u8(0x76, self.mask_anm_end)
            .u8(0x77, self.mask_start_frame)
            .u8(0x78, self.mask_anm_rnd)
            .u8(0x79, self.mask_anm_spd_rnd)
            .u16(0x7a, self.flag)
            .u32(0x7c, self.shader_variation_flag)
            .f32(0x80, self.projection_rate)
            .f32(0x84, self.sim_rate_decay)
            .f32(0x88, self.mosaic_rate)
            .f32(0x8c, self.mosaic_rate_mask)
            .f32(0x90, self.fresnel_rate)
            .f32(0x94, self.cube_rate)
            .u16(0x98, self.cube_id)
            .u8(0x9a, self.cube_no)
            .i8(0x9b, self.color_luminance)
            .f32(0x9c, self.shadow_rate)
            .f32(0xa0, self.tone_curve_color_decay)
            .f32(0xa4, self.tone_curve_alpha_decay)
            .f32(0xa8, self.tangent_fresnel_rate)
            .bytes(0xac, &self.u_0xac);
    }

    fn read(data: &[u8]) -> Self {
        let r = Reader::new(data);
        let f = |at: usize| r.f32_at(at).unwrap_or(0.0);
        let b = |at: usize| r.u8_at(at).unwrap_or(0);
        let c = |at: usize| r.i8_at(at).unwrap_or(0);
        Self {
            time_rate: f(0x00),
            tex_id: r.u16_at(0x04).unwrap_or(0),
            mask_tex_id: r.u16_at(0x06).unwrap_or(0),
            pos_ofsset: f(0x08),
            alpha_near: f(0x0c),
            alpha_far: f(0x10),
            tex_cx: f(0x14),
            tex_cy: f(0x18),
            anm_spd: r.i16_at(0x1c).unwrap_or(0),
            anm_start: b(0x1e),
            anm_end: b(0x1f),
            anm_flag: r.u32_at(0x20).unwrap_or(0),
            anm_rnd: b(0x24),
            blend_type: b(0x25),
            mask_ptn_no: b(0x26),
            anm_start_frame: b(0x27),
            sim_rate: f(0x28),
            prim_type: r.i16_at(0x2c).unwrap_or(0),
            shd_type: b(0x2e),
            shd_type_sub: b(0x2f),
            shd_col0: f32_array(&r, 0x30),
            shd_col1: f32_array(&r, 0x40),
            shd_param: c(0x50),
            anm_spd_rnd: b(0x51),
            smooth_alpha_curve_min: c(0x52),
            smooth_alpha_curve_max: c(0x53),
            soft_pt_rate: f(0x54),
            tone_curve_alpha: f(0x58),
            soft_pt_decay: f(0x5c),
            alpha_near_lod: f(0x60),
            alpha_far_lod: f(0x64),
            tone_curve_color: f(0x68),
            luminance_rate: f(0x6c),
            monochrome_rate: f(0x70),
            mask_anm_spd: r.i16_at(0x74).unwrap_or(0),
            mask_anm_end: b(0x76),
            mask_start_frame: b(0x77),
            mask_anm_rnd: b(0x78),
            mask_anm_spd_rnd: b(0x79),
            flag: r.u16_at(0x7a).unwrap_or(0),
            shader_variation_flag: r.u32_at(0x7c).unwrap_or(0),
            projection_rate: f(0x80),
            sim_rate_decay: f(0x84),
            mosaic_rate: f(0x88),
            mosaic_rate_mask: f(0x8c),
            fresnel_rate: f(0x90),
            cube_rate: f(0x94),
            cube_id: r.u16_at(0x98).unwrap_or(0),
            cube_no: b(0x9a),
            color_luminance: c(0x9b),
            shadow_rate: f(0x9c),
            tone_curve_color_decay: f(0xa0),
            tone_curve_alpha_decay: f(0xa4),
            tangent_fresnel_rate: f(0xa8),
            u_0xac: byte_array(&r, 0xac),
        }
    }
}

crate::est_entry_layout!(EffectTextureInfoData, last: 0xac, 4);
