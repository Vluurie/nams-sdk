use std::ptr::from_mut;

use crate::bindings::cModel::Behavior::BAB::Pl0000::Pl0000;
use crate::bindings::cModel::Behavior::BAB::PodMask;
use crate::bindings::cModel::Behavior::PlFaceMask;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    EntityHandle_GetHandlePtr, EntityHandle_copy, PlFaceMask_CopyBonesFromPlayer,
    PlFaceMask_UpdateVisibilityAndEffects,
};

impl PlFaceMask {
    /// Syncs the playerHandle field from the player's entity info.
    /// Required so that CopyBonesFromPlayer can find the correct player.
    pub fn sync_player_handle(&mut self, player: &mut Pl0000) {
        unsafe {
            if let Some(pe) = player.BehaviorAppBase.Behavior.cObj.entity_info.as_mut() {
                let pe_handle = EntityHandle_GetHandlePtr(pe);
                if let Some(src) = pe_handle.as_mut() {
                    EntityHandle_copy(&mut self.playerHandle, src);
                }
            }
        }
    }

    /// Runs the vanilla UpdateVisibilityAndEffects which syncs transparency,
    /// copies bones from the player, and handles hacking particle effects.
    pub fn update_visibility_and_effects(&mut self) {
        unsafe { PlFaceMask_UpdateVisibilityAndEffects(self) };
    }

    /// Shows a single mesh by name on this accessory entity.
    pub fn show_mesh_by_name(&mut self, name: &str) {
        unsafe {
            let mesh_info = &mut self.base.cObj.cModel.cMesh2Info;
            let Some(model_data) = mesh_info.model_data.as_ref() else {
                return;
            };
            let index = model_data.get_mesh_index_by_name(name);
            if index >= 0
                && index < mesh_info.cMesh2_n
                && let Some(mesh) = mesh_info.meshes_mut().get_mut(index as usize)
            {
                mesh.m_bShow = 1;
            }
        }
    }

    /// Hides all meshes on this accessory entity.
    pub fn hide_all_meshes(&mut self) {
        self.base.cObj.cModel.cMesh2Info.set_all_visible(false);
    }
}

impl PodMask {
    /// Copies matching bones and root position from the owner pod referenced by its owner handle.
    #[allow(deprecated)]
    pub fn copy_bones_from_owner(&mut self) {
        // SAFETY: `PodMask` shares the `(Behavior, owner_handle)` layout prefix with `PlFaceMask`.
        unsafe { PlFaceMask_CopyBonesFromPlayer(from_mut(self).cast()) };
    }
}
