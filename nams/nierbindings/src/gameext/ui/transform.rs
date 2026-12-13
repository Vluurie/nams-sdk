use super::handle::{PartMut, PartRef};
use super::uid::Channel;
use crate::bindings::UI::cUIParts;

const LAYOUT_AFFINE_INDEX: usize = 0;
const RUNTIME_AFFINE_INDEX: usize = 1;

impl PartRef<'_> {
    /// The runtime translation (x, y, z), which each transform update adds to the layout translation.
    pub fn translation(&self) -> (f32, f32, f32) {
        self.part().get_translation()
    }

    /// The translation the part's UID file gives it, sampled from the file again every tick.
    pub fn layout_translation(&self) -> (f32, f32, f32) {
        let unit = &self.part().affine_unit_arr_4[LAYOUT_AFFINE_INDEX];
        (unit.translation_x, unit.translation_y, unit.translation_z)
    }

    /// The value the part's UID file gives `channel` this tick: the layer's own value, or, with
    /// the channel's tracks switched on, its last track of `channel` sampled at the part's clock.
    /// `None` for a text channel.
    pub fn layout_value(&self, channel: Channel) -> Option<f32> {
        let unit = &self.part().affine_unit_arr_4[LAYOUT_AFFINE_INDEX];
        Some(match channel.index() {
            0 => unit.translation_x,
            1 => unit.translation_y,
            2 => unit.translation_z,
            3 => unit.rotation_x,
            4 => unit.rotation_y,
            5 => unit.rotation_z,
            6 => unit.scale_x,
            7 => unit.scale_y,
            8 => unit.rgb_r,
            9 => unit.rgb_g,
            10 => unit.rgb_b,
            11 => unit.rgb_alpha,
            12 => unit.gradient_r,
            13 => unit.gradient_g,
            14 => unit.gradient_b,
            15 => unit.gradient_alpha,
            _ => return None,
        })
    }

    /// The runtime scale (x, y), which each transform update multiplies with the layout scale.
    pub fn scale(&self) -> (f32, f32) {
        self.part().get_scale()
    }

    /// The runtime color (r, g, b, a), which each transform update multiplies with the layout color.
    pub fn color(&self) -> (f32, f32, f32, f32) {
        self.part().get_color()
    }

    pub fn global_alpha(&self) -> f32 {
        self.part().get_global_alpha()
    }
}

impl PartMut<'_> {
    /// Runtime translation, added on top of the layout position.
    pub fn set_translation(&mut self, x: f32, y: f32, z: f32) {
        self.part_mut().set_translation(x, y, z);
    }

    /// Sets the y of the runtime translation, which each transform update adds to the layout translation.
    pub fn set_translation_y(&mut self, y: f32) {
        self.part_mut().set_translation_y(y);
    }

    /// Sets the runtime scale, which each transform update multiplies with the layout scale; (1, 1) keeps the layout's.
    pub fn set_scale(&mut self, x: f32, y: f32) {
        self.part_mut().set_scale(x, y);
    }

    /// Sets the runtime color, which each transform update multiplies with the layout color; all 1 keeps the layout's.
    pub fn set_color(&mut self, r: f32, g: f32, b: f32, a: f32) {
        self.part_mut().set_color(r, g, b, a);
    }

    /// Sets the runtime alpha, which each transform update multiplies with the layout alpha; 1 keeps the layout's.
    pub fn set_color_alpha(&mut self, alpha: f32) {
        self.part_mut().set_color_alpha(alpha);
    }

    pub fn set_global_alpha(&mut self, alpha: f32) {
        self.part_mut().set_global_alpha(alpha);
    }
}

impl cUIParts {
    /// The runtime translation (x, y, z), which each transform update adds to the layout translation.
    pub fn get_translation(&self) -> (f32, f32, f32) {
        let unit = &self.affine_unit_arr_4[RUNTIME_AFFINE_INDEX];
        (unit.translation_x, unit.translation_y, unit.translation_z)
    }

    /// Sets the runtime translation, which each transform update adds to the layout translation; (0, 0, 0) keeps the layout's.
    pub fn set_translation(&mut self, x: f32, y: f32, z: f32) {
        let unit = &mut self.affine_unit_arr_4[RUNTIME_AFFINE_INDEX];
        unit.translation_x = x;
        unit.translation_y = y;
        unit.translation_z = z;
    }

    /// The x of the runtime translation, which each transform update adds to the layout translation.
    pub fn get_translation_x(&self) -> f32 {
        self.affine_unit_arr_4[RUNTIME_AFFINE_INDEX].translation_x
    }

    /// The y of the runtime translation, which each transform update adds to the layout translation.
    pub fn get_translation_y(&self) -> f32 {
        self.affine_unit_arr_4[RUNTIME_AFFINE_INDEX].translation_y
    }

    /// The z of the runtime translation, which each transform update adds to the layout translation.
    pub fn get_translation_z(&self) -> f32 {
        self.affine_unit_arr_4[RUNTIME_AFFINE_INDEX].translation_z
    }

    /// Sets the x of the runtime translation, which each transform update adds to the layout translation.
    pub fn set_translation_x(&mut self, x: f32) {
        self.affine_unit_arr_4[RUNTIME_AFFINE_INDEX].translation_x = x;
    }

    /// Sets the y of the runtime translation, which each transform update adds to the layout translation.
    pub fn set_translation_y(&mut self, y: f32) {
        self.affine_unit_arr_4[RUNTIME_AFFINE_INDEX].translation_y = y;
    }

    /// Sets the z of the runtime translation, which each transform update adds to the layout translation.
    pub fn set_translation_z(&mut self, z: f32) {
        self.affine_unit_arr_4[RUNTIME_AFFINE_INDEX].translation_z = z;
    }

    /// The runtime rotation (x, y, z) in radians, which each transform update adds to the layout rotation.
    pub fn get_rotation(&self) -> (f32, f32, f32) {
        let unit = &self.affine_unit_arr_4[RUNTIME_AFFINE_INDEX];
        (unit.rotation_x, unit.rotation_y, unit.rotation_z)
    }

    /// Sets the runtime rotation in radians, which each transform update adds to the layout rotation; (0, 0, 0) keeps the layout's.
    pub fn set_rotation(&mut self, x: f32, y: f32, z: f32) {
        let unit = &mut self.affine_unit_arr_4[RUNTIME_AFFINE_INDEX];
        unit.rotation_x = x;
        unit.rotation_y = y;
        unit.rotation_z = z;
    }

    /// The x of the runtime rotation in radians, which each transform update adds to the layout rotation.
    pub fn get_rotation_x(&self) -> f32 {
        self.affine_unit_arr_4[RUNTIME_AFFINE_INDEX].rotation_x
    }

    /// The y of the runtime rotation in radians, which each transform update adds to the layout rotation.
    pub fn get_rotation_y(&self) -> f32 {
        self.affine_unit_arr_4[RUNTIME_AFFINE_INDEX].rotation_y
    }

    /// The z of the runtime rotation in radians, which each transform update adds to the layout rotation.
    pub fn get_rotation_z(&self) -> f32 {
        self.affine_unit_arr_4[RUNTIME_AFFINE_INDEX].rotation_z
    }

    /// Sets the x of the runtime rotation in radians, which each transform update adds to the layout rotation.
    pub fn set_rotation_x(&mut self, x: f32) {
        self.affine_unit_arr_4[RUNTIME_AFFINE_INDEX].rotation_x = x;
    }

    /// Sets the y of the runtime rotation in radians, which each transform update adds to the layout rotation.
    pub fn set_rotation_y(&mut self, y: f32) {
        self.affine_unit_arr_4[RUNTIME_AFFINE_INDEX].rotation_y = y;
    }

    /// Sets the z of the runtime rotation in radians, which each transform update adds to the layout rotation.
    pub fn set_rotation_z(&mut self, z: f32) {
        self.affine_unit_arr_4[RUNTIME_AFFINE_INDEX].rotation_z = z;
    }

    /// The runtime scale (x, y), which each transform update multiplies with the layout scale.
    pub fn get_scale(&self) -> (f32, f32) {
        let unit = &self.affine_unit_arr_4[RUNTIME_AFFINE_INDEX];
        (unit.scale_x, unit.scale_y)
    }

    /// Sets the runtime scale, which each transform update multiplies with the layout scale; (1, 1) keeps the layout's.
    pub fn set_scale(&mut self, x: f32, y: f32) {
        let unit = &mut self.affine_unit_arr_4[RUNTIME_AFFINE_INDEX];
        unit.scale_x = x;
        unit.scale_y = y;
    }

    /// Sets both runtime scale factors to `scale`, which each transform update multiplies with the layout scale.
    pub fn set_uniform_scale(&mut self, scale: f32) {
        self.set_scale(scale, scale);
    }

    /// The x of the runtime scale, which each transform update multiplies with the layout scale.
    pub fn get_scale_x(&self) -> f32 {
        self.affine_unit_arr_4[RUNTIME_AFFINE_INDEX].scale_x
    }

    /// The y of the runtime scale, which each transform update multiplies with the layout scale.
    pub fn get_scale_y(&self) -> f32 {
        self.affine_unit_arr_4[RUNTIME_AFFINE_INDEX].scale_y
    }

    /// Sets the x of the runtime scale, which each transform update multiplies with the layout scale.
    pub fn set_scale_x(&mut self, x: f32) {
        self.affine_unit_arr_4[RUNTIME_AFFINE_INDEX].scale_x = x;
    }

    /// Sets the y of the runtime scale, which each transform update multiplies with the layout scale.
    pub fn set_scale_y(&mut self, y: f32) {
        self.affine_unit_arr_4[RUNTIME_AFFINE_INDEX].scale_y = y;
    }

    /// The runtime color (r, g, b, a), which each transform update multiplies with the layout color.
    pub fn get_color(&self) -> (f32, f32, f32, f32) {
        let unit = &self.affine_unit_arr_4[RUNTIME_AFFINE_INDEX];
        (unit.rgb_r, unit.rgb_g, unit.rgb_b, unit.rgb_alpha)
    }

    /// Sets the runtime color, which each transform update multiplies with the layout color; all 1 keeps the layout's.
    pub fn set_color(&mut self, r: f32, g: f32, b: f32, a: f32) {
        let unit = &mut self.affine_unit_arr_4[RUNTIME_AFFINE_INDEX];
        unit.rgb_r = r;
        unit.rgb_g = g;
        unit.rgb_b = b;
        unit.rgb_alpha = a;
    }

    /// Sets the red, green and blue of the runtime color and keeps its alpha; each transform update multiplies them with the layout color.
    pub fn set_color_rgb(&mut self, r: f32, g: f32, b: f32) {
        let unit = &mut self.affine_unit_arr_4[RUNTIME_AFFINE_INDEX];
        unit.rgb_r = r;
        unit.rgb_g = g;
        unit.rgb_b = b;
    }

    /// The red of the runtime color, which each transform update multiplies with the layout red.
    pub fn get_color_r(&self) -> f32 {
        self.affine_unit_arr_4[RUNTIME_AFFINE_INDEX].rgb_r
    }

    /// The green of the runtime color, which each transform update multiplies with the layout green.
    pub fn get_color_g(&self) -> f32 {
        self.affine_unit_arr_4[RUNTIME_AFFINE_INDEX].rgb_g
    }

    /// The blue of the runtime color, which each transform update multiplies with the layout blue.
    pub fn get_color_b(&self) -> f32 {
        self.affine_unit_arr_4[RUNTIME_AFFINE_INDEX].rgb_b
    }

    /// The runtime alpha, which each transform update multiplies with the layout alpha.
    pub fn get_color_alpha(&self) -> f32 {
        self.affine_unit_arr_4[RUNTIME_AFFINE_INDEX].rgb_alpha
    }

    /// Sets the red of the runtime color, which each transform update multiplies with the layout red.
    pub fn set_color_r(&mut self, r: f32) {
        self.affine_unit_arr_4[RUNTIME_AFFINE_INDEX].rgb_r = r;
    }

    /// Sets the green of the runtime color, which each transform update multiplies with the layout green.
    pub fn set_color_g(&mut self, g: f32) {
        self.affine_unit_arr_4[RUNTIME_AFFINE_INDEX].rgb_g = g;
    }

    /// Sets the blue of the runtime color, which each transform update multiplies with the layout blue.
    pub fn set_color_b(&mut self, b: f32) {
        self.affine_unit_arr_4[RUNTIME_AFFINE_INDEX].rgb_b = b;
    }

    /// Sets the runtime alpha, which each transform update multiplies with the layout alpha; 1 keeps the layout's.
    pub fn set_color_alpha(&mut self, a: f32) {
        self.affine_unit_arr_4[RUNTIME_AFFINE_INDEX].rgb_alpha = a;
    }

    pub fn get_global_alpha(&self) -> f32 {
        self.globalAlpha
    }

    pub fn set_global_alpha(&mut self, alpha: f32) {
        self.globalAlpha = alpha;
    }

    /// Affine unit `index` of the part, `None` past 3: 0 holds the values the UID file gives the part, 1 the runtime values each transform update adds to or multiplies with them, 2 the world values that update leaves.
    pub fn get_affine_unit(&self, index: usize) -> Option<&crate::bindings::UI::cUIAffineUnit> {
        self.affine_unit_arr_4.get(index)
    }

    /// Affine unit `index` of the part, writable, `None` past 3; the units are those of [`Self::get_affine_unit`].
    pub fn get_affine_unit_mut(
        &mut self,
        index: usize,
    ) -> Option<&mut crate::bindings::UI::cUIAffineUnit> {
        self.affine_unit_arr_4.get_mut(index)
    }

    /// Copies the layout translation, rotation, scale and color into the runtime unit and leaves its gradient color; each transform update then adds the layout translation and rotation twice and multiplies the layout scale and color by themselves.
    #[deprecated(note = "this resets nothing: it is copy_layout_into_runtime()")]
    pub fn reset_affine_to_base(&mut self) {
        self.copy_layout_into_runtime();
    }

    /// Copies the layout translation, rotation, scale and color into the runtime unit and leaves its gradient color; each transform update then adds the layout translation and rotation twice and multiplies the layout scale and color by themselves.
    pub fn copy_layout_into_runtime(&mut self) {
        let tx = self.affine_unit_arr_4[0].translation_x;
        let ty = self.affine_unit_arr_4[0].translation_y;
        let tz = self.affine_unit_arr_4[0].translation_z;
        let rx = self.affine_unit_arr_4[0].rotation_x;
        let ry = self.affine_unit_arr_4[0].rotation_y;
        let rz = self.affine_unit_arr_4[0].rotation_z;
        let sx = self.affine_unit_arr_4[0].scale_x;
        let sy = self.affine_unit_arr_4[0].scale_y;
        let r = self.affine_unit_arr_4[0].rgb_r;
        let g = self.affine_unit_arr_4[0].rgb_g;
        let b = self.affine_unit_arr_4[0].rgb_b;
        let a = self.affine_unit_arr_4[0].rgb_alpha;

        let runtime = &mut self.affine_unit_arr_4[RUNTIME_AFFINE_INDEX];
        runtime.translation_x = tx;
        runtime.translation_y = ty;
        runtime.translation_z = tz;
        runtime.rotation_x = rx;
        runtime.rotation_y = ry;
        runtime.rotation_z = rz;
        runtime.scale_x = sx;
        runtime.scale_y = sy;
        runtime.rgb_r = r;
        runtime.rgb_g = g;
        runtime.rgb_b = b;
        runtime.rgb_alpha = a;
    }
}
