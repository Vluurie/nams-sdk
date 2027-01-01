use std::ffi::c_void;
use std::ptr::from_mut;

use nams_sdk::InitOptions;
use nams_sdk::events::{ItemAcquireDecision, ShopTransactionDecision};

use super::NamsModuleCallbacks;
use crate::loader::with_callback;

pub(super) fn register(options: &mut InitOptions, cb: &NamsModuleCallbacks) {
    if cb.on_vawake_before.is_some() {
        options.set_on_vawake_before(|player| {
            let _ = with_callback(
                |c| c.on_vawake_before,
                |f| f(from_mut(player).cast::<c_void>()),
            );
        });
    }
    if cb.on_vawake_after.is_some() {
        options.set_on_vawake_after(|player| {
            let _ = with_callback(
                |c| c.on_vawake_after,
                |f| f(from_mut(player).cast::<c_void>()),
            );
        });
    }
    if cb.on_post_assemble_meshes.is_some() {
        options.set_on_post_assemble_meshes(|player, obj_id| {
            let _ = with_callback(
                |c| c.on_post_assemble_meshes,
                |f| f(from_mut(player).cast::<c_void>(), obj_id),
            );
        });
    }
    if cb.on_controlled_character_changed.is_some() {
        options.set_on_controlled_character_changed(|character_type| {
            let _ = with_callback(
                |c| c.on_controlled_character_changed,
                |f| f(u32::from(character_type)),
            );
        });
    }
    if cb.on_accessory_equipped.is_some() {
        options.set_on_accessory_equipped(|id| {
            let _ = with_callback(|c| c.on_accessory_equipped, |f| f(id));
        });
    }
    if cb.on_accessory_unequipped.is_some() {
        options.set_on_accessory_unequipped(|id| {
            let _ = with_callback(|c| c.on_accessory_unequipped, |f| f(id));
        });
    }
    if cb.on_weapon_equipped.is_some() {
        options.set_on_weapon_equipped(|id| {
            let _ = with_callback(|c| c.on_weapon_equipped, |f| f(id));
        });
    }
    if cb.on_weapon_unequipped.is_some() {
        options.set_on_weapon_unequipped(|id| {
            let _ = with_callback(|c| c.on_weapon_unequipped, |f| f(id));
        });
    }
    if cb.on_entity_spawned.is_some() {
        options.set_on_entity_spawned(|handle, obj_id| {
            let _ = with_callback(
                |c| c.on_entity_spawned,
                |f| f(handle.handle, u32::from(obj_id)),
            );
        });
    }
    if cb.on_before_terminate.is_some() {
        options.set_on_before_terminate(|obj| {
            with_callback(
                |c| c.on_before_terminate,
                |f| f(from_mut(obj).cast::<c_void>()),
            )
            .unwrap_or(false)
        });
    }
    if cb.on_item_used.is_some() {
        options.set_on_item_used(|item_id| {
            let _ = with_callback(|c| c.on_item_used, |f| f(u32::from(item_id)));
        });
    }
    if cb.on_item_drop_gotten.is_some() {
        options.set_on_item_drop_gotten(|obj, flags| {
            with_callback(
                |c| c.on_item_drop_gotten,
                |f| f(from_mut(obj).cast::<c_void>(), flags),
            )
            .unwrap_or(false)
        });
    }
    if cb.on_player_exp.is_some() {
        options.set_on_player_exp(|exp, is_quest_reward| {
            let _ = with_callback(|c| c.on_player_exp, |f| f(exp, is_quest_reward));
        });
    }
    if cb.on_enemy_hijacked.is_some() {
        options.set_on_enemy_hijacked(|enemy, handle, flags| {
            let _ = with_callback(
                |c| c.on_enemy_hijacked,
                |f| f(from_mut(enemy).cast::<c_void>(), handle.handle, flags),
            );
        });
    }
    if cb.on_control_hack_ended.is_some() {
        options.set_on_control_hack_ended(|player| {
            let _ = with_callback(
                |c| c.on_control_hack_ended,
                |f| f(from_mut(player).cast::<c_void>()),
            );
        });
    }
    if cb.on_hit_received.is_some() {
        options.set_on_hit_received(|event| {
            let _ = with_callback(|c| c.on_hit_received, |f| f(event));
        });
    }
    if cb.on_damage_dealt.is_some() {
        options.set_on_damage_dealt(|event| {
            let _ = with_callback(|c| c.on_damage_dealt, |f| f(event));
        });
    }
    if cb.on_death.is_some() {
        options.set_on_death(|event| {
            let _ = with_callback(|c| c.on_death, |f| f(event));
        });
    }
    if cb.on_enemy_damage.is_some() {
        options.set_on_enemy_damage(|event| {
            with_callback(|c| c.on_enemy_damage, |f| f(event)).unwrap_or(event.damage)
        });
    }
    if cb.on_player_damage.is_some() {
        options.set_on_player_damage(|event| {
            with_callback(|c| c.on_player_damage, |f| f(event)).unwrap_or(event.damage)
        });
    }
    if cb.on_footstep.is_some() {
        options.set_on_footstep(|_, event| {
            let _ = with_callback(|c| c.on_footstep, |f| f(event));
        });
    }
    if cb.on_animation_state.is_some() {
        options.set_on_animation_state(|_, player, event| {
            let _ = with_callback(
                |c| c.on_animation_state,
                |f| f(from_mut(player).cast::<c_void>(), event),
            );
        });
    }
    if cb.on_shop_transaction.is_some() {
        options.set_on_shop_transaction(|event| {
            let mut decision = ShopTransactionDecision::allow();
            let _ = with_callback(|c| c.on_shop_transaction, |f| f(event, &mut decision));
            decision.to_result()
        });
    }
    if cb.on_shop_can_transact.is_some() {
        options.set_on_shop_can_transact(|event| {
            with_callback(|c| c.on_shop_can_transact, |f| f(event))
                .unwrap_or_else(|| event.default_allowed())
        });
    }
    if cb.on_item_acquire.is_some() {
        options.set_on_item_acquire(|event| {
            let mut decision = ItemAcquireDecision::allow();
            let _ = with_callback(|c| c.on_item_acquire, |f| f(event, &mut decision));
            decision.to_result()
        });
    }
    if cb.on_money_change.is_some() {
        options.set_on_money_change(|event| {
            with_callback(|c| c.on_money_change, |f| f(event)).unwrap_or(event.delta)
        });
    }
    if cb.on_exp_modify.is_some() {
        options.set_on_exp_modify(|event| {
            with_callback(|c| c.on_exp_modify, |f| f(event)).unwrap_or(event.amount)
        });
    }
    if cb.on_can_damage.is_some() {
        options.set_on_can_damage(|event| {
            with_callback(|c| c.on_can_damage, |f| f(event)).unwrap_or(true)
        });
    }
}
