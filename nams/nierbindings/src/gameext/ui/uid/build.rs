use crate::gameext::bytes::Patch;
use crate::gameext::ui::core::LayerType;
use crate::gameext::ui::extension::ExtensionType;

use super::{
    ANIM_SIZE, ENTRY_SIZE, ENTRY2_SIZE, HEADER_SIZE, KEY_SIZE, LAYER_REFS, MAX_CHANNEL, MAX_DEPTH,
    MAX_LAYER_ID, MAX_LAYERS, MAX_LOOKUP_INDEX, MIN_LAYER_ID, OFFSET_BLOB, OFFSET_DEPTH,
    OFFSET_EXT, OFFSET_EXT_TYPE, OFFSET_TEXTURE_SWAP, OFFSET_TRACK_COUNT, OFFSET_TRACKS,
    TRACK_HEADER_SIZE, UidError, UidFile,
};

fn offset(at: usize) -> Result<u32, UidError> {
    u32::try_from(at).map_err(|_| UidError::TooLarge)
}

fn append(out: &mut Vec<u8>, bytes: &[u8]) -> Result<u32, UidError> {
    let at = offset(out.len())?;
    out.extend_from_slice(bytes);
    Ok(at)
}

struct Placed {
    blob: u32,
    tracks: u32,
    extension: u32,
}

impl UidFile {
    /// Checks what the parser refuses or would read wrongly.
    pub fn validate(&self) -> Result<(), UidError> {
        let layers = self.layers();
        let count = layers.len();
        if count > MAX_LAYERS {
            return Err(UidError::TooManyLayers { count });
        }
        if !(self.frame_duration.is_finite() && self.frame_duration > 0.0) {
            return Err(UidError::BadFrameDuration);
        }
        let mut ids: Vec<u32> = Vec::with_capacity(count);
        for (index, layer) in layers.iter().enumerate() {
            if layer.layer_type() == LayerType::Unknown {
                return Err(UidError::UnknownLayerType { index });
            }
            if !layer.blob_fits() {
                return Err(UidError::BlobTooShort { index });
            }
            if let Some(extension) = layer.extension()
                && matches!(
                    extension.kind(),
                    ExtensionType::None | ExtensionType::Unknown
                )
            {
                return Err(UidError::BadExtension { index });
            }
            let id = layer.layer_id();
            if id != 0 {
                if !(MIN_LAYER_ID..=MAX_LAYER_ID).contains(&id) {
                    return Err(UidError::LayerIdOutOfRange { index, id });
                }
                if ids.contains(&id) {
                    return Err(UidError::DuplicateLayerId { id });
                }
                if index > MAX_LOOKUP_INDEX {
                    return Err(UidError::LayerBeyondLookup { index });
                }
                ids.push(id);
            }
            if layer.parent().is_some_and(|parent| parent >= index) {
                return Err(UidError::ParentAfterChild { index });
            }
            match self.depth_or_cycle(index) {
                None => return Err(UidError::WouldCycle { index }),
                Some(depth) if depth > MAX_DEPTH => return Err(UidError::TooDeep { index }),
                Some(_) => {}
            }
            for (slot, track) in layer.tracks.iter().enumerate() {
                let not_finite = UidError::NotFinite {
                    layer: index,
                    track: slot,
                };
                if track.keys.is_empty() {
                    return Err(UidError::EmptyTrack {
                        layer: index,
                        track: slot,
                    });
                }
                if track.channel.index() > MAX_CHANNEL {
                    return Err(UidError::BadChannel {
                        layer: index,
                        track: slot,
                        channel: track.channel.index(),
                    });
                }
                let bounds = [track.min(), track.scale(), track.start, track.end];
                if !bounds.iter().all(|value| value.is_finite()) {
                    return Err(not_finite);
                }
                if !track.keys.iter().all(|key| key.time.is_finite()) {
                    return Err(not_finite);
                }
                if !track
                    .keys
                    .windows(2)
                    .all(|pair| pair[0].time <= pair[1].time)
                {
                    return Err(UidError::KeysUnordered {
                        layer: index,
                        track: slot,
                    });
                }
            }
        }
        for (animation, item) in self.animations().iter().enumerate() {
            if item.layers.len() > LAYER_REFS {
                return Err(UidError::LayerRefsFull { animation });
            }
            if let Some(id) = item.layers.iter().find(|id| **id == 0 || **id >= 0xff) {
                return Err(UidError::BadLayerRef { animation, id: *id });
            }
            if !(item.start_time.is_finite() && item.end_time.is_finite()) {
                return Err(UidError::AnimationNotFinite { animation });
            }
        }
        Ok(())
    }

    /// Writes the `.uid` in the order the shipped files use: header, entries, then per layer its type data,
    /// extension words and tracks, then the id table of the layers with an id, then the
    /// animations.
    pub fn build(&self) -> Result<Vec<u8>, UidError> {
        self.validate()?;
        let layers = self.layers();
        let animations = self.animations();
        let count = layers.len();
        let entries_at = HEADER_SIZE;
        let mut out = vec![0u8; entries_at + count * ENTRY_SIZE];

        let mut placed: Vec<Placed> = Vec::with_capacity(count);
        for layer in layers {
            let blob = layer.blob();
            let blob_at = if blob.is_empty() {
                0
            } else {
                append(&mut out, blob)?
            };
            let extension_at = match layer.extension() {
                Some(extension) => append(&mut out, extension.bytes())?,
                None => 0,
            };
            let mut tracks_at = 0;
            if !layer.tracks.is_empty() {
                let heads_at = out.len();
                tracks_at = offset(heads_at)?;
                out.resize(heads_at + layer.tracks.len() * TRACK_HEADER_SIZE, 0);
                for (slot, track) in layer.tracks.iter().enumerate() {
                    let keys_at = offset(out.len())?;
                    for key in &track.keys {
                        out.extend_from_slice(&key.time.to_le_bytes());
                        out.extend_from_slice(&key.fraction.to_le_bytes());
                        out.extend_from_slice(&[0; KEY_SIZE - 6]);
                    }
                    let head = heads_at + slot * TRACK_HEADER_SIZE;
                    Patch::new(&mut out)
                        .u32(head, keys_at)
                        .u32(head + 0x04, offset(track.keys.len())?)
                        .u32(head + 0x08, track.channel.index())
                        .f32(head + 0x0c, track.min())
                        .f32(head + 0x10, track.scale())
                        .f32(head + 0x14, track.start)
                        .f32(head + 0x18, track.end)
                        .u32(head + 0x1c, u32::from(track.wrap));
                }
            }
            placed.push(Placed {
                blob: blob_at,
                tracks: tracks_at,
                extension: extension_at,
            });
        }

        let mut by_id: Vec<usize> = (0..count).filter(|i| layers[*i].layer_id() != 0).collect();
        by_id.sort_by_key(|index| layers[*index].layer_id());
        let entry2_at = out.len();
        out.resize(entry2_at + by_id.len() * ENTRY2_SIZE, 0);
        let animations_at = out.len();
        out.resize(animations_at + animations.len() * ANIM_SIZE, 0);

        let mut patch = Patch::new(&mut out);
        patch
            .u32(0x00, offset(count)?)
            .u32(0x04, offset(by_id.len())?)
            .u32(0x08, offset(animations.len())?)
            .u32(0x0c, offset(entries_at)?)
            .u32(
                0x10,
                if by_id.is_empty() {
                    0
                } else {
                    offset(entry2_at)?
                },
            )
            .u32(
                0x14,
                if animations.is_empty() {
                    0
                } else {
                    offset(animations_at)?
                },
            )
            .f32(0x18, self.frame_duration)
            .u32(0x1c, self.alignment_flags);
        for (slot, word) in self.reserved().iter().enumerate() {
            patch.u32(0x20 + slot * 4, *word);
        }

        for (index, layer) in layers.iter().enumerate() {
            let at = entries_at + index * ENTRY_SIZE;
            patch.bytes(at, layer.entry());
            patch.u32(at + OFFSET_DEPTH, self.depth(index));
            patch
                .u32(at + OFFSET_BLOB, placed[index].blob)
                .u32(at + OFFSET_TRACK_COUNT, offset(layer.tracks.len())?)
                .u32(at + OFFSET_TRACKS, placed[index].tracks)
                .u32(at + OFFSET_TEXTURE_SWAP, 0);
            match layer.extension() {
                Some(extension) => patch
                    .u32(at + OFFSET_EXT_TYPE, extension.type_id())
                    .u32(at + OFFSET_EXT, placed[index].extension),
                None => patch.u32(at + OFFSET_EXT_TYPE, 0).u32(at + OFFSET_EXT, 0),
            };
        }

        for (slot, index) in by_id.iter().enumerate() {
            let at = entry2_at + slot * ENTRY2_SIZE;
            patch
                .u32(at, layers[*index].layer_id())
                .u32(at + 4, offset(*index)?);
        }

        for (slot, animation) in animations.iter().enumerate() {
            let at = animations_at + slot * ANIM_SIZE;
            patch
                .u32(at, animation.index)
                .f32(at + 0x04, animation.start_time)
                .f32(at + 0x08, animation.end_time)
                .u32(at + 0x0c, u32::from(animation.looped))
                .bytes(at + 0x10, &[0xff; LAYER_REFS]);
            for (position, id) in animation.layers.iter().enumerate() {
                let id = u8::try_from(*id).map_err(|_| UidError::BadLayerRef {
                    animation: slot,
                    id: *id,
                })?;
                patch.u8(at + 0x10 + position, id);
            }
        }

        Ok(out)
    }
}
