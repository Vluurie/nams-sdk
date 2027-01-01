use std::ffi::c_void;
use std::marker::PhantomData;
use std::mem::zeroed;
use std::ptr::{from_mut, from_ref, null_mut};

use crate::HasVTable;
use crate::bindings::{
    app::EntityLayout,
    funcgen::Funcs::{
        GetTypeId_sys_String, hap_VariantMap_ctor, hap_VariantMap_dtor, hap_VariantMap_put,
        lib_tr_VariantCore_find_variant_by_crc,
    },
    hap::{Action, Hap, HashedString, IsActionChildClass},
    lib::TypeId,
    lib::variants::{AllocateType, Variant, VariantCore},
};
use crate::gameext::scenestate::crc32;
use crate::generics::{DynamicArray, pair};

/// The words a parameter list takes in memory: the array header and its allocator.
const PARAMS_WORDS: usize = 5;

/// A parameter list of its own: names with values, the way scripts hand them to native methods.
/// It is made, used and dropped on the thread that runs the scripts.
pub struct OwnedParams {
    storage: Box<[usize; PARAMS_WORDS]>,
    _script_thread: PhantomData<*mut ()>,
}

impl OwnedParams {
    /// A copy of `source` with its own copy of every value.
    pub fn copy_of(source: &DynamicArray<pair<HashedString, Variant>>) -> Self {
        let mut copy = Self {
            storage: Box::new([0; PARAMS_WORDS]),
            _script_thread: PhantomData,
        };
        let list = copy.as_ptr();
        // SAFETY: the storage has the size of a parameter list and the constructor fills it.
        unsafe { hap_VariantMap_ctor(list) };
        for entry in source.as_slice() {
            // SAFETY: `put` only reads the name and the value and stores copies of both.
            unsafe {
                hap_VariantMap_put(
                    list,
                    from_ref(&entry.a).cast_mut(),
                    from_ref(&entry.b).cast_mut(),
                );
            }
        }
        copy
    }

    /// The list, for a native method that takes one.
    pub fn as_ptr(&mut self) -> *mut DynamicArray<pair<HashedString, Variant>> {
        self.storage.as_mut_ptr().cast()
    }
}

impl Drop for OwnedParams {
    fn drop(&mut self) {
        // SAFETY: the list was constructed in `copy_of` and is destroyed once.
        unsafe { hap_VariantMap_dtor(self.as_ptr()) };
    }
}

impl DynamicArray<pair<HashedString, Variant>> {
    /// The variant stored under `name`.
    pub fn variant(&self, name: &str) -> Option<&Variant> {
        let key = crc32(name);
        self.as_slice()
            .iter()
            .find(|entry| entry.a.get_crc() == key)
            .map(|entry| &entry.b)
    }
}

impl Variant {
    /// The variant's value as text, as its type hands it out; `None` when the type hands out none.
    pub fn string(&self) -> Option<String> {
        // SAFETY: a variant's core is null or one of the registered type cores, which live for
        // the whole run.
        let core = unsafe { self.core.as_ref() }?;
        // SAFETY: an all-zero `HashedString` is the empty one.
        let mut text: HashedString = unsafe { zeroed() };
        let unbox = core.vt().vUnbox;
        // SAFETY: the slot takes the core, the wanted type, the place for the value and the
        // variant's own value; `text` is a valid place for a `sys::String`.
        let held = unsafe {
            unbox(
                self.core,
                GetTypeId_sys_String(),
                from_mut(&mut text).cast(),
                from_ref(&self.id).cast_mut().cast(),
            )
        };
        held.then(|| text.to_string())
    }
}

impl Variant {
    /// True when the variant's type is `type_id` or one of its ancestors (for a reference to a script object, the object's class chain is walked); false for a variant without a type.
    pub fn inherits_from(&self, type_id: u32) -> bool {
        let Some(core) = (unsafe { self.core.as_ref() }) else {
            return false;
        };
        let Some(vt) = (unsafe { core.vt.as_ref() }) else {
            return false;
        };
        unsafe {
            (vt.inherits_from)(
                self.core,
                TypeId::new_unchecked(type_id),
                from_ref(&self.id).cast_mut().cast(),
            )
        }
    }

    /// Resolves the referenced object via the variant's `vGetByID` vtable slot.
    pub fn get_by_id(&self) -> *mut c_void {
        let Some(core) = (unsafe { self.core.as_ref() }) else {
            return null_mut();
        };
        let Some(vt) = (unsafe { core.vt.as_ref() }) else {
            return null_mut();
        };
        unsafe { (vt.vGetByID)(self.core, from_ref(&self.id).cast_mut().cast()).cast::<c_void>() }
    }

    /// Resolves a read-only pointer to the payload via the variant's `vGetByID` vtable slot.
    pub fn get_by_id_ref(&self) -> *const c_void {
        let Some(core) = (unsafe { self.core.as_ref() }) else {
            return null_mut();
        };
        let Some(vt) = (unsafe { core.vt.as_ref() }) else {
            return null_mut();
        };
        unsafe {
            (vt.vGetByID)(self.core, from_ref(&self.id).cast_mut().cast())
                .cast::<c_void>()
                .cast_const()
        }
    }

    /// Resolves a mutable pointer to the payload via the variant's `vGetByID` vtable slot.
    pub fn get_by_id_mut(&mut self) -> *mut c_void {
        let Some(core) = (unsafe { self.core.as_ref() }) else {
            return null_mut();
        };
        let Some(vt) = (unsafe { core.vt.as_ref() }) else {
            return null_mut();
        };
        unsafe { (vt.vGetByID)(self.core, from_mut(&mut self.id).cast()).cast::<c_void>() }
    }
}

impl VariantCore {
    /// Stores `value` through this type's `vAssignValue` slot using `allocator`.
    ///
    /// # Safety
    /// `self.vt` must point to a valid `VariantCore` vtable and `value` must match this core's
    /// value type.
    pub unsafe fn assign_value_with_alloc(
        &self,
        out_variant_id: &mut u64,
        value: *const c_void,
        allocator: &mut AllocateType,
    ) -> bool {
        let Some(vt) = (unsafe { self.vt.as_ref() }) else {
            return false;
        };
        unsafe {
            (vt.vAssignValue)(
                from_ref(self).cast_mut(),
                from_mut(out_variant_id).cast(),
                value.cast_mut().cast(),
                allocator,
            )
        }
    }
    /// Stores `value` through this type's assign slot and returns a variant with only the resulting id set, or `None` when the type has no vtable or the slot fails.
    ///
    /// # Safety
    /// `self.vt` must be null or point to a valid `VariantCore` vtable, `value` must match this core's expected value type, and this core's assign slot must accept a null allocator.
    pub unsafe fn assign_ref<T>(&self, value: &T) -> Option<Variant> {
        let vt = unsafe { self.vt.as_ref()? };
        let mut result_variant: Variant = unsafe { zeroed() };
        let success = unsafe {
            (vt.vAssignValue)(
                from_ref(self).cast_mut(),
                from_mut(&mut result_variant.id).cast(),
                from_ref(value).cast_mut().cast(),
                null_mut(),
            )
        };

        if success { Some(result_variant) } else { None }
    }
}

impl Variant {
    /// A variant referring to `action` by its id, of the type registered for the action class's name hash; `None` when the action has no class node or no type is registered for it.
    pub fn from_action<T: IsActionChildClass>(action: &mut T) -> Option<Self> {
        let action_base: &mut Action = unsafe { std::mem::transmute(action) };

        let node = action_base.node()?;

        let crc = node.name_crc32;

        let id = action_base.id;

        unsafe {
            let blueprint = lib_tr_VariantCore_find_variant_by_crc(crc.into());
            if blueprint.is_null() {
                return None;
            }

            let mut variant = std::mem::zeroed::<Variant>();
            variant.core = blueprint;
            variant.id = id as u64;
            Some(variant)
        }
    }

    /// A variant of type `app::EntityLayout` referring to `layout` by its scene id; `None` when that type is not registered.
    pub fn from_entity_layout(layout: &mut EntityLayout) -> Option<Self> {
        unsafe {
            let blueprint = lib_tr_VariantCore_find_variant_by_crc(0xd8efbb45);
            if blueprint.is_null() {
                return None;
            }

            let mut variant = std::mem::zeroed::<Variant>();
            variant.core = blueprint;
            variant.id = layout.scene_id as u64;
            Some(variant)
        }
    }

    /// A variant of type `hap::Hap` referring to `hap` by its id; `None` when that type is not registered.
    pub fn from_hap(hap: &mut Hap) -> Option<Self> {
        unsafe {
            let blueprint = lib_tr_VariantCore_find_variant_by_crc(0x66a261b7);
            if blueprint.is_null() {
                return None;
            }

            let mut variant = std::mem::zeroed::<Variant>();
            variant.core = blueprint;
            variant.id = hap.id as u64;
            Some(variant)
        }
    }
}
