//! The model manager's model data store: a node pool, a red-black tree over the loaded nodes
//! keyed by WMB pointer, and the list of loaded nodes. `cModelManager::rw_lock` guards all of it.
use std::ptr::{from_mut, from_ref, null_mut};

use crate::bindings::cModel::cModelWork::{
    CModelDataList, cModelData, cModelDataNode, cModelManager,
};
use crate::bindings::func_ptr::cModelDataCallback;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    CModelDataList_FreeNode, cModelData_ctor, cModelData_load_from_wmb, cModelDataNode_TreeInsert,
};
use crate::game_globals;

impl cModelManager {
    /// The model manager, `None` before it is allocated and after it is destroyed.
    pub fn global() -> Option<&'static mut cModelManager> {
        unsafe { game_globals().pModelManager.as_mut() }
    }
}

impl CModelDataList {
    /// The loaded entry for `wmb`; the caller holds the manager's lock.
    pub fn find(&mut self, wmb: *const ()) -> Option<&mut cModelData> {
        let mut node = self.m_pRoot;
        while let Some(current) = unsafe { node.as_mut() } {
            let key = current.m_Data.m_pWmbKey.cast_const();
            node = if key < wmb {
                current.m_pRight
            } else if key > wmb {
                current.m_pLeft
            } else {
                return Some(&mut current.m_Data);
            };
        }
        None
    }

    /// A node off the free stack with its data constructed, or None when the pool is used up.
    /// The node's storage is the manager's pool, so it outlives every borrow of the list.
    pub fn acquire_node(&mut self) -> Option<&'static mut cModelDataNode> {
        let top = usize::try_from(self.m_iFreeTop).ok()?;
        let node = unsafe { self.m_ppFreeNodes.add(top).replace(null_mut()) };
        self.m_iFreeTop -= 1;
        let node = unsafe { node.as_mut() }?;
        node.m_uColour = 0;
        node.m_pParent = null_mut();
        node.m_pRight = null_mut();
        node.m_pLeft = null_mut();
        node.m_Data.m_pDrawData = null_mut();
        unsafe { cModelData_ctor(&mut node.m_Data) };
        Some(node)
    }

    /// Index of `node` in the pool, -1 when it is not a pool node.
    pub fn node_index(&self, node: &cModelDataNode) -> i32 {
        let count = usize::try_from(self.m_nNodes).unwrap_or(0);
        let first = self.m_pNodes.cast_const();
        if first.is_null() {
            return -1;
        }
        let node = from_ref(node);
        let end = unsafe { first.add(count) };
        if node < first || node >= end {
            return -1;
        }
        unsafe { node.offset_from(first) as i32 }
    }

    /// Returns `node` to the free stack; its draw buffers are released with it.
    pub fn free_node(&mut self, node: &mut cModelDataNode) -> bool {
        unsafe { CModelDataList_FreeNode(self, node) }.get()
    }

    /// Files a loaded node under `wmb`: the loaded list, the tree and the loaded callback.
    pub fn link_loaded(&mut self, node: &mut cModelDataNode, wmb: *mut ()) {
        node.m_Data.m_pWmbKey = wmb;
        if let Some(tail) = unsafe { self.m_pLoadedTail.as_mut() } {
            tail.m_Data.m_pNextLoaded = from_mut(node);
        }
        node.m_Data.m_pNextLoaded = null_mut();
        node.m_Data.m_pPrevLoaded = self.m_pLoadedTail;
        self.m_pLoadedTail = from_mut(node);
        self.m_nLoaded += 1;
        unsafe { cModelDataNode_TreeInsert(&mut self.m_pRoot, node) };
        if let Some(on_loaded) = self.on_loaded() {
            unsafe { on_loaded(&mut node.m_Data) };
        }
    }

    /// The loaded callback; the binding types the funcdef pointer as a bare fn, the game leaves
    /// it null when none was configured.
    fn on_loaded(&self) -> Option<cModelDataCallback> {
        unsafe {
            (&raw const self.m_pfnOnLoaded)
                .cast::<Option<cModelDataCallback>>()
                .read()
        }
    }
}

impl cModelData {
    /// Parses `wmb` into this entry; `model_id` is its pool index.
    pub fn load_from_wmb(
        &mut self,
        manager: &mut cModelManager,
        wmb: *mut (),
        model_id: i32,
    ) -> bool {
        unsafe { cModelData_load_from_wmb(self, manager, wmb.cast(), model_id) }.get()
    }
}
