use std::fmt;
use std::iter::successors;

use crate::bindings::{CLASS_NAMES, CLASS_PARENTS};
use crate::hooks::{class_order_of_vtable, class_vtables};
use crate::{VTClass, game_base};

pub fn try_static_addr_of<E>(a: *const E) -> String {
    let staticptr = (a as usize).checked_sub(game_base());

    match staticptr {
        Some(result) => format!("image + 0x{:X?}", result),
        None => format!("0x{:X?}", a as usize),
    }
}

/// What [`ClassOf::class_name`] answers for an object on a vtable the game image does not list.
pub const UNKNOWN_CLASS: &str = "<unknown>";

/// A class of the game image, by its number in the class tree the bindings were generated from:
/// a depth-first walk along the primary bases, the base at offset 0. The number is the first of
/// [`VTClass::CLASS_ORDER`].
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Class(u32);

impl Class {
    /// The class `T` is.
    pub const fn of<T: VTClass>() -> Option<Self> {
        match T::CLASS_ORDER {
            Some((first, _)) => Some(Self(first)),
            None => None,
        }
    }

    /// The class whose vtable sits at `vtable`; `None` for an address that is no vtable of the
    /// game image, such as the copies custom behaviors run on.
    pub fn of_vtable(vtable: usize) -> Option<Self> {
        class_order_of_vtable(vtable).map(Self)
    }

    /// Every class of the game image that has a vtable, with that vtable's address.
    pub fn with_vtables() -> impl Iterator<Item = (Self, usize)> {
        class_vtables().map(|(vtable, order)| (Self(order), vtable))
    }

    /// The class's number in the tree.
    pub const fn number(self) -> u32 {
        self.0
    }

    /// The class's name, namespaces included.
    pub const fn name(self) -> &'static str {
        CLASS_NAMES[self.0 as usize]
    }

    /// The class's primary base.
    pub const fn base(self) -> Option<Self> {
        match CLASS_PARENTS[self.0 as usize] {
            u32::MAX => None,
            base => Some(Self(base)),
        }
    }

    /// The class, then each primary base up to the root.
    pub fn lineage(self) -> impl Iterator<Item = Self> {
        successors(Some(self), |class| class.base())
    }

    /// Whether the class is `T` or built on it.
    pub const fn is<T: VTClass>(self) -> bool {
        match T::CLASS_ORDER {
            Some((first, last)) => first <= self.0 && self.0 <= last,
            None => false,
        }
    }
}

impl fmt::Debug for Class {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} ({})", self.name(), self.0)
    }
}

/// The runtime class of an object, read from the vtable in its first qword. Every class with a
/// vtable of its own has it, so the receiver may sit behind any number of references.
pub trait ClassOf: VTClass {
    /// The object's class; `None` on a vtable the game image does not list.
    fn class(&self) -> Option<Class> {
        Class::of_vtable(unsafe { *(self as *const Self).cast::<usize>() })
    }

    /// The name of the object's class, [`UNKNOWN_CLASS`] on a vtable the game image does not list.
    fn class_name(&self) -> &'static str {
        self.class().map_or(UNKNOWN_CLASS, Class::name)
    }

    /// The names of the object's class and of each primary base up to the root; empty on a vtable
    /// the game image does not list.
    fn class_hierarchy(&self) -> Vec<&'static str> {
        self.class()
            .into_iter()
            .flat_map(Class::lineage)
            .map(Class::name)
            .collect()
    }
}

impl<T: VTClass> ClassOf for T {}
