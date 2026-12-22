use crate::bindings::Hw::Graphics::cTexture;
use crate::bindings::UI::Layer::{IMGLayerData, cUILayerImage};
use crate::gameext::ui::handle::PartMut;
use core::mem::zeroed;

impl PartMut<'_> {
    /// Points an image part at a runtime texture of `width` x `height` pixels, sampled whole;
    /// `false` when the part is not an image.
    ///
    /// # Safety
    /// `tex` must stay alive until the part is cleared or the UI is gone.
    pub unsafe fn set_runtime_texture(
        &mut self,
        tex: *mut cTexture,
        width: f32,
        height: f32,
    ) -> bool {
        match self.part_mut().layer_as_mut::<cUILayerImage>() {
            Some(layer) => {
                layer.set_runtime_texture(tex, width, height);
                true
            }
            None => false,
        }
    }

    /// Detaches the texture of an image part.
    pub fn clear_texture(&mut self) {
        if let Some(layer) = self.part_mut().layer_as_mut::<cUILayerImage>() {
            layer.set_texture_raw(std::ptr::null_mut());
        }
    }

    /// Mirrors an image part top to bottom (`true`) or not (`false`); does nothing for a part of another layer type.
    pub fn set_flip_y(&mut self, flip: bool) {
        if let Some(layer) = self.part_mut().layer_as_mut::<cUILayerImage>() {
            layer.set_flip_y(flip);
        }
    }
}

impl From<&cUILayerImage> for IMGLayerData {
    fn from(img: &cUILayerImage) -> Self {
        let mut data: IMGLayerData = unsafe { zeroed() };

        data.width = img.width;
        data.height = img.height;
        data.anchorX = img.anchorX;
        data.anchorY = img.anchorY;
        data.blendStateIndex = img.blendStateIndex;
        data.pivotBlendMode = img.pivotBlendMode;
        data.renderMode = img.renderMode;
        data.tileMode = img.tileMode as u8;
        data.textureFlags = img.textureFlags as u8;
        data.alphaFlag = img.alphaFlag;
        data.useCrop = img.useCrop;
        data.animSpeed = f32::from_bits(img.animSpeed as u32);
        data.frameCount = img.frameCount as f32;
        data.flipX = img.flipX;
        data.flipY = img.flipY;
        data.cropLeft = img.cropLeft;
        data.cropTop = img.cropTop;
        data.cropRight = img.cropRight;
        data.cropBottom = img.cropBottom;
        data.textureHash = img.textureHash;
        data.spriteId = img.spriteId;

        data
    }
}

impl cUILayerImage {
    pub fn apply_file_data(&mut self, data: &IMGLayerData) {
        self.width = data.width;
        self.height = data.height;
        self.baseWidth = data.width;
        self.baseHeight = data.height;
        self.anchorX = data.anchorX;
        self.anchorY = data.anchorY;
        self.blendStateIndex = data.blendStateIndex;
        self.pivotBlendMode = data.pivotBlendMode;
        self.renderMode = data.renderMode;
        self.tileMode = i32::from(data.tileMode);
        self.textureFlags = u32::from(data.textureFlags != 0);
        self.useCrop = data.useCrop;
        self.alphaFlag = u8::from(data.alphaFlag != 0);
        self.animSpeed = data.animSpeed.to_bits() as i32;
        self.frameCount = if data.frameCount > 1.0 {
            data.frameCount as i32
        } else {
            1
        };
        self.flipX = data.flipX;
        self.flipY = data.flipY;
        self.cropLeft = data.cropLeft;
        self.cropTop = data.cropTop;
        self.cropRight = data.cropRight;
        self.cropBottom = data.cropBottom;
        self.textureHash = data.textureHash;
        self.spriteId = data.spriteId;
    }

    pub fn to_file_data(&self) -> IMGLayerData {
        IMGLayerData::from(self)
    }

    /// The width and height the image is drawn and laid out at, except while crop is on with a texture (then the sprite's size less the crop) or in render mode 1 (then the screen's size).
    pub fn get_size(&self) -> (f32, f32) {
        (self.width, self.height)
    }

    /// Sets the width and height the image is drawn and laid out at from the next render; they go unused while crop is on with a texture or in render mode 1.
    pub fn set_size(&mut self, width: f32, height: f32) {
        self.width = width;
        self.height = height;
    }

    /// The width and height the UI file gives the image, kept when the drawn size changes; a sprite change asked to fit the picture without a box of its own sizes it from this one at the sprite's aspect.
    pub fn get_base_size(&self) -> (f32, f32) {
        (self.baseWidth, self.baseHeight)
    }

    /// The size in texture pixels of the region the image takes from its texture (its sprite's, or a custom region), 100 x 100 when its texture was not found.
    pub fn get_source_size(&self) -> (f32, f32) {
        (self.sourceWidth, self.sourceHeight)
    }

    /// Where the image sits on the part's position per axis: 0 starts there, 1 is centered on it, 2 ends there.
    pub fn get_anchor(&self) -> (i32, i32) {
        (self.anchorX, self.anchorY)
    }

    /// Sets where the image sits on the part's position per axis (0 starts there, 1 centered on it, 2 ends there) from the next render.
    pub fn set_anchor(&mut self, x: i32, y: i32) {
        self.anchorX = x;
        self.anchorY = y;
    }

    /// The blend state the quad draws with.
    pub fn get_blend_state_index(&self) -> i32 {
        self.blendStateIndex
    }

    /// Sets the blend state the quad draws with from the next render; 1, 2 and 3 each pick their own, every other value the same default one.
    pub fn set_blend_state_index(&mut self, index: i32) {
        self.blendStateIndex = index;
    }

    /// 0, 1 or 2: how the texture blends at the pivot.
    pub fn get_pivot_blend_mode(&self) -> i32 {
        self.pivotBlendMode
    }

    /// Sets the pivot blend mode from the next render; the quad is drawn only for 0, 1 and 2 and skipped for any other value.
    pub fn set_pivot_blend_mode(&mut self, mode: i32) {
        self.pivotBlendMode = mode;
    }

    /// The texture pixels cut off the sprite's left, top, right and bottom edges; they are cut from the drawn picture whether crop is on or not.
    pub fn get_crop(&self) -> (f32, f32, f32, f32) {
        (self.cropLeft, self.cropTop, self.cropRight, self.cropBottom)
    }

    /// Sets the texture pixels cut off the sprite's left, top, right and bottom edges from the next render.
    pub fn set_crop(&mut self, left: f32, top: f32, right: f32, bottom: f32) {
        self.cropLeft = left;
        self.cropTop = top;
        self.cropRight = right;
        self.cropBottom = bottom;
    }

    /// Whether the image, while it has a texture, is sized as its sprite less the crop instead of by its width and height.
    pub fn is_crop_enabled(&self) -> bool {
        self.useCrop
    }

    /// Sizes the image, while it has a texture, as its sprite less the crop (`true`) or by its width and height (`false`) from the next render.
    pub fn set_crop_enabled(&mut self, enabled: bool) {
        self.useCrop = enabled;
    }

    /// The size the image is laid out and drawn at outside render mode 1: with a texture and crop on the sprite's size less the crop (0 where the crop covers it), otherwise its width and height.
    pub fn get_effective_size(&self) -> (f32, f32) {
        if self.texture.is_null() || !self.useCrop {
            return (self.width, self.height);
        }

        let mut w = self.sourceWidth;
        let crop_h = self.cropLeft + self.cropRight;
        if w <= crop_h {
            w = 0.0;
        } else {
            w -= crop_h;
        }

        let mut h = self.sourceHeight;
        let crop_v = self.cropTop + self.cropBottom;
        if h <= crop_v {
            h = 0.0;
        } else {
            h -= crop_v;
        }

        (w, h)
    }

    /// Whether the image is mirrored left to right.
    pub fn is_flip_x(&self) -> bool {
        self.flipX
    }

    /// Whether the image is mirrored top to bottom.
    pub fn is_flip_y(&self) -> bool {
        self.flipY
    }

    /// Mirrors the image left to right (`true`) or not (`false`) from the next render.
    pub fn set_flip_x(&mut self, flip: bool) {
        self.flipX = flip;
    }

    /// Mirrors the image top to bottom (`true`) or not (`false`) from the next render.
    pub fn set_flip_y(&mut self, flip: bool) {
        self.flipY = flip;
    }

    /// Sets left-to-right (`x`) and top-to-bottom (`y`) mirroring of the image from the next render.
    pub fn set_flip(&mut self, x: bool, y: bool) {
        self.flipX = x;
        self.flipY = y;
    }

    /// How the image draws: 1 at the screen's size, 2 stepping each [`Self::get_frame_count`] UI ticks through the numbered sprites named like its sprite (while [`Self::get_alpha_flag`] is 0), any other value its sprite; a tile mode other than 0 draws tiles instead.
    pub fn get_render_mode(&self) -> i32 {
        self.renderMode
    }

    /// Sets how the image draws (1 at the screen's size, 2 through its numbered sprites, other values its sprite) from the next UI tick and render.
    pub fn set_render_mode(&mut self, mode: i32) {
        self.renderMode = mode;
    }

    /// Whether render mode is 1, in which the image is laid out at the screen's size instead of its own.
    pub fn is_fullscreen(&self) -> bool {
        self.renderMode == 1
    }

    /// 0 draws the sprite once over the image's size; any other value fills that size with copies of the sprite, one per sprite-sized cell.
    pub fn get_tile_mode(&self) -> i32 {
        self.tileMode
    }

    /// Sets whether the image draws its sprite once (0) or fills its size with sprite-sized copies (other values) from the next render.
    pub fn set_tile_mode(&mut self, mode: i32) {
        self.tileMode = mode;
    }

    /// Whether tile mode is not 0, so the image fills its size with sprite-sized copies of its sprite.
    pub fn is_tiled(&self) -> bool {
        self.tileMode != 0
    }

    /// In render mode 2, how many UI ticks each numbered sprite stays before the next one shows.
    pub fn get_frame_count(&self) -> i32 {
        self.frameCount
    }

    /// Sets how many UI ticks each numbered sprite stays in render mode 2; values below 1 become 1.
    pub fn set_frame_count(&mut self, count: i32) {
        self.frameCount = count.max(1);
    }

    pub fn get_anim_speed(&self) -> f32 {
        f32::from_bits(self.animSpeed as u32)
    }

    pub fn set_anim_speed(&mut self, speed: f32) {
        self.animSpeed = speed.to_bits() as i32;
    }

    /// Whether the frame count is above 1, so a render-mode-2 image keeps each numbered sprite for more than one UI tick; it does not tell whether the image changes sprites.
    pub fn is_animated(&self) -> bool {
        self.frameCount > 1
    }

    /// The hash of the atlas texture the UI file names; the texture is looked up from it when the UI is created and whenever the sprite changes.
    pub fn get_texture_hash(&self) -> u32 {
        self.textureHash
    }

    /// The id of the sprite the UI file names on that texture; it stays when sprite keys or a render-mode-2 series show other sprites.
    pub fn get_sprite_id(&self) -> u32 {
        self.spriteId
    }

    /// Whether the layer holds a texture; without one it draws a stand-in texture whole and, outside render mode 1, is sized by its width and height.
    pub fn has_texture(&self) -> bool {
        !self.texture.is_null()
    }

    /// Raw pointer to the texture currently bound to the layer, or null when none is bound.
    pub fn texture_raw(&self) -> *mut cTexture {
        self.texture
    }

    /// Points the layer at `tex` (null for none) from the next render, keeping the atlas offset and source size of the previous picture; nothing keeps `tex` alive.
    pub fn set_texture_raw(&mut self, tex: *mut cTexture) {
        self.texture = tex;
    }

    /// Point the layer at a runtime texture of the given pixel size and make it
    /// sample the whole texture (source size = texture size, no atlas offset or
    /// crop) so UVs resolve to 0..1. Use for a full-frame runtime surface.
    pub fn set_runtime_texture(&mut self, tex: *mut cTexture, width: f32, height: f32) {
        self.texture = tex;
        self.sourceWidth = width;
        self.sourceHeight = height;
        self.atlasOffsetX = 0.0;
        self.atlasOffsetY = 0.0;
        self.cropLeft = 0.0;
        self.cropTop = 0.0;
        self.cropRight = 0.0;
        self.cropBottom = 0.0;
        self.useCrop = false;
    }

    /// Where the picture's region starts on the texture, in texture pixels.
    pub fn get_atlas_offset(&self) -> (f32, f32) {
        (self.atlasOffsetX, self.atlasOffsetY)
    }

    /// Moves the start of the picture's region on the texture, in texture pixels, from the next render.
    pub fn set_atlas_offset(&mut self, x: f32, y: f32) {
        self.atlasOffsetX = x;
        self.atlasOffsetY = y;
    }

    /// Non-zero: each UI tick takes the sprite from the playing animation's sprite keys (the UI file's sprite where none applies) instead of from a render-mode-2 series.
    pub fn get_alpha_flag(&self) -> u8 {
        self.alphaFlag
    }

    /// Makes each UI tick take the sprite from the playing animation's sprite keys (non-zero) or leave it to the render mode (0).
    pub fn set_alpha_flag(&mut self, flag: u8) {
        self.alphaFlag = flag;
    }

    pub fn get_texture_flags(&self) -> u32 {
        self.textureFlags
    }

    pub fn set_texture_flags(&mut self, flags: u32) {
        self.textureFlags = flags;
    }

    pub fn calc_uvs(&self) -> (f32, f32, f32, f32) {
        if self.sourceWidth <= 0.0 || self.sourceHeight <= 0.0 {
            return (0.0, 0.0, 1.0, 1.0);
        }

        let mut u_left = self.atlasOffsetX / self.sourceWidth;
        let mut v_top = self.atlasOffsetY / self.sourceHeight;
        let mut u_right = (self.atlasOffsetX + self.width) / self.sourceWidth;
        let mut v_bottom = (self.atlasOffsetY + self.height) / self.sourceHeight;

        if self.flipX {
            std::mem::swap(&mut u_left, &mut u_right);
        }
        if self.flipY {
            std::mem::swap(&mut v_top, &mut v_bottom);
        }

        (u_left, v_top, u_right, v_bottom)
    }

    /// The x offset of the image's left edge from the part's position for its anchor: 0, minus half or minus all of the width of [`Self::get_effective_size`] for anchor 0, 1 or 2.
    pub fn calc_anchor_offset_x(&self) -> f32 {
        let (w, _) = self.get_effective_size();
        match self.anchorX {
            1 => -w * 0.5,
            2 => -w,
            _ => 0.0,
        }
    }

    /// The y offset of the image's top edge from the part's position for its anchor: 0, minus half or minus all of the height of [`Self::get_effective_size`] for anchor 0, 1 or 2.
    pub fn calc_anchor_offset_y(&self) -> f32 {
        let (_, h) = self.get_effective_size();
        match self.anchorY {
            1 => -h * 0.5,
            2 => -h,
            _ => 0.0,
        }
    }
}
