//! Document records.
#![deny(unsafe_op_in_unsafe_fn)]

use std::iter::from_fn;
use std::marker::PhantomData;
use std::mem::zeroed;
use std::ptr::NonNull;

use crate::bindings::GameGlobals;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    hap_Hap_DocumentRecord_ParseDoc, hap_Hap_DocumentRecord_vFree,
};
use crate::bindings::hap::Actions::{DocumentNode, DocumentRecord};
use crate::gameext::document_archivez_ext::YaxArchive;
use crate::gameext::scenestate::crc32;
use crate::gameext::threads::{CanReadHap, Scene};

use super::system::HapSystem;

const LOOKUP_SKIPS: u32 = 0x401;

/// A document record, readable while the token is borrowed.
#[derive(Clone, Copy)]
pub struct RecordRef<'t> {
    ptr: NonNull<DocumentRecord>,
    _token: PhantomData<(&'t (), *const ())>,
}

/// A node of a document tree, readable while the token is borrowed.
#[derive(Clone, Copy)]
pub struct NodeRef<'t> {
    ptr: NonNull<DocumentNode>,
    _token: PhantomData<(&'t (), *const ())>,
}

impl<'t> HapSystem<'t> {
    /// Every document record, in the order of the record list.
    pub fn records(self) -> impl Iterator<Item = RecordRef<'t>> {
        // SAFETY: the token keeps the list unchanged for `'t`.
        let mut next = unsafe { (*(*GameGlobals::ptr()).g_HapDocumentModifies.as_ptr()).record };
        from_fn(move || {
            let record = NonNull::new(next)?;
            next = unsafe { (*record.as_ptr()).next };
            Some(RecordRef {
                ptr: record,
                _token: PhantomData,
            })
        })
    }

    /// The record named `name` a lookup by name finds.
    pub fn record(self, name: &str) -> Option<RecordRef<'t>> {
        let crc = crc32(name);
        self.records()
            .find(|record| record.is_enabled() && record.name_crc() == crc)
    }

    /// The live game state the save keeps.
    pub fn live_state(self) -> NodeRef<'t> {
        // SAFETY: the address of a field of the system global.
        let node = unsafe {
            NonNull::new_unchecked(
                &raw mut (*(*GameGlobals::ptr()).g_HAP_SYSTEM.as_ptr()).live_game_state_node,
            )
        };
        NodeRef {
            ptr: node,
            _token: PhantomData,
        }
    }
}

impl<'t> RecordRef<'t> {
    /// The document's `id` from its file.
    pub fn id(&self) -> u32 {
        unsafe { (*self.ptr.as_ptr()).id }
    }

    /// The document's `name` from its file, the name a lookup by name matches.
    pub fn name(&self) -> String {
        unsafe { (*self.ptr.as_ptr()).name.to_string() }
    }

    /// The `owner` text from the document's file.
    pub fn owner(&self) -> String {
        // SAFETY: `ptr` stays live for `'t`.
        unsafe { (*self.ptr.as_ptr()).owner.to_string() }
    }

    /// Comment stored on the record.
    pub fn comment(&self) -> String {
        // SAFETY: `ptr` stays live for `'t`.
        unsafe { (*self.ptr.as_ptr()).comment.to_string() }
    }

    /// The `priority` from the document's file.
    pub fn priority(&self) -> i32 {
        // SAFETY: `ptr` stays live for `'t`.
        unsafe { (*self.ptr.as_ptr()).priority }
    }

    /// Raw attribute flags stored on the record.
    pub fn attribute(&self) -> u32 {
        // SAFETY: `ptr` stays live for `'t`.
        unsafe { (*self.ptr.as_ptr()).attribute }
    }

    /// Group id stored on the record.
    pub fn group(&self) -> u32 {
        // SAFETY: `ptr` stays live for `'t`.
        unsafe { (*self.ptr.as_ptr()).group }
    }

    /// Source file path stored on the record.
    pub fn source_file(&self) -> String {
        // SAFETY: `ptr` stays live for `'t`.
        unsafe { (*self.ptr.as_ptr()).source_file.to_string() }
    }

    /// Whether a lookup by name can find the record.
    pub fn is_enabled(&self) -> bool {
        let attribute = unsafe { (*self.ptr.as_ptr()).attribute };
        attribute & LOOKUP_SKIPS == 0
    }

    /// The record's tree.
    pub fn root(self) -> NodeRef<'t> {
        // SAFETY: the address of a field of a live record.
        let node = unsafe { NonNull::new_unchecked(&raw mut (*self.ptr.as_ptr()).node) };
        NodeRef {
            ptr: node,
            _token: PhantomData,
        }
    }

    fn name_crc(&self) -> u32 {
        unsafe { (*self.ptr.as_ptr()).name.get_crc() }
    }
}

impl<'t> NodeRef<'t> {
    /// The node's key text, written as `tag` in a document file.
    pub fn key(&self) -> String {
        unsafe { (*self.ptr.as_ptr()).key.to_string() }
    }

    /// The node's value text, written as `value` in a document file.
    pub fn value(&self) -> String {
        unsafe { (*self.ptr.as_ptr()).value.to_string() }
    }

    /// The child nodes, in order.
    pub fn children(self) -> impl Iterator<Item = NodeRef<'t>> {
        let mut next = unsafe { (*self.ptr.as_ptr()).first_child };
        from_fn(move || {
            let node = NonNull::new(next)?;
            next = unsafe { (*node.as_ptr()).next };
            Some(NodeRef {
                ptr: node,
                _token: PhantomData,
            })
        })
    }

    /// The first child with key `key`.
    pub fn child(self, key: &str) -> Option<NodeRef<'t>> {
        let crc = crc32(key);
        self.children()
            .find(|node| unsafe { (*node.ptr.as_ptr()).key.get_crc() } == crc)
    }
}

/// A parsed document record kept outside the loaded record list, freed when dropped.
pub struct DetachedRecord(Box<DocumentRecord>);

impl DetachedRecord {
    /// Parses one document `.yax` blob into an owned record without inserting it into the loaded list.
    #[allow(deprecated)]
    pub fn from_yax(_scene: &mut Scene<'_>, yax: &[u8]) -> Option<Self> {
        let mut archive = YaxArchive::new(yax)?;
        // SAFETY: an all-zero `DocumentRecord` has null string and node pointers and is boxed
        // before parsing so child `previous` pointers to `record.node` keep a stable address.
        let mut owned = Self(Box::new(unsafe { zeroed() }));
        // SAFETY: `&mut Scene` grants exclusive access on the scene task; `archive` validates its
        // records in place, and the RNG state is restored after parsing.
        let parsed = unsafe {
            let rng_ptr = (*GameGlobals::ptr()).MAIN_RNG_LCG_STATE.as_ptr();
            let rng = rng_ptr.read();
            let ok = hap_Hap_DocumentRecord_ParseDoc(&raw mut *owned.0, archive.as_ptr());
            rng_ptr.write(rng);
            ok
        };
        parsed.then_some(owned)
    }

    /// A read view of this record valid while the HAP token and record are borrowed.
    pub fn as_ref<'t>(&'t self, _hap: &'t impl CanReadHap) -> RecordRef<'t> {
        RecordRef {
            ptr: NonNull::from(&*self.0),
            _token: PhantomData,
        }
    }
}

impl Drop for DetachedRecord {
    #[allow(deprecated)]
    fn drop(&mut self) {
        // SAFETY: flag `0` releases owned hashed strings and child nodes without freeing the
        // `Box`-owned `DocumentRecord` storage.
        unsafe {
            hap_Hap_DocumentRecord_vFree(&raw mut *self.0, 0);
        }
    }
}
