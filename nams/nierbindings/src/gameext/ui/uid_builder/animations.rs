use super::{AnimKeyframe, AnimProperty, Animation};

pub struct AnimationBuilder {
    animation: Animation,
}

impl AnimationBuilder {
    /// An animation for slot `index` with the window `start_time..end_time` in seconds, no tracks, no target layers and not looping.
    pub fn new(index: u32, start_time: f32, end_time: f32) -> Self {
        Self {
            animation: Animation {
                index,
                start_frame: start_time,
                end_frame: end_time,
                reverse: 0,
                properties: Vec::new(),
                layer_refs: Vec::new(),
            },
        }
    }

    /// Adds an alpha track with the range 0..1 to the layer at index `layer`, spanning the times of the first and last of `keys`; nothing for empty `keys`.
    pub fn with_alpha_track(mut self, layer: i32, keys: Vec<AnimKeyframe>) -> Self {
        if let (Some(first), Some(last)) = (keys.first(), keys.last()) {
            let start_time = first.time;
            let end_time = last.time;
            self.animation.properties.push(AnimProperty {
                layer,
                property_index: 11,
                min_value: 0.0,
                max_value: 1.0,
                start_time,
                end_time,
                keys,
            });
        }
        self
    }

    /// Adds the layer at index `layer` to the layers the animation moves, ignored outside 0..=253; an animation without any moves the layers its tracks key.
    pub fn with_target_layer(mut self, layer: i32) -> Self {
        let Ok(index) = u8::try_from(layer) else {
            return self;
        };
        if index >= 254 {
            return self;
        }
        self.animation.layer_refs.push(index + 1);
        self
    }

    /// The finished animation, for [`UidBuilder::add_animation`](super::UidBuilder::add_animation).
    pub fn build(self) -> Animation {
        self.animation
    }
}

impl AnimKeyframe {
    /// `steps + 1` keys evenly spaced from `start_time` to `end_time`, their values eased from `from` to `to` by smoothstep; `steps` 0 counts as 1.
    pub fn smoothstep(
        start_time: f32,
        end_time: f32,
        from: f32,
        to: f32,
        steps: usize,
    ) -> Vec<Self> {
        let steps = steps.max(1);
        (0..=steps)
            .map(|i| {
                let t = i as f32 / steps as f32;
                let eased = t * t * (3.0 - 2.0 * t);
                Self {
                    time: start_time + (end_time - start_time) * t,
                    value: from + (to - from) * eased,
                }
            })
            .collect()
    }
}
