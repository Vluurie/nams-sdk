//! HUD elements, menus, widgets, text, and UI layouts.

pub mod animation;
pub mod archive_reads;
pub mod atlas;
pub mod bounds;
pub mod core;
pub mod core_menu;
pub mod data_menu;
pub mod downcast;
pub mod editor;
pub mod etc_hud;
pub mod extension;
pub mod flags;
pub mod floating_numbers;
pub mod global_filter;
pub mod handle;
pub mod head_icon;
pub mod holders;
pub mod hud;
pub mod hud_visibility;
pub mod item_notice;
pub mod item_shortcut;
pub mod item_thumbnails;
pub mod layers;
pub mod logmess;
pub mod map;
pub mod menu_input;
pub mod menu_tabs;
pub mod message_windows;
pub mod options_menu;
pub mod shop;
pub mod subtitles;
pub mod system_work;
pub mod text;
pub mod transform;
pub mod tree;
pub mod uid;
pub mod uid_builder;
pub mod widget;

pub use core::{
    DieFilterLevel, LayerType, NoiseLevel, ReaderMut, UILayerDowncast, WorkListMut,
    active_fingerprint, active_readers, active_uis, clear_2b_die_filter, clear_ui_noise_filter,
    destroy, destroy_all_works, find_ui, free_completed_works, free_released_ctrl_impls,
    manager_initialized, read_request_begin, read_request_commit, read_request_is_pending,
    set_2b_die_filter, set_group_enabled, set_ui_noise_filter, sync_readers, ui_delta_time,
    with_ctrl_impl_pool, with_current_list, with_current_list_mut, with_pending_list,
    with_pending_list_mut,
};

pub use handle::{MAX_DEPTH, PartMut, PartRef, UIHandle, UIPartHandle, UiMut, UiRef};

pub use downcast::UiClass;

pub use widget::{Closed, Handle, Tick, UiApi, UiClassDesc, UiWidgetVTable, Widget};

pub use bounds::UIBounds;

pub use text::TextScale;
pub use text::{dialog_result, format_body, localize, localize_dat, spawn_message_dialog};

pub use tree::PartWithDepth;

pub use editor::{UIPartSelection, pick_all_parts_global, pick_part_global};


pub use item_shortcut::item_shortcut;

pub use animation::{ANIM_HIDE, ANIM_SHOW, combine_anim_flags};

pub use extension::{ExtensionType, UIExtensionDowncast};
