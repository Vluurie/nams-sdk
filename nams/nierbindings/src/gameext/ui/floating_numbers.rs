//! Floating damage and recovery numbers.

#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

use crate::bindings::BOOL;
use crate::bindings::Hw::cVec3;
use crate::bindings::cModel::Entity::EntityHandle;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    EntityHandle_ShowDamageNumber, EntityHandle_ShowDamageNumberAtPosition,
    EntityHandle_ShowRecoveryNumber,
};
use crate::gameext::threads::CanTouchUi;

/// Which of the three number parts of its kind a floating number is drawn with.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u32)]
pub enum NumberStyle {
    /// The first part.
    #[default]
    First = 0,
    /// The second part.
    Second = 1,
    /// The third part.
    Third = 2,
}

impl EntityHandle {
    /// Shows `damage` HP as a floating number that follows this entity: at its lock-on point, plus `lockon_offset` meters for a `pl` object, or on bone id `bone` (`None` = bone 3) when it has no lock-on point; `critical` picks the critical parts; needs the Damage Values chip, normally shows only within 30 m, does nothing once the entity is gone, and steps the main RNG three times.
    #[allow(deprecated)]
    pub fn show_damage_number(
        mut self,
        _ui: &impl CanTouchUi,
        damage: i32,
        critical: bool,
        style: NumberStyle,
        bone: Option<u16>,
        mut lockon_offset: cVec3,
    ) {
        if self.get_entity().is_none() {
            return;
        }
        // SAFETY: the handle resolves; the callee takes the HUD lock and copies `lockon_offset`.
        unsafe {
            EntityHandle_ShowDamageNumber(
                &mut self,
                bone.map_or(-1, i32::from),
                &mut lockon_offset,
                damage,
                BOOL::from(critical),
                style as u32,
            )
        }
    }

    /// Shows `damage` HP as a floating number at the world position `pos`, following nothing; this entity only gives the scatter around `pos`, the choice of part and the 30 m test, under the conditions of [`Self::show_damage_number`].
    #[allow(deprecated)]
    pub fn show_damage_number_at(
        mut self,
        _ui: &impl CanTouchUi,
        mut pos: cVec3,
        damage: i32,
        critical: bool,
        style: NumberStyle,
    ) {
        if self.get_entity().is_none() {
            return;
        }
        // SAFETY: the handle resolves; the callee takes the HUD lock and copies `pos`.
        unsafe {
            EntityHandle_ShowDamageNumberAtPosition(
                &mut self,
                &mut pos,
                damage,
                BOOL::from(critical),
                style as u32,
            )
        }
    }

    /// Shows `+value` HP as a floating recovery number on this entity, placed and limited like [`Self::show_damage_number`]; on `em5000` the values add up and one number with the sum shows on every 20th call.
    #[allow(deprecated)]
    pub fn show_recovery_number(
        mut self,
        _ui: &impl CanTouchUi,
        value: i32,
        style: NumberStyle,
        bone: Option<u16>,
        mut lockon_offset: cVec3,
    ) {
        if self.get_entity().is_none() {
            return;
        }
        // SAFETY: the handle resolves, which the callee relies on; it takes the HUD lock and copies `lockon_offset`.
        unsafe {
            EntityHandle_ShowRecoveryNumber(
                &mut self,
                bone.map_or(-1, i32::from),
                &mut lockon_offset,
                value,
                style as u32,
            )
        }
    }
}
