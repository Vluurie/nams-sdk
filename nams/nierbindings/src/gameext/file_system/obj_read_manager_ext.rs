//! The object read manager: the files behind an object id.
//!
//! Before an object can stand in the world its files have to be in memory, and the object id names
//! them. Whoever is about to place an object asks the read manager for the id, a layout or an enemy
//! generator for example. The manager looks the id up in the core's read-info table, which says
//! which other ids have to come along, and asks the read system for every one of them. The read
//! system has the file manager read an id's two archives, into a heap picked by the id's kind, the
//! texture archive into video memory. The id is ready once both archives and the object's effect
//! container are loaded, and it is asked again until it is. Every request is counted on the files,
//! and whoever asked gives it back when the object is gone. `entity_loader` asks here the same way.
//!
//! ```text
//!   layout · enemy generator · cutscene · EntityLoader
//!        │  pl0000
//!        ▼
//!   object read manager ── core.dat/objReadInfo.bxm:  pl0000 comes with pl0010 (the flight
//!        │                                              unit) and pl001f (its animations)
//!        │  one request per id
//!        ▼
//!   object read system ─── one work node per id
//!        │
//!        ├─► pl\pl0000.dat   animations · collision · stat tables        heap of the kind
//!        ├─► pl\pl0000.dtt   mesh · texture pixels                      video memory
//!        └─► its effect container, when it has one (effect\em1000.eff for em1000)
//! ```

use crate::bindings::app::Enums::eObj;
use crate::bindings::app::cObjReadManager;
use crate::bindings::funcgen::Funcs::{
    cObjReadManager_GetReadInfo, cObjReadManager_isReadEnd, cObjReadManager_requestEnd,
    cObjReadManager_requestStart, cObjReadManager_useCountDown,
};
use crate::game_globals;

impl cObjReadManager {
    /// Requests the model data for the given eObj to be loaded.
    /// Increments the internal ref count.
    pub fn request_start(&mut self, obj_id: eObj, set_type: i32) {
        unsafe { cObjReadManager_requestStart(self, obj_id, set_type) };
    }

    /// Returns true if the model data for the given eObj has finished loading.
    pub fn is_loaded(&mut self, obj_id: eObj, set_type: i32) -> bool {
        unsafe { cObjReadManager_isReadEnd(self, obj_id, set_type).get() }
    }

    /// Decrements the ref count for the given eObj. No-op if obj_id is zero.
    pub fn decrement(&mut self, obj_id: eObj, set_type: i32) {
        let raw: i32 = unsafe { std::mem::transmute_copy(&obj_id) };
        if raw == 0 {
            return;
        }
        unsafe { cObjReadManager_requestEnd(self, obj_id, set_type) };
    }

    /// Decrements the usage counter for `obj_id` and `set_type`.
    pub fn use_count_down(&mut self, obj_id: eObj, set_type: i32) {
        // SAFETY: `self` is exclusively borrowed and valid.
        unsafe { cObjReadManager_useCountDown(self, obj_id, set_type) };
    }

    /// The object whose files `obj_id` is read from: while the id remap is on, the object the
    /// remap table names for it (`pl0000` -> `pl000d`), else `obj_id`.
    pub fn remapped(obj_id: eObj) -> eObj {
        if !game_globals().g_ObjIdRemapEnabled.get() {
            return obj_id;
        }
        game_globals()
            .OBJ_ID_REMAPS
            .iter()
            .take_while(|remap| remap.from != eObj::OBJ_INVALID)
            .find(|remap| remap.from == obj_id)
            .map_or(obj_id, |remap| remap.to)
    }

    /// `obj_id` and the objects whose files come along with it for `set_type`, as the read-info
    /// table lists them, each after [`Self::remapped`]. `obj_id` is the remapped id, the one the
    /// table is keyed by.
    pub fn read_with(&mut self, obj_id: eObj, set_type: i32) -> Vec<eObj> {
        let mut objects = vec![obj_id];
        // SAFETY: the read-info table is filled once at startup and stays for the process.
        let info = unsafe { cObjReadManager_GetReadInfo(self, obj_id, set_type).as_ref() };
        if let Some(info) = info {
            objects.extend(
                info.with_obj_ids
                    .iter()
                    .copied()
                    .take_while(|&listed| listed != !eObj::OBJ_INVALID)
                    .map(Self::remapped),
            );
        }
        objects
    }
}
