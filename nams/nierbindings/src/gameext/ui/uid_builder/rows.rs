use super::{Anchor, ComponentBuilder, UidBuilder};

pub struct HorizontalRowBuilder {
    parent: i32,
    position: [f32; 2],
    spacing: f32,
    alignment: Anchor,
}

impl HorizontalRowBuilder {
    /// A row whose layers stand `spacing` apart along x, at (0, 0), under no parent and aligned `Start`.
    pub fn new(spacing: f32) -> Self {
        Self {
            parent: -1,
            position: [0.0; 2],
            spacing,
            alignment: Anchor::Start,
        }
    }

    /// Hangs every layer of the row under the layer at index `parent`; -1, the default, makes them roots.
    pub fn with_parent(mut self, parent: i32) -> Self {
        self.parent = parent;
        self
    }

    /// Sets the point the row is aligned on; every layer of the row gets `y`.
    pub fn with_position(mut self, x: f32, y: f32) -> Self {
        self.position = [x, y];
        self
    }

    /// Which point of the row sits at its position: the first layer with `Start`, the middle between first and last with `Center`, the last with `End`.
    pub fn with_alignment(mut self, alignment: Anchor) -> Self {
        self.alignment = alignment;
        self
    }

    /// Adds `components` to `builder` in order, under the row's parent and placed `spacing` apart along x by the row's alignment and position, replacing their own parent and x and y, and returns their indices.
    pub fn build<const N: usize>(
        self,
        builder: &mut UidBuilder,
        components: [ComponentBuilder; N],
    ) -> [i32; N] {
        let last = N.saturating_sub(1) as f32;
        let origin = match self.alignment {
            Anchor::Start => 0.0,
            Anchor::Center => last / 2.0,
            Anchor::End => last,
        };
        let mut index = 0usize;
        components.map(|component| {
            let x = self.position[0] + (index as f32 - origin) * self.spacing;
            index += 1;
            component
                .with_parent(self.parent)
                .with_position(x, self.position[1])
                .build(builder)
        })
    }
}
