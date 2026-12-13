//! The texture resource manager: loaded banks in a tree keyed by their wtp then wta pointer and
//! in a flat list, plus the id registry every bank shares. `m_Lock` guards all of it. Loading a
//! bank, unloading it with the memory it was read from, freeing a texture's D3D resources and
//! deleting a registry entry all happen inside the lock. A texture's D3D resources are created
//! before the texture is registered and before its bank is filed, and both of those happen inside
//! the lock, so a reader inside it only reaches finished textures. Every walk and every change
//! from Rust goes through a [`ManagerLock`], which holds the lock.
//!
//! Lock order: banks are loaded and unloaded from UI work (texture atlases, message controllers),
//! from file read callbacks and from the grid loader, which may hold their own locks when they
//! take this one; inside it they allocate and free heap memory and call into D3D. So while a
//! [`ManagerLock`] lives, Rust calls nothing that takes a UI or a file manager lock.
#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

use std::cmp::Ordering;
use std::marker::PhantomData;
use std::ops::Range;
use std::ptr::{NonNull, eq, null_mut};

use windows::Win32::Graphics::Direct3D11::ID3D11Texture2D;
use windows::Win32::System::Threading::{EnterCriticalSection, LeaveCriticalSection};

use crate::bindings::GameGlobals;
use crate::bindings::Hw::Graphics::{cTexture, cTextureLookupEntry, cTextureLookupRef};
use crate::bindings::Hw::Texture::{WTBHeader, WTBTextureEntry, cTextureResource};
use crate::bindings::Hw::{cHeapInfo, cTextureResourceManager};
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    Hw_cTexture_ctor, Hw_cTextureResource_Destroy, TextureResourceTree_Insert,
    cTextureLookupNode_Destroy, cTextureLookupTable_Insert,
};
use crate::gameext::heap::EngineArray;

/// The rebalancing both trees get after a removal does not keep them balanced, so a walk down
/// one is bounded only by its node count; a walk past it has met a cycle.
const MAX_TREE_DEPTH: usize = MAX_LIST_LEN;
/// More banks or references than are ever loaded at once; a walk past it has met a cycle.
const MAX_LIST_LEN: usize = 1 << 20;

/// Length of the count a bank's entry array follows.
const COUNT_LEN: usize = size_of::<u64>();
/// Bytes from one bank entry to the next, in the allocation, in the walks and in a bank's
/// teardown.
const ENTRY_STRIDE: usize = 0x28;
const _: () = assert!(size_of::<WTBTextureEntry>() == ENTRY_STRIDE);

/// `m_Lock` held. Every walk and every change of the banks and the id registry goes through it,
/// and the lock is left when it drops. Not `Send`: a critical section is left on the thread that
/// entered it. The critical section is recursive, so a thread holding a guard may take a second
/// one; no method forms a reference to the manager, so two guards never alias it.
pub struct ManagerLock {
    manager: NonNull<cTextureResourceManager>,
    _not_send: PhantomData<*const ()>,
}

/// An object the lock keeps alive, readable while the guard `'g` lives.
pub struct Held<'g, T> {
    ptr: NonNull<T>,
    _guard: PhantomData<&'g ManagerLock>,
}

impl<T> Clone for Held<'_, T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Copy for Held<'_, T> {}

impl<'g, T> Held<'g, T> {
    fn new(ptr: NonNull<T>) -> Self {
        Self {
            ptr,
            _guard: PhantomData,
        }
    }

    /// The object's address; after the guard drops it is only an address.
    pub fn as_ptr(self) -> *mut T {
        self.ptr.as_ptr()
    }
}

/// A filed bank as [`ManagerLock::find`] met it.
#[derive(Clone, Copy)]
pub struct FoundBank<'g> {
    pub bank: Held<'g, cTextureResource>,
    /// Whether its load finished; a bank whose load failed keeps a state other than 0.
    pub loaded: bool,
}

impl cTextureResourceManager {
    fn ptr() -> *mut Self {
        // SAFETY: only the field's address is taken; no reference to the globals is formed.
        unsafe {
            &raw mut (*(*GameGlobals::ptr()).g_GraphicsGlobals.as_ptr()).m_TextureResourceManager
        }
    }

    /// Whether `manager` is the global texture resource manager.
    pub fn is_global(manager: *const Self) -> bool {
        eq(manager, Self::ptr())
    }

    /// Takes `m_Lock`. None while the manager is off or its lock is not set up; until then
    /// nothing reaches the manager from Rust.
    pub fn lock() -> Option<ManagerLock> {
        let manager = NonNull::new(Self::ptr())?;
        // SAFETY: plain reads of two fields the manager sets once while it starts.
        let ready = unsafe {
            (*manager.as_ptr()).enabled.get()
                &&(*manager.as_ptr()).m_Lock.m_bCriticalSectionInitalized != 0
        };
        if !ready {
            return None;
        }
        // SAFETY: an initialised critical section, reached through its address alone since other
        // threads take it at the same time.
        unsafe { EnterCriticalSection(&raw mut (*manager.as_ptr()).m_Lock.m_CriticalSection) };
        Some(ManagerLock {
            manager,
            _not_send: PhantomData,
        })
    }

    /// The D3D texture registered under `id`, once uploaded; takes and leaves `m_Lock`.
    pub fn d3d_texture_by_id(id: u32) -> Option<ID3D11Texture2D> {
        Self::lock()?.d3d_texture_by_id(id)
    }

    /// The D3D texture of `texture` while a filed bank holds it; takes and leaves `m_Lock`.
    pub fn d3d_texture_of_bank(texture: *const cTexture) -> Option<ID3D11Texture2D> {
        Self::lock()?.d3d_texture_of_bank(texture)
    }
}

impl Drop for ManagerLock {
    fn drop(&mut self) {
        // SAFETY: entered in `lock` on this thread, which the guard cannot leave.
        unsafe { LeaveCriticalSection(&raw mut (*self.manager.as_ptr()).m_Lock.m_CriticalSection) };
    }
}

impl ManagerLock {
    fn manager(&self) -> *mut cTextureResourceManager {
        self.manager.as_ptr()
    }

    /// The filed bank for this wta/wtp pair.
    pub fn find(&self, wta: *mut WTBHeader, wtp: *mut WTBHeader) -> Option<FoundBank<'_>> {
        // SAFETY: the root of the bank tree, read under the lock.
        let mut node = unsafe { (*self.manager()).m_pRoot };
        for _ in 0..MAX_TREE_DEPTH {
            let bank = NonNull::new(node)?;
            // SAFETY: a filed bank, which the lock keeps alive.
            let (left, right, bank_wta, bank_wtp, state) = unsafe {
                let bank = bank.as_ptr();
                (
                    (*bank).m_pLeft,
                    (*bank).m_pRight,
                    (*bank).m_pWtaData,
                    (*bank).m_pWtpData,
                    (*bank).m_iLoadState,
                )
            };
            node = match wtp.cmp(&bank_wtp).then(wta.cmp(&bank_wta)) {
                Ordering::Less => left,
                Ordering::Greater => right,
                Ordering::Equal => {
                    return Some(FoundBank {
                        bank: Held::new(bank),
                        loaded: state == 0,
                    });
                }
            };
        }
        None
    }

    /// An empty bank from the manager heap, every field zero and filed nowhere; None when the
    /// heap is full.
    pub fn new_resource(&mut self) -> Option<NonNull<cTextureResource>> {
        let bank = self.alloc_one::<cTextureResource>()?;
        // SAFETY: a fresh allocation of one bank; zero is the empty value of every field: no
        // links, no data, no entries.
        unsafe { bank.as_ptr().write_bytes(0, 1) };
        Some(bank)
    }

    /// `count` constructed entries for `bank`, behind an eight-byte count of them. Sets the bank's
    /// entries and their count at once, so a teardown at any later point releases whatever the
    /// entries have registered. None when the heap is full.
    ///
    /// # Safety
    /// `bank` came from [`Self::new_resource`], is filed nowhere and has no entries yet.
    #[allow(deprecated)]
    pub unsafe fn alloc_entries(
        &mut self,
        bank: NonNull<cTextureResource>,
        count: u32,
    ) -> Option<NonNull<WTBTextureEntry>> {
        let len = usize::try_from(count).ok()?;
        // SAFETY: the manager's heap, alive for the process; storage for `len` entries behind
        // their count, filled in below before anything reads it; a teardown gives it back.
        let first = unsafe {
            EngineArray::<COUNT_LEN>::allocate_counted_at::<WTBTextureEntry, ENTRY_STRIDE>(
                self.heap(),
                len,
            )
        }?;
        for index in 0..len {
            // SAFETY: entry `index` lies within the allocation sized for `count` entries.
            let entry = unsafe { first.add(index) }.as_ptr();
            // SAFETY: storage for one entry: zeroed, then `Hw_cTexture_ctor` sets up its texture;
            // both through raw pointers, so no reference to uninitialised memory forms.
            unsafe {
                entry.write_bytes(0, 1);
                Hw_cTexture_ctor(&raw mut (*entry).m_Texture);
            }
        }
        // SAFETY: the caller's contract: a bank only the guard's holder reaches.
        unsafe {
            (*bank.as_ptr()).m_pEntries = first.as_ptr();
            (*bank.as_ptr()).m_nEntries = count;
        }
        Some(first)
    }

    /// Registers the texture of bank entry `slot` under `id`: in the registry entry for `id`,
    /// created when there is none, at the tail of the flagged or the default variant list as the
    /// slot's `m_bUseFlaggedList` says. A bank's teardown releases each registration through the
    /// slot's `m_pLookupEntry` and that flag, so a slot registers once, and its `m_pLookupEntry`
    /// is set last, once the reference is linked. False, with nothing changed, when the slot is
    /// registered already, the texture is on one of the entry's lists, or the heap is full.
    ///
    /// # Safety
    /// `slot` is an entry from [`Self::alloc_entries`] of a bank filed nowhere, its texture is
    /// uploaded, its `m_bUseFlaggedList` is set from the bank file's `SECONDARY_VARIANT_LIST`
    /// flag, and no other thread reaches the slot.
    pub unsafe fn register(&mut self, slot: NonNull<WTBTextureEntry>, id: u32) -> bool {
        let slot = slot.as_ptr();
        // SAFETY: the caller's contract: an entry of our bank; only its texture's address is
        // taken.
        let (texture, flagged, registered) = unsafe {
            (
                &raw mut (*slot).m_Texture,
                (*slot).m_bUseFlaggedList != 0,
                !(*slot).m_pLookupEntry.is_null(),
            )
        };
        if registered {
            return false;
        }
        if id != 0
            && let Some(existing) = self.find_entry(id)
        {
            // SAFETY: the list heads of a live registry entry, read under the lock.
            let (default, flagged_list) = unsafe {
                let existing = existing.as_ptr();
                (
                    (*existing).m_pDefaultListHead,
                    (*existing).m_pFlaggedListHead,
                )
            };
            if (lists(default, texture), lists(flagged_list, texture)) != (Some(false), Some(false))
            {
                return false;
            }
        }
        let Some(reference) = self.alloc_one::<cTextureLookupRef>() else {
            return false;
        };
        let Some(entry) = self.find_or_create_entry(id) else {
            // SAFETY: just allocated from the manager heap, and nothing refers to it.
            unsafe { cHeapInfo::free(reference.as_ptr()) };
            return false;
        };
        let (reference, entry) = (reference.as_ptr(), entry.as_ptr());
        // SAFETY: a fresh allocation for one reference, zeroed and linked at the tail of the live
        // entry's chosen list under the lock; then the slot's back-pointer, which now names the
        // one registration it releases.
        unsafe {
            let (head, tail) = if flagged {
                (
                    &raw mut (*entry).m_pFlaggedListHead,
                    &raw mut (*entry).m_pFlaggedListTail,
                )
            } else {
                (
                    &raw mut (*entry).m_pDefaultListHead,
                    &raw mut (*entry).m_pDefaultListTail,
                )
            };
            reference.write_bytes(0, 1);
            (*reference).m_pTexture = texture;
            (*reference).m_pPrev = *tail;
            if let Some(last) = NonNull::new(*tail) {
                (*last.as_ptr()).m_pNext = reference;
            }
            *tail = reference;
            if (*head).is_null() {
                *head = reference;
            }
            (*entry).m_iRefCount = (*entry).m_iRefCount.wrapping_add(1);
            (*slot).m_pLookupEntry = entry;
        }
        true
    }

    /// Files a loaded bank: head of the flat list, the tree, and the dirty flag the mesh update
    /// job watches. False, and nothing filed, when its load state is not 0, a bank of the same
    /// pair is filed already, or `bank` is in the list.
    ///
    /// # Safety
    /// `bank` came from [`Self::new_resource`], and nothing else files it.
    #[allow(deprecated)]
    pub unsafe fn link(&mut self, bank: NonNull<cTextureResource>) -> bool {
        let bank_ptr = bank.as_ptr();
        // SAFETY: the caller's contract: our bank, read under the lock.
        let (wta, wtp, state) = unsafe {
            (
                (*bank_ptr).m_pWtaData,
                (*bank_ptr).m_pWtpData,
                (*bank_ptr).m_iLoadState,
            )
        };
        if state != 0 || self.find(wta, wtp).is_some() || self.in_list(bank) != Some(false) {
            return false;
        }
        let manager = self.manager();
        // SAFETY: the head of the flat list and our bank, changed under the lock.
        unsafe {
            let head = (*manager).m_pTextures;
            (*bank_ptr).m_pPrev = null_mut();
            (*bank_ptr).m_pNext = head;
            if let Some(head) = NonNull::new(head) {
                (*head.as_ptr()).m_pPrev = bank_ptr;
            }
            (*manager).m_pTextures = bank_ptr;
        }
        // SAFETY: `TextureResourceTree_Insert` puts the bank into the bank tree, under the lock.
        unsafe { TextureResourceTree_Insert(&raw mut (*manager).m_pRoot, bank_ptr) };
        self.mark_dirty();
        true
    }

    /// Tears `bank` down, releasing what its entries registered, and returns its memory. False,
    /// and nothing freed, when `bank` is filed.
    ///
    /// # Safety
    /// `bank` came from [`Self::new_resource`], and nothing refers to it.
    #[allow(deprecated)]
    pub unsafe fn discard(&mut self, bank: NonNull<cTextureResource>) -> bool {
        // SAFETY: the caller's contract: our bank, read under the lock.
        let (wta, wtp) = unsafe { ((*bank.as_ptr()).m_pWtaData, (*bank.as_ptr()).m_pWtpData) };
        let in_tree = self
            .find(wta, wtp)
            .is_some_and(|found| eq(found.bank.as_ptr(), bank.as_ptr()));
        if in_tree || self.in_list(bank) != Some(false) {
            return false;
        }
        // SAFETY: an unfiled bank of the caller's, under the lock.
        unsafe { Hw_cTextureResource_Destroy(bank.as_ptr()) };
        // SAFETY: the bank came from the manager heap and nothing refers to it any more.
        unsafe { cHeapInfo::free(bank.as_ptr()) };
        true
    }

    /// Deletes the registry entries whose last texture went away, then moves the mesh update
    /// job's dirty flag to the other half. Runs once per frame, after the present.
    #[allow(deprecated)]
    pub fn drain_pending_destroys(&mut self) {
        for _ in 0..MAX_LIST_LEN {
            let Some(entry) = self.pop_pending_destroy() else {
                break;
            };
            // SAFETY: an entry taken off the deletion queue, which nothing else reaches.
            unsafe { cTextureLookupNode_Destroy(entry.as_ptr()) };
        }
        self.flip_dirty();
    }

    /// Takes the head off the deletion queue.
    fn pop_pending_destroy(&mut self) -> Option<NonNull<cTextureLookupEntry>> {
        let queue = self.manager();
        // SAFETY: the queue's head and its successor, changed under the lock.
        unsafe {
            let head = NonNull::new((*queue).m_TextureLookup.m_pPendingDestroyList)?;
            let next = (*head.as_ptr()).m_pNextInTable;
            (*queue).m_TextureLookup.m_pPendingDestroyList = next;
            if let Some(next) = NonNull::new(next) {
                (*next.as_ptr()).m_pPrevInTable = null_mut();
            }
            Some(head)
        }
    }

    /// Moves the dirty flag the mesh update job reads to the other half, cleared.
    fn flip_dirty(&mut self) {
        let manager = self.manager();
        // SAFETY: two fields changed only under the lock.
        unsafe {
            let index = (*manager).dirtyIndex.wrapping_sub(1) & 1;
            (*manager).dirtyIndex = index;
            if let Some(flag) = usize::try_from(index)
                .ok()
                .and_then(|index| (*manager).m_aDirtyFlags.get_mut(index))
            {
                *flag = 0;
            }
        }
    }

    /// The texture registered under `id`: the head of the default variant list, else of the
    /// flagged one.
    pub fn registered_texture(&self, id: u32) -> Option<Held<'_, cTexture>> {
        if id == 0 {
            return None;
        }
        let entry = self.find_entry(id)?.as_ptr();
        // SAFETY: a registry entry and the reference at the head of one of its lists, read under
        // the lock.
        let texture = unsafe {
            let list = if (*entry).m_pDefaultListHead.is_null() {
                (*entry).m_pFlaggedListHead
            } else {
                (*entry).m_pDefaultListHead
            };
            (*NonNull::new(list)?.as_ptr()).m_pTexture
        };
        NonNull::new(texture).map(Held::new)
    }

    /// The D3D texture registered under `id`, once uploaded; id 0 names none.
    pub fn d3d_texture_by_id(&self, id: u32) -> Option<ID3D11Texture2D> {
        let texture = self.registered_texture(id)?;
        // SAFETY: a registered texture, which the lock keeps alive.
        unsafe { d3d_texture(texture.ptr) }
    }

    /// The D3D texture of `texture` while a filed bank holds it; `texture` is only compared until
    /// a bank's entry is found at its address.
    pub fn d3d_texture_of_bank(&self, texture: *const cTexture) -> Option<ID3D11Texture2D> {
        // SAFETY: the head of the flat list, read under the lock.
        let mut node = unsafe { (*self.manager()).m_pTextures };
        for _ in 0..MAX_LIST_LEN {
            let bank = NonNull::new(node)?.as_ptr();
            // SAFETY: a filed bank, which the lock keeps alive.
            let (entries, count, next) =
                unsafe { ((*bank).m_pEntries, (*bank).m_nEntries, (*bank).m_pNext) };
            if let Some(first) = NonNull::new(entries) {
                for index in 0..usize::try_from(count).ok()? {
                    // SAFETY: entry `index` of the bank's array of `count` entries; only its
                    // address is taken.
                    let held = unsafe { &raw mut (*first.as_ptr().add(index)).m_Texture };
                    if eq(held, texture) {
                        // SAFETY: a filed bank's texture, which the lock keeps alive.
                        return unsafe { d3d_texture(NonNull::new(held)?) };
                    }
                }
            }
            node = next;
        }
        None
    }

    /// The textures of every filed bank whose wta or wtp lies in the memory range `file`, as
    /// addresses: the textures that go away when that file is released.
    pub fn textures_of_file(&self, file: &Range<usize>) -> Vec<usize> {
        let mut textures = Vec::new();
        // SAFETY: the head of the flat list, read under the lock.
        let mut node = unsafe { (*self.manager()).m_pTextures };
        for _ in 0..MAX_LIST_LEN {
            let Some(bank) = NonNull::new(node) else {
                break;
            };
            let bank = bank.as_ptr();
            // SAFETY: a filed bank, which the lock keeps alive.
            let (wta, wtp, entries, count, next) = unsafe {
                (
                    (*bank).m_pWtaData,
                    (*bank).m_pWtpData,
                    (*bank).m_pEntries,
                    (*bank).m_nEntries,
                    (*bank).m_pNext,
                )
            };
            if !entries.is_null() && (file.contains(&wta.addr()) || file.contains(&wtp.addr())) {
                for index in 0..usize::try_from(count).unwrap_or(0) {
                    // SAFETY: entry `index` of the bank's array of `count` entries; only its
                    // texture's address is taken.
                    textures.push(unsafe { (&raw const (*entries.add(index)).m_Texture).addr() });
                }
            }
            node = next;
        }
        textures
    }

    /// The registry entry for `id`. The tree sends larger ids down the left branch.
    fn find_entry(&self, id: u32) -> Option<NonNull<cTextureLookupEntry>> {
        // SAFETY: the root of the registry tree, read under the lock.
        let mut node = unsafe { (*self.manager()).m_TextureLookup.m_pRoot };
        for _ in 0..MAX_TREE_DEPTH {
            let entry = NonNull::new(node)?;
            // SAFETY: a registry entry, which the lock keeps alive.
            let (entry_id, left, right) = unsafe {
                let entry = entry.as_ptr();
                ((*entry).m_uTextureId, (*entry).m_pLeft, (*entry).m_pRight)
            };
            node = match id.cmp(&entry_id) {
                Ordering::Greater => left,
                Ordering::Less => right,
                Ordering::Equal => return Some(entry),
            };
        }
        None
    }

    /// The registry entry for `id`, created when there is none; id 0 always gets a new entry,
    /// which goes into the live list but not the tree. None when the heap is full.
    fn find_or_create_entry(&mut self, id: u32) -> Option<NonNull<cTextureLookupEntry>> {
        if id != 0
            && let Some(found) = self.find_entry(id)
        {
            return Some(found);
        }
        self.create_entry(id)
    }

    #[allow(deprecated)]
    fn create_entry(&mut self, id: u32) -> Option<NonNull<cTextureLookupEntry>> {
        let entry = self.alloc_one::<cTextureLookupEntry>()?;
        let entry_ptr = entry.as_ptr();
        let manager = self.manager();
        // SAFETY: a fresh allocation for one entry, zeroed and filled in; the registry and its
        // live list are changed under the lock.
        let table = unsafe {
            let table = &raw mut (*manager).m_TextureLookup;
            entry_ptr.write_bytes(0, 1);
            (*entry_ptr).m_uTextureId = id;
            (*entry_ptr).m_pOwnerTable = table;
            (*entry_ptr).m_pNextInTable = (*table).m_pLiveList;
            if let Some(head) = NonNull::new((*table).m_pLiveList) {
                (*head.as_ptr()).m_pPrevInTable = entry_ptr;
            }
            (*table).m_pLiveList = entry_ptr;
            (*table).m_iLiveCount = (*table).m_iLiveCount.wrapping_add(1);
            table
        };
        if id != 0 {
            // SAFETY: `cTextureLookupTable_Insert` puts the entry into the registry tree, under
            // the lock.
            unsafe { cTextureLookupTable_Insert(table, entry_ptr) };
        }
        Some(entry)
    }

    /// Whether `bank` is in the flat list; None when the walk does not end.
    fn in_list(&self, bank: NonNull<cTextureResource>) -> Option<bool> {
        // SAFETY: the head of the flat list, read under the lock.
        let mut node = unsafe { (*self.manager()).m_pTextures };
        for _ in 0..MAX_LIST_LEN {
            let Some(current) = NonNull::new(node) else {
                return Some(false);
            };
            if current == bank {
                return Some(true);
            }
            // SAFETY: a filed bank, which the lock keeps alive.
            node = unsafe { (*current.as_ptr()).m_pNext };
        }
        None
    }

    /// Flags the banks changed for the mesh update job, which reads the flag under the lock.
    fn mark_dirty(&mut self) {
        let manager = self.manager();
        // SAFETY: two fields changed only under the lock.
        unsafe {
            let index = usize::try_from((*manager).dirtyIndex).ok();
            if let Some(flag) = index.and_then(|index| (*manager).m_aDirtyFlags.get_mut(index)) {
                *flag = 1;
            }
        }
    }

    /// The manager's heap, by its address alone.
    fn heap(&self) -> NonNull<cHeapInfo> {
        // SAFETY: only the field's address is taken.
        let heap = unsafe { &raw mut (*self.manager()).m_Heap };
        // SAFETY: a field of the non-null manager.
        unsafe { NonNull::new_unchecked(heap) }
    }

    /// One uninitialised `T` from the manager heap, aligned for it; None when the heap is full.
    fn alloc_one<T>(&mut self) -> Option<NonNull<T>> {
        // SAFETY: the manager's heap, alive for the process; allocations from it and frees of its
        // blocks run inside the lock, here and in `LoadOrGetTextureResources`, a bank's teardown
        // and the registry's deletion queue.
        unsafe { cHeapInfo::alloc_uninit::<T>(self.heap()) }.map(NonNull::cast)
    }

    /// Where `entry` stands in the registry.
    ///
    /// # Safety
    /// `entry` is readable: a registry entry, or memory one was freed from.
    pub unsafe fn entry_state(&self, entry: NonNull<cTextureLookupEntry>) -> EntryState {
        // SAFETY: the caller's contract; plain reads under the lock.
        let (id, table, ref_count, default, flagged) = unsafe {
            let entry = entry.as_ptr();
            (
                (*entry).m_uTextureId,
                (*entry).m_pOwnerTable,
                (*entry).m_iRefCount,
                (*entry).m_pDefaultListHead,
                (*entry).m_pFlaggedListHead,
            )
        };
        // SAFETY: only the field's address is taken.
        let registry = unsafe { &raw mut (*self.manager()).m_TextureLookup };
        EntryState {
            id,
            in_registry: eq(table, registry),
            filed: id != 0 && self.find_entry(id) == Some(entry),
            ref_count,
            listed: !default.is_null() || !flagged.is_null(),
        }
    }

    /// The first texture of `bank` whose registration the registry no longer holds as it was
    /// made: its entry in this registry, filed under its id, listing the texture and counting it.
    ///
    /// # Safety
    /// `bank` is filed.
    pub unsafe fn lost_registration(
        &self,
        bank: NonNull<cTextureResource>,
    ) -> Option<LostRegistration> {
        // SAFETY: the caller's contract: a filed bank, read under the lock.
        let (first, count) = unsafe { ((*bank.as_ptr()).m_pEntries, (*bank.as_ptr()).m_nEntries) };
        let first = NonNull::new(first)?;
        (0..count).find_map(|index| {
            // SAFETY: entry `index` of the bank's array of `count` entries.
            let slot = unsafe { first.as_ptr().add(usize::try_from(index).ok()?) };
            // SAFETY: a slot of a filed bank, read under the lock; only its texture's address is
            // taken. A slot without an entry registered nothing.
            let (entry, flagged, texture) = unsafe {
                (
                    NonNull::new((*slot).m_pLookupEntry)?,
                    (*slot).m_bUseFlaggedList != 0,
                    &raw mut (*slot).m_Texture,
                )
            };
            // SAFETY: the entry a filed bank registered under, readable while the bank is filed.
            let state = unsafe { self.entry_state(entry) };
            // SAFETY: a list head of that entry.
            let head = unsafe {
                if flagged {
                    (*entry.as_ptr()).m_pFlaggedListHead
                } else {
                    (*entry.as_ptr()).m_pDefaultListHead
                }
            };
            let fault = if !state.in_registry {
                RegistrationFault::ForeignEntry
            } else if state.id != 0 && !state.filed {
                RegistrationFault::NotFiled
            } else if lists(head, texture) != Some(true) {
                RegistrationFault::NotListed
            } else if state.ref_count < 1 {
                RegistrationFault::NotCounted
            } else {
                return None;
            };
            Some(LostRegistration {
                index,
                id: state.id,
                entry,
                fault,
            })
        })
    }

    /// The first filed bank, in list order, with a texture whose registration the registry no
    /// longer holds, and that registration.
    pub fn first_lost_registration(
        &self,
    ) -> Option<(Held<'_, cTextureResource>, LostRegistration)> {
        // SAFETY: the head of the flat list, read under the lock.
        let mut node = unsafe { (*self.manager()).m_pTextures };
        for _ in 0..MAX_LIST_LEN {
            let bank = NonNull::new(node)?;
            // SAFETY: a filed bank, which the lock keeps alive.
            if let Some(lost) = unsafe { self.lost_registration(bank) } {
                return Some((Held::new(bank), lost));
            }
            // SAFETY: as above.
            node = unsafe { (*bank.as_ptr()).m_pNext };
        }
        None
    }

    /// Where `entry` sits in the id tree and the registry's lists.
    ///
    /// # Safety
    /// `entry` is readable: a registry entry, or memory one was freed from.
    pub unsafe fn placement(&self, entry: NonNull<cTextureLookupEntry>) -> EntryPlacement {
        // SAFETY: the caller's contract; plain reads under the lock.
        let (id, colour, parent, left, right) = unsafe {
            let entry = entry.as_ptr();
            (
                (*entry).m_uTextureId,
                (*entry).m_uColour,
                (*entry).m_pParent,
                (*entry).m_pLeft,
                (*entry).m_pRight,
            )
        };
        // SAFETY: the heads of the registry's two lists, read under the lock.
        let (live, pending) = unsafe {
            let table = &raw mut (*self.manager()).m_TextureLookup;
            ((*table).m_pLiveList, (*table).m_pPendingDestroyList)
        };
        EntryPlacement {
            id,
            colour,
            parent: parent.addr(),
            left: left.addr(),
            right: right.addr(),
            on_live_list: on_list(live, entry),
            on_pending_list: on_list(pending, entry),
            // SAFETY: the same entry.
            linked_to_root: unsafe { self.linked_to_root(entry) },
            // SAFETY: the same entry.
            ordered_under_parent: unsafe { ordered_under_parent(entry) },
            filed_instead: self
                .find_entry(id)
                .filter(|found| *found != entry)
                .map(|found| found.as_ptr().addr()),
        }
    }

    /// Whether following parents from `entry` reaches the tree's root, each parent naming the
    /// child it was reached from; None when the walk does not end.
    ///
    /// # Safety
    /// As [`Self::placement`].
    unsafe fn linked_to_root(&self, entry: NonNull<cTextureLookupEntry>) -> Option<bool> {
        // SAFETY: the root of the id tree, read under the lock.
        let root = unsafe { (*self.manager()).m_TextureLookup.m_pRoot };
        let mut child = entry.as_ptr();
        for _ in 0..MAX_TREE_DEPTH {
            // SAFETY: the caller's contract for `entry`; every parent after it is a tree node
            // read under the lock.
            let parent = unsafe { (*child).m_pParent };
            let Some(parent) = NonNull::new(parent) else {
                return Some(eq(child, root));
            };
            // SAFETY: as above.
            let (left, right) =
                unsafe { ((*parent.as_ptr()).m_pLeft, (*parent.as_ptr()).m_pRight) };
            if !eq(left, child) && !eq(right, child) {
                return Some(false);
            }
            child = parent.as_ptr();
        }
        None
    }

    /// The first fault in the id tree's shape: a child that does not name its parent, a node
    /// outside the id range its place allows, or a live entry the tree does not file under its
    /// id. The tree keeps larger ids left and equal or smaller ones right.
    pub fn tree_fault(&self) -> Option<TreeFault> {
        // SAFETY: the root and the live list of the registry, read under the lock.
        let (root, live) = unsafe {
            let table = &raw mut (*self.manager()).m_TextureLookup;
            ((*table).m_pRoot, (*table).m_pLiveList)
        };
        // A node, the id its ids stay above, and the id they stay at or below.
        let mut pending: Vec<(NonNull<cTextureLookupEntry>, Option<u32>, Option<u32>)> =
            NonNull::new(root)
                .map(|root| (root, None, None))
                .into_iter()
                .collect();
        let mut visited = 0usize;
        while let Some((node, above, at_most)) = pending.pop() {
            visited += 1;
            if visited > MAX_LIST_LEN {
                return Some(TreeFault::Endless);
            }
            // SAFETY: a node of the id tree, read under the lock.
            let (id, left, right) = unsafe {
                let node = node.as_ptr();
                ((*node).m_uTextureId, (*node).m_pLeft, (*node).m_pRight)
            };
            if above.is_some_and(|above| id <= above) || at_most.is_some_and(|at_most| id > at_most)
            {
                return Some(TreeFault::OutOfOrder {
                    node: node.as_ptr().addr(),
                    id,
                });
            }
            for (child, bounds) in [(left, (Some(id), at_most)), (right, (above, Some(id)))] {
                let Some(child) = NonNull::new(child) else {
                    continue;
                };
                // SAFETY: a child of a tree node, read under the lock.
                if !eq(unsafe { (*child.as_ptr()).m_pParent }, node.as_ptr()) {
                    return Some(TreeFault::BrokenLink {
                        node: node.as_ptr().addr(),
                        child: child.as_ptr().addr(),
                    });
                }
                pending.push((child, bounds.0, bounds.1));
            }
        }
        let mut node = live;
        for _ in 0..MAX_LIST_LEN {
            let entry = NonNull::new(node)?;
            // SAFETY: an entry of the live list, read under the lock.
            let (id, next) = unsafe {
                (
                    (*entry.as_ptr()).m_uTextureId,
                    (*entry.as_ptr()).m_pNextInTable,
                )
            };
            if id != 0 && self.find_entry(id) != Some(entry) {
                return Some(TreeFault::Unfiled {
                    entry: entry.as_ptr().addr(),
                    id,
                });
            }
            node = next;
        }
        Some(TreeFault::Endless)
    }
}

impl ManagerLock {
    /// The nodes a removal of `entry` from the id tree touches: the entry, its parent, children
    /// and sibling, and the node that takes its place when it has two children (the rightmost
    /// one below its left child) with that node's parent and left child.
    ///
    /// # Safety
    /// `entry` is a node of the id tree.
    pub unsafe fn surroundings(&self, entry: NonNull<cTextureLookupEntry>) -> NodeSurroundings {
        // SAFETY: the caller's contract; every node reached from it is a tree node, read under
        // the lock.
        unsafe {
            let entry = entry.as_ptr();
            let (parent, left, right) = ((*entry).m_pParent, (*entry).m_pLeft, (*entry).m_pRight);
            let sibling = match NonNull::new(parent) {
                Some(parent) if eq((*parent.as_ptr()).m_pLeft, entry) => {
                    (*parent.as_ptr()).m_pRight
                }
                Some(parent) => (*parent.as_ptr()).m_pLeft,
                None => null_mut(),
            };
            let mut replacement = left;
            for _ in 0..MAX_TREE_DEPTH {
                let Some(node) = NonNull::new(replacement) else {
                    break;
                };
                let next = (*node.as_ptr()).m_pRight;
                if next.is_null() {
                    break;
                }
                replacement = next;
            }
            let (replacement_parent, replacement_left) = match NonNull::new(replacement) {
                Some(node) => ((*node.as_ptr()).m_pParent, (*node.as_ptr()).m_pLeft),
                None => (null_mut(), null_mut()),
            };
            NodeSurroundings {
                node: node_info(entry),
                parent: node_info(parent),
                left: node_info(left),
                right: node_info(right),
                sibling: node_info(sibling),
                replacement: node_info(replacement),
                replacement_parent: node_info(replacement_parent),
                replacement_left: node_info(replacement_left),
            }
        }
    }
}

impl ManagerLock {
    /// The links and colour of every node of the id tree, in no particular order; at most
    /// [`MAX_LIST_LEN`] nodes.
    pub fn tree_links(&self) -> Vec<NodeLinks> {
        // SAFETY: the root of the id tree, read under the lock.
        let root = unsafe { (*self.manager()).m_TextureLookup.m_pRoot };
        let mut pending: Vec<NonNull<cTextureLookupEntry>> =
            NonNull::new(root).into_iter().collect();
        let mut links = Vec::new();
        while let Some(node) = pending.pop() {
            if links.len() >= MAX_LIST_LEN {
                break;
            }
            // SAFETY: a node of the id tree, read under the lock.
            let link = unsafe {
                let node = node.as_ptr();
                NodeLinks {
                    at: node.addr(),
                    id: (*node).m_uTextureId,
                    colour: (*node).m_uColour,
                    parent: (*node).m_pParent.addr(),
                    left: (*node).m_pLeft.addr(),
                    right: (*node).m_pRight.addr(),
                }
            };
            // SAFETY: as above.
            let (left, right) = unsafe { ((*node.as_ptr()).m_pLeft, (*node.as_ptr()).m_pRight) };
            pending.extend(NonNull::new(left));
            pending.extend(NonNull::new(right));
            links.push(link);
        }
        links
    }
}

/// A tree node's address, id, colour and links, as addresses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NodeLinks {
    pub at: usize,
    pub id: u32,
    pub colour: i32,
    pub parent: usize,
    pub left: usize,
    pub right: usize,
}

/// A node's address, id and colour.
///
/// # Safety
/// `node` is null or a tree node; the caller holds the manager lock.
unsafe fn node_info(node: *mut cTextureLookupEntry) -> Option<NodeInfo> {
    let node = NonNull::new(node)?;
    // SAFETY: the caller's contract.
    let (id, colour) = unsafe { ((*node.as_ptr()).m_uTextureId, (*node.as_ptr()).m_uColour) };
    Some(NodeInfo {
        at: node.as_ptr().addr(),
        id,
        colour,
    })
}

/// A tree node's address, id and colour.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NodeInfo {
    pub at: usize,
    pub id: u32,
    pub colour: i32,
}

/// The nodes a removal from the id tree touches; see [`ManagerLock::surroundings`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NodeSurroundings {
    pub node: Option<NodeInfo>,
    pub parent: Option<NodeInfo>,
    pub left: Option<NodeInfo>,
    pub right: Option<NodeInfo>,
    pub sibling: Option<NodeInfo>,
    pub replacement: Option<NodeInfo>,
    pub replacement_parent: Option<NodeInfo>,
    pub replacement_left: Option<NodeInfo>,
}

/// A fault in the shape of the id tree.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TreeFault {
    /// `child` hangs under `node` but names another parent.
    BrokenLink { node: usize, child: usize },
    /// `node`'s id lies outside the range its place in the tree allows.
    OutOfOrder { node: usize, id: u32 },
    /// A live entry the tree does not file under its id.
    Unfiled { entry: usize, id: u32 },
    /// A walk of the tree or the live list that does not end.
    Endless,
}

/// Whether the walk along `m_pNextInTable` from `head` meets `entry`; None when it does not end.
/// The caller holds the manager lock.
fn on_list(head: *mut cTextureLookupEntry, entry: NonNull<cTextureLookupEntry>) -> Option<bool> {
    let mut node = head;
    for _ in 0..MAX_LIST_LEN {
        let Some(current) = NonNull::new(node) else {
            return Some(false);
        };
        if current == entry {
            return Some(true);
        }
        // SAFETY: an entry of a registry list, which the lock keeps alive.
        node = unsafe { (*current.as_ptr()).m_pNextInTable };
    }
    None
}

/// Whether `entry`'s id fits the side of its parent it hangs on: the tree sends larger ids left.
/// True for an entry without a parent.
///
/// # Safety
/// `entry` and its parent are readable; the caller holds the manager lock.
unsafe fn ordered_under_parent(entry: NonNull<cTextureLookupEntry>) -> bool {
    // SAFETY: the caller's contract.
    unsafe {
        let entry = entry.as_ptr();
        let Some(parent) = NonNull::new((*entry).m_pParent) else {
            return true;
        };
        let (parent_id, id) = ((*parent.as_ptr()).m_uTextureId, (*entry).m_uTextureId);
        if eq((*parent.as_ptr()).m_pLeft, entry) {
            parent_id < id
        } else {
            parent_id >= id
        }
    }
}

/// Where a registry entry sits in the id tree and the registry's lists.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EntryPlacement {
    pub id: u32,
    pub colour: i32,
    pub parent: usize,
    pub left: usize,
    pub right: usize,
    pub on_live_list: Option<bool>,
    pub on_pending_list: Option<bool>,
    /// Its parents lead to the root, each naming the child below it.
    pub linked_to_root: Option<bool>,
    /// Its id fits the side of its parent it hangs on.
    pub ordered_under_parent: bool,
    /// The entry the id tree files under its id instead of it.
    pub filed_instead: Option<usize>,
}

/// Where a registry entry stands, as read under the lock.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EntryState {
    pub id: u32,
    /// Its table is this manager's registry.
    pub in_registry: bool,
    /// The id tree files it under its id; an entry of id 0 is never filed.
    pub filed: bool,
    pub ref_count: i32,
    /// One of its variant lists holds a reference.
    pub listed: bool,
}

/// A texture registration the registry no longer holds as it was made.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LostRegistration {
    /// The texture's index in its bank.
    pub index: u32,
    pub id: u32,
    /// The registry entry the texture's slot names.
    pub entry: NonNull<cTextureLookupEntry>,
    pub fault: RegistrationFault,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegistrationFault {
    /// Its entry belongs to no registry of this manager.
    ForeignEntry,
    /// The id tree files another entry under its id, or none.
    NotFiled,
    /// Its entry no longer lists the texture.
    NotListed,
    /// Its entry counts no registration.
    NotCounted,
}

/// Whether the reference list starting at `head` holds `texture`; None when the walk does not
/// end. The caller holds the manager lock.
fn lists(head: *mut cTextureLookupRef, texture: *mut cTexture) -> Option<bool> {
    let mut node = head;
    for _ in 0..MAX_LIST_LEN {
        let Some(reference) = NonNull::new(node) else {
            return Some(false);
        };
        // SAFETY: a reference of a live entry, which the lock keeps alive.
        let (held, next) = unsafe {
            (
                (*reference.as_ptr()).m_pTexture,
                (*reference.as_ptr()).m_pNext,
            )
        };
        if eq(held, texture) {
            return Some(true);
        }
        node = next;
    }
    None
}

/// The D3D texture behind `texture`, once uploaded.
///
/// # Safety
/// `texture` stays alive for the call: the manager lock is held and a bank holds it.
unsafe fn d3d_texture(texture: NonNull<cTexture>) -> Option<ID3D11Texture2D> {
    // SAFETY: the caller's contract; the implementation and its views belong to the texture and
    // were set before it could be reached under the lock.
    unsafe {
        let implementation = NonNull::new((*texture.as_ptr()).m_pTexture)?;
        let views = NonNull::new((*implementation.as_ptr()).m_pViews)?;
        (*views.as_ptr()).m_pTexture.clone()
    }
}
