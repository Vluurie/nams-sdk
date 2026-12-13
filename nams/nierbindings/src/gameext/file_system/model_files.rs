//! Model files held in memory.

use crate::bindings::app::Enums::eObj;
use crate::game_globals;
use crate::gameext::threads::Scene;

pub(crate) const SET_TYPE: i32 = 0;

/// The files of one model, kept in memory while this request lives, together with the files the model needs along with them.
#[must_use = "a request dropped without `release` keeps the files in memory"]
pub struct ModelFiles {
    id: eObj,
}

impl ModelFiles {
    /// Requests the files of the model `id`; they load over the next frames.
    pub fn request(_scene: &mut Scene<'_>, id: eObj) -> Self {
        game_globals().g_ObjReadManager.request_start(id, SET_TYPE);
        Self { id }
    }

    /// The model the files belong to.
    pub fn id(&self) -> eObj {
        self.id
    }

    /// Whether the files are loaded.
    pub fn is_ready(&self, _scene: &Scene<'_>) -> bool {
        game_globals().g_ObjReadManager.is_loaded(self.id, SET_TYPE)
    }

    /// Gives the request back; the files stay while any other request or entity still holds them.
    pub fn release(self, _scene: &mut Scene<'_>) {
        game_globals().g_ObjReadManager.decrement(self.id, SET_TYPE);
    }
}
