use crate::gameext::ui::core::LayerType;
use crate::gameext::ui::extension::ExtensionType;

use super::{FieldName, UidFile, UidLayer};

/// A way a file would stop the class built on the original from finding what it addresses.
/// Classes reach layers by id and animations by index, so these are the parts of the original
/// that have to stay.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Incompatibility {
    /// The original has a layer with this id and the file has none.
    MissingLayerId { id: u32 },
    LayerTypeChanged {
        id: u32,
        original: LayerType,
        now: LayerType,
    },
    ExtensionChanged {
        id: u32,
        original: Option<ExtensionType>,
        now: Option<ExtensionType>,
    },
    /// A container with an id embeds another UI or part than the original.
    EmbedChanged { id: u32 },
    /// The original has an animation with this index and the file has none.
    MissingAnimation { index: u32 },
}

fn embed(layer: &UidLayer) -> (Option<String>, Option<f64>) {
    let name = layer
        .field(FieldName::EmbeddedName)
        .and_then(|field| layer.text(field));
    (name, layer.get(FieldName::EmbeddedPart, 0))
}

impl UidFile {
    /// What the class built on `original` could no longer find in this file: every layer id,
    /// its type, extension and embedded UI, and every animation index of `original` have to be
    /// present. Layers without an id, new ids and new animations are free.
    pub fn compatible_with(&self, original: &UidFile) -> Vec<Incompatibility> {
        let mut out = Vec::new();
        for theirs in original
            .layers()
            .iter()
            .filter(|layer| layer.layer_id() != 0)
        {
            let id = theirs.layer_id();
            let Some(ours) = self
                .layer_by_id(id)
                .and_then(|index| self.layers().get(index))
            else {
                out.push(Incompatibility::MissingLayerId { id });
                continue;
            };
            if ours.layer_type() != theirs.layer_type() {
                out.push(Incompatibility::LayerTypeChanged {
                    id,
                    original: theirs.layer_type(),
                    now: ours.layer_type(),
                });
            }
            let kinds = (
                theirs.extension().map(|extension| extension.kind()),
                ours.extension().map(|extension| extension.kind()),
            );
            if kinds.0 != kinds.1 {
                out.push(Incompatibility::ExtensionChanged {
                    id,
                    original: kinds.0,
                    now: kinds.1,
                });
            }
            if theirs.layer_type() == LayerType::Loc && embed(theirs) != embed(ours) {
                out.push(Incompatibility::EmbedChanged { id });
            }
        }
        for animation in original.animations() {
            if !self
                .animations()
                .iter()
                .any(|ours| ours.index == animation.index)
            {
                out.push(Incompatibility::MissingAnimation {
                    index: animation.index,
                });
            }
        }
        out
    }
}
