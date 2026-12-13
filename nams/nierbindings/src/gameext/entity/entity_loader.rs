//! A NAMS object brought into the world without a layout.
//!
//! An object placed by a layout is loaded and spawned by that layout. An object NAMS puts into the
//! world on its own, an equipped accessory for example, has no layout, so its owner carries an
//! `EntityLoader` instead. The loader asks the object read manager for the object's files, waits for
//! them frame by frame and gives up after a while, then holds the handle of the object once it is
//! spawned. The owner ticks it every frame, so a loader whose object has died notices and starts
//! over, and when the owner lets go the object is terminated and the files are given back.
//!
//! ```text
//!   accessory_100.toml with filename = "ete977"
//!        │ equipped
//!        ▼
//!   EntityLoader ──► object read manager: et\ete977.dat + .dtt ──► ready ──► spawned, handle held
//!        ▲                                                                       │
//!        └───────────────── the object died: handle dropped, loaded again ───────┘
//! ```

use crate::bindings::app::Enums::eObj;
use crate::bindings::cModel::Behavior::cObj;
use crate::bindings::cModel::Entity::EntityHandle;
use crate::game_globals;

/// Generic loading state machine for game entities.
/// Handles the full lifecycle: request load → wait → spawn → track → destroy.
pub struct EntityLoader {
    pub handle: EntityHandle,
    pub loading: bool,
    pub load_obj_id: eObj,
    pub load_frames: u32,
}

const LOAD_TIMEOUT_FRAMES: u32 = 300;

impl EntityLoader {
    /// A loader with an empty handle, no load running, object id 0 and its frame count at 0.
    pub fn new() -> Self {
        Self {
            handle: EntityHandle::default(),
            loading: false,
            load_obj_id: unsafe { std::mem::transmute_copy(&0i32) },
            load_frames: 0,
        }
    }

    /// Returns true if the entity exists and its EntityInfo is still valid.
    pub fn is_alive(&self) -> bool {
        self.handle.handle != 0 && self.handle.get_entity_mut().is_some()
    }

    /// Returns true if a handle has been assigned (entity was spawned).
    pub fn is_spawned(&self) -> bool {
        self.handle.handle != 0
    }

    /// Returns true if no load is in progress and no entity is spawned.
    pub fn needs_load(&self) -> bool {
        !self.loading && self.handle.handle == 0
    }

    /// True if `load_obj_id` is non-zero (i.e. an eObj was resolved at some point).
    pub fn has_obj(&self) -> bool {
        let raw: i32 = unsafe { std::mem::transmute_copy(&self.load_obj_id) };
        raw != 0
    }

    /// Requests the model data to be loaded via the object read manager.
    pub fn start_loading(&mut self, obj_id: eObj) {
        game_globals().g_ObjReadManager.request_start(obj_id, 0);
        self.loading = true;
        self.load_obj_id = obj_id;
        self.load_frames = 0;
    }

    /// Returns true if the model data has finished loading.
    pub fn is_loaded(&mut self) -> bool {
        game_globals().g_ObjReadManager.is_loaded(self.load_obj_id, 0)
    }

    /// Returns true if loading has exceeded the timeout threshold.
    pub fn is_timed_out(&self) -> bool {
        self.load_frames > LOAD_TIMEOUT_FRAMES
    }

    /// Increments the frame counter during loading.
    pub fn tick_load_frames(&mut self) {
        self.load_frames += 1;
    }

    /// Assigns a spawned entity handle and marks loading as complete.
    pub fn set_handle(&mut self, handle: EntityHandle) {
        self.handle = handle;
        self.loading = false;
    }

    /// Decrements the ObjReadManager ref count and resets the handle to zero.
    pub fn reset(&mut self) {
        game_globals().g_ObjReadManager.decrement(self.load_obj_id, 0);
        self.handle = EntityHandle::default();
    }

    /// Terminates the spawned entity (if alive) and resets.
    pub fn terminate(&mut self) {
        if self.handle.handle != 0
            && let Some(cobj) = self.handle.get_behavior_mut::<cObj>()
        {
            cobj.terminate();
        }
        self.reset();
    }
}

impl Default for EntityLoader {
    fn default() -> Self {
        Self::new()
    }
}
