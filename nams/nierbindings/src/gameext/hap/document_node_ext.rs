//! HAP documents.
//!
//! A hap carries documents next to its lists. A document is a named tree of tagged values, and
//! several share a name. The `SceneState` documents hold every scene state name, a `Quest` document
//! the quests with their texts. Documents are ordered by priority, and a lookup by name returns the
//! first enabled one. NAMS writes its quests and scene states into them.
//!
//! ```text
//!   core_hap.pak
//!    ├─ 13.xml   SceneState   q020/REQ · q020/RUN_1 · …
//!    ├─ 16.xml   SceneState   Route/A · Route/B · …
//!    └─ 1.xml    Quest        qb00 → name "Haikyo City Underground Dungeon"
//! ```

use crate::bindings::funcgen::Funcs::allocate;
use crate::bindings::hap::Actions::DocumentNode;
use crate::game_globals;
use crate::gameext::HashedStr;
use crate::gameext::scenestate::crc32;
use std::collections::HashMap;
use std::ptr::{NonNull, write_bytes};

pub trait DocumentNodeExt {
    fn collect(&mut self) -> HashMap<String, String>;
    fn append_child_with_key(&mut self, key_str: &str) -> bool;
    fn append_child_with_key_value(&mut self, key_str: &str, value_str: &str) -> bool;
    fn has_child_with_key(&self, key_str: &str) -> bool;
    fn find_child_by_key(&mut self, key_str: &str) -> Option<&mut DocumentNode>;
    fn child_count(&self) -> usize;
}

impl DocumentNode {
    /// Allocate a fresh, zeroed `DocumentNode` from the document-system heap.
    /// Zeroed so the initial `Drop` of its `HashedString` key/value is a no-op.
    unsafe fn alloc() -> Option<&'static mut DocumentNode> {
        let heap = game_globals().g_DocumentSystemHeap.as_ptr();
        // SAFETY: allocates a `DocumentNode` from the document heap, zeroes it, and returns unique ownership.
        unsafe {
            let mut node = NonNull::new(allocate(heap, 0x28, 0, 0) as *mut DocumentNode)?;
            write_bytes(node.as_ptr(), 0, 1);
            Some(node.as_mut())
        }
    }

    /// Append `node` as the last child of `self`.
    unsafe fn link_child_at_end(&mut self, node: &'static mut DocumentNode) {
        node.previous = self;
        if self.first_child.is_null() {
            self.first_child = node;
            return;
        }
        let mut tail = self.first_child;
        // SAFETY: caller guarantees `self.first_child` heads a valid, acyclic sibling list.
        unsafe {
            while !(*tail).next.is_null() {
                tail = (*tail).next;
            }
            (*tail).next = node;
        }
    }
}

impl DocumentNodeExt for DocumentNode {
    fn collect(&mut self) -> HashMap<String, String> {
        let mut kv = HashMap::new();
        unsafe {
            collect_recursive(self.first_child, &mut kv);
        }
        kv
    }

    fn append_child_with_key(&mut self, key_str: &str) -> bool {
        let Some(key) = HashedStr::new(key_str) else {
            return false;
        };
        unsafe {
            let Some(node) = DocumentNode::alloc() else {
                return false;
            };
            node.key = key.into_handle();
            self.link_child_at_end(node);
            true
        }
    }

    fn append_child_with_key_value(&mut self, key_str: &str, value_str: &str) -> bool {
        let (Some(key), Some(value)) = (HashedStr::new(key_str), HashedStr::new(value_str)) else {
            return false;
        };
        unsafe {
            let Some(node) = DocumentNode::alloc() else {
                return false;
            };
            node.key = key.into_handle();
            node.value = value.into_handle();
            self.link_child_at_end(node);
            true
        }
    }

    fn has_child_with_key(&self, key_str: &str) -> bool {
        unsafe {
            let crc = crc32(key_str);
            let mut child = self.first_child;
            while let Some(node) = child.as_ref() {
                if node.key.get_crc() == crc {
                    return true;
                }
                child = node.next;
            }
            false
        }
    }

    fn find_child_by_key(&mut self, key_str: &str) -> Option<&mut DocumentNode> {
        unsafe {
            let crc = crc32(key_str);
            let mut child = self.first_child;
            while let Some(node) = child.as_mut() {
                if node.key.get_crc() == crc {
                    return Some(node);
                }
                child = node.next;
            }
            None
        }
    }

    fn child_count(&self) -> usize {
        unsafe {
            let mut count = 0usize;
            let mut child = self.first_child;
            while let Some(node) = child.as_ref() {
                count += 1;
                child = node.next;
            }
            count
        }
    }
}

unsafe fn collect_recursive(mut node: *mut DocumentNode, kv: &mut HashMap<String, String>) {
    // SAFETY: caller guarantees `node` is null or heads a valid, exclusively accessed `DocumentNode` tree.
    while let Some(n) = unsafe { node.as_mut() } {
        kv.insert(n.key.to_string(), n.value.to_string());
        // SAFETY: child subtrees share the caller's validity guarantee.
        unsafe { collect_recursive(n.first_child, kv) };
        node = n.next;
    }
}

/// The tree of the first document named `record_name` in the document list whose own attribute does not switch it off; unlike the document system's own lookup it does not check whether the document's group is off. `None` when there is none.
///
/// # Safety
/// The document list must be initialized and not concurrently modified, and no aliasing reference to the returned node may coexist.
pub unsafe fn find_record(record_name: &str) -> Option<&'static mut DocumentNode> {
    let name_crc = crc32(record_name);

    let mut record = game_globals().g_HapDocumentModifies.record;
    // SAFETY: caller guarantees the document list is initialized and not concurrently modified.
    while let Some(rec) = unsafe { record.as_mut() } {
        if rec.name.get_crc() == name_crc && (rec.attribute & 0x401) == 0 {
            return Some(&mut rec.node);
        }
        record = rec.next;
    }
    None
}

/// The trees of every document named `record_name` whose own attribute does not switch it off, in document list order; whether a document's group is off is not checked.
///
/// # Safety
/// The document list must be initialized and not concurrently modified during traversal.
pub unsafe fn find_all_records(record_name: &str) -> Vec<*mut DocumentNode> {
    let name_crc = crc32(record_name);

    let mut results = Vec::new();
    let mut record = game_globals().g_HapDocumentModifies.record;
    // SAFETY: caller guarantees the document list is initialized and not concurrently modified.
    while let Some(rec) = unsafe { record.as_mut() } {
        if rec.name.get_crc() == name_crc && (rec.attribute & 0x401) == 0 {
            results.push(&mut rec.node as *mut DocumentNode);
        }
        record = rec.next;
    }
    results
}

/// Inject child nodes (by key) into a DocumentRecord.
///
/// ```no_run
/// use nierbindings::gameext::document_node_ext::inject_nodes;
///
/// inject_nodes("SceneState", &["q450/REQ", "q450/RUN_1", "q450/DONE"]);
/// inject_nodes("Quest", &["q450"]);
/// inject_nodes("Values", &["my_value"]);
/// inject_nodes("StateFilter", &["my_filter"]);
/// inject_nodes("CharName", &["custom_char"]);
/// ```
pub fn inject_nodes(record_name: &str, keys: &[&str]) -> u32 {
    unsafe {
        let root = match find_record(record_name) {
            Some(node) => node,
            None => return 0,
        };

        let mut injected = 0u32;
        for &key in keys {
            if root.has_child_with_key(key) {
                continue;
            }
            if root.append_child_with_key(key) {
                injected += 1;
            }
        }

        injected
    }
}

/// Inject child nodes with key AND value.
///
/// ```no_run
/// use nierbindings::gameext::document_node_ext::inject_nodes_with_values;
///
/// inject_nodes_with_values("CharName", &[
///     ("custom_npc", "My Custom NPC"),
///     ("custom_npc_2", "Another NPC"),
/// ]);
/// ```
pub fn inject_nodes_with_values(record_name: &str, entries: &[(&str, &str)]) -> u32 {
    unsafe {
        let root = match find_record(record_name) {
            Some(node) => node,
            None => return 0,
        };

        let mut injected = 0u32;
        for &(key, value) in entries {
            if root.has_child_with_key(key) {
                continue;
            }
            if root.append_child_with_key_value(key, value) {
                injected += 1;
            }
        }

        injected
    }
}

/// Inject a subtree: a parent node (by key) with child key/value pairs.
///
/// ```no_run
/// use nierbindings::gameext::document_node_ext::inject_subtree;
///
/// inject_subtree("Quest", "q450", &[
///     ("category", "SUB"),
///     ("actor", "ba0000"),
/// ]);
/// ```
pub fn inject_subtree(record_name: &str, parent_key: &str, children: &[(&str, &str)]) -> bool {
    unsafe {
        let root = match find_record(record_name) {
            Some(node) => node,
            None => return false,
        };

        let parent = if let Some(existing) = root.find_child_by_key(parent_key) {
            existing
        } else {
            if !root.append_child_with_key(parent_key) {
                return false;
            }
            match root.find_child_by_key(parent_key) {
                Some(p) => p,
                None => return false,
            }
        };

        for &(key, value) in children {
            if !parent.has_child_with_key(key) {
                parent.append_child_with_key_value(key, value);
            }
        }

        true
    }
}
