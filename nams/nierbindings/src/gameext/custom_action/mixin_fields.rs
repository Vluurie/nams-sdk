use std::ffi::CStr;
use std::mem::{MaybeUninit, zeroed};

use crate::CStrPtr;
use crate::bindings::datagen::{
    HAP_BEZIER_CONTROL_POINT_ARRAY_VT, HAP_BEZIER_CURVE_MIXIN_VT, HAP_BEZIER_NODE_ARRAY_VT,
    HAP_CONDITION_MIXIN_VT, HAP_MULTI_CONDITION_ITEM_ARRAY_VT, HAP_MULTI_CONDITION_MIXIN_VT,
};
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    hap_BezierCurveMixin_dtor, hap_ConditionMixin_dtor, hap_LocationMixin_Default,
    hap_LocationMixin_vFree, hap_MultiConditionMixin_dtor,
    lib_DynamicArray_lt_hap_BezierCurveAction_MyNode_gt__dtor,
};
use crate::bindings::hap::ConditionMixins::MultiConditionMixin;
use crate::bindings::hap::{
    Action, BezierCurveMixinT_BezierCurveAction_MyNode, ConditionMixin, LocationMixin,
    VT_Mixin_Action,
};
use crate::bindings::lib::Archive;
use crate::gameext::document_archivez_ext::TYPE_NODE;

use super::field::{ActionField, ParseError, read_if_present};

/// `ConditionAction`'s condition: a state and the predicate it is compared with.
impl ActionField for ConditionMixin {
    const LINKED: bool = true;

    /// `hap::ConditionAction::allocate`: on zeroed memory the condition already is a
    /// `HAP_STATE` compared with `EQUAL`.
    fn init(slot: &mut MaybeUninit<Self>, action: &mut Action, label: &'static CStr) {
        let mixin = slot.write(unsafe { zeroed() });
        mixin.base.name = label.as_cptr();
        mixin.base.base.vt = HAP_CONDITION_MIXIN_VT.as_ptr::<VT_Mixin_Action>();
        // SAFETY: `slot` is where `action` holds the field, which lives and stays put with it.
        unsafe { mixin.base.base.link_to(action) };
    }

    fn read(
        &mut self,
        archive: &mut Archive,
        name: &'static CStr,
        _initial: Option<&Self>,
    ) -> Result<(), ParseError> {
        if archive.read_condition_property(name, self) {
            Ok(())
        } else {
            Err(ParseError::at(name))
        }
    }

    #[allow(deprecated)]
    fn release(&mut self) {
        unsafe { hap_ConditionMixin_dtor(self) };
    }
}

/// A list of conditions and how they combine.
impl ActionField for MultiConditionMixin {
    const LINKED: bool = true;

    /// `hap::MultiConditionBlock::Allocate`: on zeroed memory the conditions combine with `AND`.
    fn init(slot: &mut MaybeUninit<Self>, action: &mut Action, label: &'static CStr) {
        let mixin = slot.write(unsafe { zeroed() });
        mixin.base.name = label.as_cptr();
        mixin.base.base.vt = HAP_MULTI_CONDITION_MIXIN_VT.as_ptr::<VT_Mixin_Action>();
        mixin.conditions.mvt = HAP_MULTI_CONDITION_ITEM_ARRAY_VT.as_ptr::<usize>();
        // SAFETY: `slot` is where `action` holds the field, which lives and stays put with it.
        unsafe { mixin.base.base.link_to(action) };
    }

    fn read(
        &mut self,
        archive: &mut Archive,
        name: &'static CStr,
        _initial: Option<&Self>,
    ) -> Result<(), ParseError> {
        read_if_present(
            name,
            archive.read_multi_condition_element_if_present(name, self),
        )
    }

    #[allow(deprecated)]
    fn release(&mut self) {
        unsafe { hap_MultiConditionMixin_dtor(self) };
    }
}

/// A position and rotation, optionally relative to a parent object.
impl ActionField for LocationMixin {
    const LINKED: bool = true;

    /// `hap::BunkerAction::Allocate`: `LocationMixin::Default` sets the vtable, the origin and
    /// no parent.
    #[allow(deprecated)]
    fn init(slot: &mut MaybeUninit<Self>, action: &mut Action, label: &'static CStr) {
        let mixin = slot.write(unsafe { zeroed() });
        unsafe { hap_LocationMixin_Default(mixin, label.as_cptr()) };
        // SAFETY: `slot` is where `action` holds the field, which lives and stays put with it.
        unsafe { mixin.base.base.link_to(action) };
    }

    fn read(
        &mut self,
        archive: &mut Archive,
        name: &'static CStr,
        _initial: Option<&Self>,
    ) -> Result<(), ParseError> {
        read_if_present(name, archive.read_location_element_if_present(name, self))
    }

    #[allow(deprecated)]
    fn release(&mut self) {
        unsafe { hap_LocationMixin_vFree(self, 0) };
    }
}

/// `BezierCurveAction`'s curve: control points and the points sampled along them.
impl ActionField for BezierCurveMixinT_BezierCurveAction_MyNode {
    const LINKED: bool = true;

    /// `hap::BezierCurveAction::Allocate`: no parent and two empty arrays.
    fn init(slot: &mut MaybeUninit<Self>, action: &mut Action, label: &'static CStr) {
        let curve = slot.write(unsafe { zeroed() });
        curve.name = label.as_cptr();
        curve.matrix_get.nParts = -1;
        curve.controls.mvt = HAP_BEZIER_CONTROL_POINT_ARRAY_VT.as_ptr::<usize>();
        curve.vt = HAP_BEZIER_CURVE_MIXIN_VT.as_ptr::<VT_Mixin_Action>();
        curve.nodes.mvt = HAP_BEZIER_NODE_ARRAY_VT.as_ptr::<usize>();
        // SAFETY: `slot` is where `action` holds the field, which lives and stays put with it.
        unsafe { curve.link_to(action) };
    }

    fn read(
        &mut self,
        archive: &mut Archive,
        name: &'static CStr,
        _initial: Option<&Self>,
    ) -> Result<(), ParseError> {
        if !archive.find_node(name, TYPE_NODE) {
            return Ok(());
        }
        let read = archive.read_curve(self);
        archive.end_section(name, TYPE_NODE);
        if read {
            Ok(())
        } else {
            Err(ParseError::at(name))
        }
    }

    /// `hap::BezierCurveAction::vFree`: the sampled points, then the curve.
    #[allow(deprecated)]
    fn release(&mut self) {
        unsafe {
            lib_DynamicArray_lt_hap_BezierCurveAction_MyNode_gt__dtor(&mut self.nodes);
            hap_BezierCurveMixin_dtor(&mut self.base);
        }
    }
}
