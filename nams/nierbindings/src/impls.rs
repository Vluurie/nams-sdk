use crate::bindings::Animation::Motion::{AnimationPlaybackProgress, MotionFade};
use crate::bindings::Effect::EspEmitContext;
use crate::bindings::Hw::SaveData::{
    CharacterSlots, CharacterSlotsByte, PlayerCharacterType, SettingsExt,
};
use crate::bindings::Hw::{cHeapInfo, cVec3, cVec3Unaligned};
use crate::bindings::Math::{Matrix4x4f, cVec4};
use crate::bindings::cModel::Behavior::BAB::Pl0000::Pl0000;
use crate::bindings::cModel::Behavior::BAB::{BehaviorAppBase, EItemId};
use crate::bindings::cModel::Behavior::EmBase::Em0110Container;
use crate::bindings::cModel::Behavior::Pl1010;
use crate::bindings::cModel::Behavior::{Behavior, Entity, cObj};
use crate::bindings::cModel::CharaterController::CharacterController;
use crate::bindings::cModel::Entity::EntityHandle;
use crate::bindings::cModel::cModel;
use crate::bindings::cModel::cModelWork::Camera::{CamPTUGroup, CameraInterpConfig, cCameraGame};
use crate::bindings::funcgen::Funcs::ComputeGridXZ;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    GetHighresGridNrForLocation, cVec4_Normalize, cVec4_TransformDirection,
};
use crate::bindings::hap::PuidMixin;
use crate::gameext::cmodelext::get_grid_nr;
use crate::gameext::map::GridTile;
use crate::generics::{AllocatedArray, Array, DynamicArray, StaticArray};
use crate::rtti::ClassOf;
use crate::types::canonical_f32;
use crate::zeroed_unchecked;
use core::slice;
use std::cmp::Ordering;
use std::fmt::{self, Debug, Formatter};
use std::mem::{MaybeUninit, transmute, transmute_copy, zeroed};
use std::ops::{Add, AddAssign, Deref, DerefMut, Index, IndexMut, MulAssign, Sub};
use std::ptr::{from_mut, null_mut};

impl Matrix4x4f {
    /// sets w with w_w to 1.0
    /// Equivalent to Matrix4x4f::set_w_to_vec3
    #[inline(always)]
    pub const fn set_w(&mut self, new_w: cVec4) {
        self.w.x = new_w.x;
        self.w.y = new_w.y;
        self.w.z = new_w.z;
        self.w.w = 1.0;
    }

    pub const fn new(a: cVec4, b: cVec4, c: cVec4, d: cVec4) -> Self {
        let mut ret: Matrix4x4f = unsafe { std::mem::zeroed() };

        ret.x = a;
        ret.y = b;
        ret.z = c;
        ret.w.x = d.x;
        ret.w.y = d.y;
        ret.w.z = d.z;
        ret.w.w = d.w;

        ret
    }

    pub const IDENTITY: Matrix4x4f = Matrix4x4f::new(
        cVec4::new(1.0, 0.0, 0.0, 0.0),
        cVec4::new(0.0, 1.0, 0.0, 0.0),
        cVec4::new(0.0, 0.0, 1.0, 0.0),
        cVec4::new(0.0, 0.0, 0.0, 1.0),
    );
}

impl Default for SettingsExt {
    fn default() -> Self {
        unsafe { zeroed() }
    }
}


impl Ord for cVec3 {
    fn cmp(&self, other: &Self) -> Ordering {
        canonical_f32(self.x)
            .total_cmp(&canonical_f32(other.x))
            .then_with(|| canonical_f32(self.y).total_cmp(&canonical_f32(other.y)))
            .then_with(|| canonical_f32(self.z).total_cmp(&canonical_f32(other.z)))
    }
}

impl<T: 'static + Debug, const N: usize> StaticArray<T, N> {
    /// Wires up the embedded `arr` header to point at the inline `items` buffer:
    /// vtable, item pointer, count = 0, capacity = N.
    ///
    /// # Safety
    /// `vt` must be the valid `StaticArray<T, N>` vtable address, and `self` must stay pinned while used through the header.
    pub unsafe fn init_local(&mut self, vt: usize) {
        let items_ptr = self.items.as_mut_ptr();
        self.arr.mvt = vt as *mut usize;
        self.arr.p_items = items_ptr;
        self.arr.count = 0;
        self.arr.size = N;
    }
}

impl<T: 'static + Debug, const N: usize> Deref for StaticArray<T, N> {
    type Target = Array<T>;

    fn deref(&self) -> &Self::Target {
        &self.arr
    }
}
impl<T: 'static + Debug> Deref for DynamicArray<T> {
    type Target = Array<T>;

    fn deref(&self) -> &Self::Target {
        &self.arr
    }
}
impl<T: 'static + Debug> Deref for AllocatedArray<T> {
    type Target = Array<T>;

    fn deref(&self) -> &Self::Target {
        &self.arr
    }
}

impl<T: 'static + Debug, const N: usize> DerefMut for StaticArray<T, N> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.arr
    }
}
impl<T: 'static + Debug> DerefMut for DynamicArray<T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.arr
    }
}
impl<T: 'static + Debug> DerefMut for AllocatedArray<T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.arr
    }
}

impl<T: 'static + Debug> Index<usize> for Array<T> {
    type Output = T;

    fn index(&self, index: usize) -> &Self::Output {
        assert!(
            !self.p_items.is_null() && index < self.count,
            "Array index {index} out of bounds (len {})",
            self.count
        );
        // SAFETY: `p_items` is non-null and `index < count`, within initialized elements.
        unsafe { &*self.p_items.add(index) }
    }
}

impl<T: 'static + Debug> IndexMut<usize> for Array<T> {
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        assert!(
            !self.p_items.is_null() && index < self.count,
            "Array index {index} out of bounds (len {})",
            self.count
        );
        // SAFETY: `p_items` is non-null and `index < count`, within initialized elements.
        unsafe { &mut *self.p_items.add(index) }
    }
}

impl Deref for Pl1010 {
    type Target = BehaviorAppBase;

    fn deref(&self) -> &Self::Target {
        &self.bse
    }
}
impl DerefMut for Pl1010 {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.bse
    }
}
impl Deref for Em0110Container {
    type Target = BehaviorAppBase;

    fn deref(&self) -> &Self::Target {
        &self.parent
    }
}
impl DerefMut for Em0110Container {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.parent
    }
}
impl Deref for Pl0000 {
    type Target = BehaviorAppBase;

    fn deref(&self) -> &Self::Target {
        &self.BehaviorAppBase
    }
}
impl DerefMut for Pl0000 {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.BehaviorAppBase
    }
}
impl Deref for BehaviorAppBase {
    type Target = Behavior;

    fn deref(&self) -> &Self::Target {
        &self.Behavior
    }
}
impl DerefMut for BehaviorAppBase {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.Behavior
    }
}
impl Deref for Behavior {
    type Target = cObj;

    fn deref(&self) -> &Self::Target {
        &self.cObj
    }
}
impl DerefMut for Behavior {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.cObj
    }
}
impl Deref for cObj {
    type Target = cModel;

    fn deref(&self) -> &Self::Target {
        &self.cModel
    }
}
impl DerefMut for cObj {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.cModel
    }
}
impl Debug for PuidMixin {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.debug_struct("PuidMixin").finish_non_exhaustive()
    }
}

impl<T: 'static + Debug> Array<T> {
    /// Initializes the array header as an empty dynamic array with vtable `vt`.
    ///
    /// # Safety
    /// `vt` must be the valid `DynamicArray<T>` vtable address, and any prior owned storage must already be freed.
    pub unsafe fn init_dynamic(&mut self, vt: usize) {
        self.mvt = vt as *mut usize;
        self.p_items = null_mut();
        self.count = 0;
        self.size = 0;
    }

    pub fn insert(&mut self, newval: &T) -> bool {
        unsafe {
            let f = *self
                .mvt
                .add(2)
                .cast::<unsafe extern "C" fn(&mut Array<T>, &T) -> bool>();
            f(self, newval)
        }
    }
    pub fn reserve(&mut self, newlen: usize) -> bool {
        unsafe {
            let f = *self
                .mvt
                .add(4)
                .cast::<unsafe extern "C" fn(&mut Array<T>, usize) -> bool>();
            f(self, newlen)
        }
    }
    pub fn size(&self) -> usize {
        unsafe {
            let f = *self
                .mvt
                .add(1)
                .cast::<unsafe extern "C" fn(&Array<T>) -> usize>();
            f(self)
        }
    }

    #[inline(always)]
    pub fn len(&self) -> usize {
        self.count
    }

    pub fn remove(&mut self, index: usize) -> Option<T> {
        if index >= self.count {
            return None;
        }

        let removed = unsafe { std::ptr::read(self.p_items.add(index)) };

        let shift_count = self.count - index - 1;
        if shift_count > 0 {
            unsafe {
                std::ptr::copy(
                    self.p_items.add(index + 1),
                    self.p_items.add(index),
                    shift_count,
                );
            }
        }

        self.count -= 1;

        Some(removed)
    }

    pub fn sort_by<F>(&mut self, mut compare: F)
    where
        F: FnMut(&T, &T) -> Ordering,
    {
        if self.p_items.is_null() || self.is_empty() {
            return;
        }
        unsafe {
            let slice = slice::from_raw_parts_mut(self.p_items, self.len());
            slice.sort_by(&mut compare);
        }
    }

    #[inline(always)]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn get(&self, index: usize) -> Option<&T> {
        if !self.p_items.is_null() && index < self.len() {
            unsafe { Some(&*self.p_items.add(index)) }
        } else {
            None
        }
    }

    pub fn get_mut(&mut self, index: usize) -> Option<&mut T> {
        if !self.p_items.is_null() && index < self.len() {
            unsafe { Some(&mut *self.p_items.add(index)) }
        } else {
            None
        }
    }

    pub fn first(&self) -> Option<&T> {
        self.get(0)
    }

    pub fn last(&self) -> Option<&T> {
        if self.is_empty() {
            None
        } else {
            self.get(self.len() - 1)
        }
    }

    pub fn contains(&self, x: &T) -> bool
    where
        T: PartialEq,
    {
        self.as_slice().contains(x)
    }

    pub fn as_slice(&self) -> &[T] {
        if self.p_items.is_null() || self.is_empty() {
            return &[];
        }
        unsafe { std::slice::from_raw_parts(self.p_items, self.len()) }
    }

    pub fn as_mut_slice(&mut self) -> &mut [T] {
        if self.p_items.is_null() || self.is_empty() {
            return &mut [];
        }
        unsafe { std::slice::from_raw_parts_mut(self.p_items, self.len()) }
    }

    pub fn clear(&mut self) {
        self.truncate(0);
    }

    /// Resets `count` to zero when storage is allocated and non-empty (matches the game's
    /// inlined clear on arrays of plain values / pointers).
    #[inline(always)]
    pub fn clear_if_allocated(&mut self)
    where
        T: Copy,
    {
        if !self.p_items.is_null() && self.count != 0 {
            self.count = 0;
        }
    }

    /// Resets vtable, clears element count, and detaches backing storage without freeing.
    ///
    /// # Safety
    /// `base_vt` must be the matching base array vtable pointer and storage must be owned elsewhere.
    #[inline]
    pub unsafe fn reset_with_vtable(&mut self, base_vt: *mut usize) {
        let prev_items = self.p_items;
        self.mvt = base_vt;
        self.p_items = null_mut();
        self.size = 0;
        if !prev_items.is_null() && self.count != 0 {
            self.count = 0;
        }
    }

    /// Drops every element and returns heap-allocated element storage to the allocator, leaving the
    /// array without capacity.
    ///
    /// # Safety
    /// `self.p_items` must be null or point to uniquely owned `cHeapInfo` storage (never call on an
    /// inline `StaticArray` buffer).
    pub unsafe fn free_storage(&mut self) {
        self.clear();
        if !self.p_items.is_null() {
            // SAFETY: caller guarantees `p_items` was heap-allocated and uniquely owned.
            unsafe { cHeapInfo::free(self.p_items) };
            self.p_items = null_mut();
            self.size = 0;
        }
    }

    /// How many elements fit before an insert starts failing.
    #[inline(always)]
    pub fn capacity(&self) -> usize {
        self.size
    }

    /// Points the array at `items`/`capacity`, moving the elements it already holds over. The old
    /// storage is left alone — use this for arrays whose buffer is inline in a global (the game's
    /// `StaticArray`s), where freeing it would corrupt the surrounding struct.
    ///
    /// # Safety
    /// `items` must be writable for `capacity` elements and outlive the array.
    pub unsafe fn rebind_storage(&mut self, items: *mut T, capacity: usize) {
        assert!(!items.is_null() && capacity >= self.count);
        if !self.p_items.is_null() && self.count != 0 {
            unsafe { std::ptr::copy_nonoverlapping(self.p_items, items, self.count) };
        }
        self.p_items = items;
        self.size = capacity;
    }

    /// Appends an element initialized in place by `init` when capacity remains.
    pub fn push_with(&mut self, init: impl FnOnce(&mut T)) -> bool {
        if self.p_items.is_null() || self.count >= self.size {
            return false;
        }
        // SAFETY: `p_items` is non-null and `count < size`, within allocated storage.
        unsafe { init(&mut *self.p_items.add(self.count)) };
        self.count += 1;
        true
    }

    pub fn truncate(&mut self, len: usize) {
        if len < self.len() {
            let current_len = self.len();
            for i in len..current_len {
                unsafe {
                    std::ptr::drop_in_place(self.p_items.add(i));
                }
            }
            self.count = len;
        }
    }
}

pub struct NierArrayIterator<'a, T: 'static + Debug> {
    count: usize,
    array: &'a Array<T>,
}

impl<'a, T: 'static + Debug> IntoIterator for &'a Array<T> {
    type Item = &'a T;

    type IntoIter = NierArrayIterator<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        NierArrayIterator {
            count: 0,
            array: self,
        }
    }
}

impl<'a, T: 'static + Debug, const N: usize> IntoIterator for &'a StaticArray<T, N> {
    type Item = &'a T;

    type IntoIter = NierArrayIterator<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        NierArrayIterator {
            count: 0,
            array: self,
        }
    }
}

impl<'a, T: 'static + Debug> IntoIterator for &'a DynamicArray<T> {
    type Item = &'a T;

    type IntoIter = NierArrayIterator<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        NierArrayIterator {
            count: 0,
            array: self,
        }
    }
}

impl<'a, T: 'static + Debug> IntoIterator for &'a AllocatedArray<T> {
    type Item = &'a T;

    type IntoIter = NierArrayIterator<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        NierArrayIterator {
            count: 0,
            array: self,
        }
    }
}

impl<'a, T: 'static + Debug> Iterator for NierArrayIterator<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<Self::Item> {
        self.count += 1;
        let length = self.array.len();

        if self.count - 1 < length {
            Some(&self.array[self.count - 1])
        } else {
            None
        }
    }
}

//############### MUTABLE #############################################################
pub struct NierArrayMutIterator<'a, T: 'static + Debug> {
    count: usize,
    array: &'a mut Array<T>,
}

impl<'a, T: 'static + Debug> IntoIterator for &'a mut Array<T> {
    type Item = &'a mut T;

    type IntoIter = NierArrayMutIterator<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        NierArrayMutIterator {
            count: 0,
            array: self,
        }
    }
}

impl<'a, T: 'static + Debug, const N: usize> IntoIterator for &'a mut StaticArray<T, N> {
    type Item = &'a mut T;

    type IntoIter = NierArrayMutIterator<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        NierArrayMutIterator {
            count: 0,
            array: self,
        }
    }
}

impl<'a, T: 'static + Debug> IntoIterator for &'a mut DynamicArray<T> {
    type Item = &'a mut T;

    type IntoIter = NierArrayMutIterator<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        NierArrayMutIterator {
            count: 0,
            array: self,
        }
    }
}

impl<'a, T: 'static + Debug> IntoIterator for &'a mut AllocatedArray<T> {
    type Item = &'a mut T;

    type IntoIter = NierArrayMutIterator<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        NierArrayMutIterator {
            count: 0,
            array: self,
        }
    }
}

impl<'a, T: 'static + Debug> Iterator for NierArrayMutIterator<'a, T> {
    type Item = &'a mut T;

    fn next(&mut self) -> Option<Self::Item> {
        self.count += 1;
        let length = self.array.len();

        if self.count - 1 < length {
            let ptr = from_mut(&mut self.array[self.count - 1]);
            // SAFETY: each yielded index is distinct and stays within `self.array` for `'a`.
            Some(unsafe { &mut *ptr })
        } else {
            None
        }
    }
}

//###########################################################################

impl Add<cVec3> for cVec3 {
    type Output = cVec3;

    fn add(self, rhs: cVec3) -> Self::Output {
        let mut result = MaybeUninit::<Self>::uninit();
        let ptr = result.as_mut_ptr();
        unsafe {
            (*ptr).x = self.x + rhs.x;
            (*ptr).y = self.y + rhs.y;
            (*ptr).z = self.z + rhs.z;
            (*ptr).w = self.w + rhs.w;

            result.assume_init()
        }
    }
}

impl Add<cVec4> for cVec3 {
    type Output = cVec3;

    fn add(self, rhs: cVec4) -> Self::Output {
        let mut result = MaybeUninit::<cVec3>::uninit();
        let ptr = result.as_mut_ptr();
        unsafe {
            (*ptr).x = self.x + rhs.x;
            (*ptr).y = self.y + rhs.y;
            (*ptr).z = self.z + rhs.z;
            (*ptr).w = self.w + rhs.w;

            result.assume_init()
        }
    }
}

impl Default for CameraInterpConfig {
    fn default() -> Self {
        unsafe { zeroed_unchecked() }
    }
}
impl Default for CamPTUGroup {
    fn default() -> Self {
        unsafe { zeroed_unchecked() }
    }
}
impl Default for AnimationPlaybackProgress {
    fn default() -> Self {
        unsafe { zeroed_unchecked() }
    }
}
impl Default for MotionFade {
    fn default() -> Self {
        unsafe { zeroed_unchecked() }
    }
}
impl Add<cVec4> for cVec4 {
    type Output = cVec4;

    fn add(self, rhs: cVec4) -> Self::Output {
        cVec4::new(
            self.x + rhs.x,
            self.y + rhs.y,
            self.z + rhs.z,
            self.w + rhs.w,
        )
    }
}
impl Add<cVec3> for cVec4 {
    type Output = cVec4;

    fn add(self, rhs: cVec3) -> Self::Output {
        cVec4::new(
            self.x + rhs.x,
            self.y + rhs.y,
            self.z + rhs.z,
            self.w + rhs.w,
        )
    }
}
impl AddAssign<cVec4> for cVec4 {
    fn add_assign(&mut self, rhs: cVec4) {
        *self = cVec4::new(
            self.x + rhs.x,
            self.y + rhs.y,
            self.z + rhs.z,
            self.w + rhs.w,
        );
    }
}
impl MulAssign<f32> for cVec4 {
    fn mul_assign(&mut self, rhs: f32) {
        *self = (*self) * rhs;
    }
}
impl MulAssign<f32> for cVec3 {
    fn mul_assign(&mut self, rhs: f32) {
        *self = (*self) * rhs;
    }
}
impl Sub<cVec4> for cVec4 {
    type Output = cVec4;

    fn sub(self, rhs: cVec4) -> Self::Output {
        cVec4::new(
            self.x - rhs.x,
            self.y - rhs.y,
            self.z - rhs.z,
            self.w - rhs.w,
        )
    }
}

impl PartialOrd for cVec3 {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl std::ops::Div<f32> for cVec3 {
    type Output = Self;

    fn div(self, rhs: f32) -> Self::Output {
        let mut result = MaybeUninit::<Self>::uninit();
        let ptr = result.as_mut_ptr();
        unsafe {
            (*ptr).x = self.x / rhs;
            (*ptr).y = self.y / rhs;
            (*ptr).z = self.z / rhs;
            (*ptr).w = self.w / rhs;

            result.assume_init()
        }
    }
}

impl AsRef<cVec3> for cVec4 {
    #[inline(always)]
    fn as_ref(&self) -> &cVec3 {
        unsafe { transmute(self) }
    }
}
impl AsMut<cVec3> for cVec4 {
    #[inline(always)]
    fn as_mut(&mut self) -> &mut cVec3 {
        unsafe { transmute(self) }
    }
}
impl AsRef<cVec4> for cVec3 {
    #[inline(always)]
    fn as_ref(&self) -> &cVec4 {
        unsafe { transmute(self) }
    }
}
impl AsMut<cVec4> for cVec3 {
    #[inline(always)]
    fn as_mut(&mut self) -> &mut cVec4 {
        unsafe { transmute(self) }
    }
}

impl std::ops::Div<f32> for cVec4 {
    type Output = Self;

    fn div(self, rhs: f32) -> Self::Output {
        cVec4::new(self.x / rhs, self.y / rhs, self.z / rhs, self.w / rhs)
    }
}
impl From<cVec3> for [f32; 3] {
    fn from(val: cVec3) -> Self {
        [val.x, val.y, val.z]
    }
}

impl std::ops::Mul<f32> for cVec3 {
    type Output = Self;

    fn mul(self, rhs: f32) -> Self::Output {
        cVec3::new(self.x * rhs, self.y * rhs, self.z * rhs)
    }
}
impl std::ops::Sub<Self> for cVec3 {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        let mut result = MaybeUninit::<Self>::uninit();
        let ptr = result.as_mut_ptr();
        unsafe {
            (*ptr).x = self.x - rhs.x;
            (*ptr).y = self.y - rhs.y;
            (*ptr).z = self.z - rhs.z;
            (*ptr).w = self.w - rhs.w;

            result.assume_init()
        }
    }
}
impl std::ops::Sub<cVec4> for cVec3 {
    type Output = Self;

    fn sub(self, rhs: cVec4) -> Self::Output {
        let mut result = MaybeUninit::<Self>::uninit();
        let ptr = result.as_mut_ptr();
        unsafe {
            (*ptr).x = self.x - rhs.x;
            (*ptr).y = self.y - rhs.y;
            (*ptr).z = self.z - rhs.z;
            (*ptr).w = self.w - rhs.w;

            result.assume_init()
        }
    }
}
impl std::ops::Sub<cVec3> for cVec4 {
    type Output = Self;

    fn sub(self, rhs: cVec3) -> Self::Output {
        let mut result = MaybeUninit::<Self>::uninit();
        let ptr = result.as_mut_ptr();
        unsafe {
            (*ptr).x = self.x - rhs.x;
            (*ptr).y = self.y - rhs.y;
            (*ptr).z = self.z - rhs.z;
            (*ptr).w = self.w - rhs.w;

            result.assume_init()
        }
    }
}
impl std::ops::AddAssign<Self> for cVec3 {
    fn add_assign(&mut self, rhs: Self) {
        *self = *self + rhs;
    }
}
impl std::ops::AddAssign<cVec4> for cVec3 {
    fn add_assign(&mut self, rhs: cVec4) {
        *self = *self + rhs;
    }
}
impl From<&cVec3> for &cVec4 {
    fn from(value: &cVec3) -> Self {
        unsafe { transmute(value) }
    }
}
impl From<&cVec4> for &cVec3 {
    fn from(value: &cVec4) -> Self {
        unsafe { transmute(value) }
    }
}
impl From<&mut cVec3> for &mut cVec4 {
    fn from(value: &mut cVec3) -> Self {
        unsafe { transmute(value) }
    }
}
impl From<&mut cVec4> for &mut cVec3 {
    fn from(value: &mut cVec4) -> Self {
        unsafe { transmute(value) }
    }
}
impl From<&mut cVec3> for *mut cVec4 {
    fn from(value: &mut cVec3) -> Self {
        from_mut(value).cast::<cVec4>()
    }
}

impl From<&mut cVec4> for *mut cVec3 {
    fn from(value: &mut cVec4) -> Self {
        from_mut(value).cast::<cVec3>()
    }
}

impl std::ops::SubAssign<Self> for cVec3 {
    fn sub_assign(&mut self, rhs: Self) {
        *self = *self - rhs;
    }
}

impl std::ops::Mul<f32> for cVec4 {
    type Output = Self;

    fn mul(self, rhs: f32) -> Self::Output {
        cVec4::new(self.x * rhs, self.y * rhs, self.z * rhs, self.w * rhs)
    }
}

impl Default for EItemId {
    fn default() -> Self {
        unsafe { Self::new_unchecked(0) }
    }
}

impl cVec3Unaligned {
    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        let arr = [0u8; size_of::<cVec3Unaligned>()];
        let mut res: cVec3Unaligned = unsafe { transmute(arr) };
        res.x = x;
        res.y = y;
        res.z = z;
        res
    }

    ///Extends the cVec3 to cVec4 by appending a the default value 1.0 for the w component
    pub const fn extend(self) -> cVec4 {
        cVec4::new(self.x, self.y, self.z, 1.0)
    }

    pub const ONE: Self = cVec3Unaligned::new(1.0, 1.0, 1.0);
    pub const UP: Self = cVec3Unaligned::new(0.0, 1.0, 0.0);
    pub const ZERO: Self = cVec3Unaligned::new(0.0, 0.0, 0.0);
}

impl From<cVec3> for cVec3Unaligned {
    fn from(value: cVec3) -> Self {
        cVec3Unaligned::new(value.x, value.y, value.z)
    }
}
impl From<cVec3Unaligned> for cVec3 {
    fn from(value: cVec3Unaligned) -> Self {
        cVec3::new(value.x, value.y, value.z)
    }
}

#[derive(PartialEq, Eq)]
pub enum GridResolution {
    High,
    Low,
}

impl From<cVec4> for cVec3 {
    fn from(v: cVec4) -> Self {
        unsafe { transmute(v) }
    }
}

impl From<cVec3> for cVec4 {
    #[inline(always)]
    fn from(v: cVec3) -> Self {
        unsafe { transmute(v) }
    }
}

impl cVec3 {
    /// True when x, y and z are all 0.0 (either sign).
    #[inline(always)]
    pub const fn is_zero_xyz(&self) -> bool {
        self.x == 0.0 && self.y == 0.0 && self.z == 0.0
    }

    /// True when x, y and z are all finite numbers.
    #[inline(always)]
    pub fn is_finite(&self) -> bool {
        self.x.is_finite() && self.y.is_finite() && self.z.is_finite()
    }

    #[inline(always)]
    pub fn cross(self, other: cVec3) -> cVec3 {
        let mut result = cVec3::new(
            self.y * other.z - self.z * other.y,
            self.z * other.x - self.x * other.z,
            self.x * other.y - self.y * other.x,
        );
        result.w = 0.0;
        result
    }

    /// True when any of x, y, or z differs (including NaN), matching SSE `cmpeqps` + `movmskps & 7 != 7`.
    #[inline(always)]
    pub const fn not_equals_xyz(&self, other: &Self) -> bool {
        !(self.x == other.x && self.y == other.y && self.z == other.z)
    }

    #[inline(always)]
    #[allow(deprecated)]
    pub fn normalize(&mut self) {
        let ptr = from_mut(self).cast::<cVec4>();
        // SAFETY: cVec3 and cVec4 share identical 16-byte layout and alignment.
        unsafe { cVec4_Normalize(ptr, ptr) }
    }

    #[inline(always)]
    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        let arr = [0u8; size_of::<cVec3>()];
        let mut res: cVec3 = unsafe { transmute(arr) };
        res.x = x;
        res.y = y;
        res.z = z;
        res.w = 1.0;
        res
    }

    pub const fn to_array(&self) -> [f32; 3] {
        [self.x, self.y, self.z]
    }

    pub const ONE: Self = cVec3::new(1.0, 1.0, 1.0);
    pub const UP: Self = cVec3::new(0.0, 1.0, 0.0);

    pub const ZERO: Self = cVec3::new(0.0, 0.0, 0.0);

    #[inline(always)]
    pub fn round(self) -> Self {
        let mut ret = self;
        ret.x = self.x.round();
        ret.y = self.y.round();
        ret.z = self.z.round();
        ret
    }

    #[allow(deprecated)]
    pub fn get_grid_nr(&self) -> u32 {
        let mut position = *self;
        // SAFETY: position is an aligned cVec3 and lives through the call.
        unsafe { GetHighresGridNrForLocation(&mut position) }
    }

    ///Extends the cVec3 to cVec4 by appending a the default value 1.0 for the w component
    pub const fn extend(self) -> cVec4 {
        cVec4::new(self.x, self.y, self.z, 1.0)
    }

    pub fn get_grid_info(&self, res: GridResolution) -> GridTile {
        let mut q = i32::MIN;
        let mut r = i32::MIN;
        let mut out_center = cVec3::ZERO;
        let mut pos: cVec4 = (*self).into();
        // SAFETY: out_center, q, r, and pos are valid stack locals for ComputeGridXZ.
        let roomnr = unsafe {
            ComputeGridXZ(&mut out_center, &mut q, &mut r, &mut pos);

            get_grid_nr(q, r, res == GridResolution::Low)
        };

        GridTile::new(roomnr, out_center)
    }

    pub fn grids_within(&self, max_dist: f32) -> Vec<GridTile> {
        let center = self.get_grid_info(GridResolution::High);
        let mut result = vec![center];
        if !max_dist.is_finite() || max_dist <= 0.0 {
            return result;
        }
        let max_rings = ((max_dist + 100.0) / 150.0).ceil().clamp(0.0, 32.0) as i32;
        for radius in 1..=max_rings {
            for tile in center.ring(radius, false) {
                if tile.center().distance_horizontal_plane(self) < max_dist {
                    result.push(tile);
                }
            }
        }
        result
    }

    pub fn distance(&self, other: &Self) -> f32 {
        let dx = self.x - other.x;
        let dy = self.y - other.y;
        let dz = self.z - other.z;
        (dx * dx + dz * dz + dy * dy).sqrt()
    }
    pub fn distance_squared(&self, other: &Self) -> f32 {
        let dx = self.x - other.x;
        let dy = self.y - other.y;
        let dz = self.z - other.z;
        dx * dx + dy * dy + dz * dz
    }
    pub fn distance_horizontal_plane(&self, other: &Self) -> f32 {
        ((self.x - other.x).powi(2) + (self.z - other.z).powi(2)).sqrt()
    }
    pub const fn distance_horizontal_plane_squared(&self, other: &Self) -> f32 {
        ((self.x - other.x) * (self.x - other.x)) + ((self.z - other.z) * (self.z - other.z))
    }
    pub fn length(&self) -> f32 {
        ((self.x * self.x) + (self.z * self.z) + (self.y * self.y)).sqrt()
    }
    pub const fn squared_sum(&self) -> f32 {
        (self.x * self.x) + (self.y * self.y) + (self.z * self.z)
    }
}

impl Default for cVec3 {
    fn default() -> Self {
        Self::ZERO
    }
}
impl Default for cVec3Unaligned {
    fn default() -> Self {
        Self::ZERO
    }
}
impl Default for cVec4 {
    fn default() -> Self {
        Self::new(0.0, 0.0, 0.0, 1.0)
    }
}

impl cVec4 {
    pub fn length(&self) -> f32 {
        ((self.x * self.x) + (self.y * self.y) + (self.z * self.z) + (self.w * self.w)).sqrt()
    }

    #[inline(always)]
    pub const fn new(x: f32, y: f32, z: f32, w: f32) -> Self {
        let arr = [0u8; size_of::<cVec4>()];
        let mut res: cVec4 = unsafe { transmute(arr) };
        res.x = x;
        res.y = y;
        res.z = z;
        res.w = w;
        res
    }

    /// True when x, y, z and w are all finite numbers.
    #[inline(always)]
    pub fn is_finite(&self) -> bool {
        self.x.is_finite() && self.y.is_finite() && self.z.is_finite() && self.w.is_finite()
    }

    #[allow(deprecated)]
    pub fn normalize(&mut self) {
        let ptr = from_mut(self);
        // SAFETY: ptr references a valid mutable cVec4 for the duration of the call.
        unsafe { cVec4_Normalize(ptr, ptr) }
    }

    /// Packed 0xAARRGGBB. Channels normalised to 0.0..=1.0; stored as
    /// `(r, g, b, a)` to match the rendering convention used everywhere else
    /// (`m_vTint`, `m_vColor`, mesh color overrides).
    pub const fn from_argb(argb: u32) -> Self {
        let a = ((argb >> 24) & 0xff) as f32 / 255.0;
        let r = ((argb >> 16) & 0xff) as f32 / 255.0;
        let g = ((argb >> 8) & 0xff) as f32 / 255.0;
        let b = (argb & 0xff) as f32 / 255.0;
        Self::new(r, g, b, a)
    }

    pub fn from_argb_hex(hex: &str) -> Option<Self> {
        let digits = hex.trim().trim_start_matches('#');
        if digits.len() != 8 {
            return None;
        }
        u32::from_str_radix(digits, 16).ok().map(Self::from_argb)
    }

    /// `RRGGBB` with alpha 1.0, or `AARRGGBB`.
    pub fn from_rgb_hex(hex: &str) -> Option<Self> {
        let digits = hex.trim().trim_start_matches('#');
        match digits.len() {
            6 => u32::from_str_radix(digits, 16)
                .ok()
                .map(|rgb| Self::from_argb(0xff00_0000 | rgb)),
            8 => Self::from_argb_hex(digits),
            _ => None,
        }
    }

    /// Packs an RGBA `[f32; 4]` back into 0xAARRGGBB. Channels are clamped to
    /// 0.0..=1.0. Inverse of [`cVec4::from_argb`].
    pub fn rgba_to_argb(c: [f32; 4]) -> u32 {
        let r = (c[0].clamp(0.0, 1.0) * 255.0) as u32;
        let g = (c[1].clamp(0.0, 1.0) * 255.0) as u32;
        let b = (c[2].clamp(0.0, 1.0) * 255.0) as u32;
        let a = (c[3].clamp(0.0, 1.0) * 255.0) as u32;
        (a << 24) | (r << 16) | (g << 8) | b
    }

    pub const fn to_array(&self) -> [f32; 4] {
        [self.x, self.y, self.z, self.w]
    }

    pub const fn truncate(&self) -> cVec3 {
        cVec3::new(self.x, self.y, self.z)
    }

    pub const fn one() -> Self {
        cVec4::new(1.0, 1.0, 1.0, 1.0)
    }

    pub const fn zero() -> Self {
        cVec4::new(0.0, 0.0, 0.0, 0.0)
    }

    /// True when x, y and z are all 0.0 (either sign).
    #[inline(always)]
    pub const fn is_zero_xyz(&self) -> bool {
        self.x == 0.0 && self.y == 0.0 && self.z == 0.0
    }

    /// Returns a copy with x, y and z replaced and w preserved.
    #[inline(always)]
    pub const fn with_xyz(self, x: f32, y: f32, z: f32) -> Self {
        Self::new(x, y, z, self.w)
    }

    /// Sets x, y and z in place while preserving w.
    #[inline(always)]
    pub const fn set_xyz(&mut self, x: f32, y: f32, z: f32) {
        self.x = x;
        self.y = y;
        self.z = z;
    }

    /// Four-lane sum matching SSE `ADDPS`.
    #[inline(always)]
    pub const fn add_lanes(self, other: Self) -> Self {
        Self::new(
            self.x + other.x,
            self.y + other.y,
            self.z + other.z,
            self.w + other.w,
        )
    }

    /// Four-lane difference matching SSE `SUBPS`.
    #[inline(always)]
    pub const fn sub_lanes(self, other: Self) -> Self {
        Self::new(
            self.x - other.x,
            self.y - other.y,
            self.z - other.z,
            self.w - other.w,
        )
    }

    /// Four-lane scalar product matching SSE `MULPS`.
    #[inline(always)]
    pub const fn scale_lanes(self, scalar: f32) -> Self {
        Self::new(
            self.x * scalar,
            self.y * scalar,
            self.z * scalar,
            self.w * scalar,
        )
    }

    /// Four-lane component-wise product matching SSE `MULPS`.
    #[inline(always)]
    pub const fn mul_lanes(self, other: Self) -> Self {
        Self::new(
            self.x * other.x,
            self.y * other.y,
            self.z * other.z,
            self.w * other.w,
        )
    }

    /// Scales all four lanes by `length / xyz_length`, matching `Vec3_ScaleToLength`.
    #[inline(always)]
    pub fn scale_to_length(self, length: f32) -> Self {
        self.scale_lanes(length / self.truncate().length())
    }

    /// True when any of x, y, or z differs (including NaN), matching SSE `cmpeqps` + `movmskps & 7 != 7`.
    #[inline(always)]
    pub const fn not_equals_xyz(&self, other: &Self) -> bool {
        !(self.x == other.x && self.y == other.y && self.z == other.z)
    }

    /// In-place initialiser game uses
    #[deprecated = "just assign the vec: (let) vec = cVec4::new(x,y,z,w);"]
    pub fn assign_xyzw(&mut self, x: f32, y: f32, z: f32, w: f32) {
        *self = Self::new(x, y, z, w);
    }

    /// Copies every component from `src` into `self`.
    #[deprecated = "just assign the vec: (let) vec = vec2;"]
    pub fn copy_from(&mut self, src: &mut cVec4) {
        *self = *src;
    }

    /// equivalent to `self = matrix * src`.
    #[allow(deprecated)]
    pub fn transform_from(&mut self, src: &mut cVec3, matrix: &mut Matrix4x4f) {
        // SAFETY: self, src, and matrix are valid aligned mutable references.
        unsafe { cVec4_TransformDirection(self, src, matrix) };
    }

    /// `self = a + b`, component-wise.
    pub fn add_into(&mut self, a: &mut cVec4, b: &mut cVec4) {
        *self = a.add_lanes(*b);
    }

    pub fn round(&self) -> Self {
        let mut ret = *self;
        ret.x = self.x.round();
        ret.y = self.y.round();
        ret.z = self.z.round();
        ret.w = self.w.round();
        ret
    }
}

impl Clone for cCameraGame {
    fn clone(&self) -> Self {
        unsafe { transmute_copy(self) }
    }
}
impl Clone for CharacterController {
    fn clone(&self) -> Self {
        unsafe { transmute_copy(self) }
    }
}

impl Default for Matrix4x4f {
    fn default() -> Self {
        unsafe { transmute([0u8; size_of::<Self>()]) }
    }
}
impl From<EntityHandle> for usize {
    fn from(value: EntityHandle) -> Self {
        value.handle as usize
    }
}
impl From<EntityHandle> for u32 {
    fn from(value: EntityHandle) -> Self {
        value.handle
    }
}
impl std::fmt::Debug for EntityHandle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let extra = if let Some(behav) = self.get_behavior::<Behavior>() {
            format!(
                " -> type {} objID: [{:?}] name: {:?}",
                behav.class_name(),
                behav.objID,
                behav.get_entity().get_name()
            )
        } else {
            "".to_owned()
        };
        write!(f, "EntityHandle ({:#x?}{extra})", self.handle,)
    }
}

impl std::fmt::Debug for Entity {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Entity")
            .field("handle", &self.handle.handle)
            .finish()
    }
}

impl Clone for EspEmitContext {
    fn clone(&self) -> Self {
        unsafe { transmute_copy(self) }
    }
}

macro_rules! character_slots_access {
    ($slots:ty, $value:ty) => {
        impl $slots {
            pub fn get(&self, character: PlayerCharacterType) -> Option<&$value> {
                match character {
                    PlayerCharacterType::_2B => Some(&self._2b),
                    PlayerCharacterType::_9S => Some(&self._9s),
                    PlayerCharacterType::A2 => Some(&self.a2),
                    _ => None,
                }
            }

            pub fn get_mut(&mut self, character: PlayerCharacterType) -> Option<&mut $value> {
                match character {
                    PlayerCharacterType::_2B => Some(&mut self._2b),
                    PlayerCharacterType::_9S => Some(&mut self._9s),
                    PlayerCharacterType::A2 => Some(&mut self.a2),
                    _ => None,
                }
            }
        }
    };
}

character_slots_access!(CharacterSlots, u32);
character_slots_access!(CharacterSlotsByte, u8);
