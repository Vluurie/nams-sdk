//! Sound areas.
//!
//! A room carries its sound areas as `<room>_Se.sar`, a BXM document inside the room's `.dat`,
//! and background music has `<room>_Bgm.sar` beside it. The document is a set of layers, each a
//! list of shape groups. A shape group names the event that starts when the player enters one of
//! its shapes and the event that stops it when the player leaves. Its shapes are volumes in the
//! room, and a shape may cut a silent hole instead. The sound area system tests the shapes against
//! the player's position and plays the in and out events accordingly. NAMS builds such a document
//! for `[[ambient]]` and `[[music]]` and places it into the room's `.dat`.
//!
//! ```text
//!   r110_Se.sar
//!    └─ Layer
//!        └─ ShapeGroup   InEvent r110_vo_Buzz
//!            ├─ Shape    box
//!            └─ Shape    exclude box
//! ```
//!
//! ```toml
//! [[ambient]]
//! name = "camp_ambience"
//! wem  = "camp_ambience"
//! room = 0x110
//! zone = { pos = [263.0, 9.5, 665.0], size = [80.0, 20.0, 80.0] }
//! ```

use crate::gameext::bxm_parser::{BxmNode, write_bxm};

pub const SHAPE_SPHERE: u32 = 0;
pub const SHAPE_LINE: u32 = 1;
pub const SHAPE_WALL: u32 = 2;
pub const SHAPE_BOX: u32 = 10;
pub const SHAPE_PRISM: u32 = 11;
pub const SHAPE_CYLINDER: u32 = 15;
pub const SHAPE_BORDER: u32 = 100;
pub const SHAPE_RAIL: u32 = 200;

pub const FIELD_SE: u32 = 0;
pub const FIELD_BGM: u32 = 1;
pub const FIELD_EFFECT: u32 = 2;

pub const CHECK_POS_PLAYER: u32 = 3;
pub const CHECK_POS_SE: u32 = 2;

#[derive(Clone)]
pub enum SoundAreaShape {
    Box {
        origin: [f32; 3],
        size: [f32; 3],
        rot_y: f32,
    },
    ExcludeBox {
        origin: [f32; 3],
        size: [f32; 3],
        rot_y: f32,
    },
    Path {
        points: Vec<[f32; 3]>,
        edge_radius: f32,
        core_radius: f32,
    },
    Cylinder {
        origin: [f32; 3],
        edge_radius: f32,
        height: f32,
        rot_y: f32,
    },
}

pub struct SoundAreaGroup {
    pub in_event: String,
    pub out_event: String,
    pub param: String,
    pub sync_state: String,
    pub check_pos_type: u32,
    pub shapes: Vec<SoundAreaShape>,
}

impl SoundAreaGroup {
    /// A shape group without shapes whose in event is `in_event` and out event `out_event`, with an empty parameter and sync state and the check position type [`CHECK_POS_PLAYER`].
    pub fn new(in_event: impl Into<String>, out_event: impl Into<String>) -> Self {
        Self {
            in_event: in_event.into(),
            out_event: out_event.into(),
            param: String::new(),
            sync_state: String::new(),
            check_pos_type: CHECK_POS_PLAYER,
            shapes: Vec::new(),
        }
    }

    /// The group with `shape` added after its other shapes.
    pub fn with_shape(mut self, shape: SoundAreaShape) -> Self {
        self.shapes.push(shape);
        self
    }
}

fn vec4(v: [f32; 3], w: f32) -> String {
    format!("{} {} {} {}", v[0], v[1], v[2], w)
}

fn box_node(origin: [f32; 3], size: [f32; 3], rot_y: f32, work_type: u32) -> BxmNode {
    BxmNode::new("Shape")
        .with_attr("ShapeType", SHAPE_BOX.to_string())
        .with_attr("WorkType", work_type.to_string())
        .with_attr("Origin", vec4(origin, 0.0))
        .with_attr("Rot", format!("0 {rot_y} 0 1"))
        .with_attr("Size", vec4(size, 1.0))
        .with_attr("DepthTop", "0")
        .with_attr("DepthBottom", "0")
        .with_attr("DepthSide", "0 0 0 0")
}

fn shape_node(shape: &SoundAreaShape) -> BxmNode {
    match shape {
        SoundAreaShape::Box {
            origin,
            size,
            rot_y,
        } => box_node(*origin, *size, *rot_y, 0),
        SoundAreaShape::ExcludeBox {
            origin,
            size,
            rot_y,
        } => box_node(*origin, *size, *rot_y, 1),
        SoundAreaShape::Path {
            points,
            edge_radius,
            core_radius,
        } => {
            let mut node = BxmNode::new("Shape")
                .with_attr("ShapeType", SHAPE_LINE.to_string())
                .with_attr("WorkType", "0")
                .with_attr("EdgeRadius", edge_radius.to_string())
                .with_attr("CoreRadius", core_radius.to_string())
                .with_attr("IsLoop", "0");
            for point in points {
                node.push_child(BxmNode::new("Point").with_attr("Pos", vec4(*point, 0.0)));
            }
            node
        }
        SoundAreaShape::Cylinder {
            origin,
            edge_radius,
            height,
            rot_y,
        } => BxmNode::new("Shape")
            .with_attr("ShapeType", SHAPE_CYLINDER.to_string())
            .with_attr("WorkType", "0")
            .with_attr("Origin", vec4(*origin, 0.0))
            .with_attr("Rot", format!("0 {rot_y} 0 1"))
            .with_attr("EdgeRadius", edge_radius.to_string())
            .with_attr("CoreRadius", "0")
            .with_attr("Height", height.to_string())
            .with_attr("DepthTop", "0")
            .with_attr("DepthBottom", "0"),
    }
}

fn group_node(group: &SoundAreaGroup) -> BxmNode {
    let mut node = BxmNode::new("ShapeGroup")
        .with_attr("CheckPosType", group.check_pos_type.to_string())
        .with_attr("ParentObjId", "-1")
        .with_attr("ParentUniqueId", "0")
        .with_attr("ParentPartsNo", "-1")
        .with_attr("InEvent", group.in_event.clone())
        .with_attr("OutEvent", group.out_event.clone())
        .with_attr("Param", group.param.clone())
        .with_attr("SyncState", group.sync_state.clone());
    for shape in &group.shapes {
        node.push_child(shape_node(shape));
    }
    node
}

pub struct SoundAreaLayer {
    pub name: String,
    pub enabled: bool,
    pub groups: Vec<SoundAreaGroup>,
}

fn layer_node(layer: &SoundAreaLayer) -> BxmNode {
    let mut node = BxmNode::new("Layer")
        .with_attr("Name", layer.name.clone())
        .with_attr("IsEnable", if layer.enabled { "1" } else { "0" });
    for group in &layer.groups {
        node.push_child(group_node(group));
    }
    node
}

/// Serializes `Field -> Layer -> ShapeGroup -> Shape` into the BXM a `.sar` holds,
/// ready for `xml_Initialize` on a `SoundArea::FieldWork`.
pub fn build_sound_area_layers(field_type: u32, layers: &[SoundAreaLayer]) -> Vec<u8> {
    let mut field = BxmNode::new("Field").with_attr("Type", field_type.to_string());
    for layer in layers {
        field.push_child(layer_node(layer));
    }
    write_bxm(&field)
}

/// The BXM a `.sar` holds, a `Field` of type `field_type` (`FIELD_SE`, `FIELD_BGM` or `FIELD_EFFECT`) with one enabled layer named `layer_name` that holds `groups`.
pub fn build_sound_area(field_type: u32, layer_name: &str, groups: &[SoundAreaGroup]) -> Vec<u8> {
    let mut layer = BxmNode::new("Layer")
        .with_attr("Name", layer_name)
        .with_attr("IsEnable", "1");
    for group in groups {
        layer.push_child(group_node(group));
    }

    let mut field = BxmNode::new("Field").with_attr("Type", field_type.to_string());
    field.push_child(layer);

    write_bxm(&field)
}
