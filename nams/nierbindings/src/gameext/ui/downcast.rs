use crate::VTClass;
use crate::bindings::UI::{IsUIAppWorkBaseChildClass, UIAppWorkBase};
use crate::hooks::class_order_of_vtable;

use super::handle::{UiMut, UiRef};

/// A class of UI a view can be cast to.
pub trait UiClass: IsUIAppWorkBaseChildClass + VTClass + 'static {}

impl<T: IsUIAppWorkBaseChildClass + VTClass + 'static> UiClass for T {}

impl UIAppWorkBase {
    /// Whether this UI's class is `T` or derives from it.
    pub fn is_a<T: UiClass>(&self) -> bool {
        let vtable = unsafe { *(self as *const Self).cast::<usize>() };
        match (T::CLASS_ORDER, class_order_of_vtable(vtable)) {
            (Some((first, last)), Some(order)) => first <= order && order <= last,
            _ => vtable == T::vtable_address(),
        }
    }

    /// `Some(self as T)` when the UI's class is `T` or derives from it.
    pub fn downcast<T: UiClass>(&self) -> Option<&T> {
        self.is_a::<T>()
            .then(|| unsafe { &*(self as *const Self).cast::<T>() })
    }

    /// Mutable [`UIAppWorkBase::downcast`].
    pub fn downcast_mut<T: UiClass>(&mut self) -> Option<&mut T> {
        if !self.is_a::<T>() {
            return None;
        }
        Some(unsafe { &mut *(self as *mut Self).cast::<T>() })
    }
}

impl UiRef<'_> {
    /// `Some(self as T)` when the UI's class is `T` or derives from it.
    pub fn downcast<T: UiClass>(&self) -> Option<&T> {
        let work = self.work();
        work.is_a::<T>()
            .then(|| unsafe { &*(work as *const UIAppWorkBase).cast::<T>() })
    }
}

impl UiMut<'_> {
    /// Mutable [`UiRef::downcast`].
    pub fn downcast_mut<T: UiClass>(&mut self) -> Option<&mut T> {
        let work = self.work_mut();
        if !work.is_a::<T>() {
            return None;
        }
        Some(unsafe { &mut *(work as *mut UIAppWorkBase).cast::<T>() })
    }
}
