use std::ffi::{CStr, CString, c_char};
use std::mem::{MaybeUninit, size_of};
use std::ptr::null;
use std::sync::OnceLock;

use nierbindings::abi::Abi;
use nierbindings::bindings::FileRead::FileLoadEvent;
use nierbindings::bindings::Hw::GridLoaderSlot;
use nierbindings::bindings::UI::cPF::MainMenuData;
use nierbindings::bindings::cModel::Behavior::BAB::Pl0000::Pl0000;
use nierbindings::bindings::cModel::Behavior::EmBase::EmBase;
use nierbindings::bindings::cModel::Behavior::cObj;
use nierbindings::bindings::cModel::CharaterController::CharacterController;
use nierbindings::bindings::cModel::Entity::EntityHandle;
use nierbindings::bindings::hap::cRoomReadInfo;

use crate::events::{
    CameraTickConfig, CanDamageEvent, DamageEvent, DeathEvent, EnemyDamageEvent, ExpModifyEvent,
    FootstepEvent, HitEvent, ItemAcquireDecision, ItemAcquireEvent, MoneyChangeEvent,
    PlayerDamageEvent, PresentFrame, ShaderCreateEvent, ShopCanTransactEvent,
    ShopTransactionDecision, ShopTransactionEvent, WndprocEvent,
};
use crate::plugin::{InitOptions, try_registration};
use crate::services::host_services;

use super::trampolines::*;
use super::version::{RefusalDetail, SDK_CORE_VERSION, SDK_VERSION, refusal};

/// The table a plugin returns from `nams_plugin_entry`. Every callback is optional; see the
/// matching setter of [`InitOptions`] for when it runs.
#[repr(C)]
#[derive(Abi)]
pub struct PluginApi {
    pub size: u32,
    pub version: u32,
    /// [`SDK_VERSION`] of the plugin.
    pub sdk_version: u32,
    /// A [`refusal`] code; anything but `NONE` means the plugin did not start.
    pub refusal: u32,
    /// Binding ids NAMS could not resolve for this plugin.
    pub unresolved_bindings: u32,
    /// NUL-terminated plugin name, used for logs, the `--only` filter and the overlay folder.
    pub name: *const c_char,
    /// NUL-terminated `CARGO_PKG_VERSION` of the plugin.
    pub plugin_version: *const c_char,
    /// See [`InitOptions::set_max_thread_count`].
    pub max_thread_count: u8,
    /// See [`InitOptions::set_on_init`].
    pub on_init: Option<extern "C" fn()>,
    /// See [`InitOptions::set_on_heaps_ready`].
    pub on_heaps_ready: Option<extern "C" fn()>,
    /// See [`InitOptions::set_pre_update`]. Returns an [`crate::events::OnUpdateResult`] as `u32`.
    pub on_update: Option<extern "C" fn() -> u32>,
    /// See [`InitOptions::set_on_post_behavior_update`].
    pub on_post_behavior_update: Option<extern "C" fn()>,
    /// See [`InitOptions::set_on_post_scene_tick`].
    pub on_post_scene_tick: Option<extern "C" fn()>,
    /// See [`InitOptions::set_on_render_tick`].
    pub on_render_tick: Option<extern "C" fn()>,
    /// See [`InitOptions::set_on_camera_tick`]. Writes the result to the pointer.
    pub on_camera_tick: Option<extern "C" fn(*mut CameraTickConfig)>,
    /// See [`InitOptions::set_on_camera_tick_after`].
    pub on_camera_tick_after: Option<extern "C" fn()>,
    /// See [`InitOptions::set_on_vawake_before`].
    pub on_vawake_before: Option<extern "C" fn(*mut u8)>,
    /// See [`InitOptions::set_on_vawake_after`].
    pub on_vawake_after: Option<extern "C" fn(*mut u8)>,
    /// See [`InitOptions::set_on_accessory_equipped`].
    pub on_accessory_equipped: Option<extern "C" fn(u32)>,
    /// See [`InitOptions::set_on_accessory_unequipped`].
    pub on_accessory_unequipped: Option<extern "C" fn(u32)>,
    /// See [`InitOptions::set_on_weapon_equipped`].
    pub on_weapon_equipped: Option<extern "C" fn(i32)>,
    /// See [`InitOptions::set_on_weapon_unequipped`].
    pub on_weapon_unequipped: Option<extern "C" fn(i32)>,
    /// See [`InitOptions::set_on_post_assemble_meshes`].
    pub on_post_assemble_meshes: Option<extern "C" fn(*mut u8, i32)>,
    /// See [`InitOptions::set_on_message`].
    pub on_message: Option<extern "C" fn(*mut WndprocEvent)>,
    /// See [`InitOptions::set_on_scene_state_changed`]. Both states as `MainSceneState` values.
    pub on_scene_state_changed: Option<extern "C" fn(u32, u32)>,
    /// See [`InitOptions::set_on_loading_screen_tick`]. Returns `0` to keep the loading screen.
    pub on_loading_screen_tick: Option<extern "C" fn() -> u32>,
    /// See [`InitOptions::set_on_scene_cleanup`].
    pub on_scene_cleanup: Option<extern "C" fn()>,
    /// See [`InitOptions::set_on_before_behavior_pre_update`].
    pub on_before_behavior_pre_update: Option<extern "C" fn()>,
    /// See [`InitOptions::set_on_after_behavior_pre_update`].
    pub on_after_behavior_pre_update: Option<extern "C" fn()>,
    /// See [`InitOptions::set_on_after_behavior_post_update`].
    pub on_after_behavior_post_update: Option<extern "C" fn()>,
    /// See [`InitOptions::set_on_entity_spawned`]. The object id as an `eObj` value.
    pub on_entity_spawned: Option<extern "C" fn(EntityHandle, u32)>,
    /// See [`InitOptions::set_on_before_terminate`]. Returns `1` to keep the object.
    pub on_before_terminate: Option<extern "C" fn(*mut cObj) -> u32>,
    /// See [`InitOptions::set_on_controlled_character_changed`]. A `PlayerCharacterType` value.
    pub on_controlled_character_changed: Option<extern "C" fn(u32)>,
    /// See [`InitOptions::set_on_subphase_changed`].
    pub on_subphase_changed: Option<extern "C" fn(i32, u32)>,
    /// See [`InitOptions::set_on_mruby_script_loaded`].
    pub on_mruby_script_loaded: Option<extern "C" fn()>,
    /// See [`InitOptions::set_on_shutdown`].
    pub on_shutdown: Option<extern "C" fn()>,
    /// See [`InitOptions::set_on_swapchain_resize_pre`].
    pub on_swapchain_resize_pre: Option<extern "C" fn()>,
    /// See [`InitOptions::set_on_swapchain_resize_post`].
    pub on_swapchain_resize_post: Option<extern "C" fn()>,
    /// See [`InitOptions::set_on_vram_exhausted`].
    pub on_vram_exhausted: Option<extern "C" fn() -> u64>,
    /// See [`InitOptions::set_on_item_used`]. The item id as an `EItemId` value.
    pub on_item_used: Option<extern "C" fn(u32)>,
    /// See [`InitOptions::set_on_item_drop_gotten`]. Returns `1` when the handler took the drop.
    pub on_item_drop_gotten: Option<extern "C" fn(*mut cObj, u32) -> u32>,
    /// See [`InitOptions::set_on_player_exp`]. The second argument is `1` for a quest reward.
    pub on_player_exp: Option<extern "C" fn(i32, u32)>,
    /// See [`InitOptions::set_on_enemy_hijacked`].
    pub on_enemy_hijacked: Option<extern "C" fn(*mut EmBase, EntityHandle, i32)>,
    /// See [`InitOptions::set_on_control_hack_ended`].
    pub on_control_hack_ended: Option<extern "C" fn(*mut Pl0000)>,
    /// See [`InitOptions::set_on_background_music`]. The track as UTF-8 bytes and length;
    /// returns `0` to suppress it.
    pub on_background_music: Option<extern "C" fn(*const u8, usize, i32) -> u32>,
    /// See [`InitOptions::set_on_room_unload`].
    pub on_room_unload: Option<extern "C" fn(*mut cRoomReadInfo)>,
    /// See [`InitOptions::set_on_save_write`].
    pub on_save_write: Option<extern "C" fn(i32)>,
    /// See [`InitOptions::set_on_save_loaded`].
    pub on_save_loaded: Option<extern "C" fn(i32)>,
    /// See [`InitOptions::set_on_after_handle_buttons`].
    pub on_after_handle_buttons: Option<extern "C" fn(*mut CharacterController)>,
    /// See [`InitOptions::set_on_hit_received`].
    pub on_hit_received: Option<extern "C" fn(*const HitEvent)>,
    /// See [`InitOptions::set_on_damage_dealt`].
    pub on_damage_dealt: Option<extern "C" fn(*const DamageEvent)>,
    /// See [`InitOptions::set_on_death`].
    pub on_death: Option<extern "C" fn(*const DeathEvent)>,
    /// See [`InitOptions::set_on_frame`].
    pub on_frame: Option<extern "C" fn()>,
    /// See [`InitOptions::set_on_draw`].
    pub on_draw: Option<extern "C" fn()>,
    /// See [`InitOptions::set_on_audio`].
    pub on_audio: Option<extern "C" fn()>,
    /// See [`InitOptions::set_on_grid_loaded`].
    pub on_grid_loaded: Option<extern "C" fn(*mut GridLoaderSlot)>,
    /// See [`InitOptions::set_on_after_present_draw`].
    pub on_after_present_draw: Option<extern "C" fn(*const PresentFrame)>,
    /// See [`InitOptions::set_on_input`].
    pub on_input: Option<extern "C" fn()>,
    /// See [`InitOptions::set_on_character_input`]. Takes the character's handle, its
    /// [`crate::events::CharacterKind`] as `u32` and its input state; returns a
    /// [`crate::events::CharacterInputResult`] as `u32`.
    pub on_character_input:
        Option<extern "C" fn(EntityHandle, u32, *mut CharacterController) -> u32>,
    /// See [`InitOptions::set_on_enemy_damage`]. Takes the event and returns the damage the hit
    /// goes on with.
    pub on_enemy_damage: Option<extern "C" fn(*const EnemyDamageEvent) -> i32>,
    /// See [`InitOptions::set_on_title_menu_transition_out`].
    pub on_title_menu_transition_out: Option<extern "C" fn(*mut MainMenuData)>,
    /// See [`InitOptions::set_on_file_read_end`].
    pub on_file_read_end: Option<extern "C" fn(*const FileLoadEvent)>,
    /// See [`InitOptions::set_on_file_release`].
    pub on_file_release: Option<extern "C" fn(*const FileLoadEvent)>,
    /// See [`InitOptions::set_on_file_not_found`].
    pub on_file_not_found: Option<extern "C" fn(*const FileLoadEvent)>,
    /// See [`InitOptions::set_on_player_damage`]. Takes the event and returns the damage to apply.
    pub on_player_damage: Option<extern "C" fn(*const PlayerDamageEvent) -> i32>,
    /// See [`InitOptions::set_on_footstep`].
    pub on_footstep: Option<extern "C" fn(*const FootstepEvent)>,
    /// See [`InitOptions::set_on_shader_create`].
    pub on_shader_create: Option<extern "C" fn(*const ShaderCreateEvent)>,
    /// See [`InitOptions::set_on_shop_transaction`].
    pub on_shop_transaction:
        Option<extern "C" fn(*const ShopTransactionEvent, *mut ShopTransactionDecision)>,
    /// See [`InitOptions::set_on_shop_can_transact`].
    pub on_shop_can_transact: Option<extern "C" fn(*const ShopCanTransactEvent) -> u32>,
    /// See [`InitOptions::set_on_item_acquire`].
    pub on_item_acquire:
        Option<extern "C" fn(*const ItemAcquireEvent, *mut ItemAcquireDecision)>,
    /// See [`InitOptions::set_on_money_change`].
    pub on_money_change: Option<extern "C" fn(*const MoneyChangeEvent) -> i32>,
    /// See [`InitOptions::set_on_exp_modify`].
    pub on_exp_modify: Option<extern "C" fn(*const ExpModifyEvent) -> i32>,
    /// See [`InitOptions::set_on_can_damage`].
    pub on_can_damage: Option<extern "C" fn(*const CanDamageEvent) -> u32>,
    /// Optional structured mismatch detail when `refusal != refusal::NONE`; null for older plugins.
    pub refusal_detail: *const RefusalDetail,
}

unsafe impl Send for PluginApi {}
unsafe impl Sync for PluginApi {}

impl PluginApi {
    /// The plugin's `CARGO_PKG_VERSION`.
    pub fn plugin_version(&self) -> &str {
        if self.plugin_version.is_null() {
            return "";
        }
        unsafe { CStr::from_ptr(self.plugin_version) }
            .to_str()
            .unwrap_or("")
    }
}

static NAME: OnceLock<CString> = OnceLock::new();
static PLUGIN_VERSION: OnceLock<CString> = OnceLock::new();
static REFUSAL_DETAIL: OnceLock<RefusalDetail> = OnceLock::new();

fn plugin_name_cstr() -> &'static CString {
    NAME.get_or_init(|| {
        let name = try_registration().map_or("", |r| r.name);
        CString::new(name).unwrap_or_default()
    })
}

fn plugin_version_cstr() -> &'static CString {
    PLUGIN_VERSION.get_or_init(|| {
        let version = try_registration().map_or("", |r| r.version);
        CString::new(version).unwrap_or_default()
    })
}

pub(super) fn refused_plugin_api(
    code: u32,
    unresolved: usize,
    detail: Option<RefusalDetail>,
) -> PluginApi {
    // SAFETY: `PluginApi` consists solely of integers, raw pointers, and `Option<extern "C" fn>`.
    let mut api: PluginApi = unsafe { MaybeUninit::zeroed().assume_init() };
    api.size = size_of::<PluginApi>() as u32;
    api.version = SDK_CORE_VERSION;
    api.sdk_version = SDK_VERSION;
    api.refusal = code;
    api.unresolved_bindings = u32::try_from(unresolved).unwrap_or(u32::MAX);
    api.name = plugin_name_cstr().as_ptr();
    api.plugin_version = plugin_version_cstr().as_ptr();
    api.refusal_detail = detail
        .map(|d| &raw const *REFUSAL_DETAIL.get_or_init(|| d))
        .unwrap_or(null());
    api
}

pub(super) fn build_plugin_api(options: &InitOptions, unresolved: usize) -> PluginApi {
    if let Some(handler) = options.on_animation_state {
        host_services().player_states.on_animation_state(handler);
    }
    let name = plugin_name_cstr();
    let plugin_version = plugin_version_cstr();
    PluginApi {
        size: size_of::<PluginApi>() as u32,
        version: SDK_CORE_VERSION,
        refusal: refusal::NONE,
        name: name.as_ptr(),
        max_thread_count: options.max_thread_count,
        on_init: options.on_init.map(|_| on_init as extern "C" fn()),
        on_heaps_ready: options.on_heaps_ready.map(|_| on_heaps_ready as extern "C" fn()),
        on_update: Some(on_update),
        on_post_behavior_update: options
            .on_post_behavior_update
            .map(|_| on_post_behavior_update as extern "C" fn()),
        on_post_scene_tick: options
            .on_post_scene_tick
            .map(|_| on_post_scene_tick as extern "C" fn()),
        on_render_tick: Some(on_render_tick),
        on_camera_tick: options
            .on_camera_tick
            .map(|_| on_camera_tick as extern "C" fn(*mut CameraTickConfig)),
        on_camera_tick_after: options
            .on_camera_tick_after
            .map(|_| on_camera_tick_after as extern "C" fn()),
        on_vawake_before: (!options.on_vawake_before.is_empty())
            .then_some(on_vawake_before as extern "C" fn(*mut u8)),
        on_vawake_after: (!options.on_vawake_after.is_empty())
            .then_some(on_vawake_after as extern "C" fn(*mut u8)),
        on_accessory_equipped: options
            .on_accessory_equipped
            .map(|_| on_accessory_equipped as extern "C" fn(u32)),
        on_accessory_unequipped: options
            .on_accessory_unequipped
            .map(|_| on_accessory_unequipped as extern "C" fn(u32)),
        on_weapon_equipped: options
            .on_weapon_equipped
            .map(|_| on_weapon_equipped as extern "C" fn(i32)),
        on_weapon_unequipped: options
            .on_weapon_unequipped
            .map(|_| on_weapon_unequipped as extern "C" fn(i32)),
        on_post_assemble_meshes: options
            .on_post_assemble_meshes
            .map(|_| on_post_assemble_meshes as extern "C" fn(*mut u8, i32)),
        on_message: options
            .on_message
            .map(|_| on_message as extern "C" fn(*mut WndprocEvent)),
        sdk_version: SDK_VERSION,
        plugin_version: plugin_version.as_ptr(),
        unresolved_bindings: u32::try_from(unresolved).unwrap_or(u32::MAX),
        on_scene_state_changed: options
            .on_scene_state_changed
            .map(|_| on_scene_state_changed as extern "C" fn(u32, u32)),
        on_loading_screen_tick: options
            .on_loading_screen_tick
            .map(|_| on_loading_screen_tick as extern "C" fn() -> u32),
        on_scene_cleanup: options
            .on_scene_cleanup
            .map(|_| on_scene_cleanup as extern "C" fn()),
        on_before_behavior_pre_update: options
            .on_before_behavior_pre_update
            .map(|_| on_before_behavior_pre_update as extern "C" fn()),
        on_after_behavior_pre_update: options
            .on_after_behavior_pre_update
            .map(|_| on_after_behavior_pre_update as extern "C" fn()),
        on_after_behavior_post_update: options
            .on_after_behavior_post_update
            .map(|_| on_after_behavior_post_update as extern "C" fn()),
        on_entity_spawned: options
            .on_entity_spawned
            .map(|_| on_entity_spawned as extern "C" fn(EntityHandle, u32)),
        on_before_terminate: options
            .on_before_terminate
            .map(|_| on_before_terminate as extern "C" fn(*mut cObj) -> u32),
        on_controlled_character_changed: options
            .on_controlled_character_changed
            .map(|_| on_controlled_character_changed as extern "C" fn(u32)),
        on_subphase_changed: options
            .on_subphase_changed
            .map(|_| on_subphase_changed as extern "C" fn(i32, u32)),
        on_mruby_script_loaded: options
            .on_mruby_script_loaded
            .map(|_| on_mruby_script_loaded as extern "C" fn()),
        on_shutdown: options.on_shutdown.map(|_| on_shutdown as extern "C" fn()),
        on_swapchain_resize_pre: options
            .on_swapchain_resize_pre
            .map(|_| on_swapchain_resize_pre as extern "C" fn()),
        on_swapchain_resize_post: options
            .on_swapchain_resize_post
            .map(|_| on_swapchain_resize_post as extern "C" fn()),
        on_vram_exhausted: options
            .on_vram_exhausted
            .map(|_| on_vram_exhausted as extern "C" fn() -> u64),
        on_item_used: options
            .on_item_used
            .map(|_| on_item_used as extern "C" fn(u32)),
        on_item_drop_gotten: options
            .on_item_drop_gotten
            .map(|_| on_item_drop_gotten as extern "C" fn(*mut cObj, u32) -> u32),
        on_player_exp: options
            .on_player_exp
            .map(|_| on_player_exp as extern "C" fn(i32, u32)),
        on_enemy_hijacked: options
            .on_enemy_hijacked
            .map(|_| on_enemy_hijacked as extern "C" fn(*mut EmBase, EntityHandle, i32)),
        on_control_hack_ended: options
            .on_control_hack_ended
            .map(|_| on_control_hack_ended as extern "C" fn(*mut Pl0000)),
        on_background_music: options
            .on_background_music
            .map(|_| on_background_music as extern "C" fn(*const u8, usize, i32) -> u32),
        on_room_unload: options
            .on_room_unload
            .map(|_| on_room_unload as extern "C" fn(*mut cRoomReadInfo)),
        on_save_write: options
            .on_save_write
            .map(|_| on_save_write as extern "C" fn(i32)),
        on_save_loaded: options
            .on_save_loaded
            .map(|_| on_save_loaded as extern "C" fn(i32)),
        on_after_handle_buttons: options
            .on_after_handle_buttons
            .map(|_| on_after_handle_buttons as extern "C" fn(*mut CharacterController)),
        on_hit_received: options
            .on_hit_received
            .map(|_| on_hit_received as extern "C" fn(*const HitEvent)),
        on_damage_dealt: options
            .on_damage_dealt
            .map(|_| on_damage_dealt as extern "C" fn(*const DamageEvent)),
        on_death: options
            .on_death
            .map(|_| on_death as extern "C" fn(*const DeathEvent)),
        on_frame: options.on_frame.map(|_| on_frame as extern "C" fn()),
        on_draw: options.on_draw.map(|_| on_draw as extern "C" fn()),
        on_audio: options.on_audio.map(|_| on_audio as extern "C" fn()),
        on_grid_loaded: options
            .on_grid_loaded
            .map(|_| on_grid_loaded as extern "C" fn(*mut GridLoaderSlot)),
        on_after_present_draw: options
            .on_after_present_draw
            .map(|_| on_after_present_draw as extern "C" fn(*const PresentFrame)),
        on_input: options.on_input.map(|_| on_input as extern "C" fn()),
        on_character_input: options.on_character_input.map(|_| {
            on_character_input as extern "C" fn(EntityHandle, u32, *mut CharacterController) -> u32
        }),
        on_enemy_damage: options
            .on_enemy_damage
            .map(|_| on_enemy_damage as extern "C" fn(*const EnemyDamageEvent) -> i32),
        on_title_menu_transition_out: options
            .on_title_menu_transition_out
            .map(|_| on_title_menu_transition_out as extern "C" fn(*mut MainMenuData)),
        on_file_read_end: options
            .on_file_read_end
            .map(|_| on_file_read_end as extern "C" fn(*const FileLoadEvent)),
        on_file_release: options
            .on_file_release
            .map(|_| on_file_release as extern "C" fn(*const FileLoadEvent)),
        on_file_not_found: options
            .on_file_not_found
            .map(|_| on_file_not_found as extern "C" fn(*const FileLoadEvent)),
        on_player_damage: options
            .on_player_damage
            .map(|_| on_player_damage as extern "C" fn(*const PlayerDamageEvent) -> i32),
        on_footstep: options
            .on_footstep
            .map(|_| on_footstep as extern "C" fn(*const FootstepEvent)),
        on_shader_create: options
            .on_shader_create
            .map(|_| on_shader_create as extern "C" fn(*const ShaderCreateEvent)),
        on_shop_transaction: options.on_shop_transaction.map(|_| {
            on_shop_transaction
                as extern "C" fn(*const ShopTransactionEvent, *mut ShopTransactionDecision)
        }),
        on_shop_can_transact: options
            .on_shop_can_transact
            .map(|_| on_shop_can_transact as extern "C" fn(*const ShopCanTransactEvent) -> u32),
        on_item_acquire: options.on_item_acquire.map(|_| {
            on_item_acquire as extern "C" fn(*const ItemAcquireEvent, *mut ItemAcquireDecision)
        }),
        on_money_change: options
            .on_money_change
            .map(|_| on_money_change as extern "C" fn(*const MoneyChangeEvent) -> i32),
        on_exp_modify: options
            .on_exp_modify
            .map(|_| on_exp_modify as extern "C" fn(*const ExpModifyEvent) -> i32),
        on_can_damage: options
            .on_can_damage
            .map(|_| on_can_damage as extern "C" fn(*const CanDamageEvent) -> u32),
        refusal_detail: null(),
    }
}
