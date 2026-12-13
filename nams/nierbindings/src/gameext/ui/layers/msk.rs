use crate::bindings::UI::Layer::{MSKLayerData, cUILayerMask};
use core::mem::zeroed;

impl From<&cUILayerMask> for MSKLayerData {
    fn from(m: &cUILayerMask) -> Self {
        let mut data: MSKLayerData = unsafe { zeroed() };

        data.rectMask = m.rectMask as u8;
        data.fullAlpha = m.fullAlpha as u8;
        data.textureIndex = m.textureIndex as u8;
        data.anchorX = m.anchorX;
        data.anchorY = m.anchorY;
        data.maskWidth = m.maskWidth;
        data.maskHeight = m.maskHeight;

        data
    }
}

impl cUILayerMask {
    /// Puts the values of an MSK entry of a UI file into the layer.
    pub fn apply_file_data(&mut self, data: &MSKLayerData) {
        self.rectMask = i32::from(data.rectMask);
        self.fullAlpha = i32::from(data.fullAlpha);
        self.textureIndex = i32::from(data.textureIndex);
        self.anchorX = data.anchorX;
        self.anchorY = data.anchorY;
        self.set_mask_size(data.maskWidth, data.maskHeight);
    }

    /// The layer's values as an MSK entry of a UI file.
    pub fn to_file_data(&self) -> MSKLayerData {
        MSKLayerData::from(self)
    }

    /// The width and height of a rectangle mask before the part's scale; a texture mask does not use them.
    pub fn get_mask_size(&self) -> (f32, f32) {
        (self.maskWidth, self.maskHeight)
    }

    /// Sets the width and height of a rectangle mask before the part's scale, from the next render.
    pub fn set_mask_size(&mut self, width: f32, height: f32) {
        self.maskWidth = width;
        self.maskHeight = height;
        self.width_copy = width as u32;
        self.height_copy = height as u32;
    }

    /// Where a rectangle mask sits on the part's position per axis: 0 starts there, 1 is centered on it, 2 ends there.
    pub fn get_anchor(&self) -> (i32, i32) {
        (self.anchorX, self.anchorY)
    }

    /// Sets where a rectangle mask sits on the part's position per axis (0 starts there, 1 centered on it, 2 ends there) from the next render.
    pub fn set_anchor(&mut self, x: i32, y: i32) {
        self.anchorX = x;
        self.anchorY = y;
    }

    /// Masks with a rectangle; otherwise with the mask texture.
    pub fn is_rect_mask(&self) -> bool {
        self.rectMask != 0
    }

    /// Makes the layer mask with a rectangle (`true`) or with its mask texture (`false`) from the next render.
    pub fn set_rect_mask(&mut self, rect: bool) {
        self.rectMask = i32::from(rect);
    }

    /// Masks with the full color, alpha included; otherwise with the color alone.
    pub fn uses_full_alpha(&self) -> bool {
        self.fullAlpha != 0
    }

    /// Turns full alpha on or off from the next render; a texture mask then draws with alpha 255 or 0.
    pub fn set_full_alpha(&mut self, full_alpha: bool) {
        self.fullAlpha = i32::from(full_alpha);
    }

    /// The mask color the prim draws with.
    pub fn get_mask_color(&self) -> u32 {
        if self.fullAlpha != 0 {
            0xffffffff
        } else {
            0xffffff
        }
    }

    /// Which mask texture a texture mask uses.
    pub fn get_texture_index(&self) -> i32 {
        self.textureIndex
    }

    /// Picks the mask texture a texture mask uses from the next render.
    pub fn set_texture_index(&mut self, index: i32) {
        self.textureIndex = index;
    }
}
