//! UI resource holders.
//!
//! `cDataHolder`, `cTexHolder` and `cMessageHolder` are the three static holders the loaded UI
//! archives live in: a record per archive with the archive's files, a texture atlas per archive
//! with its textures and sprite table, and a message controller per archive with its message
//! file. Each holder takes its entries from a fixed pool of thirty records, fifty atlases and
//! forty controllers, and lists them in registration order; the pools and lists are allocated when
//! the UI starts up. A reader registers an archive when it loads it, another reader of the same
//! archive counts it up, and the last one to unload it releases it; the UI cleanup destroys
//! whatever remains.
use std::iter::FusedIterator;
use std::marker::PhantomData;

use crate::bindings::GameGlobals;
use crate::bindings::UI::{
    DataContainerListNode, MessageControllerListNode, TextureAtlasListNode, cDataContainer,
    cMsgCtrl, cTextureContainer,
};
use crate::bindings::hap::crc;
use crate::gameext::threads::Scene;

/// A node of a holder's list.
trait ListNode {
    type Item;
    fn next_node(&self) -> *mut Self;
    fn item(&self) -> *mut Self::Item;
}

impl ListNode for TextureAtlasListNode {
    type Item = cTextureContainer;

    fn next_node(&self) -> *mut Self {
        self.next
    }

    fn item(&self) -> *mut cTextureContainer {
        self.container
    }
}

impl ListNode for DataContainerListNode {
    type Item = cDataContainer;

    fn next_node(&self) -> *mut Self {
        self.next
    }

    fn item(&self) -> *mut cDataContainer {
        self.container
    }
}

impl ListNode for MessageControllerListNode {
    type Item = cMsgCtrl;

    fn next_node(&self) -> *mut Self {
        self.next
    }

    fn item(&self) -> *mut cMsgCtrl {
        self.controller
    }
}

/// The entries of a holder's list from head to end, at most as many as the list has nodes.
struct Chain<'a, N> {
    node: *mut N,
    end: *mut N,
    /// The list's node count; a longer chain is corrupt.
    left: usize,
    _scene: PhantomData<&'a ()>,
}

impl<N> Chain<'_, N> {
    fn new(head: *mut N, end: *mut N, capacity: u64) -> Self {
        Self {
            node: head,
            end,
            left: usize::try_from(capacity).unwrap_or(0),
            _scene: PhantomData,
        }
    }
}

impl<'a, N: ListNode + 'a> Iterator for Chain<'a, N>
where
    N::Item: 'a,
{
    type Item = &'a N::Item;

    fn next(&mut self) -> Option<Self::Item> {
        while self.node != self.end && self.left > 0 {
            self.left -= 1;
            // SAFETY: the chain lives inside a borrow of the scene token. Only tasks link and
            // unlink nodes and register or release entries, no other task runs while the token
            // lives, and every path that unloads an archive takes the token exclusively, so a node
            // between head and end stays linked for `'a`.
            let Some(node) = (unsafe { self.node.as_ref() }) else {
                self.left = 0;
                return None;
            };
            self.node = node.next_node();
            // SAFETY: as above; a linked node holds the entry it was registered with, and the
            // entry is released only after its node is unlinked.
            if let Some(item) = unsafe { node.item().as_ref() } {
                return Some(item);
            }
        }
        None
    }
}

impl<'a, N: ListNode + 'a> FusedIterator for Chain<'a, N> where N::Item: 'a {}

/// The texture atlases of the loaded UI archives, first registered first: the order image and
/// nine-grid layers search them.
pub fn texture_atlases<'a>(
    _scene: &'a Scene<'_>,
) -> impl FusedIterator<Item = &'a cTextureContainer> + 'a {
    let globals = GameGlobals::ptr();
    // SAFETY: plain reads of three fields of the list, which change only in tasks; none runs
    // while the scene is borrowed. No reference to the globals is formed.
    let (head, end, capacity) = unsafe {
        let list = &raw const (*(*globals).g_TexHolder.as_ptr()).list;
        ((*list).head, (*list).end, (*list).capacity)
    };
    Chain::new(head, end, capacity)
}

/// The records of the loaded UI archives, first registered first.
pub fn archive_records<'a>(
    _scene: &'a Scene<'_>,
) -> impl FusedIterator<Item = &'a cDataContainer> + 'a {
    let globals = GameGlobals::ptr();
    // SAFETY: as in `texture_atlases`.
    let (head, end, capacity) = unsafe {
        let list = &raw const (*(*globals).g_DataHolder.as_ptr()).list;
        ((*list).head, (*list).end, (*list).capacity)
    };
    Chain::new(head, end, capacity)
}

/// The message controllers of the loaded UI archives, first registered first.
pub fn message_controllers<'a>(
    _scene: &'a Scene<'_>,
) -> impl FusedIterator<Item = &'a cMsgCtrl> + 'a {
    let globals = GameGlobals::ptr();
    // SAFETY: as in `texture_atlases`.
    let (head, end, capacity) = unsafe {
        let list = &raw const (*(*globals).g_MessageHolder.as_ptr()).list;
        ((*list).head, (*list).end, (*list).capacity)
    };
    Chain::new(head, end, capacity)
}

/// The record of the UI archive whose name hashes to `name_crc`; registering finds an archive's
/// record the same way.
pub fn archive_record<'a>(scene: &'a Scene<'_>, name_crc: crc) -> Option<&'a cDataContainer> {
    archive_records(scene).find(|record| record.nameCrc == name_crc)
}
