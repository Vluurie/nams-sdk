use std::mem::size_of;

use nierbindings::abi::Abi;
use nierbindings::bindings::cModel::Behavior::BAB::Pl0000::Pl0000;
use nierbindings::bindings::cModel::Entity::EntityHandle;

/// Damage about to be applied to a player (`Pl0000`), handed to `set_on_player_damage`.
#[repr(C)]
#[non_exhaustive]
#[derive(Abi)]
pub struct PlayerDamageEvent {
    /// Byte size of this struct in the sender's ABI.
    pub size: u32,
    pub(crate) player: *const Pl0000,
    /// Damage computed so far, before this callback's adjustment. Return `0` to negate the hit.
    pub damage: i32,
    /// Requested damage before plugin adjustments.
    pub base_damage: i32,
    /// Damage scale multiplier passed to `Pl0000::vApplyDamage`.
    pub damage_scale: f32,
    /// Entity that dealt the hit, or zero when unknown.
    pub attacker: EntityHandle,
    /// Damage kind argument passed to `Pl0000::vApplyDamage`.
    pub damage_kind: i32,
    /// Extra flags argument passed to `Pl0000::vApplyDamage`.
    pub extra_flags: i32,
}

impl PlayerDamageEvent {
    #[doc(hidden)]
    #[allow(clippy::too_many_arguments)]
    pub const fn new(
        player: &Pl0000,
        damage: i32,
        base_damage: i32,
        damage_scale: f32,
        attacker: EntityHandle,
        damage_kind: i32,
        extra_flags: i32,
    ) -> Self {
        Self {
            size: size_of::<Self>() as u32,
            player: &raw const *player,
            damage,
            base_damage,
            damage_scale,
            attacker,
            damage_kind,
            extra_flags,
        }
    }

    /// The player taking damage.
    pub fn player(&self) -> &Pl0000 {
        // SAFETY: constructed from a live `&Pl0000` and checked non-null and aligned at the trampoline boundary.
        unsafe { &*self.player }
    }
}
