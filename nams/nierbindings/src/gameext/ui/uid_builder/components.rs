use super::{Anchor, EntryCommon, LayerData, UidBuilder};

pub struct ComponentBuilder {
    common: EntryCommon,
    data: LayerData,
    size_scale: [f32; 2],
}

impl ComponentBuilder {
    /// A container layer that embeds no UID file, with default animation index 0.
    pub fn container() -> Self {
        Self::container_with_animation(0)
    }

    /// A container layer that embeds no UID file, with default animation index -1.
    pub fn group() -> Self {
        Self::container_with_animation(-1)
    }

    fn container_with_animation(default_anim_index: i32) -> Self {
        Self {
            common: EntryCommon::default(),
            data: LayerData::Loc {
                uid_name: String::new(),
                part_index: 0,
                flag2: 0,
                default_anim_index,
            },
            size_scale: [1.0; 2],
        }
    }

    /// An image layer `width` by `height` with texture hash 0, sprite id 0 and both anchors `Start`.
    pub fn image(width: f32, height: f32) -> Self {
        Self {
            common: EntryCommon::default(),
            data: LayerData::Img {
                width,
                height,
                anchor_x: Anchor::Start,
                anchor_y: Anchor::Start,
                pivot_x: 0,
                pivot_y: 0,
                render_mode: 0,
                texture_hash: 0,
                sprite_id: 0,
                use_crop: 0,
                texture_flags: 1,
                flip_x: false,
                flip_y: false,
                crop: [0.0; 4],
                anim_speed: 0.0,
                frame_count: 1.0,
            },
            size_scale: [1.0; 2],
        }
    }

    /// A nine-grid layer naming sprite `0x7f346b96` on texture `0x0dcd0e51` with the size 411 by 64, which [`Self::build`] scales to `width` by `height`.
    pub fn rectangle(width: f32, height: f32) -> Self {
        Self {
            common: EntryCommon::default(),
            data: LayerData::NineGrid {
                center: [411.0, 64.0],
                border: [17.0, 0.0],
                anchor_x: 1,
                anchor_y: 1,
                pivot_x: 0,
                pivot_y: 0,
                texture_hash: 0x0dcd_0e51,
                sprite_id: 0x7f34_6b96,
                use_sprite_size: 0,
                texture_flags: 1,
                flip_x: 0,
                flip_y: 0,
                alpha_flag: 0,
                scale_mode: 0,
            },
            size_scale: [width / 411.0, height / 64.0],
        }
    }

    /// A string layer anchored `horizontal` and `vertical`, with a white main color and a black shadow color.
    pub fn text(horizontal: Anchor, vertical: Anchor) -> Self {
        Self {
            common: EntryCommon::default(),
            data: LayerData::Str {
                anchor_h: horizontal.into(),
                anchor_v: vertical.into(),
                letter_spacing: 0.0,
                kerning: 1,
                shadow_mode: 3,
                main_mode: 1,
                shadow_color: [0.0, 0.0, 0.0, 1.0],
                main_color: [1.0; 4],
                shadow_field2: 1,
                main_field2: 1,
                offset: [0; 2],
            },
            size_scale: [1.0; 2],
        }
    }

    /// Hangs the layer under the layer at index `parent`; -1, the default, makes it a root.
    pub fn with_parent(mut self, parent: i32) -> Self {
        self.common.parent = parent;
        self
    }

    /// Sets the x and y of the layer's translation and keeps its z.
    pub fn with_position(mut self, x: f32, y: f32) -> Self {
        self.common.translation[0] = x;
        self.common.translation[1] = y;
        self
    }

    /// Sets the layer's x and y scale, 1 by default; [`Self::build`] multiplies a rectangle's size factor in.
    pub fn with_scale(mut self, x: f32, y: f32) -> Self {
        self.common.scale[0] = x;
        self.common.scale[1] = y;
        self
    }

    /// Sets both scales of the layer to `scale`, as [`Self::with_scale`] does.
    pub fn with_uniform_scale(self, scale: f32) -> Self {
        self.with_scale(scale, scale)
    }

    /// Sets the layer's alpha, 1 by default.
    pub fn with_opacity(mut self, opacity: f32) -> Self {
        self.common.alpha = opacity;
        self
    }

    /// Sets the layer's color from the first three of `rgba` and its alpha from the fourth.
    pub fn with_color(mut self, rgba: [f32; 4]) -> Self {
        self.common.color_rgb = [rgba[0], rgba[1], rgba[2]];
        self.common.alpha = rgba[3];
        self
    }

    /// Sets the layer's color and keeps its alpha.
    pub fn with_rgb(mut self, rgb: [f32; 3]) -> Self {
        self.common.color_rgb = rgb;
        self
    }

    /// Sets the z order value written into the layer's entry, 0 by default.
    pub fn with_z_order(mut self, order: f32) -> Self {
        self.common.z_order = order;
        self
    }

    /// Adds the layer to `builder` with a rectangle's size factor multiplied into its scale, and returns its index for use as a parent.
    pub fn build(mut self, builder: &mut UidBuilder) -> i32 {
        self.common.scale[0] *= self.size_scale[0];
        self.common.scale[1] *= self.size_scale[1];
        builder.add(self.common, self.data)
    }
}

impl From<Anchor> for u32 {
    fn from(anchor: Anchor) -> Self {
        match anchor {
            Anchor::Start => 0,
            Anchor::Center => 1,
            Anchor::End => 2,
        }
    }
}
