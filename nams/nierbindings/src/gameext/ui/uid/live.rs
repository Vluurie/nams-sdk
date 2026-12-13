use std::ptr::NonNull;

use crate::bindings::UI::Extend::cUIExtendBase;
use crate::bindings::UI::Layer::{
    UILayerFlags, cUILayer9Grid, cUILayerImage, cUILayerMask, cUILayerMessage, cUILayerString,
};
use crate::bindings::UI::{UIDHeader, cAnimation, cUICtrlImpl, cUIParts};
use crate::gameext::ui::core::LayerType;
use crate::gameext::ui::extension::ExtensionType;
use crate::gameext::ui::handle::{PartMut, PartRef, UiMut};
use crate::gameext::ui::layers::str::pivot_blend_mode_from_file;

use super::{FieldName as N, LAYER_REFS, UidAnimation, UidExtension, UidFile, UidLayer};

const LAYOUT_UNIT: usize = 0;

/// Why a layer could not be put into a part on screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApplyError {
    /// The file has a different number of layers than the UI has parts.
    PartCount { parts: u32, layers: usize },
    /// The part at `index` is not of the layer's type.
    LayerType { index: usize },
    /// The part at `index` does not hang under the layer's parent.
    Parent { index: usize },
    /// The part at `index` has another layer id.
    LayerId { index: usize },
    /// The part at `index` has another extension, or none.
    Extension { index: usize },
    /// The UI has no part at `index`.
    NoPart { index: usize },
    /// The part at `index` reads no UID file, or another one than the UI's first part.
    OtherFile { index: usize },
}

/// A layer's values by field name, in the types the parts hold them in.
struct Values<'a>(&'a UidLayer);

impl Values<'_> {
    fn f(&self, name: N, component: u8) -> f32 {
        self.0.get(name, component).unwrap_or(0.0) as f32
    }

    fn i(&self, name: N, component: u8) -> i32 {
        self.0.get(name, component).unwrap_or(0.0) as i32
    }

    fn u(&self, name: N, component: u8) -> u32 {
        self.0.get(name, component).unwrap_or(0.0) as u32
    }

    fn on(&self, name: N) -> bool {
        self.0.get(name, 0).unwrap_or(0.0) != 0.0
    }
}

fn check(part: &PartRef<'_>, layer: &UidLayer, index: usize) -> Result<(), ApplyError> {
    if part.layer_type() != layer.layer_type() {
        return Err(ApplyError::LayerType { index });
    }
    if part.parent().map(|parent| parent.index() as usize) != layer.parent() {
        return Err(ApplyError::Parent { index });
    }
    if part.layer_id() != layer.layer_id() {
        return Err(ApplyError::LayerId { index });
    }
    let kind = part
        .part()
        .get_extension_direct()
        .map(cUIExtendBase::get_extension_type)
        .filter(|kind| !matches!(kind, ExtensionType::None | ExtensionType::Unknown));
    if kind != layer.extension().map(UidExtension::kind) {
        return Err(ApplyError::Extension { index });
    }
    Ok(())
}

fn apply_entry(part: &mut cUIParts, v: &Values<'_>) {
    let unit = &mut part.affine_unit_arr_4[LAYOUT_UNIT];
    unit.translation_x = v.f(N::Translation, 0);
    unit.translation_y = v.f(N::Translation, 1);
    unit.translation_z = v.f(N::Translation, 2);
    unit.rotation_x = v.f(N::Rotation, 0);
    unit.rotation_y = v.f(N::Rotation, 1);
    unit.rotation_z = v.f(N::Rotation, 2);
    unit.scale_x = v.f(N::Scale, 0);
    unit.scale_y = v.f(N::Scale, 1);
    unit.rgb_r = v.f(N::Color, 0);
    unit.rgb_g = v.f(N::Color, 1);
    unit.rgb_b = v.f(N::Color, 2);
    unit.rgb_alpha = v.f(N::Alpha, 0);
    unit.gradient_r = v.f(N::GradientColor, 0);
    unit.gradient_g = v.f(N::GradientColor, 1);
    unit.gradient_b = v.f(N::GradientColor, 2);
    unit.gradient_alpha = v.f(N::GradientColor, 3);
    part.set_layer_flag(UILayerFlags::Visible, v.on(N::Visible));
    part.set_layer_flag(
        UILayerFlags::IgnoreParentTranslation,
        v.on(N::IgnoreParentPosition),
    );
    part.set_layer_flag(
        UILayerFlags::IgnoreParentRotation,
        v.on(N::IgnoreParentRotation),
    );
    part.set_layer_flag(UILayerFlags::IgnoreParentScale, v.on(N::IgnoreParentScale));
    part.set_layer_flag(UILayerFlags::IgnoreParentColor, v.on(N::IgnoreParentColor));
    part.gradientMode = v.u(N::GradientMode, 0) as u16 as i16;
    part.gradientOffsetPx = v.u(N::GradientOffset, 0) as u16;
    part.gradientLengthPx = v.u(N::GradientLength, 0) as u16;
    let packed = v.u(N::AnchorPivot, 0) as u8;
    part.anchorH = i32::from(packed >> 6);
    part.anchorV = u32::from((packed >> 4) & 3);
    part.pivotMode = u32::from((packed >> 2) & 3);
    part.zOrder = v.f(N::ZOrder, 0);
}

fn apply_blob(part: &mut cUIParts, kind: LayerType, v: &Values<'_>) {
    match kind {
        LayerType::Img => {
            let Some(img) = part.layer_as_mut::<cUILayerImage>() else {
                return;
            };
            img.set_size(v.f(N::Width, 0), v.f(N::Height, 0));
            img.set_anchor(v.i(N::AnchorX, 0), v.i(N::AnchorY, 0));
            img.set_blend_state_index(v.i(N::BlendStateIndex, 0));
            img.set_pivot_blend_mode(v.i(N::PivotBlendMode, 0));
            img.set_render_mode(v.i(N::RenderMode, 0));
            img.set_crop_enabled(v.on(N::UseCrop));
            img.set_texture_flags(u32::from(v.on(N::TextureFlags)));
            img.set_alpha_flag(u8::from(v.on(N::AlphaFlag)));
            img.set_tile_mode(v.i(N::TileMode, 0));
            img.set_flip(v.on(N::FlipX), v.on(N::FlipY));
            img.set_crop(
                v.f(N::Crop, 0),
                v.f(N::Crop, 1),
                v.f(N::Crop, 2),
                v.f(N::Crop, 3),
            );
            img.set_frame_count(v.f(N::FrameCount, 0) as i32);
        }
        LayerType::NineGrid => {
            let Some(grid) = part.layer_as_mut::<cUILayer9Grid>() else {
                return;
            };
            grid.set_center_size(v.f(N::Center, 0), v.f(N::Center, 1));
            grid.set_border_size(v.f(N::Border, 0), v.f(N::Border, 1));
            grid.set_anchor(v.i(N::AnchorX, 0), v.i(N::AnchorY, 0));
            grid.set_blend_state_index(v.i(N::BlendStateIndex, 0));
            grid.set_pivot_blend_mode(v.i(N::PivotBlendMode, 0));
            grid.set_flip(v.on(N::FlipX), v.on(N::FlipY));
            grid.set_texture_flags(u8::from(v.on(N::TextureFlags)));
            grid.set_use_sprite_size(v.on(N::UseSpriteSize));
            grid.set_alpha_flag(u8::from(v.on(N::AlphaFlag)));
            grid.set_scale_mode(u8::from(v.on(N::ScaleMode)));
        }
        LayerType::Msg => {
            let Some(msg) = part.layer_as_mut::<cUILayerMessage>() else {
                return;
            };
            let packed = v.u(N::AnchorPacked, 0) as u8;
            msg.set_anchor(i32::from(packed >> 4), i32::from(packed & 0xf));
            msg.set_letter_spacing(v.f(N::LetterSpacing, 0));
            msg.set_line_spacing(v.f(N::LineSpacing, 0));
            msg.set_shadow_offset(v.f(N::ShadowOffset, 0), v.f(N::ShadowOffset, 1));
            msg.set_paragraph_index(v.i(N::Paragraph, 0));
            msg.set_color(
                0,
                v.f(N::ShadowColor, 0),
                v.f(N::ShadowColor, 1),
                v.f(N::ShadowColor, 2),
                v.f(N::ShadowColor, 3),
            );
            msg.set_color(
                1,
                v.f(N::MainColor, 0),
                v.f(N::MainColor, 1),
                v.f(N::MainColor, 2),
                v.f(N::MainColor, 3),
            );
            for slot in 1..msg.slotSpacing.len() {
                msg.slotSpacing[slot] = v.f(N::SlotSpacing, slot as u8);
            }
            msg.slotSpacing[0] = 0.0;
        }
        LayerType::Str => {
            let Some(counter) = part.layer_as_mut::<cUILayerString>() else {
                return;
            };
            counter.set_anchor(v.i(N::AnchorH, 0), v.i(N::AnchorV, 0));
            counter.set_letter_spacing(v.f(N::LetterSpacing, 0));
            counter.set_font_id(v.u(N::FontId, 0));
            counter.set_shadow_pivot_blend_mode(pivot_blend_mode_from_file(
                v.u(N::ShadowPivotBlendMode, 0),
            ));
            counter.set_main_pivot_blend_mode(pivot_blend_mode_from_file(
                v.u(N::MainPivotBlendMode, 0),
            ));
            counter.renderParams0.blendStateIndex = v.u(N::ShadowBlendStateIndex, 0);
            counter.renderParams1.blendStateIndex = v.u(N::MainBlendStateIndex, 0);
            counter.renderParams0.textureFlags = v.i(N::ShadowTextureFlags, 0);
            counter.renderParams1.textureFlags = v.i(N::MainTextureFlags, 0);
            counter.set_shadow_color(
                v.f(N::ShadowColor, 0),
                v.f(N::ShadowColor, 1),
                v.f(N::ShadowColor, 2),
                v.f(N::ShadowColor, 3),
            );
            counter.set_main_color(
                v.f(N::MainColor, 0),
                v.f(N::MainColor, 1),
                v.f(N::MainColor, 2),
                v.f(N::MainColor, 3),
            );
            counter.set_shadow_offset(v.f(N::ShadowOffset, 0), v.f(N::ShadowOffset, 1));
        }
        LayerType::Msk => {
            let Some(mask) = part.layer_as_mut::<cUILayerMask>() else {
                return;
            };
            mask.set_rect_mask(v.on(N::MaskRect));
            mask.set_full_alpha(v.on(N::MaskFullAlpha));
            mask.set_texture_index(i32::from(v.u(N::MaskTexture, 0) as u8 as i8));
            mask.set_anchor(v.i(N::AnchorX, 0), v.i(N::AnchorY, 0));
            mask.set_mask_size(v.f(N::Width, 0), v.f(N::Height, 0));
        }
        LayerType::Loc | LayerType::Txt | LayerType::Unknown => {}
    }
}

/// Runs the extension's parser again over the layer's words; `false` when the part has no
/// extension to parse into.
fn apply_extension(part: &mut cUIParts, extension: &UidExtension) -> bool {
    let Some(ext) = part.get_extension_direct_mut() else {
        return false;
    };
    // SAFETY: a live extension of a part on the scene task has its vtable.
    let Some(vt) = (unsafe { ext.vt.as_ref() }) else {
        return false;
    };
    let parse = vt.vParse;
    let words = extension.bytes().as_ptr().cast_mut().cast();
    // SAFETY: the registry gave this extension its parser; it reads at most fourteen words, which
    // the extension always holds, and writes only into the extension.
    unsafe { parse(ext, words).get() }
}

/// Fills `slot` from `animation`: the index byte, the loop flag, the window, and the parts of the
/// listed layer ids that a layer has.
fn fill_slot(slot: &mut cAnimation, animation: &UidAnimation, file: &UidFile) {
    slot.animIndex = animation.index as u8;
    slot.set_looped(animation.looped);
    slot.startTime = animation.start_time;
    slot.endTime = animation.end_time;
    slot.layerRefs = [0xff; LAYER_REFS];
    let parts = animation
        .layers
        .iter()
        .filter_map(|id| file.layer_by_id(*id));
    let mut count = 0u8;
    for (at, index) in slot.layerRefs.iter_mut().zip(parts) {
        *at = index as u8;
        count += 1;
    }
    slot.layerRefCount = count;
}

/// Fills the controller's slots from `file`'s animations when it holds as many slots as `file`
/// has animations; it cannot hold more than it was created with, so otherwise they stay.
fn fill_slots(ctrl: &mut cUICtrlImpl, file: &UidFile) {
    let animations = file.animations();
    if !ctrl.is_setup_done() || ctrl.get_animation_count() != animations.len() {
        return;
    }
    for (index, animation) in animations.iter().enumerate() {
        if let Some(slot) = ctrl.get_animation_mut(index) {
            fill_slot(slot, animation, file);
        }
    }
}

impl PartRef<'_> {
    /// Whether [`PartMut::apply_layer`] would take `layer`: the part has the layer's type,
    /// parent, layer id and extension.
    pub fn accepts(&self, layer: &UidLayer) -> Result<(), ApplyError> {
        check(self, layer, self.index() as usize)
    }
}

impl PartMut<'_> {
    /// Puts the values of `layer` that reach a part on screen (`FieldDef::live`) into the part:
    /// the layout transform and colors, visibility and the ignore-parent flags, gradient,
    /// anchors, pivot mode and z order, the type data, and the extension's words through its
    /// parser. Parent, layer id, random units and tracks stay as parsed. Nothing changes on an
    /// error.
    pub fn apply_layer(&mut self, layer: &UidLayer) -> Result<(), ApplyError> {
        let index = self.as_ref().index() as usize;
        check(&self.as_ref(), layer, index)?;
        let part = self.part_mut();
        let values = Values(layer);
        apply_entry(part, &values);
        apply_blob(part, layer.layer_type(), &values);
        if let Some(extension) = layer.extension() {
            apply_extension(part, extension);
        }
        Ok(())
    }

    /// Points every part of the UI this container part embeds at `header`, which holds `file`,
    /// so each tick samples them from it, and fills that UI's animation slots from `file` when it
    /// holds as many as `file` has animations. Nothing changes unless every embedded part takes
    /// its layer and all of them read one file.
    ///
    /// # Safety
    /// `header` is the start of a UID file with `file`'s bytes that stays allocated and unchanged
    /// while any part points into it.
    pub unsafe fn read_embedded_from(
        &mut self,
        header: NonNull<UIDHeader>,
        file: &UidFile,
    ) -> Result<(), ApplyError> {
        let layers = file.layers();
        let parts = self.as_ref().embedded_parts_count();
        if parts as usize != layers.len() {
            return Err(ApplyError::PartCount {
                parts,
                layers: layers.len(),
            });
        }
        let mut read = None;
        for (index, layer) in layers.iter().enumerate() {
            let part = self
                .as_ref()
                .embedded_part(index as u32)
                .ok_or(ApplyError::NoPart { index })?;
            check(&part, layer, index)?;
            let header = part.uid_header();
            if header.is_null() || *read.get_or_insert(header) != header {
                return Err(ApplyError::OtherFile { index });
            }
        }
        for index in 0..parts {
            if let Some(mut part) = self.embedded_part_mut(index) {
                part.part_mut().uidHeader = header.as_ptr();
            }
        }
        if let Some(ctrl) = self.part_mut().get_linked_impl_mut() {
            fill_slots(ctrl, file);
        }
        Ok(())
    }
}

impl UiMut<'_> {
    /// Puts every layer of `file` into the part at its index with [`PartMut::apply_layer`];
    /// nothing changes unless every part takes its layer.
    pub fn apply_layers(&mut self, file: &UidFile) -> Result<(), ApplyError> {
        let layers = file.layers();
        let parts = self.as_ref().parts_count();
        if parts as usize != layers.len() {
            return Err(ApplyError::PartCount {
                parts,
                layers: layers.len(),
            });
        }
        for (index, layer) in layers.iter().enumerate() {
            let part = self
                .as_ref()
                .part(index as u32)
                .ok_or(ApplyError::NoPart { index })?;
            check(&part, layer, index)?;
        }
        for (index, layer) in layers.iter().enumerate() {
            if let Some(mut part) = self.part_mut(index as u32) {
                part.apply_layer(layer)?;
            }
        }
        Ok(())
    }

    /// Points every part of the UI at `header`, which holds `file`, so each tick samples the
    /// parts' transforms, colors and tracks from it instead of the file the UI was built from,
    /// and fills the controller's animation slots from `file` when it holds as many as `file` has
    /// animations; a slot takes effect when it is next played. Nothing changes unless every part
    /// takes its layer and all parts read one file.
    ///
    /// # Safety
    /// `header` is the start of a UID file with `file`'s bytes that stays allocated and unchanged
    /// while any part points into it.
    pub unsafe fn read_from(
        &mut self,
        header: NonNull<UIDHeader>,
        file: &UidFile,
    ) -> Result<(), ApplyError> {
        let layers = file.layers();
        let parts = self.as_ref().parts_count();
        if parts as usize != layers.len() {
            return Err(ApplyError::PartCount {
                parts,
                layers: layers.len(),
            });
        }
        let mut read = None;
        for (index, layer) in layers.iter().enumerate() {
            let part = self
                .as_ref()
                .part(index as u32)
                .ok_or(ApplyError::NoPart { index })?;
            check(&part, layer, index)?;
            let header = part.uid_header();
            if header.is_null() || *read.get_or_insert(header) != header {
                return Err(ApplyError::OtherFile { index });
            }
        }
        for index in 0..parts {
            if let Some(mut part) = self.part_mut(index) {
                part.part_mut().uidHeader = header.as_ptr();
            }
        }
        if let Some(ctrl) = self.work_mut().base.controller.get_impl_mut() {
            fill_slots(ctrl, file);
        }
        Ok(())
    }
}
