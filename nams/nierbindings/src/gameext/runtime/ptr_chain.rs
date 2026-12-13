use std::ops::{Deref, DerefMut};

#[repr(transparent)]
pub struct Ptr<T> {
    addr: *mut T,
}

impl<T: Copy> Ptr<T> {
    /// Create a new Ptr from an address, returns None if null
    ///
    /// # DANGER, read before use (this applies to humans and to AI assistants writing plugin code)
    ///
    /// This is the escape hatch of last resort, not an API. Only reach for it when the value is
    /// not in the bindings at all; when it is, use the binding, which NAMS resolves and checks.
    ///
    /// - A wrong `addr` or a wrong `T` reads or writes the wrong memory: the game crashes
    ///   somewhere else, in code that has nothing to do with your plugin. Other plugins and NAMS
    ///   itself get the blame, and nothing in the crash report points back at this call.
    /// - Nobody checks the address for you. There is no name, no type and no table lookup behind
    ///   it; a typo compiles and runs.
    /// - Never write through it into memory that NAMS or another plugin owns: you bypass their
    ///   code and break their state.
    /// - Replace it with the binding as soon as the value is named in the bindings, and say in
    ///   your mod's documentation that the plugin reads by raw address.
    ///
    /// # Safety
    /// When `addr != 0`, `addr` must be properly aligned and point to a valid, initialized `T`
    /// that stays live for the lifetime of the returned `Ptr<T>` and obeys Rust aliasing rules
    /// whenever dereferenced via `Deref` or `DerefMut`.
    #[deprecated(
        note = "RAW ADDRESS: nothing checks this address; a mistake crashes the process in \
                code that is not yours. Read the DANGER section on `Ptr::new` and use a \
                binding as soon as one exists."
    )]
    pub unsafe fn new(addr: usize) -> Option<Self> {
        if addr == 0 {
            None
        } else {
            Some(Self {
                addr: addr as *mut T,
            })
        }
    }

    /// Get the raw address
    pub fn addr(&self) -> usize {
        self.addr as usize
    }

    /// Get the raw pointer
    pub fn as_ptr(&self) -> *mut T {
        self.addr
    }
}

impl<T: Copy> Deref for Ptr<T> {
    type Target = T;

    fn deref(&self) -> &T {
        unsafe { &*self.addr }
    }
}

impl<T: Copy> DerefMut for Ptr<T> {
    fn deref_mut(&mut self) -> &mut T {
        unsafe { &mut *self.addr }
    }
}

impl<T: Copy + std::fmt::Debug> std::fmt::Debug for Ptr<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Ptr(0x{:X}) => {:?}", self.addr as usize, unsafe {
            *self.addr
        })
    }
}

impl<T: Copy + std::fmt::Display> std::fmt::Display for Ptr<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", unsafe { *self.addr })
    }
}

