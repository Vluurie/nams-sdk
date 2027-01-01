mod frame;
mod gameplay;
mod world;

use std::ffi::c_void;
use std::mem::size_of;

use nams_sdk::InitOptions;
use nams_sdk::events::{
    CameraTickConfig, CanDamageEvent, CharacterKind, DamageEvent, DeathEvent, EnemyDamageEvent,
    ExpModifyEvent, FootstepEvent, HitEvent, ItemAcquireDecision, ItemAcquireEvent,
    MoneyChangeEvent, PlayerDamageEvent, PresentFrame, ShaderCreateEvent, ShopCanTransactEvent,
    ShopTransactionDecision, ShopTransactionEvent, WndprocEvent,
};
use nams_sdk::services::AnimationStateEvent;

use crate::bridge::NamsFileEvent;
use crate::constants::NAMS_C_SDK_BRIDGE_VERSION;
use crate::loader::LoadedModule;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NamsModuleCallbacks {
    pub size: u32,
    pub bridge_version: u32,
    pub on_dll_main: Option<extern "C" fn()>,
    pub on_init: Option<extern "C" fn()>,
    pub on_heaps_ready: Option<extern "C" fn()>,
    pub on_shutdown: Option<extern "C" fn()>,
    pub on_update: Option<extern "C" fn() -> u32>,
    pub on_before_behavior_pre_update: Option<extern "C" fn()>,
    pub on_after_behavior_pre_update: Option<extern "C" fn()>,
    pub on_post_behavior_update: Option<extern "C" fn()>,
    pub on_after_behavior_post_update: Option<extern "C" fn()>,
    pub on_post_scene_tick: Option<extern "C" fn()>,
    pub on_render_tick: Option<extern "C" fn()>,
    pub on_after_present_draw: Option<extern "C" fn(frame: *const PresentFrame)>,
    pub on_frame: Option<extern "C" fn()>,
    pub on_draw: Option<extern "C" fn()>,
    pub on_audio: Option<extern "C" fn()>,
    pub on_camera_tick: Option<extern "C" fn(out_config: *mut CameraTickConfig) -> bool>,
    pub on_camera_tick_after: Option<extern "C" fn()>,
    pub on_swapchain_resize_pre: Option<extern "C" fn()>,
    pub on_swapchain_resize_post: Option<extern "C" fn()>,
    pub on_vram_exhausted: Option<extern "C" fn() -> u64>,
    pub on_shader_create: Option<extern "C" fn(event: *const ShaderCreateEvent)>,
    pub on_message: Option<extern "C" fn(event: *mut WndprocEvent)>,
    pub on_input: Option<extern "C" fn()>,
    pub on_character_input:
        Option<extern "C" fn(handle: u32, kind: CharacterKind, controller: *mut c_void) -> u32>,
    pub on_after_handle_buttons: Option<extern "C" fn(controller: *mut c_void)>,
    pub on_scene_state_changed: Option<extern "C" fn(prev_state: u32, new_state: u32)>,
    pub on_loading_screen_tick: Option<extern "C" fn() -> bool>,
    pub on_scene_cleanup: Option<extern "C" fn()>,
    pub on_subphase_changed: Option<extern "C" fn(phase_group: i32, subphase_crc: u32)>,
    pub on_grid_loaded: Option<extern "C" fn(grid_slot: *mut c_void)>,
    pub on_room_unload: Option<extern "C" fn(room_info: *mut c_void)>,
    pub on_file_read_end: Option<extern "C" fn(event: *const NamsFileEvent)>,
    pub on_file_release: Option<extern "C" fn(event: *const NamsFileEvent)>,
    pub on_file_not_found: Option<extern "C" fn(event: *const NamsFileEvent)>,
    pub on_mruby_script_loaded: Option<extern "C" fn()>,
    pub on_background_music:
        Option<extern "C" fn(name: *const u8, name_len: usize, flags: i32) -> bool>,
    pub on_title_menu_transition_out: Option<extern "C" fn(menu_data: *mut c_void)>,
    pub on_save_write: Option<extern "C" fn(slot: i32)>,
    pub on_save_loaded: Option<extern "C" fn(slot: i32)>,
    pub on_vawake_before: Option<extern "C" fn(player: *mut c_void)>,
    pub on_vawake_after: Option<extern "C" fn(player: *mut c_void)>,
    pub on_post_assemble_meshes: Option<extern "C" fn(player: *mut c_void, obj_id: i32)>,
    pub on_controlled_character_changed: Option<extern "C" fn(character_type: u32)>,
    pub on_accessory_equipped: Option<extern "C" fn(accessory_id: u32)>,
    pub on_accessory_unequipped: Option<extern "C" fn(accessory_id: u32)>,
    pub on_weapon_equipped: Option<extern "C" fn(weapon_id: i32)>,
    pub on_weapon_unequipped: Option<extern "C" fn(weapon_id: i32)>,
    pub on_entity_spawned: Option<extern "C" fn(handle: u32, obj_id: u32)>,
    pub on_before_terminate: Option<extern "C" fn(obj: *mut c_void) -> bool>,
    pub on_item_used: Option<extern "C" fn(item_id: u32)>,
    pub on_item_drop_gotten: Option<extern "C" fn(obj: *mut c_void, flags: u32) -> bool>,
    pub on_player_exp: Option<extern "C" fn(exp: i32, is_quest_reward: bool)>,
    pub on_enemy_hijacked: Option<extern "C" fn(enemy: *mut c_void, handle: u32, flags: i32)>,
    pub on_control_hack_ended: Option<extern "C" fn(player: *mut c_void)>,
    pub on_hit_received: Option<extern "C" fn(event: *const HitEvent)>,
    pub on_damage_dealt: Option<extern "C" fn(event: *const DamageEvent)>,
    pub on_death: Option<extern "C" fn(event: *const DeathEvent)>,
    pub on_enemy_damage: Option<extern "C" fn(event: *const EnemyDamageEvent) -> i32>,
    pub on_player_damage: Option<extern "C" fn(event: *const PlayerDamageEvent) -> i32>,
    pub on_footstep: Option<extern "C" fn(event: *const FootstepEvent)>,
    pub on_animation_state:
        Option<extern "C" fn(player: *mut c_void, event: *const AnimationStateEvent)>,
    pub on_shop_transaction: Option<
        extern "C" fn(event: *const ShopTransactionEvent, decision: *mut ShopTransactionDecision),
    >,
    pub on_shop_can_transact: Option<extern "C" fn(event: *const ShopCanTransactEvent) -> bool>,
    pub on_item_acquire:
        Option<extern "C" fn(event: *const ItemAcquireEvent, decision: *mut ItemAcquireDecision)>,
    pub on_money_change: Option<extern "C" fn(event: *const MoneyChangeEvent) -> i32>,
    pub on_exp_modify: Option<extern "C" fn(event: *const ExpModifyEvent) -> i32>,
    pub on_can_damage: Option<extern "C" fn(event: *const CanDamageEvent) -> bool>,
}

impl NamsModuleCallbacks {
    pub(crate) const fn empty() -> Self {
        Self {
            size: size_of::<Self>() as u32,
            bridge_version: NAMS_C_SDK_BRIDGE_VERSION,
            on_dll_main: None,
            on_init: None,
            on_heaps_ready: None,
            on_shutdown: None,
            on_update: None,
            on_before_behavior_pre_update: None,
            on_after_behavior_pre_update: None,
            on_post_behavior_update: None,
            on_after_behavior_post_update: None,
            on_post_scene_tick: None,
            on_render_tick: None,
            on_after_present_draw: None,
            on_frame: None,
            on_draw: None,
            on_audio: None,
            on_camera_tick: None,
            on_camera_tick_after: None,
            on_swapchain_resize_pre: None,
            on_swapchain_resize_post: None,
            on_vram_exhausted: None,
            on_shader_create: None,
            on_message: None,
            on_input: None,
            on_character_input: None,
            on_after_handle_buttons: None,
            on_scene_state_changed: None,
            on_loading_screen_tick: None,
            on_scene_cleanup: None,
            on_subphase_changed: None,
            on_grid_loaded: None,
            on_room_unload: None,
            on_file_read_end: None,
            on_file_release: None,
            on_file_not_found: None,
            on_mruby_script_loaded: None,
            on_background_music: None,
            on_title_menu_transition_out: None,
            on_save_write: None,
            on_save_loaded: None,
            on_vawake_before: None,
            on_vawake_after: None,
            on_post_assemble_meshes: None,
            on_controlled_character_changed: None,
            on_accessory_equipped: None,
            on_accessory_unequipped: None,
            on_weapon_equipped: None,
            on_weapon_unequipped: None,
            on_entity_spawned: None,
            on_before_terminate: None,
            on_item_used: None,
            on_item_drop_gotten: None,
            on_player_exp: None,
            on_enemy_hijacked: None,
            on_control_hack_ended: None,
            on_hit_received: None,
            on_damage_dealt: None,
            on_death: None,
            on_enemy_damage: None,
            on_player_damage: None,
            on_footstep: None,
            on_animation_state: None,
            on_shop_transaction: None,
            on_shop_can_transact: None,
            on_item_acquire: None,
            on_money_change: None,
            on_exp_modify: None,
            on_can_damage: None,
        }
    }
}

pub(crate) fn any_callback(
    modules: &[LoadedModule],
    pred: impl Fn(&NamsModuleCallbacks) -> bool,
) -> bool {
    modules.iter().any(|m| pred(&m.callbacks))
}

pub(crate) fn register_callbacks(options: &mut InitOptions, modules: &[LoadedModule]) {
    frame::register(options, modules);
    world::register(options, modules);
    gameplay::register(options, modules);
}
