use std::mem::size_of;

use nierbindings::abi::Abi;
use nierbindings::bindings::cModel::Behavior::EmBase::EmBase;
use nierbindings::bindings::cModel::Entity::EntityHandle;

/// Damage about to be applied to an enemy, handed to `set_on_enemy_damage`.
#[repr(C)]
#[non_exhaustive]
#[derive(Abi)]
pub struct EnemyDamageEvent {
    /// Byte size of this struct in the sender's ABI.
    pub size: u32,
    pub(crate) enemy: *const EmBase,
    /// Damage computed so far, before this callback's adjustment.
    pub damage: i32,
    /// Requested base damage before level scaling.
    pub base_damage: i32,
    /// Multiplier applied after this callback.
    pub damage_scale: f32,
    /// Entity that dealt the hit, or zero when unknown.
    pub attacker: EntityHandle,
    pub attack_source_type: i32,
    /// A `DmgWkDamageType` value, or `0` when no hit info was present.
    pub damage_type: u32,
    pub damage_flags: u32,
    pub hit_attr_flags: u32,
    /// See the `EnemyDamageEvent::*` constants.
    pub flags: u32,
}

impl EnemyDamageEvent {
    /// Hit metadata (`attacker`, `attack_source_type`, `damage_type`, flags) was present.
    pub const HAS_HIT: u32 = 1;
    /// The attack originated from a player character.
    pub const IS_PLAYER_ORIGIN: u32 = 2;

    #[doc(hidden)]
    #[allow(clippy::too_many_arguments)]
    pub const fn new(
        enemy: &EmBase,
        damage: i32,
        base_damage: i32,
        damage_scale: f32,
        attacker: EntityHandle,
        attack_source_type: i32,
        damage_type: u32,
        damage_flags: u32,
        hit_attr_flags: u32,
        flags: u32,
    ) -> Self {
        Self {
            size: size_of::<Self>() as u32,
            enemy: &raw const *enemy,
            damage,
            base_damage,
            damage_scale,
            attacker,
            attack_source_type,
            damage_type,
            damage_flags,
            hit_attr_flags,
            flags,
        }
    }

    /// The enemy taking damage.
    pub fn enemy(&self) -> &EmBase {
        // SAFETY: constructed from a live `&EmBase` and checked non-null and aligned at the trampoline boundary.
        unsafe { &*self.enemy }
    }
}
