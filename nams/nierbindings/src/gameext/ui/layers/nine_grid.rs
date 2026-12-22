use crate::bindings::Hw::Graphics::cTexture;
use crate::bindings::UI::Layer::{NineGDLayerData, cUILayer9Grid};
use core::mem::zeroed;

impl From<&cUILayer9Grid> for NineGDLayerData {
    fn from(grid: &cUILayer9Grid) -> Self {
        let mut data: NineGDLayerData = unsafe { zeroed() };

        data.centerWidth = grid.centerWidth;
        data.centerHeight = grid.centerHeight;
        data.borderWidth = grid.borderWidth;
        data.borderHeight = grid.borderHeight;
        data.anchorX = grid.anchorX;
        data.anchorY = grid.anchorY;
        data.blendStateIndex = grid.blendStateIndex;
        data.pivotBlendMode = grid.pivotBlendMode;
        data.flipX = grid.flipX;
        data.flipY = grid.flipY;
        data.textureFlags = grid.textureFlags;
        data.useSpriteSize = grid.useSpriteSize;
        data.alphaFlag = grid.alphaFlag;
        data.scaleMode = grid.scaleMode;
        data.textureHash = grid.textureHash;
        data.spriteId = grid.spriteId;

        data
    }
}

impl cUILayer9Grid {
    /// Puts the values of a 9GD entry of a UI file into the layer; its texture and sprite are not looked up again.
    pub fn apply_file_data(&mut self, data: &NineGDLayerData) {
        self.centerWidth = data.centerWidth;
        self.centerHeight = data.centerHeight;
        self.borderWidth = data.borderWidth;
        self.borderHeight = data.borderHeight;
        self.anchorX = data.anchorX;
        self.anchorY = data.anchorY;
        self.blendStateIndex = data.blendStateIndex;
        self.pivotBlendMode = data.pivotBlendMode;
        self.flipX = data.flipX;
        self.flipY = data.flipY;
        self.textureFlags = data.textureFlags;
        self.useSpriteSize = data.useSpriteSize;
        self.alphaFlag = data.alphaFlag;
        self.scaleMode = data.scaleMode;
        self.textureHash = data.textureHash;
        self.spriteId = data.spriteId;
    }

    /// The layer's values as a 9GD entry of a UI file.
    pub fn to_file_data(&self) -> NineGDLayerData {
        NineGDLayerData::from(self)
    }

    /// The width and height of the grid's middle before the part's scale; the sprite's size takes its place while sprite size is on and the layer has a texture.
    pub fn get_center_size(&self) -> (f32, f32) {
        (self.centerWidth, self.centerHeight)
    }

    /// Sets the width and height of the grid's middle before the part's scale, from the next render.
    pub fn set_center_size(&mut self, width: f32, height: f32) {
        self.centerWidth = width;
        self.centerHeight = height;
    }

    /// The width of the left and right edges and the height of the top and bottom edges; the grid's bounds count them without the part's scale.
    pub fn get_border_size(&self) -> (f32, f32) {
        (self.borderWidth, self.borderHeight)
    }

    /// Sets the width of the left and right edges and the height of the top and bottom edges from the next render.
    pub fn set_border_size(&mut self, width: f32, height: f32) {
        self.borderWidth = width;
        self.borderHeight = height;
    }

    /// Where the grid sits on the part's position per axis: 0 starts there, 1 is centered on it, 2 ends there.
    pub fn get_anchor(&self) -> (i32, i32) {
        (self.anchorX, self.anchorY)
    }

    /// Sets where the grid sits on the part's position per axis (0 starts there, 1 centered on it, 2 ends there) from the next render.
    pub fn set_anchor(&mut self, x: i32, y: i32) {
        self.anchorX = x;
        self.anchorY = y;
    }

    /// The blend state the slices draw with.
    pub fn get_blend_state_index(&self) -> i32 {
        self.blendStateIndex
    }

    /// Sets the blend state the slices draw with from the next render; 1, 2 and 3 each pick their own, every other value the same default one.
    pub fn set_blend_state_index(&mut self, index: i32) {
        self.blendStateIndex = index;
    }

    /// 0, 1 or 2: how the texture blends at the pivot.
    pub fn get_pivot_blend_mode(&self) -> i32 {
        self.pivotBlendMode
    }

    /// Sets the pivot blend mode from the next render; the grid is drawn only for 0, 1 and 2 and skipped for any other value.
    pub fn set_pivot_blend_mode(&mut self, mode: i32) {
        self.pivotBlendMode = mode;
    }

    /// Whether the grid's picture is mirrored left to right.
    pub fn is_flip_x(&self) -> bool {
        self.flipX
    }

    /// Whether the grid's picture is mirrored top to bottom.
    pub fn is_flip_y(&self) -> bool {
        self.flipY
    }

    /// Mirrors the grid's picture left to right (`true`) or not (`false`) from the next render.
    pub fn set_flip_x(&mut self, flip: bool) {
        self.flipX = flip;
    }

    /// Mirrors the grid's picture top to bottom (`true`) or not (`false`) from the next render.
    pub fn set_flip_y(&mut self, flip: bool) {
        self.flipY = flip;
    }

    /// Sets left-to-right (`x`) and top-to-bottom (`y`) mirroring of the grid's picture from the next render.
    pub fn set_flip(&mut self, x: bool, y: bool) {
        self.flipX = x;
        self.flipY = y;
    }

    /// 0: the edges are added around the scaled middle; any other value: the grid covers only the scaled middle, with the edges inside it.
    pub fn get_scale_mode(&self) -> u8 {
        self.scaleMode
    }

    /// Sets whether the edges are added around the scaled middle (0) or sit inside it (other values) from the next render.
    pub fn set_scale_mode(&mut self, mode: u8) {
        self.scaleMode = mode;
    }

    /// Whether scale mode is 0, in which the grid covers its scaled middle plus an edge on each side.
    pub fn is_fixed_border_mode(&self) -> bool {
        self.scaleMode == 0
    }

    /// Whether scale mode is not 0, in which the grid covers only its scaled middle and the edges sit inside it.
    pub fn is_proportional_mode(&self) -> bool {
        self.scaleMode != 0
    }

    /// Whether the middle takes the sprite's size instead of the center size while the layer has a texture.
    pub fn uses_sprite_size(&self) -> bool {
        self.useSpriteSize
    }

    /// Makes the middle take the sprite's size (`true`) or the center size (`false`) while the layer has a texture, from the next render.
    pub fn set_use_sprite_size(&mut self, use_sprite: bool) {
        self.useSpriteSize = use_sprite;
    }

    /// The size in texture pixels of the region the grid takes from its texture (its sprite's, or a custom region), 100 x 100 when its texture was not found.
    pub fn get_source_size(&self) -> (f32, f32) {
        (self.sourceWidth, self.sourceHeight)
    }

    /// The hash of the atlas texture the UI file names; the texture is looked up from it when the UI is created and whenever the sprite changes.
    pub fn get_texture_hash(&self) -> u32 {
        self.textureHash
    }

    /// The id of the sprite the UI file names on that texture; it stays when sprite keys show other sprites.
    pub fn get_sprite_id(&self) -> u32 {
        self.spriteId
    }

    /// Whether the layer holds a texture; without one the middle takes the center size even with sprite size on.
    pub fn has_texture(&self) -> bool {
        !self.texture.is_null()
    }

    /// Raw pointer to the texture currently bound to the layer, or null when none is bound.
    pub fn texture_raw(&self) -> *mut cTexture {
        self.texture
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

    pub fn get_texture_flags(&self) -> u8 {
        self.textureFlags
    }

    pub fn set_texture_flags(&mut self, flags: u8) {
        self.textureFlags = flags;
    }

    /// Non-zero: each UI tick takes the grid's sprite from the playing animation's sprite keys, the UI file's sprite where none applies.
    pub fn get_alpha_flag(&self) -> u8 {
        self.alphaFlag
    }

    /// Makes each UI tick take the grid's sprite from the playing animation's sprite keys (non-zero) or leave it (0).
    pub fn set_alpha_flag(&mut self, flag: u8) {
        self.alphaFlag = flag;
    }

    /// The size of the grid's middle before the part's scale: the sprite's size with a texture and sprite size on, otherwise the center size.
    pub fn get_effective_center_size(&self) -> (f32, f32) {
        if !self.texture.is_null() && self.useSpriteSize {
            (self.sourceWidth, self.sourceHeight)
        } else {
            (self.centerWidth, self.centerHeight)
        }
    }

    /// The size the grid covers at a part scale of 1: the middle alone in a scale mode other than 0, the middle plus an edge on each side in scale mode 0.
    pub fn get_total_size(&self) -> (f32, f32) {
        let (cw, ch) = self.get_effective_center_size();
        let bw = self.borderWidth;
        let bh = self.borderHeight;

        if self.scaleMode != 0 {
            (cw, ch)
        } else {
            (cw + bw * 2.0, ch + bh * 2.0)
        }
    }

    /// The size the grid covers at a part scale of `scale_x` x `scale_y`: the scaled middle, plus an unscaled edge on each side in scale mode 0.
    pub fn calc_size_at_scale(&self, scale_x: f32, scale_y: f32) -> (f32, f32) {
        let (cw, ch) = self.get_effective_center_size();
        let bw = self.borderWidth;
        let bh = self.borderHeight;

        if self.scaleMode != 0 {
            (cw * scale_x, ch * scale_y)
        } else {
            (cw * scale_x + bw * 2.0, ch * scale_y + bh * 2.0)
        }
    }

    /// The number of quads the grid sets up to draw, counted per axis from the center and border sizes (sprite size not used): 3 when both are non-zero, 1 with only the center, 2 with only the border, 0 with neither.
    pub fn get_quad_count(&self) -> i32 {
        let cols = if self.centerWidth == 0.0 {
            if self.borderWidth == 0.0 { 0 } else { 2 }
        } else if self.borderWidth != 0.0 {
            3
        } else {
            1
        };

        let rows = if self.centerHeight == 0.0 {
            if self.borderHeight == 0.0 { 0 } else { 2 }
        } else if self.borderHeight != 0.0 {
            3
        } else {
            1
        };

        cols * rows
    }

    /// The x offset of the left edge of a grid `total_width` wide from the part's position for the grid's anchor: 0, minus half or minus all of it for anchor 0, 1 or 2.
    pub fn calc_anchor_offset_x(&self, total_width: f32) -> f32 {
        match self.anchorX {
            1 => -total_width * 0.5,
            2 => -total_width,
            _ => 0.0,
        }
    }

    /// The y offset of the top edge of a grid `total_height` tall from the part's position for the grid's anchor: 0, minus half or minus all of it for anchor 0, 1 or 2.
    pub fn calc_anchor_offset_y(&self, total_height: f32) -> f32 {
        match self.anchorY {
            1 => -total_height * 0.5,
            2 => -total_height,
            _ => 0.0,
        }
    }
}
