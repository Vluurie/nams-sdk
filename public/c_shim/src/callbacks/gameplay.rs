use std::ffi::c_void;
use std::ptr::{from_mut, read};

use nams_sdk::InitOptions;
use nams_sdk::events::{
    ItemAcquireDecision, ItemAcquireResult, ShopTransactionDecision, ShopTransactionResult,
};

use super::any_callback;
use crate::loader::{LoadedModule, fold_callbacks, for_each_callback, try_find_callback};

pub(super) fn register(options: &mut InitOptions, modules: &[LoadedModule]) {
    if any_callback(modules, |c| c.on_vawake_before.is_some()) {
        options.set_on_vawake_before(|player| {
            let ptr = from_mut(player).cast::<c_void>();
            for_each_callback(|c| c.on_vawake_before, |f| f(ptr));
        });
    }
    if any_callback(modules, |c| c.on_vawake_after.is_some()) {
        options.set_on_vawake_after(|player| {
            let ptr = from_mut(player).cast::<c_void>();
            for_each_callback(|c| c.on_vawake_after, |f| f(ptr));
        });
    }
    if any_callback(modules, |c| c.on_post_assemble_meshes.is_some()) {
        options.set_on_post_assemble_meshes(|player, obj_id| {
            let ptr = from_mut(player).cast::<c_void>();
            for_each_callback(|c| c.on_post_assemble_meshes, |f| f(ptr, obj_id));
        });
    }
    if any_callback(modules, |c| c.on_controlled_character_changed.is_some()) {
        options.set_on_controlled_character_changed(|character_type| {
            for_each_callback(
                |c| c.on_controlled_character_changed,
                |f| f(u32::from(character_type)),
            );
        });
    }
    if any_callback(modules, |c| c.on_accessory_equipped.is_some()) {
        options.set_on_accessory_equipped(|id| {
            for_each_callback(|c| c.on_accessory_equipped, |f| f(id));
        });
    }
    if any_callback(modules, |c| c.on_accessory_unequipped.is_some()) {
        options.set_on_accessory_unequipped(|id| {
            for_each_callback(|c| c.on_accessory_unequipped, |f| f(id));
        });
    }
    if any_callback(modules, |c| c.on_weapon_equipped.is_some()) {
        options.set_on_weapon_equipped(|id| {
            for_each_callback(|c| c.on_weapon_equipped, |f| f(id));
        });
    }
    if any_callback(modules, |c| c.on_weapon_unequipped.is_some()) {
        options.set_on_weapon_unequipped(|id| {
            for_each_callback(|c| c.on_weapon_unequipped, |f| f(id));
        });
    }
    if any_callback(modules, |c| c.on_entity_spawned.is_some()) {
        options.set_on_entity_spawned(|handle, obj_id| {
            for_each_callback(
                |c| c.on_entity_spawned,
                |f| f(handle.handle, u32::from(obj_id)),
            );
        });
    }
    if any_callback(modules, |c| c.on_before_terminate.is_some()) {
        options.set_on_before_terminate(|obj| {
            let ptr = from_mut(obj).cast::<c_void>();
            try_find_callback(|c| c.on_before_terminate, |f| f(ptr).then_some(())).is_some()
        });
    }
    if any_callback(modules, |c| c.on_item_used.is_some()) {
        options.set_on_item_used(|item_id| {
            for_each_callback(|c| c.on_item_used, |f| f(u32::from(item_id)));
        });
    }
    if any_callback(modules, |c| c.on_item_drop_gotten.is_some()) {
        options.set_on_item_drop_gotten(|obj, flags| {
            let ptr = from_mut(obj).cast::<c_void>();
            try_find_callback(|c| c.on_item_drop_gotten, |f| f(ptr, flags).then_some(())).is_some()
        });
    }
    if any_callback(modules, |c| c.on_player_exp.is_some()) {
        options.set_on_player_exp(|exp, is_quest_reward| {
            for_each_callback(|c| c.on_player_exp, |f| f(exp, is_quest_reward));
        });
    }
    if any_callback(modules, |c| c.on_enemy_hijacked.is_some()) {
        options.set_on_enemy_hijacked(|enemy, handle, flags| {
            let ptr = from_mut(enemy).cast::<c_void>();
            for_each_callback(|c| c.on_enemy_hijacked, |f| f(ptr, handle.handle, flags));
        });
    }
    if any_callback(modules, |c| c.on_control_hack_ended.is_some()) {
        options.set_on_control_hack_ended(|player| {
            let ptr = from_mut(player).cast::<c_void>();
            for_each_callback(|c| c.on_control_hack_ended, |f| f(ptr));
        });
    }
    if any_callback(modules, |c| c.on_hit_received.is_some()) {
        options.set_on_hit_received(|event| {
            for_each_callback(|c| c.on_hit_received, |f| f(event));
        });
    }
    if any_callback(modules, |c| c.on_damage_dealt.is_some()) {
        options.set_on_damage_dealt(|event| {
            for_each_callback(|c| c.on_damage_dealt, |f| f(event));
        });
    }
    if any_callback(modules, |c| c.on_death.is_some()) {
        options.set_on_death(|event| {
            for_each_callback(|c| c.on_death, |f| f(event));
        });
    }
    if any_callback(modules, |c| c.on_enemy_damage.is_some()) {
        options.set_on_enemy_damage(|event| {
            // SAFETY: `EnemyDamageEvent` is a `#[repr(C)]` POD wire payload with no `Drop`.
            let mut chained = unsafe { read(event) };
            fold_callbacks(event.damage, |c| c.on_enemy_damage, |_, f| {
                let next = f(&chained);
                chained.damage = next;
                next
            })
        });
    }
    if any_callback(modules, |c| c.on_player_damage.is_some()) {
        options.set_on_player_damage(|event| {
            // SAFETY: `PlayerDamageEvent` is a `#[repr(C)]` POD wire payload with no `Drop`.
            let mut chained = unsafe { read(event) };
            fold_callbacks(event.damage, |c| c.on_player_damage, |_, f| {
                let next = f(&chained);
                chained.damage = next;
                next
            })
        });
    }
    if any_callback(modules, |c| c.on_footstep.is_some()) {
        options.set_on_footstep(|_, event| {
            for_each_callback(|c| c.on_footstep, |f| f(event));
        });
    }
    if any_callback(modules, |c| c.on_animation_state.is_some()) {
        options.set_on_animation_state(|_, player, event| {
            let ptr = from_mut(player).cast::<c_void>();
            for_each_callback(|c| c.on_animation_state, |f| f(ptr, event));
        });
    }
    if any_callback(modules, |c| c.on_shop_transaction.is_some()) {
        options.set_on_shop_transaction(|event| {
            try_find_callback(
                |c| c.on_shop_transaction,
                |f| {
                    let mut decision = ShopTransactionDecision::allow();
                    f(event, &mut decision);
                    let result = decision.to_result();
                    (!matches!(result, ShopTransactionResult::Allow)).then_some(result)
                },
            )
            .unwrap_or(ShopTransactionResult::Allow)
        });
    }
    if any_callback(modules, |c| c.on_shop_can_transact.is_some()) {
        options.set_on_shop_can_transact(|event| {
            let mut chained = *event;
            fold_callbacks(
                event.default_allowed(),
                |c| c.on_shop_can_transact,
                |acc, f| {
                    chained.set_default_allowed(acc);
                    f(&chained)
                },
            )
        });
    }
    if any_callback(modules, |c| c.on_item_acquire.is_some()) {
        options.set_on_item_acquire(|event| {
            try_find_callback(
                |c| c.on_item_acquire,
                |f| {
                    let mut decision = ItemAcquireDecision::allow();
                    f(event, &mut decision);
                    let result = decision.to_result();
                    (!matches!(result, ItemAcquireResult::Allow)).then_some(result)
                },
            )
            .unwrap_or(ItemAcquireResult::Allow)
        });
    }
    if any_callback(modules, |c| c.on_money_change.is_some()) {
        options.set_on_money_change(|event| {
            let mut chained = *event;
            fold_callbacks(event.delta, |c| c.on_money_change, |_, f| {
                let next = f(&chained);
                chained.delta = next;
                next
            })
        });
    }
    if any_callback(modules, |c| c.on_exp_modify.is_some()) {
        options.set_on_exp_modify(|event| {
            let mut chained = *event;
            fold_callbacks(event.amount, |c| c.on_exp_modify, |_, f| {
                let next = f(&chained);
                chained.amount = next;
                next
            })
        });
    }
    if any_callback(modules, |c| c.on_can_damage.is_some()) {
        options.set_on_can_damage(|event| {
            try_find_callback(|c| c.on_can_damage, |f| (!f(event)).then_some(())).is_none()
        });
    }
}
