use crate::bindings::UI::{Layer::UILayerFlags, cUIParts};

impl cUIParts {
    /// The part's flag bits: without [`UILayerFlags::Visible`] neither the part nor its children draw, and the ignore-parent bits keep the parent's translation, rotation, scale or color off the part.
    pub fn layer_flags(&self) -> UILayerFlags {
        self.layerFlags
    }

    /// Replaces the part's flag bits; clearing [`UILayerFlags::Visible`] stops the part and its children from drawing at the next render.
    pub fn set_layer_flags(&mut self, flags: UILayerFlags) {
        self.layerFlags = flags;
    }

    /// Whether every bit of `flag` is set in the part's flag bits.
    pub fn has_layer_flag(&self, flag: UILayerFlags) -> bool {
        self.layerFlags.contains(flag)
    }

    /// Sets (`value` true) or clears every bit of `flag` in the part's flag bits.
    pub fn set_layer_flag(&mut self, flag: UILayerFlags, value: bool) {
        self.layerFlags.set_flag(flag, value);
    }

    /// Whether the part draws with its own color and alpha alone instead of multiplied by its parent's.
    pub fn ignores_parent_color(&self) -> bool {
        self.has_layer_flag(UILayerFlags::IgnoreParentColor)
    }

    /// Makes the part draw with its own color and alpha alone (`true`) or multiplied by its parent's (`false`).
    pub fn set_ignores_parent_color(&mut self, ignore: bool) {
        self.set_layer_flag(UILayerFlags::IgnoreParentColor, ignore);
    }

    /// The draw-order slot the part's draws are submitted under; when the UI is created every part gets the UI's.
    pub fn get_sort_layer(&self) -> u8 {
        self.sortLayer
    }

    /// Sets the draw-order slot of this part's draws from the next render; its children keep theirs.
    pub fn set_sort_layer(&mut self, sort_layer: u8) {
        self.sortLayer = sort_layer;
    }

    /// The gap the part leaves between the visible children it lines up in a row or column (see [`Self::get_anchor_h`]).
    pub fn get_z_order(&self) -> f32 {
        self.zOrder
    }

    /// Sets the gap the part leaves between the visible children it lines up in a row or column (see [`Self::get_anchor_h`]).
    pub fn set_z_order(&mut self, z_order: f32) {
        self.zOrder = z_order;
    }

    pub fn get_render_flag(&self) -> u32 {
        self.renderFlag
    }

    pub fn set_render_flag(&mut self, flag: u32) {
        self.renderFlag = flag;
    }

    /// 0 off, else the gradient from the color to the gradient color across the quad.
    pub fn get_gradient_mode(&self) -> i16 {
        self.gradientMode
    }

    pub fn set_gradient_mode(&mut self, mode: i16) {
        self.gradientMode = mode;
    }

    /// How the part lines up its visible children on each tick of its UI: 0 not at all, 1 in a row along x, 2 in a column along y, spaced by [`Self::get_z_order`].
    pub fn get_anchor_h(&self) -> i32 {
        self.anchorH
    }

    /// Sets how the part lines up its visible children on each tick of its UI: 0 not at all, 1 in a row along x, 2 in a column along y.
    pub fn set_anchor_h(&mut self, anchor: i32) {
        self.anchorH = anchor;
    }

    /// While the part lines up its children (see [`Self::get_anchor_h`]), 1 moves it back along x by half the width it covers with them and 2 by all of it; 0 leaves it in place.
    pub fn get_anchor_v(&self) -> u32 {
        self.anchorV
    }

    /// Sets how far the part moves back along x while it lines up its children: 1 half the width it covers with them, 2 all of it, 0 none.
    pub fn set_anchor_v(&mut self, anchor: u32) {
        self.anchorV = anchor;
    }

    /// While the part lines up its children (see [`Self::get_anchor_h`]), 1 moves it back along y by half the height it covers with them and 2 by all of it; 0 leaves it in place.
    pub fn get_pivot_mode(&self) -> u32 {
        self.pivotMode
    }

    /// Sets how far the part moves back along y while it lines up its children: 1 half the height it covers with them, 2 all of it, 0 none.
    pub fn set_pivot_mode(&mut self, mode: u32) {
        self.pivotMode = mode;
    }
}
