//! Blocks a character pushes and pulls.

#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

use crate::bindings::BOOL;
use crate::bindings::Hw::cVec3;
use crate::bindings::app::Enums::AnimationState;
use crate::bindings::cModel::Behavior::BAB::Pl0000::Pl0000;
use crate::bindings::cModel::Behavior::BehaviorBg::BehaviorMovableBlock;
use crate::bindings::cModel::cModel;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::StoreLayoutStateFloat;
use crate::c_str;

const STATE_FALLING: u32 = 1;

impl BehaviorMovableBlock {
    /// Whether the block drops after a push took it over an edge; it rests again once it lands.
    pub fn is_falling(&self) -> bool {
        u32::from(self.state) == STATE_FALLING
    }

    /// Whether `character` holds this block to push or pull it.
    pub fn is_held_by(&self, character: &Pl0000) -> bool {
        let handle = self.get_handle().handle;
        handle != 0
            && character.state == AnimationState::State_0x3d
            && character.handle_0x16410.handle == handle
    }

    /// Moves the block to the world position `position` at its next update and stores it in its layout state, so a respawn starts there too; false while it falls or when its layout keeps no state.
    #[allow(deprecated)]
    pub fn move_to(&mut self, position: &cVec3) -> bool {
        if self.is_falling() {
            return false;
        }
        let model: &mut cModel = &mut *self;
        let model: *mut cModel = model;
        let mut stored = true;
        for (name, mut value) in [
            (c"trans_X", position.x),
            (c"trans_Y", position.y),
            (c"trans_Z", position.z),
        ] {
            let name = name.as_ptr().cast::<c_str>().cast_mut();
            // SAFETY: `model` is this live block; the name is terminated and `value` is a local.
            stored &= unsafe { StoreLayoutStateFloat(model, name, &mut value) };
        }
        if stored {
            self.restore_pending = BOOL::TRUE;
        }
        stored
    }
}
