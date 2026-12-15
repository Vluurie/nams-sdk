//! C ABI callback trampolines; unhandled plugin panics exit via the plugin panic hook, while `catch_unwind` stops any unwind that reaches the FFI boundary.

use std::mem::{MaybeUninit, offset_of, size_of};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::ptr::{copy_nonoverlapping, read_unaligned};
use std::sync::OnceLock;

use nierbindings::bindings::FileRead::FileLoadEvent;
use nierbindings::bindings::UI::cPF::MainMenuData;
use nierbindings::bindings::cModel::Behavior::BAB::Pl0000::Pl0000;
use nierbindings::bindings::cModel::Behavior::EmBase::EmBase;
use nierbindings::bindings::cModel::CharaterController::CharacterController;
use nierbindings::bindings::cModel::Entity::EntityHandle;
use nierbindings::bindings::hap::cRoomReadInfo;
use nierbindings::gameext::threads::{Audio, Draw, Frame, PluginLoad, Scene, Update};

use crate::events::{
    CanDamageEvent, DamageEvent, DeathEvent, ExpModifyEvent, FileEvent, HitEvent,
    ItemAcquireDecision, ItemAcquireEvent, MoneyChangeEvent, ShopCanTransactEvent,
    ShopTransactionDecision, ShopTransactionEvent,
};
use crate::plugin::{InitOptions, plugin_startup};

mod frame;
mod gameplay;

pub use frame::write_camera_tick_config;
pub(super) use frame::{
    on_after_present_draw, on_camera_tick, on_message, on_render_tick, on_shader_create, on_update,
    on_vram_exhausted,
};
pub(super) use gameplay::{
    on_background_music, on_before_terminate, on_character_input, on_controlled_character_changed,
    on_enemy_damage, on_entity_spawned, on_footstep, on_grid_loaded, on_item_drop_gotten,
    on_item_used, on_loading_screen_tick, on_player_damage, on_player_exp, on_post_assemble_meshes,
    on_scene_state_changed, on_vawake_after, on_vawake_before,
};

#[doc(hidden)]
pub static PUBLISH_GAME_VALUES: OnceLock<fn()> = OnceLock::new();

fn options() -> &'static InitOptions {
    plugin_startup()
}

unsafe fn read_sized_event<T>(ptr: *const T, min_size: usize) -> Option<T> {
    if ptr.is_null() {
        return None;
    }
    // SAFETY: caller guarantees `ptr` points to a readable size-prefixed ABI struct.
    let reported = unsafe { read_unaligned(ptr.cast::<u32>()) } as usize;
    if reported < min_size {
        return None;
    }
    let mut copy = MaybeUninit::<T>::zeroed();
    let copy_len = reported.min(size_of::<T>());
    // SAFETY: `ptr` holds at least `reported >= copy_len` readable bytes; zeroed tail is valid for `T`.
    unsafe {
        copy_nonoverlapping(ptr.cast::<u8>(), copy.as_mut_ptr().cast::<u8>(), copy_len);
        Some(copy.assume_init())
    }
}

unsafe fn write_sized_output<T>(out: *mut T, value: T) {
    if out.is_null() {
        return;
    }
    // SAFETY: caller guarantees `out` points to a writable buffer prefixed with its `u32` capacity.
    let capacity = unsafe { read_unaligned(out.cast::<u32>()) } as usize;
    if capacity < size_of::<u32>() {
        return;
    }
    let copy_len = capacity.min(size_of::<T>());
    // SAFETY: `out` is writable for at least `copy_len` bytes and does not overlap local `value`.
    unsafe {
        copy_nonoverlapping((&raw const value).cast::<u8>(), out.cast::<u8>(), copy_len);
        out.cast::<u32>().write_unaligned(copy_len as u32);
    }
}

macro_rules! trampolines {
    (plain $( $name:ident ( $( $arg:ident : $ty:ty ),* ) );* $(;)?) => {
        $(
            pub(super) extern "C" fn $name( $( $arg : $ty ),* ) {
                let _ = catch_unwind(AssertUnwindSafe(|| {
                    if let Some(handler) = options().$name {
                        handler( $( $arg ),* );
                    }
                }));
            }
        )*
    };
    (token $( $name:ident => $token:ident );* $(;)?) => {
        $(
            pub(super) extern "C" fn $name() {
                let _ = catch_unwind(AssertUnwindSafe(|| {
                    if let Some(handler) = options().$name {
                        // SAFETY: the loader invokes this callback on the thread matching `$token`.
                        unsafe { $token::with(|token| handler(token)) };
                    }
                }));
            }
        )*
    };
    (sized_const_ref $( $name:ident ( $ptr:ident : *const $ty:ty ) );* $(;)?) => {
        $(
            pub(super) extern "C" fn $name($ptr: *const $ty) {
                let _ = catch_unwind(AssertUnwindSafe(|| {
                    // SAFETY: the loader passes a readable size-prefixed event or null.
                    if let (Some(handler), Some(val)) =
                        (options().$name, unsafe { read_sized_event($ptr, size_of::<u32>()) })
                    {
                        handler(&val);
                    }
                }));
            }
        )*
    };
    (mut_ref $( $name:ident ( $ptr:ident : *mut $ty:ty $(, $arg:ident : $arg_ty:ty )* ) );* $(;)?) => {
        $(
            pub(super) extern "C" fn $name($ptr: *mut $ty $(, $arg : $arg_ty )*) {
                let _ = catch_unwind(AssertUnwindSafe(|| {
                    if $ptr.is_null() || !$ptr.is_aligned() {
                        return;
                    }
                    // SAFETY: `$ptr` is non-null, aligned, and uniquely borrowed for this callback.
                    if let (Some(handler), Some(val)) = (options().$name, unsafe { $ptr.as_mut() }) {
                        handler(val $(, $arg )*);
                    }
                }));
            }
        )*
    };
    (file_event $( $name:ident );* $(;)?) => {
        $(
            pub(super) extern "C" fn $name(event: *const FileLoadEvent) {
                let _ = catch_unwind(AssertUnwindSafe(|| {
                    if event.is_null() || !event.is_aligned() {
                        return;
                    }
                    // SAFETY: `event` is non-null, aligned, and valid for this callback.
                    if let (Some(handler), Some(event)) =
                        (options().$name, unsafe { event.as_ref() })
                    {
                        // SAFETY: `event` holds valid borrowed path and payload fields for this call.
                        handler(&unsafe { FileEvent::new(event) });
                    }
                }));
            }
        )*
    };
    (sized_decision $( $name:ident ( $ev:ty, $min_field:ident : $min_ty:ty ) -> $dec:ty );* $(;)?) => {
        $(
            pub(super) extern "C" fn $name(event: *const $ev, out: *mut $dec) {
                let _ = catch_unwind(AssertUnwindSafe(|| {
                    let min_size = offset_of!($ev, $min_field) + size_of::<$min_ty>();
                    // SAFETY: host passes a valid size-prefixed event or null.
                    let Some(event) = (unsafe { read_sized_event(event, min_size) }) else {
                        return;
                    };
                    let decision = match options().$name {
                        Some(handler) => <$dec>::from_result(handler(&event)),
                        None => <$dec>::allow(),
                    };
                    // SAFETY: host passes a writable size-prefixed decision buffer or null.
                    unsafe { write_sized_output(out, decision) };
                }));
            }
        )*
    };
    (sized_bool $( $name:ident ( $ev:ty, $min_field:ident : $min_ty:ty, null => $null_ret:expr, | $ev_ident:ident | => $default:expr ) );* $(;)?) => {
        $(
            pub(super) extern "C" fn $name(event: *const $ev) -> u32 {
                let min_size = offset_of!($ev, $min_field) + size_of::<$min_ty>();
                // SAFETY: host passes a valid size-prefixed event or null.
                let Some($ev_ident) = (unsafe { read_sized_event(event, min_size) }) else {
                    return $null_ret;
                };
                let default = u32::from($default);
                catch_unwind(AssertUnwindSafe(|| match options().$name {
                    Some(handler) => u32::from(handler(&$ev_ident)),
                    None => default,
                }))
                .unwrap_or(default)
            }
        )*
    };
    (sized_i32 $( $name:ident ( $ev:ty, $min_field:ident : $min_ty:ty, | $ev_ident:ident | => $default:expr ) );* $(;)?) => {
        $(
            pub(super) extern "C" fn $name(event: *const $ev) -> i32 {
                let min_size = offset_of!($ev, $min_field) + size_of::<$min_ty>();
                // SAFETY: host passes a valid size-prefixed event or null.
                let Some($ev_ident) = (unsafe { read_sized_event(event, min_size) }) else {
                    return 0;
                };
                let default = $default;
                catch_unwind(AssertUnwindSafe(|| match options().$name {
                    Some(handler) => handler(&$ev_ident),
                    None => default,
                }))
                .unwrap_or(default)
            }
        )*
    };
}

trampolines! {
    plain
    on_heaps_ready();
    on_accessory_equipped(id: u32);
    on_accessory_unequipped(id: u32);
    on_weapon_equipped(id: i32);
    on_weapon_unequipped(id: i32);
    on_subphase_changed(phase_group: i32, crc: u32);
    on_mruby_script_loaded();
    on_shutdown();
    on_swapchain_resize_pre();
    on_swapchain_resize_post();
    on_save_write(slot: i32);
    on_save_loaded(slot: i32);
}

trampolines! {
    token
    on_init => PluginLoad;
    on_before_behavior_pre_update => Scene;
    on_after_behavior_pre_update => Scene;
    on_post_behavior_update => Scene;
    on_after_behavior_post_update => Scene;
    on_post_scene_tick => Scene;
    on_camera_tick_after => Scene;
    on_scene_cleanup => Scene;
    on_frame => Frame;
    on_draw => Draw;
    on_audio => Audio;
    on_input => Update;
}

trampolines! {
    sized_const_ref
    on_hit_received(event: *const HitEvent);
    on_damage_dealt(event: *const DamageEvent);
    on_death(event: *const DeathEvent);
}

trampolines! {
    mut_ref
    on_title_menu_transition_out(menu: *mut MainMenuData);
    on_enemy_hijacked(em: *mut EmBase, player: EntityHandle, hack_type: i32);
    on_control_hack_ended(pl: *mut Pl0000);
    on_room_unload(room: *mut cRoomReadInfo);
    on_after_handle_buttons(cc: *mut CharacterController);
}

trampolines! {
    file_event
    on_file_read_end;
    on_file_release;
    on_file_not_found;
}

trampolines! {
    sized_decision
    on_shop_transaction(ShopTransactionEvent, total_price: i32) -> ShopTransactionDecision;
    on_item_acquire(ItemAcquireEvent, quantity: i32) -> ItemAcquireDecision;
}

trampolines! {
    sized_bool
    on_shop_can_transact(ShopCanTransactEvent, default_allowed: u32, null => 0, |e| => e.default_allowed());
    on_can_damage(CanDamageEvent, damage: i32, null => 1, |_e| => true);
}

trampolines! {
    sized_i32
    on_money_change(MoneyChangeEvent, current_money: i32, |e| => e.delta);
    on_exp_modify(ExpModifyEvent, amount: i32, |e| => e.amount);
}
