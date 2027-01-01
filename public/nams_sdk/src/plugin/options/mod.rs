mod frame;
mod gameplay;
mod world;

use nierbindings::bindings::Fw::MainSceneState;
use nierbindings::bindings::Hw::GridLoaderSlot;
use nierbindings::bindings::Hw::SaveData::PlayerCharacterType;
use nierbindings::bindings::UI::cPF::MainMenuData;
use nierbindings::bindings::app::Enums::eObj;
use nierbindings::bindings::cModel::Behavior::BAB::EItemId;
use nierbindings::bindings::cModel::Behavior::BAB::Pl0000::Pl0000;
use nierbindings::bindings::cModel::Behavior::EmBase::EmBase;
use nierbindings::bindings::cModel::Behavior::cObj;
use nierbindings::bindings::cModel::CharaterController::CharacterController;
use nierbindings::bindings::cModel::Entity::EntityHandle;
use nierbindings::bindings::hap::cRoomReadInfo;
use nierbindings::gameext::threads::{
    Audio, Draw, Frame, Loader, PluginLoad, Present, Scene, Update,
};

use crate::events::{
    BackBufferView, CameraTickConfig, CanDamageEvent, CharacterInput, CharacterInputResult,
    DamageEvent, DeathEvent, EnemyDamageEvent, ExpModifyEvent, FileEvent, FootstepEvent, HitEvent,
    ItemAcquireEvent, ItemAcquireResult, MoneyChangeEvent, OnUpdateResult, PlayerDamageEvent,
    ShaderCreate, ShopCanTransactEvent, ShopTransactionEvent, ShopTransactionResult, WndprocEvent,
};
use crate::services::AnimationStateFn;

/// Callbacks registered through [`plugin_config!`](crate::plugin_config).
///
/// Each setter states its execution context; see `nierbindings::gameext::threads` for token rules.
/// Callbacks without a token must not construct one or touch scene-only state directly; schedule
/// scene work via [`TaskApi::add_task`](crate::services::TaskApi::add_task). The handlers of
/// [`set_on_dll_main`](Self::set_on_dll_main) and [`set_on_init`](Self::set_on_init) run on the
/// main loop thread while NAMS loads the plugin, before any other callback.
///
/// ```ignore
/// use nams_sdk::{OnUpdateResult, plugin_config};
/// use nierbindings::gameext::threads::{PluginLoad, Scene};
///
/// plugin_config!("my_plugin", |options| {
///     options.set_on_init(init);
///     options.set_pre_update(update);
///     options.set_on_weapon_equipped(weapon_equipped);
/// });
///
/// fn init(_load: &mut PluginLoad) {}
///
/// fn update(scene: &mut Scene) -> OnUpdateResult {
///     OnUpdateResult::Normal
/// }
///
/// fn weapon_equipped(weapon_id: i32) {}
/// ```
pub struct InitOptions {
    pub(crate) name: String,
    pub(crate) max_thread_count: u8,
    pub(crate) on_dll_main: Option<fn()>,
    pub(crate) on_init: Option<fn(&mut PluginLoad)>,
    pub(crate) on_heaps_ready: Option<fn()>,
    pub(crate) on_update: Option<fn(&mut Scene) -> OnUpdateResult>,
    pub(crate) on_post_behavior_update: Option<fn(&mut Scene)>,
    pub(crate) on_post_scene_tick: Option<fn(&mut Scene)>,
    pub(crate) on_render_tick: Option<fn(&Present)>,
    pub(crate) on_camera_tick: Option<fn() -> Option<CameraTickConfig>>,
    pub(crate) on_camera_tick_after: Option<fn(&mut Scene)>,
    pub(crate) on_vawake_before: Vec<fn(&mut Pl0000)>,
    pub(crate) on_vawake_after: Vec<fn(&mut Pl0000)>,
    pub(crate) on_accessory_equipped: Option<fn(u32)>,
    pub(crate) on_accessory_unequipped: Option<fn(u32)>,
    pub(crate) on_weapon_equipped: Option<fn(i32)>,
    pub(crate) on_weapon_unequipped: Option<fn(i32)>,
    pub(crate) on_post_assemble_meshes: Option<fn(&mut Pl0000, i32)>,
    pub(crate) on_message: Option<fn(&mut WndprocEvent)>,
    pub(crate) on_scene_state_changed: Option<fn(MainSceneState, MainSceneState)>,
    pub(crate) on_loading_screen_tick: Option<fn() -> bool>,
    pub(crate) on_scene_cleanup: Option<fn(&mut Scene)>,
    pub(crate) on_before_behavior_pre_update: Option<fn(&mut Scene)>,
    pub(crate) on_after_behavior_pre_update: Option<fn(&mut Scene)>,
    pub(crate) on_after_behavior_post_update: Option<fn(&mut Scene)>,
    pub(crate) on_entity_spawned: Option<fn(EntityHandle, eObj)>,
    pub(crate) on_before_terminate: Option<fn(&mut cObj) -> bool>,
    pub(crate) on_controlled_character_changed: Option<fn(PlayerCharacterType)>,
    pub(crate) on_subphase_changed: Option<fn(i32, u32)>,
    pub(crate) on_mruby_script_loaded: Option<fn()>,
    pub(crate) on_shutdown: Option<fn()>,
    pub(crate) on_swapchain_resize_pre: Option<fn()>,
    pub(crate) on_swapchain_resize_post: Option<fn()>,
    pub(crate) on_vram_exhausted: Option<fn() -> u64>,
    pub(crate) on_item_used: Option<fn(EItemId)>,
    pub(crate) on_item_drop_gotten: Option<fn(&mut cObj, u32) -> bool>,
    pub(crate) on_player_exp: Option<fn(i32, bool)>,
    pub(crate) on_enemy_hijacked: Option<fn(&mut EmBase, EntityHandle, i32)>,
    pub(crate) on_enemy_damage: Option<fn(&EnemyDamageEvent) -> i32>,
    pub(crate) on_player_damage: Option<fn(&PlayerDamageEvent) -> i32>,
    pub(crate) on_title_menu_transition_out: Option<fn(&mut MainMenuData)>,
    pub(crate) on_control_hack_ended: Option<fn(&mut Pl0000)>,
    pub(crate) on_background_music: Option<fn(&str, i32) -> bool>,
    pub(crate) on_room_unload: Option<fn(&mut cRoomReadInfo)>,
    pub(crate) on_file_read_end: Option<fn(&FileEvent)>,
    pub(crate) on_file_release: Option<fn(&FileEvent)>,
    pub(crate) on_file_not_found: Option<fn(&FileEvent)>,
    pub(crate) on_save_write: Option<fn(i32)>,
    pub(crate) on_save_loaded: Option<fn(i32)>,
    pub(crate) on_after_handle_buttons: Option<fn(&mut CharacterController)>,
    pub(crate) on_hit_received: Option<fn(&HitEvent)>,
    pub(crate) on_damage_dealt: Option<fn(&DamageEvent)>,
    pub(crate) on_death: Option<fn(&DeathEvent)>,
    pub(crate) on_footstep: Option<fn(&mut Scene, &FootstepEvent)>,
    pub(crate) on_frame: Option<fn(&Frame)>,
    pub(crate) on_draw: Option<fn(&Draw)>,
    pub(crate) on_audio: Option<fn(&Audio)>,
    pub(crate) on_grid_loaded: Option<fn(&Loader, &mut GridLoaderSlot)>,
    pub(crate) on_after_present_draw: Option<fn(&Present, &BackBufferView)>,
    pub(crate) on_input: Option<fn(&mut Update)>,
    pub(crate) on_character_input: Option<fn(&mut CharacterInput) -> CharacterInputResult>,
    pub(crate) on_shader_create: Option<fn(&mut ShaderCreate)>,
    pub(crate) on_animation_state: Option<AnimationStateFn>,
    pub(crate) on_shop_transaction: Option<fn(&ShopTransactionEvent) -> ShopTransactionResult>,
    pub(crate) on_shop_can_transact: Option<fn(&ShopCanTransactEvent) -> bool>,
    pub(crate) on_item_acquire: Option<fn(&ItemAcquireEvent) -> ItemAcquireResult>,
    pub(crate) on_money_change: Option<fn(&MoneyChangeEvent) -> i32>,
    pub(crate) on_exp_modify: Option<fn(&ExpModifyEvent) -> i32>,
    pub(crate) on_can_damage: Option<fn(&CanDamageEvent) -> bool>,
}

impl InitOptions {
    /// The number of job threads when no plugin calls
    /// [`set_max_thread_count`](Self::set_max_thread_count).
    /// cbindgen:ignore
    pub const DEFAULT_MAX_THREAD_COUNT: u8 = 6;

    /// The plugin's name as given to [`plugin_config!`](crate::plugin_config).
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Lowers the number of job threads the entity update runs on. The value must be below
    /// [`DEFAULT_MAX_THREAD_COUNT`](Self::DEFAULT_MAX_THREAD_COUNT). When several plugins set
    /// it, NAMS uses the smallest value.
    pub fn set_max_thread_count(&mut self, max_thread_count: u8) {
        self.max_thread_count = max_thread_count;
    }

    /// Runs once on the main loop thread while NAMS loads the plugin, right after the
    /// [`plugin_config!`](crate::plugin_config) callback and before the handler of
    /// [`set_on_init`](Self::set_on_init).
    pub fn set_on_dll_main(&mut self, handler: fn()) {
        self.on_dll_main = Some(handler);
    }

    /// Runs once on the main loop thread right after NAMS loaded the plugin, after
    /// [`set_on_dll_main`](Self::set_on_dll_main) and before the heaps exist, with `&mut PluginLoad`.
    /// Code that allocates on a heap belongs in [`set_on_heaps_ready`](Self::set_on_heaps_ready).
    pub fn set_on_init(&mut self, handler: fn(&mut PluginLoad)) {
        self.on_init = Some(handler);
    }

    /// Runs once on the main loop thread right after all heaps are created, after
    /// [`set_on_init`](Self::set_on_init). The earliest point where heap allocations such as
    /// `cHeapInfo::alloc` are allowed.
    pub fn set_on_heaps_ready(&mut self, handler: fn()) {
        self.on_heaps_ready = Some(handler);
    }

    /// Runs once on the main loop thread on closing, before built-in cleanup. Flush files and stop
    /// any background threads here. A panic in plugin code ends the process without it.
    pub fn set_on_shutdown(&mut self, handler: fn()) {
        self.on_shutdown = Some(handler);
    }
}

impl Default for InitOptions {
    fn default() -> Self {
        Self {
            name: String::new(),
            max_thread_count: Self::DEFAULT_MAX_THREAD_COUNT,
            on_dll_main: None,
            on_init: None,
            on_heaps_ready: None,
            on_update: None,
            on_post_behavior_update: None,
            on_post_scene_tick: None,
            on_render_tick: None,
            on_camera_tick: None,
            on_camera_tick_after: None,
            on_vawake_before: Vec::new(),
            on_vawake_after: Vec::new(),
            on_accessory_equipped: None,
            on_accessory_unequipped: None,
            on_weapon_equipped: None,
            on_weapon_unequipped: None,
            on_post_assemble_meshes: None,
            on_message: None,
            on_scene_state_changed: None,
            on_loading_screen_tick: None,
            on_scene_cleanup: None,
            on_before_behavior_pre_update: None,
            on_after_behavior_pre_update: None,
            on_after_behavior_post_update: None,
            on_entity_spawned: None,
            on_before_terminate: None,
            on_controlled_character_changed: None,
            on_subphase_changed: None,
            on_mruby_script_loaded: None,
            on_shutdown: None,
            on_swapchain_resize_pre: None,
            on_swapchain_resize_post: None,
            on_vram_exhausted: None,
            on_item_used: None,
            on_item_drop_gotten: None,
            on_player_exp: None,
            on_enemy_hijacked: None,
            on_enemy_damage: None,
            on_player_damage: None,
            on_title_menu_transition_out: None,
            on_control_hack_ended: None,
            on_background_music: None,
            on_room_unload: None,
            on_file_read_end: None,
            on_file_release: None,
            on_file_not_found: None,
            on_save_write: None,
            on_save_loaded: None,
            on_after_handle_buttons: None,
            on_hit_received: None,
            on_damage_dealt: None,
            on_death: None,
            on_footstep: None,
            on_frame: None,
            on_draw: None,
            on_audio: None,
            on_grid_loaded: None,
            on_after_present_draw: None,
            on_input: None,
            on_character_input: None,
            on_shader_create: None,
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
