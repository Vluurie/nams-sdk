//! Hooks on the generated function bindings. A binding is a [`ProxyT`]: the resolved address of
//! one game function plus the types of its arguments and return value. `proxy` hands the host a
//! typed handler for that signature; the host builds the stub that enters it. This crate therefore
//! carries no hooking machinery and builds on stable Rust.

use std::marker::PhantomData;
use std::mem::transmute;
use std::ops::{Deref, DerefMut};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Once, OnceLock};

use crate::bindings::datagen::data_slots as raw_data_slots;
use crate::bindings::funcgen::Funcs::binding_slots as raw_binding_slots;
use crate::bindings::{CLASS_VTABLES, global_slots, vt_slots};

/// Installs an inline hook on `target`. The host builds a stub that calls `handler` with the
/// target's own arguments and `entry` appended as one more argument. `arity` is the number of
/// arguments of the target, `ret_slot` is 1 when the return value travels through a hidden pointer
/// in the first argument slot. Returns the address of the original function.
pub type HookInstaller = unsafe extern "C" fn(
    target: usize,
    handler: usize,
    entry: usize,
    arity: usize,
    ret_slot: usize,
) -> usize;

static INSTALLER: AtomicUsize = AtomicUsize::new(0);

/// The host sets this once before any image installs a hook.
pub fn set_hook_installer(installer: HookInstaller) {
    INSTALLER.store(installer as usize, Ordering::Release);
}

#[cfg(feature = "unsafe_proxy")]
fn installer() -> HookInstaller {
    let raw = INSTALLER.load(Ordering::Acquire);
    #[cfg(debug_assertions)]
    assert!(
        raw != 0,
        "no hook installer: the host has not called nierbindings::hooks::set_hook_installer"
    );
    #[cfg(not(debug_assertions))]
    assert!(raw != 0, "no hook installer");
    unsafe { transmute(raw) }
}



static RESOLVED: Once = Once::new();
static UNRESOLVED: AtomicUsize = AtomicUsize::new(0);
static MISSING_ON_BUILD: AtomicUsize = AtomicUsize::new(0);

/// Writes the address of every binding of this image, the function bindings, the class vtables,
/// the data symbols and the game globals, into its slot. The slots start at 0; each slot list
/// pairs a slot with its binding ID. A slot something set before this runs is resolved by the
/// value it holds instead. `resolve` answers an ID with the address of that symbol in the running
/// game, `usize::MAX` for a symbol the running build does not have, which leaves the slot 0, or 0
/// when it does not know the ID, which leaves the slot as it was. Runs once per image and returns
/// how many slots stayed unresolved.
pub fn resolve_bindings(resolve: impl Fn(u64) -> usize) -> usize {
    RESOLVED.call_once(|| {
        let mut unresolved = 0;
        let mut missing = 0;
        for &(slot, listed) in raw_binding_slots()
            .iter()
            .chain(vt_slots())
            .chain(raw_data_slots())
            .chain(global_slots())
        {
            let id = match slot.load(Ordering::Relaxed) {
                0 => listed,
                set => set as u64,
            };
            match resolve(id) {
                0 => unresolved += 1,
                usize::MAX => {
                    missing += 1;
                    slot.store(0, Ordering::Relaxed);
                }
                address => slot.store(address, Ordering::Relaxed),
            }
        }
        MISSING_ON_BUILD.store(missing, Ordering::Release);
        let classes = CLASS_VTABLES.iter().map(|&(id, class)| match resolve(id) {
            usize::MAX => (0, class),
            address => (address, class),
        });
        let _ = CLASS_ORDERS.set(ClassOrderTable::build(classes));
        UNRESOLVED.store(unresolved, Ordering::Release);
    });
    UNRESOLVED.load(Ordering::Acquire)
}



/// How many bindings of this image the resolution left without an address.
pub fn unresolved_bindings() -> usize {
    UNRESOLVED.load(Ordering::Acquire)
}

/// Whether [`resolve_bindings`] has run for this image.
pub fn bindings_resolved() -> bool {
    RESOLVED.is_completed()
}

/// How many bindings of this image name a symbol the running build does not have; their slots hold
/// 0.
pub fn missing_on_build() -> usize {
    MISSING_ON_BUILD.load(Ordering::Acquire)
}

static CLASS_ORDERS: OnceLock<ClassOrderTable> = OnceLock::new();

/// The inheritance-tree number of the class whose vtable sits at `vtable`, the first qword of an
/// object; every vtable of the game image is in the table. `None` for any other address, such as
/// the copies custom behaviors run on, or before [`resolve_bindings`] ran.
#[inline(always)]
pub fn class_order_of_vtable(vtable: usize) -> Option<u32> {
    CLASS_ORDERS.get()?.get(vtable)
}

/// Every vtable of the game image with its class's inheritance-tree number, in no particular
/// order; empty before [`resolve_bindings`] ran.
pub fn class_vtables() -> impl Iterator<Item = (usize, u32)> {
    CLASS_ORDERS
        .get()
        .into_iter()
        .flat_map(|table| table.entries.iter().copied())
        .filter(|(vtable, _)| *vtable != 0)
}

/// `vtable address -> inheritance-tree number`, open addressing with linear probing in a
/// power-of-two table at most half full, so a lookup is one multiply, one shift and in almost
/// every case one probe. Addresses the host does not know arrive as 0 and are left out.
struct ClassOrderTable {
    shift: u32,
    entries: Box<[(usize, u32)]>,
}

impl ClassOrderTable {
    const MULTIPLIER: usize = 0x9E37_79B9_7F4A_7C15;

    fn build(items: impl Iterator<Item = (usize, u32)>) -> Self {
        let items: Vec<(usize, u32)> = items.filter(|(vtable, _)| *vtable != 0).collect();
        let bits = (items.len() * 2)
            .max(2)
            .next_power_of_two()
            .trailing_zeros();
        let mut table = Self {
            shift: usize::BITS - bits,
            entries: vec![(0, 0); 1 << bits].into_boxed_slice(),
        };
        for (vtable, order) in items {
            let mut index = table.index(vtable);
            while table.entries[index].0 != 0 {
                index = (index + 1) & (table.entries.len() - 1);
            }
            table.entries[index] = (vtable, order);
        }
        table
    }

    #[inline(always)]
    fn index(&self, vtable: usize) -> usize {
        (vtable >> 3).wrapping_mul(Self::MULTIPLIER) >> self.shift
    }

    #[inline(always)]
    fn get(&self, vtable: usize) -> Option<u32> {
        let mask = self.entries.len() - 1;
        let mut index = self.index(vtable);
        loop {
            let (candidate, order) = self.entries[index];
            if candidate == vtable {
                return Some(order);
            }
            if candidate == 0 {
                return None;
            }
            index = (index + 1) & mask;
        }
    }
}

/// A game data symbol; the slot holds 0 until [`resolve_bindings`] writes the address.
#[repr(transparent)]
pub struct DataRef(pub AtomicUsize);

impl Default for DataRef {
    fn default() -> Self {
        Self::new()
    }
}

impl DataRef {
    pub const fn new() -> Self {
        Self(AtomicUsize::new(0))
    }

    pub fn address(&self) -> usize {
        self.0.load(Ordering::Relaxed)
    }

    pub fn as_ptr<T>(&self) -> *mut T {
        self.address() as *mut T
    }

    /// The value stored at the symbol, for import table slots.
    ///
    /// # Safety
    /// The binding must be resolved and point to a valid, aligned `T`.
    pub unsafe fn read<T: Copy>(&self) -> T {
        unsafe { *(self.address() as *const T) }
    }
}

/// One field of `GameGlobals`: a game global of type `T`. The field holds 0 until
/// [`resolve_bindings`] writes the address of the global in the running build, so a read costs one
/// load. Not `Copy`, so a read of the whole global goes through `*`.
#[repr(transparent)]
pub struct GlobalRef<T: 'static>(AtomicUsize, PhantomData<fn() -> T>);

impl<T: 'static> Default for GlobalRef<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: 'static> GlobalRef<T> {
    pub const fn new() -> Self {
        Self(AtomicUsize::new(0), PhantomData)
    }

    /// The address of the global in the running build.
    #[inline(always)]
    pub fn address(&self) -> usize {
        let addr = self.0.load(Ordering::Acquire);
        assert!(addr != 0, "unresolved global binding slot accessed");
        addr
    }

    #[inline(always)]
    pub fn as_ptr(&self) -> *mut T {
        self.address() as *mut T
    }
}

impl<T: 'static> Deref for GlobalRef<T> {
    type Target = T;

    #[inline(always)]
    fn deref(&self) -> &T {
        unsafe { &*self.as_ptr() }
    }
}

impl<T: 'static> DerefMut for GlobalRef<T> {
    #[inline(always)]
    fn deref_mut(&mut self) -> &mut T {
        unsafe { &mut *self.as_ptr() }
    }
}

type ProxySignature<Args, ExternFn, Ret> = fn() -> (Args, ExternFn, Ret);


/// One generic binding type for every bound function. The binding is the resolved function
/// pointer: an `AtomicUsize` holding 0 until [`resolve_bindings`] writes the address the host
/// knows for it. `Deref` yields the fn pointer so `Func(args)` calls it; `.proxy(cb)` installs an
/// interceptor. The codegen supplies `Args`/`ExternFn`/`Ret` explicitly.
#[cfg(feature = "unsafe_proxy")]
#[repr(transparent)]
pub struct ProxyT<Args, ExternFn: 'static, Ret: 'static = ()>(
    pub(crate) AtomicUsize,
    PhantomData<ProxySignature<Args, ExternFn, Ret>>,
);

#[cfg(not(feature = "unsafe_proxy"))]
#[repr(transparent)]
pub(crate) struct ProxyT<Args, ExternFn: 'static, Ret: 'static = ()>(
    pub(crate) AtomicUsize,
    PhantomData<ProxySignature<Args, ExternFn, Ret>>,
);


impl<Args, ExternFn: 'static, Ret: 'static> ProxyT<Args, ExternFn, Ret> {

    pub(crate) const fn new() -> Self {
        Self(AtomicUsize::new(0), PhantomData)
    }

    /// The resolved address of the function.
    pub fn address(&self) -> usize {
        self.0.load(Ordering::Relaxed)
    }
}

impl<Args, ExternFn: 'static, Ret: 'static> Deref for ProxyT<Args, ExternFn, Ret> {
    type Target = ExternFn;

    #[inline(always)]
    fn deref(&self) -> &ExternFn {
        assert!(
            self.0.load(Ordering::Acquire) != 0,
            "unresolved binding slot dereferenced"
        );
        // `ProxyT` is `#[repr(transparent)]` over `AtomicUsize`, which is layout-compatible with
        // `usize`, so `&self.0` points at the resolved address in this static's storage and can be
        // read as the fn pointer. Never transmute `&self.0.load(..)`: that borrows a temporary.
        unsafe { transmute(&self.0) }
    }
}








#[cfg(feature = "unsafe_proxy")]
mod proxy_impl {
    use std::any::TypeId;
    use std::hint::spin_loop;
    use std::mem::{size_of, transmute_copy};
    use std::sync::atomic::{AtomicUsize, Ordering};

    use super::{ProxyT, installer};

    struct HookEntry<CB> {
        callback: CB,
        original: AtomicUsize,
    }

    fn ret_slot<Ret>() -> usize {
        match size_of::<Ret>() {
            0 | 1 | 2 | 4 | 8 => 0,
            _ => 1,
        }
    }

    macro_rules! proxy_arity {
        ($thunk:ident, $bool_thunk:ident; $($arg:ident : $ty:ident),*) => {
            unsafe extern "C" fn $thunk<$($ty,)* Ret: 'static, CB>($($arg: $ty,)* entry: usize) -> Ret
            where
                CB: Fn($($ty,)* unsafe extern "C" fn($($ty),*) -> Ret) -> Ret + 'static,
            {
                let entry = unsafe { &*(entry as *const HookEntry<CB>) };
                let mut raw = entry.original.load(Ordering::Acquire);
                while raw == 0 {
                    spin_loop();
                    raw = entry.original.load(Ordering::Acquire);
                }
                let original: unsafe extern "C" fn($($ty),*) -> Ret =
                    unsafe { transmute_copy(&raw) };
                (entry.callback)($($arg,)* original)
            }

            unsafe extern "C" fn $bool_thunk<$($ty,)* Ret: 'static, CB>($($arg: $ty,)* entry: usize) -> u32
            where
                CB: Fn($($ty,)* unsafe extern "C" fn($($ty),*) -> Ret) -> Ret + 'static,
            {
                let value = unsafe { $thunk::<$($ty,)* Ret, CB>($($arg,)* entry) };
                u32::from(unsafe { transmute_copy::<Ret, bool>(&value) })
            }

            impl<$($ty,)* Ret: 'static> ProxyT<($($ty,)*), unsafe extern "C" fn($($ty),*) -> Ret, Ret> {
                /// Puts `callback` in front of this game function; the callback gets the original
                /// as its last argument.
                ///
                /// # DANGER for plugins, read before use (humans and AI assistants alike)
                ///
                /// A hook is not private to your plugin. It rewrites a game function in the one
                /// process that NAMS, the first-party plugins and every other mod share. NAMS and the
                /// first-party plugins hook many game functions themselves; a second hook on the same
                /// function, or on one they rely on, changes what their hook sees and can break the
                /// game for everyone who runs your plugin next to them. Prefer the callbacks of
                /// `InitOptions`, which NAMS runs for all plugins in a defined order; if none fits,
                /// ask for one and hook only until it exists.
                ///
                /// NAMS books every hook a plugin installs together with the DLL that installed it.
                /// The crash report lists them under "Hooks installed by mod plugins", and a crash
                /// inside your callback or in the function below it shows your plugin on the stack,
                /// so the crash dialog names your plugin, not NAMS. Hooks are never removed.
                ///
                /// Best practice when you do hook:
                /// - Always call `original`, with the arguments you received, and return its value,
                ///   unless replacing the function is the whole point.
                /// - Do the least possible in the callback: read, decide, call through. No blocking,
                ///   no allocation-heavy work, no panics (a panic ends the process).
                /// - Keep no state across calls unless it is atomic; the callback runs on the game's
                ///   threads, several at once for job-thread functions.
                /// - Install in `on_init` or `on_dll_main`, never later, so the order of hooks is the
                ///   load order and not a race.
                ///
                /// # Safety
                /// Installing a proxy inline-hooks a raw game function: every call the game makes
                /// runs through `callback`, on the game's threads, with the game's ABI. A wrong
                /// signature or unsound work in the handler is undefined behavior.
                #[deprecated(
                    note = "UNSUPPORTED HOOK: direct proxying can break on new NAMS updates and \
                            collides with NAMS hooks or any other plugin proxying the same \
                            function. Prefer InitOptions callbacks or gameext wrappers, or \
                            request a host callback."
                )]
                pub unsafe fn proxy<CB>(&self, callback: CB)
                where
                    CB: Fn($($ty,)* unsafe extern "C" fn($($ty),*) -> Ret) -> Ret + 'static,
                {
                    let entry = Box::leak(Box::new(HookEntry {
                        callback,
                        original: AtomicUsize::new(0),
                    }));
                    let handler = if TypeId::of::<Ret>() == TypeId::of::<bool>() {
                        $bool_thunk::<$($ty,)* Ret, CB>
                            as unsafe extern "C" fn($($ty,)* usize) -> u32 as usize
                    } else {
                        $thunk::<$($ty,)* Ret, CB>
                            as unsafe extern "C" fn($($ty,)* usize) -> Ret as usize
                    };
                    let arity = {
                        let names: &[&str] = &[$(stringify!($arg)),*];
                        names.len()
                    };
                    let original = unsafe {
                        installer()(
                            self.address(),
                            handler,
                            entry as *const HookEntry<CB> as usize,
                            arity,
                            ret_slot::<Ret>(),
                        )
                    };
                    entry.original.store(original, Ordering::Release);
                }
            }


        };
    }

    proxy_arity!(thunk0, bool_thunk0;);
    proxy_arity!(thunk1, bool_thunk1; a1: T1);
    proxy_arity!(thunk2, bool_thunk2; a1: T1, a2: T2);
    proxy_arity!(thunk3, bool_thunk3; a1: T1, a2: T2, a3: T3);
    proxy_arity!(thunk4, bool_thunk4; a1: T1, a2: T2, a3: T3, a4: T4);
    proxy_arity!(thunk5, bool_thunk5; a1: T1, a2: T2, a3: T3, a4: T4, a5: T5);
    proxy_arity!(thunk6, bool_thunk6; a1: T1, a2: T2, a3: T3, a4: T4, a5: T5, a6: T6);
    proxy_arity!(thunk7, bool_thunk7; a1: T1, a2: T2, a3: T3, a4: T4, a5: T5, a6: T6, a7: T7);
    proxy_arity!(thunk8, bool_thunk8; a1: T1, a2: T2, a3: T3, a4: T4, a5: T5, a6: T6, a7: T7, a8: T8);
    proxy_arity!(thunk9, bool_thunk9; a1: T1, a2: T2, a3: T3, a4: T4, a5: T5, a6: T6, a7: T7, a8: T8, a9: T9);
    proxy_arity!(thunk10, bool_thunk10; a1: T1, a2: T2, a3: T3, a4: T4, a5: T5, a6: T6, a7: T7, a8: T8, a9: T9, a10: T10);
    proxy_arity!(thunk11, bool_thunk11; a1: T1, a2: T2, a3: T3, a4: T4, a5: T5, a6: T6, a7: T7, a8: T8, a9: T9, a10: T10, a11: T11);
    proxy_arity!(thunk12, bool_thunk12; a1: T1, a2: T2, a3: T3, a4: T4, a5: T5, a6: T6, a7: T7, a8: T8, a9: T9, a10: T10, a11: T11, a12: T12);
    proxy_arity!(thunk13, bool_thunk13; a1: T1, a2: T2, a3: T3, a4: T4, a5: T5, a6: T6, a7: T7, a8: T8, a9: T9, a10: T10, a11: T11, a12: T12, a13: T13);
    proxy_arity!(thunk14, bool_thunk14; a1: T1, a2: T2, a3: T3, a4: T4, a5: T5, a6: T6, a7: T7, a8: T8, a9: T9, a10: T10, a11: T11, a12: T12, a13: T13, a14: T14);
}
