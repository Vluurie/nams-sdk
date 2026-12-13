use std::mem::{size_of, zeroed};
use std::ptr::null_mut;

use crate::bindings::funcgen::Funcs::{
    hap_MrbValueToPuid, mrb_class_get, mrb_data_object_alloc, mrb_malloc_simple,
};
use crate::bindings::hap::mruby::value_h::mrb_state;
use crate::bindings::hap::{Mrb_EntityPuidData, Mrb_PuidResult, Mrb_ValueRef, Puid};
use crate::bindings::mruby::boxing_no_h::mrb_value;
use crate::bindings::mruby::mrb_data_type;
use crate::game_globals;
use crate::gameext::mruby::make_data_value;

impl Puid {
    /// The puid a script value holds: a `Puid`, an `EntityPuid`, or anything
    /// that answers `puid`.
    pub fn from_value(value: mrb_value) -> Option<Self> {
        let mrb = game_globals().G_MRUBY.mrb_state;
        if mrb.is_null() {
            return None;
        }
        let mut arg: Mrb_ValueRef = unsafe { zeroed() };
        arg.value = value;
        arg.mrb = mrb;
        let mut out: Mrb_PuidResult = unsafe { zeroed() };
        if !unsafe { hap_MrbValueToPuid(&mut out, &mut arg).get() } {
            return None;
        }
        let mut puid = Self::NONE;
        puid.mixin = out.puidMixin;
        puid.id = out.puid;
        puid.parent_id = out.parent_id;
        Some(puid)
    }

    /// A Ruby `EntityPuid` holding this puid, built for a script variable.
    pub fn to_entity_puid(&self) -> Option<mrb_value> {
        let mrb = game_globals().G_MRUBY.mrb_state;
        if mrb.is_null() {
            return None;
        }
        unsafe {
            let data = mrb_malloc_simple(mrb, size_of::<Mrb_EntityPuidData>() as u64)
                as *mut Mrb_EntityPuidData;
            let data = data.as_mut()?;
            data.entity_get = match self.entity_get() {
                Some(entity_get) => entity_get,
                None => null_mut(),
            };
            data.mixin = self.mixin;
            data.id = self.id;
            data.parent_id = self.parent_id;
            let data_type = &mut game_globals().mrb_data__type_EntityPuid;
            data_object(mrb, data as *mut _ as *mut (), data_type)
        }
    }

    /// A Ruby `Action` holding this puid's action id, built for a script variable.
    pub fn to_action(&self) -> Option<mrb_value> {
        let mrb = game_globals().G_MRUBY.mrb_state;
        if mrb.is_null() {
            return None;
        }
        unsafe {
            let data = mrb_malloc_simple(mrb, size_of::<u32>() as u64) as *mut u32;
            *data.as_mut()? = self.id;
            let data_type = &mut game_globals().mrb_data__type_action;
            data_object(mrb, data as *mut (), data_type)
        }
    }

    /// A Ruby `Puid` holding this puid, built for a script variable.
    pub fn to_puid(&self) -> Option<mrb_value> {
        let mrb = game_globals().G_MRUBY.mrb_state;
        if mrb.is_null() {
            return None;
        }
        // SAFETY: `mrb` is live and `mrb_malloc_simple` / `data_object` run on the VM thread.
        unsafe {
            let data = mrb_malloc_simple(mrb, size_of::<Mrb_PuidResult>() as u64)
                as *mut Mrb_PuidResult;
            let data = data.as_mut()?;
            data.puidMixin = self.mixin;
            data.puid = self.id;
            data.parent_id = self.parent_id;
            let data_type = &mut game_globals().mrb_data__type__PUID;
            data_object(mrb, data as *mut _ as *mut (), data_type)
        }
    }
}

unsafe fn data_object(
    mrb: *mut mrb_state,
    data: *mut (),
    data_type: &mut mrb_data_type,
) -> Option<mrb_value> {
    unsafe {
        let klass = mrb_class_get(mrb, data_type.struct_name);
        let object = mrb_data_object_alloc(mrb, klass, data, data_type);
        if object.is_null() {
            return None;
        }
        Some(make_data_value(object))
    }
}
