use std::ptr::null_mut;

/// Turns an `Option<&mut T>` into a raw pointer, so the object can still be reached after the
/// `Option` was moved or consumed.
pub trait SavePtr<T> {
    /// The pointer inside the `Option`, or null for `None`. It stays valid only as long as the
    /// object it points to is alive.
    fn save_ptr(&self) -> *mut T;
}

impl<T> SavePtr<T> for Option<&mut T> {
    fn save_ptr(&self) -> *mut T {
        match self {
            Some(r) => *r as *const T as *mut T,
            None => null_mut(),
        }
    }
}
