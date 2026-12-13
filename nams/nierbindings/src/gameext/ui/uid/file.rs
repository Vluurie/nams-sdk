use crate::gameext::ui::extension::ExtensionType;

use super::{
    Key, LAYER_REFS, MAX_LAYER_ID, MAX_LAYERS, MIN_LAYER_ID, Track, UidError, UidLayer,
};

/// An animation a controller can play: a window in seconds and the layers it moves.
#[derive(Debug, Clone)]
pub struct UidAnimation {
    pub index: u32,
    pub start_time: f32,
    pub end_time: f32,
    /// Whether the window wraps to its start at its end instead of holding there.
    pub looped: bool,
    /// Layer ids.
    pub layers: Vec<u32>,
}

/// A layer cut out of a file with every layer below it, and the animations that move any of
/// them, each listing only those.
#[derive(Debug, Clone)]
pub struct UidPiece {
    /// In file order; parents are indices into these, and the first layer has none.
    layers: Vec<UidLayer>,
    animations: Vec<UidAnimation>,
}

impl UidPiece {
    /// The piece's layers in file order, the cut layer first and without a parent; parents are indices into this list.
    pub fn layers(&self) -> &[UidLayer] {
        &self.layers
    }

    /// The animations that move any layer of the piece, each listing only the piece's layer ids.
    pub fn animations(&self) -> &[UidAnimation] {
        &self.animations
    }
}

/// What a file carries that the parser skips without effect.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Problem {
    /// An animation lists a layer id no layer has.
    BadLayerRef { animation: usize, id: u32 },
}

/// A UID file as a document: its layers in file order, parents by index, and its animations.
#[derive(Debug, Clone)]
pub struct UidFile {
    pub frame_duration: f32,
    pub alignment_flags: u32,
    /// The header words after the alignment flags; the parser never reads them, a few files
    /// carry a 1 in the first.
    reserved: [u32; 4],
    layers: Vec<UidLayer>,
    animations: Vec<UidAnimation>,
}

impl Default for UidFile {
    fn default() -> Self {
        Self::new()
    }
}

impl UidFile {
    /// An empty file with a frame time of 1/60 s and the alignment flags 0x11.
    pub fn new() -> Self {
        Self {
            frame_duration: 1.0 / 60.0,
            alignment_flags: 0x11,
            reserved: [0; 4],
            layers: Vec::new(),
            animations: Vec::new(),
        }
    }

    pub(crate) fn from_parts(
        frame_duration: f32,
        alignment_flags: u32,
        reserved: [u32; 4],
        layers: Vec<UidLayer>,
        animations: Vec<UidAnimation>,
    ) -> Self {
        Self {
            frame_duration,
            alignment_flags,
            reserved,
            layers,
            animations,
        }
    }

    pub(super) fn reserved(&self) -> &[u32; 4] {
        &self.reserved
    }

    pub(crate) fn take_layers(self) -> Vec<UidLayer> {
        self.layers
    }

    /// The layers in file order; parents are indices into this list.
    pub fn layers(&self) -> &[UidLayer] {
        &self.layers
    }

    /// The animations in file order.
    pub fn animations(&self) -> &[UidAnimation] {
        &self.animations
    }

    /// The layer at `index`; `NoSuchLayer` past the last.
    pub fn layer(&self, index: usize) -> Result<&UidLayer, UidError> {
        self.layers
            .get(index)
            .ok_or(UidError::NoSuchLayer { index })
    }

    /// The layer at `index`, writable; `NoSuchLayer` past the last.
    pub fn layer_mut(&mut self, index: usize) -> Result<&mut UidLayer, UidError> {
        self.layers
            .get_mut(index)
            .ok_or(UidError::NoSuchLayer { index })
    }

    /// The layer with id `layer_id`; 0 names none.
    pub fn layer_by_id(&self, layer_id: u32) -> Option<usize> {
        if layer_id == 0 {
            return None;
        }
        self.layers
            .iter()
            .position(|layer| layer.layer_id() == layer_id)
    }

    /// The lowest layer id not in use, `None` when every id is taken.
    pub fn next_layer_id(&self) -> Option<u32> {
        (MIN_LAYER_ID..=MAX_LAYER_ID).find(|id| self.layer_by_id(*id).is_none())
    }

    /// Gives the layer at `index` the id `layer_id`, 0 for none, and renames it in every
    /// animation that lists it.
    pub fn set_layer_id(&mut self, index: usize, layer_id: u32) -> Result<(), UidError> {
        let old = self.layer(index)?.layer_id();
        if layer_id != 0 {
            if !(MIN_LAYER_ID..=MAX_LAYER_ID).contains(&layer_id) {
                return Err(UidError::LayerIdOutOfRange {
                    index,
                    id: layer_id,
                });
            }
            if self
                .layer_by_id(layer_id)
                .is_some_and(|other| other != index)
            {
                return Err(UidError::DuplicateLayerId { id: layer_id });
            }
        }
        self.layers[index].set_layer_id(layer_id);
        if old == 0 {
            return Ok(());
        }
        for animation in &mut self.animations {
            if layer_id == 0 {
                animation.layers.retain(|id| *id != old);
            } else {
                for id in &mut animation.layers {
                    if *id == old {
                        *id = layer_id;
                    }
                }
            }
        }
        Ok(())
    }

    /// Nesting depth below the roots; a parent chain longer than the layer count is a cycle and
    /// counts as depth 0.
    pub fn depth(&self, index: usize) -> u32 {
        self.depth_or_cycle(index).unwrap_or(0)
    }

    /// Nesting depth below the roots, `None` when the parent chain never reaches a root.
    pub fn depth_or_cycle(&self, index: usize) -> Option<u32> {
        let mut depth = 0;
        let mut current = self.layers.get(index).and_then(UidLayer::parent);
        while let Some(parent) = current {
            depth += 1;
            if depth as usize > self.layers.len() {
                return None;
            }
            current = self.layers.get(parent).and_then(UidLayer::parent);
        }
        Some(depth)
    }

    /// The indices of the layers whose parent is the layer at `index`, in file order; empty when none is.
    pub fn children(&self, index: usize) -> Vec<usize> {
        self.layers
            .iter()
            .enumerate()
            .filter(|(_, layer)| layer.parent() == Some(index))
            .map(|(child, _)| child)
            .collect()
    }

    /// The first layer whose parent does not come before it, in `order`.
    fn parent_after_child(layers: &[UidLayer], order: &[usize]) -> Option<usize> {
        let mut new_index = vec![0usize; layers.len()];
        for (new, old) in order.iter().enumerate() {
            new_index[*old] = new;
        }
        order.iter().enumerate().find_map(|(new, old)| {
            let parent = layers[*old].parent()?;
            (new_index.get(parent).copied() >= Some(new)).then_some(new)
        })
    }

    /// Puts `layer` at `at`. Its parent index refers to the layers before the insert and has to
    /// come before `at`; an id already in use is replaced by the lowest free one.
    pub fn insert_layer(&mut self, at: usize, mut layer: UidLayer) -> Result<usize, UidError> {
        if self.layers.len() >= MAX_LAYERS {
            return Err(UidError::TooManyLayers {
                count: self.layers.len() + 1,
            });
        }
        let at = at.min(self.layers.len());
        if layer.parent().is_some_and(|parent| parent >= at) {
            return Err(UidError::ParentAfterChild { index: at });
        }
        for existing in &mut self.layers {
            if let Some(parent) = existing.parent()
                && parent >= at
            {
                existing.set_parent(Some(parent + 1));
            }
        }
        if layer.layer_id() != 0 && self.layer_by_id(layer.layer_id()).is_some() {
            layer.set_layer_id(self.next_layer_id().ok_or(UidError::NoFreeLayerId)?);
        }
        self.layers.insert(at, layer);
        Ok(at)
    }

    /// Takes the layer at `index` out; a layer with children stays.
    pub fn remove_layer(&mut self, index: usize) -> Result<UidLayer, UidError> {
        self.layer(index)?;
        if !self.children(index).is_empty() {
            return Err(UidError::HasChildren { index });
        }
        let removed = self.layers.remove(index);
        for layer in &mut self.layers {
            if let Some(parent) = layer.parent()
                && parent > index
            {
                layer.set_parent(Some(parent - 1));
            }
        }
        let id = removed.layer_id();
        if id != 0 {
            for animation in &mut self.animations {
                animation.layers.retain(|layer| *layer != id);
            }
        }
        Ok(removed)
    }

    /// A copy of the layer at `index` right after it, with the same parent and, when the layer
    /// has an id, the lowest free id.
    pub fn duplicate_layer(&mut self, index: usize) -> Result<usize, UidError> {
        let mut copy = self.layer(index)?.clone();
        if copy.layer_id() != 0 {
            copy.set_layer_id(self.next_layer_id().ok_or(UidError::NoFreeLayerId)?);
        }
        self.insert_layer(index + 1, copy)
    }

    /// Moves the layer at `from` to `to`; parents keep coming before their children.
    pub fn move_layer(&mut self, from: usize, to: usize) -> Result<(), UidError> {
        self.layer(from)?;
        let to = to.min(self.layers.len() - 1);
        if from == to {
            return Ok(());
        }
        let mut order: Vec<usize> = (0..self.layers.len()).collect();
        let moved = order.remove(from);
        order.insert(to, moved);
        if let Some(index) = Self::parent_after_child(&self.layers, &order) {
            return Err(UidError::ParentAfterChild { index });
        }
        let mut new_index = vec![0usize; self.layers.len()];
        for (new, old) in order.iter().enumerate() {
            new_index[*old] = new;
        }
        let layer = self.layers.remove(from);
        self.layers.insert(to, layer);
        for layer in &mut self.layers {
            if let Some(parent) = layer.parent() {
                layer.set_parent(new_index.get(parent).copied());
            }
        }
        Ok(())
    }

    /// Hangs the layer at `index` under `parent`, which has to come before it, or makes it a
    /// root with `None`.
    pub fn set_parent(&mut self, index: usize, parent: Option<usize>) -> Result<(), UidError> {
        self.layer(index)?;
        if let Some(parent) = parent {
            self.layer(parent)?;
            if parent >= index {
                return Err(UidError::ParentAfterChild { index });
            }
        }
        self.layers[index].set_parent(parent);
        Ok(())
    }

    /// Gives the layer at `index` an extension of `kind` with every word zero, or none. Only an
    /// extension that draws the layer's type is taken.
    pub fn set_extension(
        &mut self,
        index: usize,
        kind: Option<ExtensionType>,
    ) -> Result<(), UidError> {
        if matches!(kind, Some(ExtensionType::None | ExtensionType::Unknown)) {
            return Err(UidError::BadExtension { index });
        }
        let layer = self.layer_mut(index)?;
        if kind.is_some_and(|kind| !kind.takes(layer.layer_type())) {
            return Err(UidError::ExtensionNotForLayer { index });
        }
        layer.set_extension(kind);
        Ok(())
    }

    /// What the parser would skip: animations naming layer ids no layer has.
    pub fn problems(&self) -> Vec<Problem> {
        let mut problems = Vec::new();
        for (animation, item) in self.animations.iter().enumerate() {
            for id in &item.layers {
                if self.layer_by_id(*id).is_none() {
                    problems.push(Problem::BadLayerRef { animation, id: *id });
                }
            }
        }
        problems
    }

    /// The animation at position `index` in file order, not the one carrying slot index `index`; `NoSuchAnimation` past the last.
    pub fn animation(&self, index: usize) -> Result<&UidAnimation, UidError> {
        self.animations
            .get(index)
            .ok_or(UidError::NoSuchAnimation { index })
    }

    /// The animation at position `index` in file order, writable; `NoSuchAnimation` past the last.
    pub fn animation_mut(&mut self, index: usize) -> Result<&mut UidAnimation, UidError> {
        self.animations
            .get_mut(index)
            .ok_or(UidError::NoSuchAnimation { index })
    }

    /// Appends `animation` and returns its position; `LayerRefsFull` when it lists more layers than an animation holds. Its slot index and layer ids are not checked.
    pub fn add_animation(&mut self, animation: UidAnimation) -> Result<usize, UidError> {
        if animation.layers.len() > LAYER_REFS {
            return Err(UidError::LayerRefsFull {
                animation: self.animations.len(),
            });
        }
        self.animations.push(animation);
        Ok(self.animations.len() - 1)
    }

    /// Takes out the animation at position `index`; `NoSuchAnimation` past the last.
    pub fn remove_animation(&mut self, index: usize) -> Result<UidAnimation, UidError> {
        self.animation(index)?;
        Ok(self.animations.remove(index))
    }

    /// The index after the highest one the file's animations have.
    pub fn next_animation_index(&self) -> u32 {
        self.animations
            .iter()
            .map(|animation| animation.index + 1)
            .max()
            .unwrap_or(0)
    }

    /// The layer at `index` with every layer below it, and the animations that move any of them.
    pub fn piece(&self, index: usize) -> Result<UidPiece, UidError> {
        self.layer(index)?;
        let mut taken = vec![index];
        for (layer_idx, layer) in self.layers.iter().enumerate().skip(index + 1) {
            if layer
                .parent()
                .is_some_and(|parent| taken.contains(&parent))
            {
                taken.push(layer_idx);
            }
        }
        let layers: Vec<UidLayer> = taken
            .iter()
            .map(|&original| {
                let mut layer = self.layers[original].clone();
                let parent = layer
                    .parent()
                    .and_then(|parent| taken.iter().position(|&kept| kept == parent));
                layer.set_parent(parent);
                layer
            })
            .collect();
        let ids: Vec<u32> = layers
            .iter()
            .map(UidLayer::layer_id)
            .filter(|id| *id != 0)
            .collect();
        let animations = self
            .animations
            .iter()
            .filter_map(|animation| {
                let moved: Vec<u32> = animation
                    .layers
                    .iter()
                    .copied()
                    .filter(|id| ids.contains(id))
                    .collect();
                (!moved.is_empty()).then(|| UidAnimation {
                    layers: moved,
                    ..animation.clone()
                })
            })
            .collect();
        Ok(UidPiece { layers, animations })
    }

    /// Puts `piece` at `at`, its first layer under `parent`, which has to come before `at`. A
    /// layer id the file has already gives way to the lowest free one, in the piece's animations
    /// too. The animations come after the file's, each keeping its index unless an animation of
    /// the file has it. Returns where the first layer went.
    pub fn insert_piece(
        &mut self,
        piece: UidPiece,
        parent: Option<usize>,
        at: usize,
    ) -> Result<usize, UidError> {
        let at = at.min(self.layers.len());
        if parent.is_some_and(|parent| parent >= at) {
            return Err(UidError::ParentAfterChild { index: at });
        }
        let mut layers = piece.layers;
        let mut given: Vec<(u32, u32)> = Vec::new();
        for layer in &mut layers {
            let id = layer.layer_id();
            if id == 0 {
                continue;
            }
            let free = |candidate: u32| {
                self.layer_by_id(candidate).is_none()
                    && !given.iter().any(|(_, new)| *new == candidate)
            };
            let new = if free(id) {
                id
            } else {
                (MIN_LAYER_ID..=MAX_LAYER_ID)
                    .find(|candidate| free(*candidate))
                    .ok_or(UidError::NoFreeLayerId)?
            };
            layer.set_layer_id(new);
            given.push((id, new));
        }
        for (offset, mut layer) in layers.into_iter().enumerate() {
            let above = match layer.parent() {
                Some(inner) => Some(at + inner),
                None => parent,
            };
            layer.set_parent(above);
            self.insert_layer(at + offset, layer)?;
        }
        for mut animation in piece.animations {
            for id in &mut animation.layers {
                if let Some((_, new)) = given.iter().find(|(old, _)| old == id) {
                    *id = *new;
                }
            }
            if self
                .animations
                .iter()
                .any(|kept| kept.index == animation.index)
            {
                animation.index = self.next_animation_index();
            }
            self.add_animation(animation)?;
        }
        Ok(at)
    }

    /// Track `track` of the layer at `layer`; `NoSuchLayer` or `NoSuchTrack` when either is missing.
    pub fn track(&self, layer: usize, track: usize) -> Result<&Track, UidError> {
        self.layer(layer)?
            .tracks
            .get(track)
            .ok_or(UidError::NoSuchTrack { layer, track })
    }

    /// Track `track` of the layer at `layer`, writable; `NoSuchLayer` or `NoSuchTrack` when either is missing.
    pub fn track_mut(&mut self, layer: usize, track: usize) -> Result<&mut Track, UidError> {
        self.layer_mut(layer)?
            .tracks
            .get_mut(track)
            .ok_or(UidError::NoSuchTrack { layer, track })
    }

    /// Appends `track` as the last track of the layer at `layer` and returns its index; `NoSuchLayer` past the last layer.
    pub fn add_track(&mut self, layer: usize, track: Track) -> Result<usize, UidError> {
        let tracks = &mut self.layer_mut(layer)?.tracks;
        tracks.push(track);
        Ok(tracks.len() - 1)
    }

    /// Takes track `track` out of the layer at `layer`; `NoSuchLayer` or `NoSuchTrack` when either is missing.
    pub fn remove_track(&mut self, layer: usize, track: usize) -> Result<Track, UidError> {
        self.track(layer, track)?;
        Ok(self.layers[layer].tracks.remove(track))
    }

    /// Puts a key at `time` into the track, keeping the keys in time order; `value` is rounded
    /// to the track's range.
    pub fn add_key(
        &mut self,
        layer: usize,
        track: usize,
        time: f32,
        value: f32,
    ) -> Result<usize, UidError> {
        let track = self.track_mut(layer, track)?;
        let fraction = track.fraction_of(value);
        let at = track.keys.partition_point(|key| key.time <= time);
        track.keys.insert(at, Key { time, fraction });
        Ok(at)
    }

    /// Changes a key and returns where it sits once the keys are in time order again.
    pub fn set_key(
        &mut self,
        layer: usize,
        track: usize,
        key: usize,
        time: f32,
        value: f32,
    ) -> Result<usize, UidError> {
        self.remove_key(layer, track, key)?;
        self.add_key(layer, track, time, value)
    }

    /// Takes key `key` out of track `track` of the layer at `layer`; an error when the layer, track or key is missing.
    pub fn remove_key(&mut self, layer: usize, track: usize, key: usize) -> Result<Key, UidError> {
        let keys = &mut self.track_mut(layer, track)?.keys;
        if key >= keys.len() {
            return Err(UidError::NoSuchKey { layer, track, key });
        }
        Ok(keys.remove(key))
    }
}
