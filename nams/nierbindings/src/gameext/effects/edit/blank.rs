use crate::gameext::est::{
    CommonKeyFrame, EffectEmitterData, EffectEmitterMoveData, EffectFreeVecWork, EffectFreeWork,
    EffectMoveData, EffectParticleGenerationData, EffectPosSinAnimation, EffectRenderSetting,
    EffectRotSinAnimation, EffectSizeSinAnimation, EffectTextureInfoData, EffectTextureSetting,
    EffectTextureSettingColor, EffectTextureSettingMask, EffectTextureSettingNormal,
    EmitterEffectFreeVecWork, EmitterEffectFreeWork, EmitterEffectPosSinAnimation,
    EmitterEffectRotSinAnimation, EmitterEffectSizeSinAnimation, ModelShaderColorMap,
    ModelShaderJackCubeMapData, ModelShaderJackDistortionData, ModelShaderJackFresnelData,
    ModelShaderJackSettingData, ModelShaderJackVertexAnimation, ModelShaderMaskMap,
    ModelShaderNormalMap, Record, UvAnim,
};

use super::slots::{
    EMFV, EMFW, EMIF, EMMV, EMPA, EMRA, EMSA, FVWK, FWK, MJCB, MJCM, MJDT, MJFN, MJMM, MJNM,
    MJSG, MJVA, MOVE, PART, PSSA, REND, RTSA, SZSA, TEX, TSC, TSM, TSN,
};

/// What a new record, or an entry of one, starts as.
pub trait Blank {
    fn blank() -> Self;
}

impl Blank for EffectParticleGenerationData {
    /// In world space, with every flag still to be derived.
    fn blank() -> Self {
        Self {
            flag: [0, 0],
            parts_no: -2,
            release_time: 0,
            event_obj_id: -1,
            ..Default::default()
        }
    }
}

impl Blank for EffectMoveData {
    fn blank() -> Self {
        Self {
            flag: 0,
            ..Default::default()
        }
    }
}

impl Blank for EffectEmitterMoveData {
    fn blank() -> Self {
        Self {
            move_data: EffectMoveData::blank(),
            ..Default::default()
        }
    }
}

impl Blank for EffectTextureSetting {
    fn blank() -> Self {
        Self {
            texture_id: 0,
            uv_anim: UvAnim {
                tile_u: 0.0,
                tile_v: 0.0,
                speed_decay_rate: 0.0,
                ..Default::default()
            },
            ..Default::default()
        }
    }
}

impl Blank for EffectRenderSetting {
    fn blank() -> Self {
        Self {
            center_x: 0.5,
            center_y: 0.5,
            ..Default::default()
        }
    }
}

impl Blank for ModelShaderJackSettingData {
    fn blank() -> Self {
        Self {
            flag: 0x0200_0000,
            center_x: 0.5,
            center_y: 0.5,
            center_z: 0.5,
            soft_edge_value: 1.0,
            ..Default::default()
        }
    }
}

impl Blank for CommonKeyFrame {
    fn blank() -> Self {
        Self {
            key_frame: [0.0, 0.25, 0.5, 0.75, 1.0],
            key_frame_value: [1.0; 5],
            ..Default::default()
        }
    }
}

impl Blank for ModelShaderJackDistortionData {
    fn blank() -> Self {
        Self {
            decay_rate: 1.0,
            key_frame: CommonKeyFrame::blank(),
            ..Default::default()
        }
    }
}

impl Blank for ModelShaderJackFresnelData {
    fn blank() -> Self {
        Self {
            decay_rate: 1.0,
            key_frame: CommonKeyFrame::blank(),
            ..Default::default()
        }
    }
}

impl Blank for Record {
    /// The slots every record has, at their start values.
    fn blank() -> Self {
        let mut record = Record::new();
        record
            .set(&EffectParticleGenerationData::blank())
            .set(&EffectMoveData::blank())
            .set(&EffectEmitterData::default())
            .set(&EffectTextureInfoData::default());
        record
    }
}

/// The bytes a slot starts with in a new record.
pub trait BlankSlot {
    /// `None` past the last slot.
    fn blank_slot(slot: usize) -> Option<Vec<u8>>;
}

impl BlankSlot for Record {
    fn blank_slot(slot: usize) -> Option<Vec<u8>> {
        let mut record = Record::new();
        match slot {
            PART => record.set(&EffectParticleGenerationData::blank()),
            MOVE => record.set(&EffectMoveData::blank()),
            EMIF => record.set(&EffectEmitterData::default()),
            TEX => record.set(&EffectTextureInfoData::default()),
            SZSA => record.set(&EffectSizeSinAnimation::default()),
            PSSA => record.set(&EffectPosSinAnimation::default()),
            RTSA => record.set(&EffectRotSinAnimation::default()),
            FVWK => record.set(&EffectFreeVecWork::default()),
            FWK => record.set(&EffectFreeWork::default()),
            EMMV => record.set(&EffectEmitterMoveData::blank()),
            EMSA => record.set(&EmitterEffectSizeSinAnimation::default()),
            EMPA => record.set(&EmitterEffectPosSinAnimation::default()),
            EMRA => record.set(&EmitterEffectRotSinAnimation::default()),
            EMFV => record.set(&EmitterEffectFreeVecWork::default()),
            EMFW => record.set(&EmitterEffectFreeWork::default()),
            TSC => record.set(&EffectTextureSettingColor(EffectTextureSetting::blank())),
            TSM => record.set(&EffectTextureSettingMask(EffectTextureSetting::blank())),
            TSN => record.set(&EffectTextureSettingNormal(EffectTextureSetting::blank())),
            REND => record.set(&EffectRenderSetting::blank()),
            MJSG => record.set(&ModelShaderJackSettingData::blank()),
            MJCM => record.set(&ModelShaderColorMap(EffectTextureSetting::blank())),
            MJNM => record.set(&ModelShaderNormalMap(EffectTextureSetting::blank())),
            MJMM => record.set(&ModelShaderMaskMap(EffectTextureSetting::blank())),
            MJDT => record.set(&ModelShaderJackDistortionData::blank()),
            MJFN => record.set(&ModelShaderJackFresnelData::blank()),
            MJCB => record.set(&ModelShaderJackCubeMapData::default()),
            MJVA => record.set(&ModelShaderJackVertexAnimation::default()),
            _ => return None,
        };
        record.take(slot)
    }
}
