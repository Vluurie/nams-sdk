//! Riding machines.

#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

use crate::bindings::Hw::{ActEventManager, ActEventType};
use crate::bindings::app::Enums::eObj;
use crate::bindings::cModel::Behavior::BAB::Pl0000::Pl0000;
use crate::bindings::cModel::Behavior::Behavior;
use crate::bindings::cModel::Behavior::EmBase::EmBase;
use crate::bindings::cModel::Behavior::Obj::ObjFlags;
use crate::bindings::cModel::Entity::EntityHandle;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{Pl0000_CanStartRiding, Pl0000_StartRiding};
use crate::gameext::act_event::act_event_manager;

const OFFER_REACH_SQ: f32 = 20.25;
const BACK_REACH_SQ: f32 = 1.0;
// SAFETY: 14 is the act event type a machine queues to offer a ride; every value of the repr is a valid `ActEventType`.
const OFFER_RIDE: ActEventType = unsafe { ActEventType::from_repr(14) };

fn offers_ride(enemy: &EmBase, player: &Pl0000) -> bool {
    if !enemy.can_be_ridden() {
        return false;
    }
    let hijacked = enemy.is_hacked.get()
        && (!enemy.left_behind.get() || i32::from(enemy.state) >= 0xa9)
        && enemy.ride_cooldown <= 0.0
        && enemy.mounted_rider_handle.get_entity().is_none()
        && enemy.state != 0x83
        && enemy.is_alive()
        && enemy
            .buddy_owner_player_handle
            .get_behavior::<Behavior>()
            .is_some_and(|target| {
                let machine = enemy.model_transform_0x10.m_Matrix.translation();
                let target = target.model_transform_0x10.m_Matrix.translation();
                machine.squared_distance_to(&target) < OFFER_REACH_SQ
            });
    let stunned = enemy.state != 0x89
        && !enemy.obj_flags.contains(ObjFlags::BIT3)
        && enemy.stun_state_timer > 0.0
        && enemy.health > 0
        && enemy
            .model_transform_0x10
            .position
            .squared_distance_to(&player.model_transform_0x10.position)
            < OFFER_REACH_SQ;
    hijacked || stunned
}

impl EmBase {
    /// Whether this enemy is a machine a player can ride: the `em0060` kind, which `um4020` also spawns.
    pub fn can_be_ridden(&self) -> bool {
        self.eObjId == eObj::em0060
    }

    /// Whether a player rides this enemy.
    pub fn is_ridden(&self) -> bool {
        self.ridden.get()
    }

    /// The player riding this enemy; `None` when nobody rides it or the rider is gone.
    pub fn rider(&self) -> Option<&Pl0000> {
        if !self.ridden.get() {
            return None;
        }
        self.exCatch.target_handle.get_behavior::<Pl0000>()
    }

    /// Seconds of game time left before this machine offers a ride again after its rider got off; 0 once over.
    pub fn ride_cooldown_left(&self) -> f32 {
        self.ride_cooldown
    }
}

impl Pl0000 {
    /// Puts this player on the enemy `enemy` names as landing on a machine that offers a ride does: an `em0060` hijacked by a player (alive, cooldown over, nothing linked to it, within 4.5 m of its target) or stunned (alive, within 4.5 m of this player); this player the controlled one, not riding, free to interact, within 2.5 m of the machine and 1 m of its root bone, act events running; an enemy linked to the machine is killed; false and nothing happens otherwise; can step the main RNG.
    #[allow(deprecated)]
    pub fn ride_enemy(&mut self, enemy: EntityHandle) -> bool {
        let Some(enemy) = enemy.get_behavior::<EmBase>() else {
            return false;
        };
        if self.riding.get()
            || enemy.ridden.get()
            || !self.is_controlled_player()
            || !offers_ride(enemy, self)
            || ActEventManager::blocked()
            || !act_event_manager().considers(OFFER_RIDE)
        {
            return false;
        }
        let Some(back) = enemy.modelInfoExt.get_bone(0).map(|bone| bone.get_pos()) else {
            return false;
        };
        let mount = enemy.entity_info;
        if mount.is_null() {
            return false;
        }
        // SAFETY: `self` is a live player and `mount` the entity of the live `enemy`; the callee only reads both.
        if !unsafe { Pl0000_CanStartRiding(self, mount) }.get() {
            return false;
        }
        let player = self.model_transform_0x10.m_Matrix.translation();
        if back.squared_distance_to(&player) >= BACK_REACH_SQ {
            return false;
        }
        // SAFETY: `self` is live and exclusively borrowed, `mount` is the entity of a live enemy whose reference is not used past this point, and the checks above are the ones the machine's ride offer and its act event make before this call.
        unsafe { Pl0000_StartRiding(self, mount) };
        self.riding.get()
    }
}
