//! `HandleManage`, the handle table of the motion nodes, and `NodePool`, the budget motion and control nodes are allocated under.

use std::ptr::null_mut;

use crate::bindings::Animation::Motion::{HandleManage, MotionNodeHandleEntry};
use crate::bindings::Animation::NodePool;
use crate::bindings::Hw::cHeapInfo;

impl HandleManage {
    /// Gives the table `capacity` empty entries from `heap`, starts its counters at zero and
    /// initialises its lock; false when `heap` has no room, which leaves the table without entries.
    pub fn init(&mut self, heap: &mut cHeapInfo, capacity: u32) -> bool {
        let entries = heap.alloc_array::<MotionNodeHandleEntry>(capacity as usize);
        self.entries = entries;
        if entries.is_null() {
            return false;
        }
        for index in 0..capacity as usize {
            unsafe {
                let entry = entries.add(index);
                (&raw mut (*entry).handle).write(u32::MAX);
                (&raw mut (*entry).node).write(null_mut());
            }
        }
        self.capacity = capacity;
        self.count = 0;
        self.next_index = 0;
        self.generation = 0;
        self.lock.init();
        true
    }
}

impl NodePool {
    /// Initialises the pool's lock and lets it hand out up to `limit` nodes from `heap`, none of
    /// them in use yet.
    pub fn init(&mut self, heap: &mut cHeapInfo, limit: i32) {
        self.lock.init();
        self.heap = heap;
        self.limit = limit;
        self.count = 0;
    }
}
