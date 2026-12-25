//! Plain-English type aliases for gameplay camera and lock-on structures.

#![forbid(unsafe_code)]

use nierbindings::bindings::cModel::cModelWork::Camera::{
    AutoLockonStruct, CCameraParams, CameraData as NativeCameraData,
    CameraDataBlock as NativeCameraDataBlock, CameraInterpParams as NativeCameraInterpParams,
    CameraOffsetByNumEntry, CameraParam12Entry, CameraParam12Values,
    CameraRequest as NativeCameraRequest, cCameraGame,
};
pub use nierbindings::gameext::camera::*;

/// Active gameplay camera (`cCameraGame`).
pub type Camera = cCameraGame;

/// Active follow camera parameter table (`CameraData`).
pub type CameraData = NativeCameraData;

/// Camera parameter block with applied state flag (`CameraDataBlock`).
pub type CameraDataBlock = NativeCameraDataBlock;

/// Loaded camera parameter preset table (`CCameraParams`).
pub type CameraParams = CCameraParams;

/// Named camera parameter preset entry (`CameraParam12Entry`).
pub type CameraParamEntry = CameraParam12Entry;

/// Per-preset follow camera distance, pitch, and field-of-view values (`CameraParam12Values`).
pub type CameraParamValues = CameraParam12Values;

/// Enemy-count camera distance and height offset tier (`CameraOffsetByNumEntry`).
pub type CameraOffsetByNum = CameraOffsetByNumEntry;

/// Camera follow-lead and field-of-view interpolation parameters (`CameraInterpParams`).
pub type CameraInterpParams = NativeCameraInterpParams;

/// Scripted or gameplay camera override request (`CameraRequest`).
pub type CameraRequest = NativeCameraRequest;

/// Global auto-lockon target tracking list (`AutoLockonStruct`).
pub type AutoLockon = AutoLockonStruct;
