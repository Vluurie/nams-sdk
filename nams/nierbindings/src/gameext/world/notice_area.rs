//! Active notice area sphere inspection, queries, and registration.
#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

use std::marker::PhantomData;
use std::ptr::NonNull;

use nams_sdk_derive::with_unchecked;

use crate::HasVTable;
use crate::bindings::Hw::cVec3;
use crate::bindings::cModel::Behavior::Behavior;
use crate::bindings::cModel::Behavior::EmBase::{
    NoticeArea, NoticeAreaFlags, NoticeAreaManagerImplement,
};
use crate::bindings::cModel::Entity::EntityHandle;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::GetNoticeAreaManager;
use crate::gameext::threads::Scene;

/// Total number of slots in the notice area pool.
pub const NOTICE_AREA_SLOT_COUNT: usize = 32;

/// Owned snapshot of an active notice area slot.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NoticeAreaSnapshot {
    /// Pool index of this notice area.
    pub index: u8,
    /// Owner entity handle, if present.
    pub owner: Option<EntityHandle>,
    /// Effect bitflags reported for entities overlapping this area.
    pub flags: NoticeAreaFlags,
    /// Base position stored when the area was registered.
    pub base_pos: cVec3,
    /// Resolved world-space center used for overlap checks.
    pub world_pos: cVec3,
    /// Sphere radius.
    pub radius: f32,
    /// Remaining active duration in seconds.
    pub duration: f32,
    /// Remaining startup delay in seconds.
    pub delay: f32,
    /// Whether this area follows an attached object transform.
    pub attached: bool,
}

/// Read view of an active notice area slot, valid while the `Scene` token is borrowed.
#[derive(Clone, Copy)]
pub struct NoticeAreaRef<'t> {
    ptr: NonNull<NoticeArea>,
    index: u8,
    _token: PhantomData<(&'t (), *const ())>,
}

impl<'t> NoticeAreaRef<'t> {
    fn entry(self) -> &'t NoticeArea {
        // SAFETY: `self.ptr` points to an active pool entry kept valid for `'t`.
        unsafe { self.ptr.as_ref() }
    }

    /// Pool index of this notice area slot.
    pub fn index(self) -> usize {
        self.index as usize
    }

    /// Owner entity handle of this notice area, if non-zero.
    pub fn owner(self) -> Option<EntityHandle> {
        let handle = self.entry().owner;
        (handle.handle != 0).then_some(handle)
    }

    /// Effect bitflags emitted by this notice area.
    pub fn flags(self) -> NoticeAreaFlags {
        self.entry().flags
    }

    /// Base position stored at registration.
    pub fn base_pos(self) -> cVec3 {
        self.entry().base_pos
    }

    /// Resolved world-space center tested during overlap queries.
    pub fn world_pos(self) -> cVec3 {
        self.entry().world_pos
    }

    /// Sphere radius of this notice area.
    pub fn radius(self) -> f32 {
        self.entry().radius
    }

    /// Remaining active duration in seconds.
    pub fn duration(self) -> f32 {
        self.entry().duration
    }

    /// Remaining startup delay in seconds.
    pub fn delay(self) -> f32 {
        self.entry().delay
    }

    /// Whether this notice area tracks an attached object or bone.
    pub fn is_attached(self) -> bool {
        !self.entry().attach.obj.is_null()
    }

    /// Attached bone part identifier, or `None` when using the root transform.
    pub fn attach_parts_no(self) -> Option<i32> {
        let parts = self.entry().attach.parts_no;
        (parts >= 0).then_some(parts)
    }

    /// Local attachment offset vector.
    pub fn attach_offset(self) -> cVec3 {
        self.entry().attach.offset
    }

    /// Copies this active notice area into an owned snapshot.
    pub fn snapshot(self) -> NoticeAreaSnapshot {
        NoticeAreaSnapshot {
            index: self.index,
            owner: self.owner(),
            flags: self.flags(),
            base_pos: self.base_pos(),
            world_pos: self.world_pos(),
            radius: self.radius(),
            duration: self.duration(),
            delay: self.delay(),
            attached: self.is_attached(),
        }
    }
}

/// Read view of the notice area manager, valid while the `Scene` token is borrowed.
#[derive(Clone, Copy)]
pub struct NoticeAreaManagerRef<'t> {
    ptr: NonNull<NoticeAreaManagerImplement>,
    _token: PhantomData<(&'t (), *const ())>,
}

impl<'t> NoticeAreaManagerRef<'t> {
    fn mgr(self) -> &'t NoticeAreaManagerImplement {
        // SAFETY: `self.ptr` points to the live manager kept valid for `'t`.
        unsafe { self.ptr.as_ref() }
    }

    /// Returns a read view when the notice area manager is allocated and initialized.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn get(_scene: &'t Scene<'_>) -> Option<Self> {
        // SAFETY: `&Scene` prevents concurrent mutation while querying the manager pointer.
        let ptr = NonNull::new(unsafe { GetNoticeAreaManager() })?;
        // SAFETY: `ptr` is non-null and valid for `'t`.
        let has_vt = unsafe { !ptr.as_ref().vt.is_null() };
        has_vt.then_some(Self {
            ptr,
            _token: PhantomData,
        })
    }

    /// Returns an active notice area at `index`, or `None` if inactive or out of range.
    pub fn slot(self, index: usize) -> Option<NoticeAreaRef<'t>> {
        let entry = self.mgr().arr_notice_area_32.get(index)?;
        if !entry.active.get() {
            return None;
        }
        Some(NoticeAreaRef {
            ptr: NonNull::from(entry),
            index: index as u8,
            _token: PhantomData,
        })
    }

    /// Iterates over all currently active notice areas.
    pub fn active_areas(self) -> impl Iterator<Item = NoticeAreaRef<'t>> {
        self.mgr()
            .arr_notice_area_32
            .as_slice()
            .iter()
            .enumerate()
            .filter(|&(_, entry)| entry.active.get())
            .map(|(index, entry)| NoticeAreaRef {
                ptr: NonNull::from(entry),
                index: index as u8,
                _token: PhantomData,
            })
    }

    /// Number of currently active notice areas.
    pub fn active_count(self) -> usize {
        self.active_areas().count()
    }

    /// Returns the combined flags of all active notice areas overlapping the sphere `(pos, radius)`.
    pub fn query_flags(self, mut pos: cVec3, radius: f32) -> NoticeAreaFlags {
        let mgr = self.mgr();
        let query = mgr.vt().vQueryFlags;
        // SAFETY: `&Scene` prevents concurrent mutation and `vQueryFlags` only reads pool entries.
        unsafe { query(&raw const **mgr as *mut _, &mut pos, radius) }
    }
}

/// Write view of the notice area manager, valid while the `Scene` token is borrowed exclusively.
pub struct NoticeAreaManagerMut<'t> {
    inner: NoticeAreaManagerRef<'t>,
}

impl<'t> NoticeAreaManagerMut<'t> {
    fn mgr_mut(&mut self) -> &mut NoticeAreaManagerImplement {
        // SAFETY: `&mut Scene` guarantees exclusive access to the live manager for `'t`.
        unsafe { self.inner.ptr.as_mut() }
    }

    /// Returns a write view when the notice area manager is allocated and initialized.
    #[with_unchecked]
    pub fn get(_scene: &'t mut Scene<'_>) -> Option<Self> {
        // SAFETY: `&mut Scene` or caller guarantees exclusive scene-thread access.
        unsafe { NoticeAreaManagerRef::get_unchecked() }.map(|inner| Self { inner })
    }

    /// A read view that cannot outlive this write view.
    pub fn as_ref(&self) -> NoticeAreaManagerRef<'_> {
        self.inner
    }

    fn first_free_slot(&self) -> Option<usize> {
        self.inner
            .mgr()
            .arr_notice_area_32
            .as_slice()
            .iter()
            .position(|entry| !entry.active.get())
    }

    fn init_world_pos_from_base(&mut self, slot_index: usize) {
        if let Some(entry) = self.mgr_mut().arr_notice_area_32.get_mut(slot_index)
            && entry.active.get()
        {
            entry.world_pos = entry.base_pos;
        }
    }

    /// Registers a world-space notice area owned by `owner` and initializes its world position.
    pub fn register(
        &mut self,
        owner: EntityHandle,
        mut pos: cVec3,
        radius: f32,
        flags: NoticeAreaFlags,
        duration: f32,
        delay: f32,
    ) -> bool {
        let Some(slot_index) = self.first_free_slot() else {
            return false;
        };
        let Some(beh) = owner.get_behavior_mut::<Behavior>() else {
            return false;
        };
        if beh.entity_info.is_null() {
            return false;
        }
        let mgr = self.mgr_mut();
        let register_fn = mgr.vt().vRegister;
        // SAFETY: `&mut Scene` guarantees exclusive access and `beh.entity_info` is non-null.
        let ok = unsafe {
            register_fn(
                &mut **mgr,
                &mut **beh,
                &mut pos,
                radius,
                flags,
                duration,
                delay,
            )
        }
        .get();
        if ok {
            self.init_world_pos_from_base(slot_index);
        }
        ok
    }

    /// Registers a notice area attached to `owner` (or one of its bone parts) and initializes its world position.
    #[allow(clippy::too_many_arguments)]
    pub fn register_attached(
        &mut self,
        owner: EntityHandle,
        mut pos: cVec3,
        radius: f32,
        flags: NoticeAreaFlags,
        duration: f32,
        delay: f32,
        parts_no: Option<i32>,
        mut offset: cVec3,
        mut rotation: cVec3,
    ) -> bool {
        let Some(slot_index) = self.first_free_slot() else {
            return false;
        };
        let Some(beh) = owner.get_behavior_mut::<Behavior>() else {
            return false;
        };
        if beh.entity_info.is_null() {
            return false;
        }
        let owner_obj = &raw mut **beh;
        let mgr = self.mgr_mut();
        let register_fn = mgr.vt().vRegisterAttached;
        // SAFETY: `&mut Scene` guarantees exclusive access; attaching to `owner` keeps the pointer valid while the slot is active.
        let ok = unsafe {
            register_fn(
                &mut **mgr,
                owner_obj,
                &mut pos,
                radius,
                flags,
                duration,
                delay,
                owner_obj,
                parts_no.unwrap_or(-1),
                &mut offset,
                &mut rotation,
            )
        }
        .get();
        if ok {
            self.init_world_pos_from_base(slot_index);
        }
        ok
    }

    /// Clears all active notice areas from the pool.
    pub fn clear_all(&mut self) {
        let mgr = self.mgr_mut();
        let clear_fn = mgr.vt().vClearAll;
        // SAFETY: `&mut Scene` guarantees exclusive access to the live manager.
        unsafe { clear_fn(&mut **mgr) };
    }
}
