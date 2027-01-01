//! Safe sequence keyframe views and string helpers for event tracks.

#![deny(unsafe_op_in_unsafe_fn)]

use crate::CCharArrayExt;
use crate::bindings::Event::{
    ActorSpawnParam, BgmSeq, BranchCondition, CameraSeq, CameraSeqData, CameraSeqFixed,
    CameraSeqMotion, CameraType, ControlCustomParam, ControlSeq, ControlSeqBasic,
    ControlSeqExecEvent, ControlSeqJumpCut, ControlSeqSlow, ControlUnionType, GraphicSeq,
    GraphicSeqFade, GraphicSeqFilter, GraphicSeqFocus, GraphicUnionType, ModelControlSeq,
    ModelControlSeqCulling, ModelControlSeqMeshVis, ModelControlSeqPattern,
    ModelControlSeqUniqueParam, ModelControlType, ScrSeq, ScrSeqLayerAct, ScrSeqMeshVis, ScrType,
    SeSeq, SeqBase,
};

/// Borrowed view of the active payload inside a [`CameraSeq`].
#[derive(Debug)]
pub enum CameraSeqView<'a> {
    /// Fixed camera keyframe payload.
    Fixed(&'a CameraSeqFixed),
    /// Motion-driven camera keyframe payload.
    Motion(&'a CameraSeqMotion),
    /// Returns to the initial pre-event camera pose.
    Initial,
    /// Hands control back to the gameplay camera.
    Game,
    /// References a camera data preset index.
    Data(&'a CameraSeqData),
    /// Unrecognized discriminator value.
    Unknown(CameraType),
}

/// Mutable view of the active payload inside a [`CameraSeq`].
#[derive(Debug)]
pub enum CameraSeqViewMut<'a> {
    /// Fixed camera keyframe payload.
    Fixed(&'a mut CameraSeqFixed),
    /// Motion-driven camera keyframe payload.
    Motion(&'a mut CameraSeqMotion),
    /// Returns to the initial pre-event camera pose.
    Initial,
    /// Hands control back to the gameplay camera.
    Game,
    /// References a camera data preset index.
    Data(&'a mut CameraSeqData),
    /// Unrecognized discriminator value.
    Unknown(CameraType),
}

/// Borrowed view of the active payload inside a [`ControlSeq`].
#[derive(Debug)]
pub enum ControlSeqView<'a> {
    /// Basic playback, skip, playable, and custom-flag control.
    Basic(&'a ControlSeqBasic),
    /// Conditional branch entry.
    Branch(&'a BranchCondition),
    /// Cut jump target.
    JumpCut(&'a ControlSeqJumpCut),
    /// Slow-motion or time-scale fade control.
    Slow(&'a ControlSeqSlow),
    /// Custom command parameter entry.
    CustomParam(&'a ControlCustomParam),
    /// Chained or concurrent event execution entry.
    ExecEvent(&'a ControlSeqExecEvent),
    /// Unrecognized discriminator value.
    Unknown(ControlUnionType),
}

/// Mutable view of the active payload inside a [`ControlSeq`].
#[derive(Debug)]
pub enum ControlSeqViewMut<'a> {
    /// Basic playback, skip, playable, and custom-flag control.
    Basic(&'a mut ControlSeqBasic),
    /// Conditional branch entry.
    Branch(&'a mut BranchCondition),
    /// Cut jump target.
    JumpCut(&'a mut ControlSeqJumpCut),
    /// Slow-motion or time-scale fade control.
    Slow(&'a mut ControlSeqSlow),
    /// Custom command parameter entry.
    CustomParam(&'a mut ControlCustomParam),
    /// Chained or concurrent event execution entry.
    ExecEvent(&'a mut ControlSeqExecEvent),
    /// Unrecognized discriminator value.
    Unknown(ControlUnionType),
}

/// Borrowed view of the active payload inside a [`GraphicSeq`].
#[derive(Debug)]
pub enum GraphicSeqView<'a> {
    /// Graphic filter ease entry.
    Filter(&'a GraphicSeqFilter),
    /// Depth-of-field focus target entry.
    Focus(&'a GraphicSeqFocus),
    /// Screen fade color ramp entry.
    Fade(&'a GraphicSeqFade),
    /// Unrecognized discriminator value.
    Unknown(GraphicUnionType),
}

/// Mutable view of the active payload inside a [`GraphicSeq`].
#[derive(Debug)]
pub enum GraphicSeqViewMut<'a> {
    /// Graphic filter ease entry.
    Filter(&'a mut GraphicSeqFilter),
    /// Depth-of-field focus target entry.
    Focus(&'a mut GraphicSeqFocus),
    /// Screen fade color ramp entry.
    Fade(&'a mut GraphicSeqFade),
    /// Unrecognized discriminator value.
    Unknown(GraphicUnionType),
}

/// Borrowed view of the active payload inside a [`ModelControlSeq`].
#[derive(Debug)]
pub enum ModelControlSeqView<'a> {
    /// Mesh visibility bitmask entry.
    MeshVisibility(&'a ModelControlSeqMeshVis),
    /// Per-model unique parameter entry.
    UniqueParam(&'a ModelControlSeqUniqueParam),
    /// Material or mesh pattern entry.
    Pattern(&'a ModelControlSeqPattern),
    /// Frustum culling override entry.
    Culling(&'a ModelControlSeqCulling),
    /// Unrecognized discriminator value.
    Unknown(ModelControlType),
}

/// Mutable view of the active payload inside a [`ModelControlSeq`].
#[derive(Debug)]
pub enum ModelControlSeqViewMut<'a> {
    /// Mesh visibility bitmask entry.
    MeshVisibility(&'a mut ModelControlSeqMeshVis),
    /// Per-model unique parameter entry.
    UniqueParam(&'a mut ModelControlSeqUniqueParam),
    /// Material or mesh pattern entry.
    Pattern(&'a mut ModelControlSeqPattern),
    /// Frustum culling override entry.
    Culling(&'a mut ModelControlSeqCulling),
    /// Unrecognized discriminator value.
    Unknown(ModelControlType),
}

/// Borrowed view of the active payload inside a [`ScrSeq`].
#[derive(Debug)]
pub enum ScrSeqView<'a> {
    /// Map mesh visibility entry.
    MeshVisibility(&'a ScrSeqMeshVis),
    /// Room layer action entry.
    LayerAct(&'a ScrSeqLayerAct),
    /// Unrecognized discriminator value.
    Unknown(ScrType),
}

/// Mutable view of the active payload inside a [`ScrSeq`].
#[derive(Debug)]
pub enum ScrSeqViewMut<'a> {
    /// Map mesh visibility entry.
    MeshVisibility(&'a mut ScrSeqMeshVis),
    /// Room layer action entry.
    LayerAct(&'a mut ScrSeqLayerAct),
    /// Unrecognized discriminator value.
    Unknown(ScrType),
}

impl SeqBase {
    /// Fractional launch frame within [`SeqBase::launchCutNo`].
    pub fn launch_frame_f32(&self) -> f32 {
        f32::from(self.launchFrame) + f32::from(self.launchFrameDecimal) * 0.01
    }
}

impl CameraSeq {
    /// Safe borrowed view of the union variant selected by [`CameraSeq::camType`].
    pub fn view(&self) -> CameraSeqView<'_> {
        match self.camType {
            // SAFETY: `camType` discriminates the active union variant.
            CameraType::CAM_FIXED => CameraSeqView::Fixed(unsafe { &self.payload.fixed }),
            CameraType::CAM_MOTION => CameraSeqView::Motion(unsafe { &self.payload.motion }),
            CameraType::CAM_INITIAL => CameraSeqView::Initial,
            CameraType::CAM_GAME => CameraSeqView::Game,
            CameraType::CAM_DATA => CameraSeqView::Data(unsafe { &self.payload.data }),
            other => CameraSeqView::Unknown(other),
        }
    }

    /// Safe mutable view of the union variant selected by [`CameraSeq::camType`].
    pub fn view_mut(&mut self) -> CameraSeqViewMut<'_> {
        match self.camType {
            // SAFETY: `camType` discriminates the active union variant.
            CameraType::CAM_FIXED => CameraSeqViewMut::Fixed(unsafe { &mut self.payload.fixed }),
            CameraType::CAM_MOTION => CameraSeqViewMut::Motion(unsafe { &mut self.payload.motion }),
            CameraType::CAM_INITIAL => CameraSeqViewMut::Initial,
            CameraType::CAM_GAME => CameraSeqViewMut::Game,
            CameraType::CAM_DATA => CameraSeqViewMut::Data(unsafe { &mut self.payload.data }),
            other => CameraSeqViewMut::Unknown(other),
        }
    }
}

impl ControlSeq {
    /// Safe borrowed view of the union variant selected by [`ControlSeq::unionType`].
    pub fn view(&self) -> ControlSeqView<'_> {
        match self.unionType {
            // SAFETY: `unionType` discriminates the active union variant.
            ControlUnionType::CTRL_BASIC => ControlSeqView::Basic(unsafe { &self.payload.basic }),
            ControlUnionType::CTRL_BRANCH => {
                ControlSeqView::Branch(unsafe { &self.payload.branch })
            }
            ControlUnionType::CTRL_JUMP_CUT => {
                ControlSeqView::JumpCut(unsafe { &self.payload.jumpCut })
            }
            ControlUnionType::CTRL_SLOW => ControlSeqView::Slow(unsafe { &self.payload.slow }),
            ControlUnionType::CTRL_CUSTOM_PARAM => {
                ControlSeqView::CustomParam(unsafe { &self.payload.customParam })
            }
            ControlUnionType::CTRL_EXEC_EVENT => {
                ControlSeqView::ExecEvent(unsafe { &self.payload.execEvent })
            }
            other => ControlSeqView::Unknown(other),
        }
    }

    /// Safe mutable view of the union variant selected by [`ControlSeq::unionType`].
    pub fn view_mut(&mut self) -> ControlSeqViewMut<'_> {
        match self.unionType {
            // SAFETY: `unionType` discriminates the active union variant.
            ControlUnionType::CTRL_BASIC => {
                ControlSeqViewMut::Basic(unsafe { &mut self.payload.basic })
            }
            ControlUnionType::CTRL_BRANCH => {
                ControlSeqViewMut::Branch(unsafe { &mut self.payload.branch })
            }
            ControlUnionType::CTRL_JUMP_CUT => {
                ControlSeqViewMut::JumpCut(unsafe { &mut self.payload.jumpCut })
            }
            ControlUnionType::CTRL_SLOW => {
                ControlSeqViewMut::Slow(unsafe { &mut self.payload.slow })
            }
            ControlUnionType::CTRL_CUSTOM_PARAM => {
                ControlSeqViewMut::CustomParam(unsafe { &mut self.payload.customParam })
            }
            ControlUnionType::CTRL_EXEC_EVENT => {
                ControlSeqViewMut::ExecEvent(unsafe { &mut self.payload.execEvent })
            }
            other => ControlSeqViewMut::Unknown(other),
        }
    }
}

impl GraphicSeq {
    /// Safe borrowed view of the union variant selected by [`GraphicSeq::unionType`].
    pub fn view(&self) -> GraphicSeqView<'_> {
        match self.unionType {
            // SAFETY: `unionType` discriminates the active union variant.
            GraphicUnionType::GRAPHIC_FILTER => {
                GraphicSeqView::Filter(unsafe { &self.payload.filter })
            }
            GraphicUnionType::GRAPHIC_FOCUS => {
                GraphicSeqView::Focus(unsafe { &self.payload.focus })
            }
            GraphicUnionType::GRAPHIC_FADE => GraphicSeqView::Fade(unsafe { &self.payload.fade }),
            other => GraphicSeqView::Unknown(other),
        }
    }

    /// Safe mutable view of the union variant selected by [`GraphicSeq::unionType`].
    pub fn view_mut(&mut self) -> GraphicSeqViewMut<'_> {
        match self.unionType {
            // SAFETY: `unionType` discriminates the active union variant.
            GraphicUnionType::GRAPHIC_FILTER => {
                GraphicSeqViewMut::Filter(unsafe { &mut self.payload.filter })
            }
            GraphicUnionType::GRAPHIC_FOCUS => {
                GraphicSeqViewMut::Focus(unsafe { &mut self.payload.focus })
            }
            GraphicUnionType::GRAPHIC_FADE => {
                GraphicSeqViewMut::Fade(unsafe { &mut self.payload.fade })
            }
            other => GraphicSeqViewMut::Unknown(other),
        }
    }
}

impl ModelControlSeq {
    /// Safe borrowed view of the union variant selected by [`ModelControlSeq::_type`].
    pub fn view(&self) -> ModelControlSeqView<'_> {
        match self._type {
            // SAFETY: `_type` discriminates the active union variant.
            ModelControlType::MODEL_CTRL_MESH_VISIBILITY => {
                ModelControlSeqView::MeshVisibility(unsafe { &self.payload.meshVis })
            }
            ModelControlType::MODEL_CTRL_UNIQUE_PARAM => {
                ModelControlSeqView::UniqueParam(unsafe { &self.payload.uniqueParam })
            }
            ModelControlType::MODEL_CTRL_PATTERN => {
                ModelControlSeqView::Pattern(unsafe { &self.payload.pattern })
            }
            ModelControlType::MODEL_CTRL_CULLING => {
                ModelControlSeqView::Culling(unsafe { &self.payload.culling })
            }
            other => ModelControlSeqView::Unknown(other),
        }
    }

    /// Safe mutable view of the union variant selected by [`ModelControlSeq::_type`].
    pub fn view_mut(&mut self) -> ModelControlSeqViewMut<'_> {
        match self._type {
            // SAFETY: `_type` discriminates the active union variant.
            ModelControlType::MODEL_CTRL_MESH_VISIBILITY => {
                ModelControlSeqViewMut::MeshVisibility(unsafe { &mut self.payload.meshVis })
            }
            ModelControlType::MODEL_CTRL_UNIQUE_PARAM => {
                ModelControlSeqViewMut::UniqueParam(unsafe { &mut self.payload.uniqueParam })
            }
            ModelControlType::MODEL_CTRL_PATTERN => {
                ModelControlSeqViewMut::Pattern(unsafe { &mut self.payload.pattern })
            }
            ModelControlType::MODEL_CTRL_CULLING => {
                ModelControlSeqViewMut::Culling(unsafe { &mut self.payload.culling })
            }
            other => ModelControlSeqViewMut::Unknown(other),
        }
    }
}

impl ScrSeq {
    /// Safe borrowed view of the union variant selected by [`ScrSeq::_type`].
    pub fn view(&self) -> ScrSeqView<'_> {
        match self._type {
            // SAFETY: `_type` discriminates the active union variant.
            ScrType::SCR_MESH_VISIBILITY => ScrSeqView::MeshVisibility(unsafe { &self.payload.meshVis }),
            ScrType::SCR_LAYER_ACT => ScrSeqView::LayerAct(unsafe { &self.payload.layerAct }),
            other => ScrSeqView::Unknown(other),
        }
    }

    /// Safe mutable view of the union variant selected by [`ScrSeq::_type`].
    pub fn view_mut(&mut self) -> ScrSeqViewMut<'_> {
        match self._type {
            // SAFETY: `_type` discriminates the active union variant.
            ScrType::SCR_MESH_VISIBILITY => {
                ScrSeqViewMut::MeshVisibility(unsafe { &mut self.payload.meshVis })
            }
            ScrType::SCR_LAYER_ACT => ScrSeqViewMut::LayerAct(unsafe { &mut self.payload.layerAct }),
            other => ScrSeqViewMut::Unknown(other),
        }
    }
}

impl ActorSpawnParam {
    /// Actor lookup identifier string.
    pub fn identifier_str(&self) -> String {
        self.identifier.to_string_acp()
    }

    /// Writes the actor lookup identifier string.
    pub fn set_identifier(&mut self, value: &str) {
        self.identifier.set_from_str(value);
    }
}

impl BranchCondition {
    /// Condition name string.
    pub fn name_str(&self) -> String {
        self.name.to_string_acp()
    }

    /// Writes the condition name string.
    pub fn set_name(&mut self, value: &str) {
        self.name.set_from_str(value);
    }
}

impl ControlCustomParam {
    /// String argument at `index` in `0..4`.
    pub fn str_arg(&self, index: usize) -> Option<String> {
        self.strArgs.get(index).map(|buf| buf.to_string_acp())
    }

    /// Writes the string argument at `index` in `0..4`.
    pub fn set_str_arg(&mut self, index: usize, value: &str) -> bool {
        let Some(buf) = self.strArgs.get_mut(index) else {
            return false;
        };
        buf.set_from_str(value);
        true
    }
}

impl BgmSeq {
    /// BGM event name string.
    pub fn event_name(&self) -> String {
        self.bgmEventName.to_string_acp()
    }

    /// Writes the BGM event name string.
    pub fn set_event_name(&mut self, value: &str) {
        self.bgmEventName.set_from_str(value);
    }
}

impl SeSeq {
    /// Sound effect event name string.
    pub fn event_name(&self) -> String {
        self.seEventName.to_string_acp()
    }

    /// Writes the sound effect event name string.
    pub fn set_event_name(&mut self, value: &str) {
        self.seEventName.set_from_str(value);
    }
}

impl ScrSeqMeshVis {
    /// Map mesh name string.
    pub fn mesh_name_str(&self) -> String {
        self.meshName.to_string_acp()
    }

    /// Writes the map mesh name string.
    pub fn set_mesh_name(&mut self, value: &str) {
        self.meshName.set_from_str(value);
    }
}
