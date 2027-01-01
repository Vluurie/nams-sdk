use std::ffi::c_void;
use std::mem::size_of;
use std::ptr::from_mut;

use nams_sdk::InitOptions;
use nams_sdk::events::FileEvent;

use super::NamsModuleCallbacks;
use crate::bridge::NamsFileEvent;
use crate::loader::with_callback;
use crate::sdk_api::slice_ptr;

fn with_file_event(event: &FileEvent, f: extern "C" fn(*const NamsFileEvent)) {
    let path = event.path();
    let bytes = event.bytes();
    let (path_ptr, path_len) = slice_ptr(path.as_bytes());
    let (data_ptr, data_len) = slice_ptr(bytes);
    let raw = NamsFileEvent {
        size: size_of::<NamsFileEvent>() as u32,
        handle: event.handle().handle,
        file_type: u32::from(event.file_type()),
        _pad: 0,
        path: path_ptr,
        path_len,
        data: data_ptr,
        data_len,
    };
    f(&raw);
}

pub(super) fn register(options: &mut InitOptions, cb: &NamsModuleCallbacks) {
    if cb.on_scene_state_changed.is_some() {
        options.set_on_scene_state_changed(|prev, next| {
            let _ = with_callback(
                |c| c.on_scene_state_changed,
                |f| f(u32::from(prev), u32::from(next)),
            );
        });
    }
    if cb.on_loading_screen_tick.is_some() {
        options.set_on_loading_screen_tick(|| {
            with_callback(|c| c.on_loading_screen_tick, |f| f()).unwrap_or(true)
        });
    }
    if cb.on_scene_cleanup.is_some() {
        options.set_on_scene_cleanup(|_| {
            let _ = with_callback(|c| c.on_scene_cleanup, |f| f());
        });
    }
    if cb.on_subphase_changed.is_some() {
        options.set_on_subphase_changed(|group, crc| {
            let _ = with_callback(|c| c.on_subphase_changed, |f| f(group, crc));
        });
    }
    if cb.on_grid_loaded.is_some() {
        options.set_on_grid_loaded(|_, slot| {
            let _ = with_callback(|c| c.on_grid_loaded, |f| f(from_mut(slot).cast::<c_void>()));
        });
    }
    if cb.on_room_unload.is_some() {
        options.set_on_room_unload(|room| {
            let _ = with_callback(|c| c.on_room_unload, |f| f(from_mut(room).cast::<c_void>()));
        });
    }
    if cb.on_file_read_end.is_some() {
        options.set_on_file_read_end(|event| {
            let _ = with_callback(|c| c.on_file_read_end, |f| with_file_event(event, f));
        });
    }
    if cb.on_file_release.is_some() {
        options.set_on_file_release(|event| {
            let _ = with_callback(|c| c.on_file_release, |f| with_file_event(event, f));
        });
    }
    if cb.on_file_not_found.is_some() {
        options.set_on_file_not_found(|event| {
            let _ = with_callback(|c| c.on_file_not_found, |f| with_file_event(event, f));
        });
    }
    if cb.on_mruby_script_loaded.is_some() {
        options.set_on_mruby_script_loaded(|| {
            let _ = with_callback(|c| c.on_mruby_script_loaded, |f| f());
        });
    }
    if cb.on_background_music.is_some() {
        options.set_on_background_music(|name, flags| {
            let (name_ptr, name_len) = slice_ptr(name.as_bytes());
            with_callback(|c| c.on_background_music, |f| f(name_ptr, name_len, flags))
                .unwrap_or(true)
        });
    }
    if cb.on_title_menu_transition_out.is_some() {
        options.set_on_title_menu_transition_out(|menu| {
            let _ = with_callback(
                |c| c.on_title_menu_transition_out,
                |f| f(from_mut(menu).cast::<c_void>()),
            );
        });
    }
    if cb.on_save_write.is_some() {
        options.set_on_save_write(|slot| {
            let _ = with_callback(|c| c.on_save_write, |f| f(slot));
        });
    }
    if cb.on_save_loaded.is_some() {
        options.set_on_save_loaded(|slot| {
            let _ = with_callback(|c| c.on_save_loaded, |f| f(slot));
        });
    }
}
