//! The archives a hap is read through: the `.yax` records of a pak, the zlib XML of a `.z` and
//! the save-state document trees all reach the same `parse` of every action.

use crate::CStrPtr;
use crate::VTClass;
use crate::bindings::Hw;
use crate::bindings::Math;
use crate::bindings::app::MatrixPuid;
use crate::bindings::datagen::HAP_DOCUMENT_ARCHIVE_Z_VT;
use crate::bindings::funcgen::Funcs::{
    DynamicVec3Array_Parse, GetTypeID_LocationMixin, GetTypeID_MultiConditionMixin,
    GetTypeID_app_Puid, GetTypeID_hapState, HapAction_ReadAreaProperty, HapAction_ReadBoolProperty,
    HapAction_ReadBoolPropertyOrDefault, HapAction_ReadConditionProperty,
    HapAction_ReadEntityLayoutsProperty, HapAction_ReadEntityLayoutsValues,
    HapAction_ReadFloatProperty, HapAction_ReadFloatPropertyOrDefault,
    HapAction_ReadFloatRangePropertyOrDefault, HapAction_ReadIdPropertyOrDefault,
    HapAction_ReadIntProperty, HapAction_ReadIntPropertyOrDefault,
    HapAction_ReadIntRangePropertyOrDefault, HapAction_ReadParamPropertyOrDefault,
    HapAction_ReadParentPropertyOrDefault, HapAction_ReadStateLabelPropertyOrDefault,
    HapAction_ReadVectorPropertyOrDefault, app_Puid_Read, app_Puid_Write,
    hap_ActionAreaMixin_ParseArea, hap_ActionAreas_ParseAreas, hap_ActionVariablesMixin_Parse,
    hap_BezierCurveMixinT_lt_hap_BezierCurveAction_MyNode_gt__Parse,
    hap_Hap_DocumentRecordNode_ParseChildSection, hap_LocationMixin_ParsePosRot,
    hap_MetaParamMixin_Parse, hap_MultiConditionMixin_Parse,
    hap_detail_DocumentArchiveZ_ExtractSerializedString,
    hap_detail_DocumentArchiveZ_GetActionElementAttribute,
    hap_detail_DocumentArchiveZ_ReadAreaElement, hap_detail_DocumentArchiveZ_ReadBoolElement,
    hap_detail_DocumentArchiveZ_ReadConditionElement, hap_detail_DocumentArchiveZ_ReadFloatElement,
    hap_detail_DocumentArchiveZ_ReadHashedStringElement, hap_detail_DocumentArchiveZ_ReadIdElement,
    hap_detail_DocumentArchiveZ_ReadIntElement, hap_detail_DocumentArchiveZ_ReadLocationElement,
    hap_detail_DocumentArchiveZ_ReadMultiConditionElement,
    hap_detail_DocumentArchiveZ_ReadPuidElement, hap_detail_DocumentArchiveZ_ReadScriptElement,
    hap_detail_DocumentArchiveZ_ReadStateBody, hap_detail_DocumentArchiveZ_ReadStateElement,
    hap_detail_DocumentArchiveZ_ReadTextIntoHashedString, hap_detail_DocumentArchiveZ_ReadVector,
};
use crate::bindings::hap;
use crate::bindings::hap::Actions::DocumentNode;
use crate::bindings::hap::Actions::Mixins::ActionAreaMixin;
use crate::bindings::hap::Actions::Mixins::EntityLayout::EntityLayoutsMixin;
use crate::bindings::hap::Actions::Mixins::EntityLayout::EntityLayoutsMixins;
use crate::bindings::hap::ConditionMixins::MultiConditionMixin;
use crate::bindings::hap::detail::DocumentArchiveZ;
use crate::bindings::lib;
use crate::bindings::lib::{Archive, IsArchiveChildClass};
use crate::c_str;
use crate::gameext::scenestate::crc32;
use crate::generics::DynamicArray;
use crate::rtti::Class;
use std::ffi::CStr;
use std::ffi::c_char;
use std::ffi::c_void;
use std::mem::zeroed;

impl Default for DocumentArchiveZ {
    fn default() -> Self {
        unsafe {
            let mut archive: Self = zeroed();
            archive.base.base.base.vt = HAP_DOCUMENT_ARCHIVE_Z_VT.address() as _;
            archive
        }
    }
}

pub const TYPE_BOOL: lib::TypeId = unsafe { lib::TypeId::from_repr(1) };
pub const TYPE_INT32: lib::TypeId = unsafe { lib::TypeId::from_repr(7) };
pub const TYPE_FLOAT32: lib::TypeId = unsafe { lib::TypeId::from_repr(0xb) };

pub const TYPE_NODE: lib::TypeId = unsafe { lib::TypeId::from_repr(0) };

/// Capacity `ExtractSerializedString` assumes for the caller's buffer.
const STRING_BUFFER_LEN: usize = 1000;

impl Archive {
    /// False while the archive is writing rather than reading. A read then
    /// leaves its target alone, which is how a missing element keeps its
    /// default.
    pub fn has_data(&mut self) -> bool {
        unsafe { ((*self.vt).hasData)(self) }
    }

    /// Whether the archive uses the binary format: true for the binary output archive, false for the document readers.
    pub fn is_binary_format(&mut self) -> bool {
        unsafe { ((*self.vt).isBinaryFormat)(self) }
    }

    /// True when the archive stores no element names: every element is found where it is
    /// asked for, and a value equal to its default is still written.
    pub fn is_sequential(&mut self) -> bool {
        unsafe { ((*self.vt).isSequential)(self) }
    }

    /// Steps into the element `name`, so the reads that follow read inside it; false when it is missing, and the reader then stays where it was.
    pub fn find_node(&mut self, name: &CStr, type_id: lib::TypeId) -> bool {
        unsafe { ((*self.vt).findNode)(self, name.as_cptr(), type_id) }
    }

    /// Steps back out of the element `name` that `find_node` stepped into.
    pub fn end_section(&mut self, name: &CStr, type_id: lib::TypeId) {
        unsafe { ((*self.vt).endSection)(self, name.as_cptr(), type_id) };
    }

    /// Steps into `name`, runs `body` on it and steps out, the way every element reader does.
    /// `None` when the element is missing; a missing element consumes nothing.
    pub fn read_present(
        &mut self,
        name: &CStr,
        type_id: lib::TypeId,
        body: impl FnOnce(&mut Self) -> bool,
    ) -> Option<bool> {
        if !self.find_node(name, type_id) {
            return None;
        }
        let read = body(self);
        self.end_section(name, type_id);
        Some(read)
    }

    /// The text of the element `name`; `None` when it is missing or the archive writes.
    pub fn read_string(&mut self, name: &CStr, type_id: lib::TypeId) -> Option<String> {
        if !self.has_data() || !self.find_node(name, type_id) {
            return None;
        }
        let text = self.read_string_here();
        self.end_section(name, type_id);
        text
    }

    /// The text of the element already stepped into; `None` on an archive that writes.
    #[allow(deprecated)]
    pub fn read_string_here(&mut self) -> Option<String> {
        if !self.has_data() {
            return None;
        }
        let mut buffer = [0u8; STRING_BUFFER_LEN];
        unsafe {
            if !hap_detail_DocumentArchiveZ_ExtractSerializedString(
                self,
                buffer.as_mut_ptr() as *mut c_str,
            ) {
                return None;
            }
            Some(
                CStr::from_ptr(buffer.as_ptr() as *const c_char)
                    .to_string_lossy()
                    .into_owned(),
            )
        }
    }
}

impl DocumentArchiveZ {
    /// Builds a `DocumentArchiveZ` over an uncompressed `.yax` buffer, reading the leading `u32` as `recordCount`.
    ///
    /// # Safety
    /// When non-null, `uncompressed_data` must point to a readable `.yax` buffer of at least 4 bytes that outlives the returned archive.
    pub unsafe fn from_uncompressed_hap_data(uncompressed_data: *mut c_void) -> Self {
        let mut archive = Self::default();

        archive.base.pFile = uncompressed_data.cast();

        if !uncompressed_data.is_null() {
            // SAFETY: caller guarantees `uncompressed_data` points to at least 4 readable bytes when non-null.
            archive.base.recordCount = unsafe { uncompressed_data.cast::<u32>().read_unaligned() };
        } else {
            archive.base.recordCount = 0;
        }

        archive
    }
}

const YAX_RECORD: usize = 9;

fn le_u32(bytes: &[u8]) -> u32 {
    u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])
}

/// The game's reader over one `.yax` document, read in place.
pub struct YaxArchive<'a> {
    archive: DocumentArchiveZ,
    records: &'a [u8],
}

impl<'a> YaxArchive<'a> {
    /// `None` when the reader would read past `yax`.
    pub fn new(yax: &'a [u8]) -> Option<Self> {
        let count = le_u32(yax.get(..4)?);
        let records = yax.get(4..4 + YAX_RECORD * count as usize)?;
        for record in records.as_chunks::<YAX_RECORD>().0 {
            let text = yax.get(le_u32(&record[5..]) as usize..)?;
            if !text.contains(&0) {
                return None;
            }
        }
        let mut archive = DocumentArchiveZ::default();
        archive.base.pFile = yax.as_ptr().cast_mut().cast();
        archive.base.recordCount = count;
        Some(Self { archive, records })
    }

    /// How many top-level elements are named `name`.
    pub fn top_level_count(&self, name: &str) -> usize {
        let crc = crc32(name);
        self.records
            .as_chunks::<YAX_RECORD>()
            .0
            .iter()
            .filter(|record| record[0] == 0 && le_u32(&record[1..]) == crc)
            .count()
    }

    /// The reader as an `Archive` pointer for the readers that take one, valid while this `YaxArchive` lives and does not move.
    pub fn as_ptr(&mut self) -> *mut Archive {
        (&raw mut self.archive).cast()
    }
}

impl Archive {
    /// The archive as its class `T`, when it is one.
    pub fn downcast_mut<T: IsArchiveChildClass + VTClass>(&mut self) -> Option<&mut T> {
        let is = Class::of_vtable(self.vt as usize).is_some_and(Class::is::<T>);
        // SAFETY: the vtable is `T`'s or a subclass's.
        is.then(|| unsafe { &mut *(self as *mut Archive).cast::<T>() })
    }
}

impl DocumentArchiveZ {
    /// The id in element `name` that the next read returns, without moving the archive.
    pub fn peek_id_element(&self, name: &CStr) -> Option<u32> {
        let mut reader = Self::default();
        reader.pFile = self.pFile;
        reader.recordCount = self.recordCount;
        reader.currentRecordIndex = self.currentRecordIndex;
        reader.depth = self.depth;
        let mut id = 0;
        reader.read_id_element(name, &mut id).then_some(id)
    }
}

/// Reading one element: step in, read, step out. A missing element fails the
/// read, so every `vParse` that must have the value uses these.
#[allow(deprecated)]
impl Archive {
    /// Steps into the element `name`, reads it into `value` and steps out; false when the element is missing or does not read.
    pub fn read_bool_element(&mut self, name: &CStr, value: &mut bool) -> bool {
        unsafe { hap_detail_DocumentArchiveZ_ReadBoolElement(self, name.as_cptr(), value) }
    }

    /// Steps into the element `name`, reads it into `value` and steps out; false when the element is missing or does not read.
    pub fn read_int_element(&mut self, name: &CStr, value: &mut i32) -> bool {
        unsafe { hap_detail_DocumentArchiveZ_ReadIntElement(self, name.as_cptr(), value) }
    }

    /// Steps into the element `name`, reads it into `value` and steps out; false when the element is missing or does not read.
    pub fn read_float_element(&mut self, name: &CStr, value: &mut f32) -> bool {
        unsafe { hap_detail_DocumentArchiveZ_ReadFloatElement(self, name.as_cptr(), value) }
    }

    /// Steps into the element `name`, reads it into `value` as an unsigned 32-bit id and steps out; false when the element is missing or does not read.
    pub fn read_id_element(&mut self, name: &CStr, value: &mut u32) -> bool {
        unsafe { hap_detail_DocumentArchiveZ_ReadIdElement(self, name.as_cptr(), value) }
    }

    /// Reads the text of the element `name` into `value` as an interned string, releasing the one `value` held; false when the element is missing or does not read.
    pub fn read_hashed_string_element(
        &mut self,
        name: &CStr,
        value: &mut hap::HashedString,
    ) -> bool {
        unsafe { hap_detail_DocumentArchiveZ_ReadHashedStringElement(self, name.as_cptr(), value) }
    }

    /// The text of the element already stepped into, as an engine refcounted string.
    pub fn read_text_into_hashed_string(&mut self, value: &mut hap::HashedString) -> bool {
        unsafe { hap_detail_DocumentArchiveZ_ReadTextIntoHashedString(self, value) }
    }

    /// The `x`/`y`/`z` of the element already stepped into. Reading sets `w` to
    /// `1.0`.
    pub fn read_vector(&mut self, value: &mut Math::cVec4) -> bool {
        unsafe { hap_detail_DocumentArchiveZ_ReadVector(self, value) }
    }

    /// Reads the reference in the element `name` into `puid`: the `code` (the crc of a class name) and the `id` of what it names; false when the element, its `code` or its `id` is missing. An archive that writes writes `puid` instead.
    pub fn read_puid_element(&mut self, name: &CStr, puid: &mut hap::Puid) -> bool {
        unsafe { hap_detail_DocumentArchiveZ_ReadPuidElement(self, name.as_cptr(), puid) }
    }

    /// Reads the area set in the element `name` into `area`: its `layer`, its `link` to another area action and its list of shapes; false when the element is missing or does not read.
    pub fn read_area_element(&mut self, name: &CStr, area: &mut ActionAreaMixin) -> bool {
        unsafe { hap_detail_DocumentArchiveZ_ReadAreaElement(self, name.as_cptr(), area) }
    }

    /// Reads the condition in the element `name`: its `type`, the `puid` of what it watches, its `condition` with a `state` and a `pred`, and its `args`; false when the element, the `puid` or the `condition` is missing.
    pub fn read_condition_element(
        &mut self,
        name: &CStr,
        condition: &mut hap::ConditionMixin,
    ) -> bool {
        unsafe { hap_detail_DocumentArchiveZ_ReadConditionElement(self, name.as_cptr(), condition) }
    }

    /// Reads the condition list in the element `name`: its `conditions` and its `type`; false when the element or its `conditions` is missing.
    pub fn read_multi_condition_element(
        &mut self,
        name: &CStr,
        conditions: &mut MultiConditionMixin,
    ) -> bool {
        unsafe {
            hap_detail_DocumentArchiveZ_ReadMultiConditionElement(self, name.as_cptr(), conditions)
        }
    }

    /// Reads the location in the element `name` through the location's own parse, which for a plain location reads `position`, `rotation` and `parent`; false when the element is missing or does not read.
    pub fn read_location_element(
        &mut self,
        name: &CStr,
        location: &mut hap::LocationMixin,
    ) -> bool {
        unsafe { hap_detail_DocumentArchiveZ_ReadLocationElement(self, name.as_cptr(), location) }
    }

    /// Reads the script `id` in the element `name` into `script`, a missing one as 0; an id other than the script's current one that is 0 or taken by another script becomes a random id instead, which steps the main RNG; false when the element is missing or its id does not read.
    pub fn read_script_element(&mut self, name: &CStr, script: &mut hap::ScriptMixin) -> bool {
        unsafe { hap_detail_DocumentArchiveZ_ReadScriptElement(self, name.as_cptr(), script) }
    }

    /// Reads the state in the element `name`: its `label` and its `value`, a missing one read as no label or 0; false when the element is missing or a part does not read.
    pub fn read_state_element(&mut self, name: &CStr, state: &mut hap::State) -> bool {
        unsafe { hap_detail_DocumentArchiveZ_ReadStateElement(self, name.as_cptr(), state) }
    }

    /// `label` and `value` of the state element already stepped into.
    pub fn read_state_body(&mut self, state: &mut hap::State) -> bool {
        unsafe { hap_detail_DocumentArchiveZ_ReadStateBody(self, state) }
    }

    /// Reads the element `name` as a tree of `tag`/`value` nodes into `node`, replacing its children; false when the element is missing or does not read. An archive that writes writes `node` instead.
    pub fn read_child_section(&mut self, name: &CStr, node: &mut DocumentNode) -> bool {
        unsafe { hap_Hap_DocumentRecordNode_ParseChildSection(self, name.as_cptr(), node) }
    }

    /// The `attribute` bits of the action element already stepped into; keeps
    /// the low five bits and derives `0x400` from `off-on-reset`.
    pub fn read_action_attribute(&mut self, attribute: &mut u32) -> bool {
        unsafe { hap_detail_DocumentArchiveZ_GetActionElementAttribute(self, attribute) }
    }

    /// A `<size>`-prefixed list of vectors.
    pub fn read_vec3_array(&mut self, values: &mut DynamicArray<Hw::cVec3>) -> bool {
        unsafe { DynamicVec3Array_Parse(self, values) }
    }

    /// A `<size>`-prefixed list: the count as a strict int element, then one
    /// `value` element per item, which is how the game writes every list into
    /// the binary hap. Returns how many items were read; a missing list reads
    /// as empty.
    ///
    /// A count larger than `items` fails the read instead of truncating —
    /// leaving the surplus `value` elements unread would put the cursor on the
    /// wrong sibling and every following element of the caller would silently
    /// read the wrong node.
    ///
    /// While the archive writes, `items` are the live items: their number is
    /// written as the count, then every item through `read_item`.
    pub fn read_list<T>(
        &mut self,
        name: &CStr,
        items: &mut [T],
        mut read_item: impl FnMut(&mut Self, &mut T) -> bool,
    ) -> Option<usize> {
        if !self.find_node(name, TYPE_NODE) {
            return Some(0);
        }

        let mut count = if self.has_data() {
            0
        } else {
            i32::try_from(items.len()).unwrap_or(-1)
        };
        if count < 0
            || !self.read_int_element(c"size", &mut count)
            || count < 0
            || count as usize > items.len()
        {
            self.end_section(name, TYPE_NODE);
            return None;
        }

        for item in items.iter_mut().take(count as usize) {
            if !self.find_node(c"value", TYPE_NODE) {
                self.end_section(name, TYPE_NODE);
                return None;
            }
            let read = read_item(self, item);
            self.end_section(c"value", TYPE_NODE);
            if !read {
                self.end_section(name, TYPE_NODE);
                return None;
            }
        }

        self.end_section(name, TYPE_NODE);
        Some(count as usize)
    }
}

/// The element readers above with a missing element told apart from one that does not read:
/// `None` when the element is missing, otherwise whether its body read. Each body is the one
/// the game's element reader runs between stepping in and out.
#[allow(deprecated)]
impl Archive {
    /// Reads the state in the element `name` as `read_state_element` does; `None` when the element is missing, else whether its `label` and `value` read.
    pub fn read_state_element_if_present(
        &mut self,
        name: &CStr,
        state: &mut hap::State,
    ) -> Option<bool> {
        let type_id = unsafe { GetTypeID_hapState() };
        self.read_present(name, type_id, |archive| {
            let mut default: hap::State = unsafe { zeroed() };
            archive.read_state_label_property_or(c"label", state, &mut default)
                && archive.read_int_property_or(c"value", &mut state.state_value, 0)
        })
    }

    /// Reads the reference in the element `name` as `read_puid_element` does; `None` when the element is missing, else whether its `code` and `id` read.
    pub fn read_puid_element_if_present(
        &mut self,
        name: &CStr,
        puid: &mut hap::Puid,
    ) -> Option<bool> {
        let type_id = unsafe { GetTypeID_app_Puid() };
        self.read_present(name, type_id, |archive| unsafe {
            if archive.has_data() {
                app_Puid_Read(puid, archive)
            } else {
                app_Puid_Write(puid, archive)
            }
        })
    }

    /// Reads the condition list in the element `name` as `read_multi_condition_element` does; `None` when the element is missing, else whether its `conditions` and `type` read.
    pub fn read_multi_condition_element_if_present(
        &mut self,
        name: &CStr,
        conditions: &mut MultiConditionMixin,
    ) -> Option<bool> {
        let type_id = unsafe { GetTypeID_MultiConditionMixin() };
        self.read_present(name, type_id, |archive| unsafe {
            hap_MultiConditionMixin_Parse(conditions, archive)
        })
    }

    /// The body is the location's own `parse`, which for a `LocationMixin` is
    /// [`Self::read_pos_rot`].
    pub fn read_location_element_if_present(
        &mut self,
        name: &CStr,
        location: &mut hap::LocationMixin,
    ) -> Option<bool> {
        let type_id = unsafe { GetTypeID_LocationMixin() };
        self.read_present(name, type_id, |archive| archive.read_pos_rot(location))
    }
}

/// A missing element leaves the target alone and still succeeds, so these are
/// for values a `vParse` may omit.
#[allow(deprecated)]
impl Archive {
    /// Reads the element `name` into `value`; a missing element leaves `value` as it is and still succeeds, false only when the element is there but does not read.
    pub fn read_bool_property(&mut self, name: &CStr, value: &mut bool) -> bool {
        unsafe { HapAction_ReadBoolProperty(self, name.as_cptr(), value) }
    }

    /// Reads the element `name` into `value`; a missing element leaves `value` as it is and still succeeds, false only when the element is there but does not read.
    pub fn read_int_property(&mut self, name: &CStr, value: &mut i32) -> bool {
        unsafe { HapAction_ReadIntProperty(self, name.as_cptr(), value) }
    }

    /// Reads the element `name` into `value`; a missing element leaves `value` as it is and still succeeds, false only when the element is there but does not read.
    pub fn read_float_property(&mut self, name: &CStr, value: &mut f32) -> bool {
        unsafe { HapAction_ReadFloatProperty(self, name.as_cptr(), value) }
    }

    /// Reads the area set (`layer`, `link` and shapes) in the element `name` into `area`; a missing element leaves `area` as it is and still succeeds, false only when the element is there but does not read.
    pub fn read_area_property(&mut self, name: &CStr, area: &mut ActionAreaMixin) -> bool {
        unsafe { HapAction_ReadAreaProperty(self, name.as_cptr(), area) }
    }

    /// Reads the condition in the element `name` as `read_condition_element` does, but a missing element leaves `condition` as it is and still succeeds.
    pub fn read_condition_property(
        &mut self,
        name: &CStr,
        condition: &mut hap::ConditionMixin,
    ) -> bool {
        unsafe { HapAction_ReadConditionProperty(self, name.as_cptr(), condition) }
    }

    /// The `normal`/`hard`/`extream` layout sets of one element.
    pub fn read_entity_layouts_property(
        &mut self,
        name: &CStr,
        layouts: &mut EntityLayoutsMixins,
    ) -> bool {
        unsafe { HapAction_ReadEntityLayoutsProperty(self, name.as_cptr(), layouts) }
    }

    /// One difficulty's layout values, the inner half of
    /// [`Self::read_entity_layouts_property`].
    pub fn read_entity_layouts_values(
        &mut self,
        name: &CStr,
        layouts: &mut EntityLayoutsMixin,
    ) -> bool {
        unsafe { HapAction_ReadEntityLayoutsValues(self, name.as_cptr(), layouts) }
    }

    /// Reads exactly like [`Self::read_area_property`]; `is_default` only
    /// matters while writing, where an empty mixin leaves the element out.
    pub fn read_area_property_or(
        &mut self,
        name: &CStr,
        area: &mut ActionAreaMixin,
        is_default: bool,
    ) -> bool {
        unsafe { hap_ActionAreaMixin_ParseArea(self, name.as_cptr(), area, is_default as u8) }
    }
}

/// Same as the `*_property` family, plus: a missing element writes the default,
/// and while writing the element is skipped entirely when the value still
/// equals it.
#[allow(deprecated)]
impl Archive {
    /// Reads the element `name` into `value`; a missing element sets `value` to `default` and still succeeds, false only when the element is there but does not read.
    pub fn read_bool_property_or(&mut self, name: &CStr, value: &mut bool, default: bool) -> bool {
        let mut default = default;
        unsafe { HapAction_ReadBoolPropertyOrDefault(self, name.as_cptr(), value, &mut default) }
    }

    /// Reads the element `name` into `value`; a missing element sets `value` to `default` and still succeeds, false only when the element is there but does not read.
    pub fn read_int_property_or(&mut self, name: &CStr, value: &mut i32, default: i32) -> bool {
        let mut default = default;
        unsafe { HapAction_ReadIntPropertyOrDefault(self, name.as_cptr(), value, &mut default) }
    }

    /// Reads the element `name` into `value`; a missing element sets `value` to `default` and still succeeds, false only when the element is there but does not read.
    pub fn read_float_property_or(&mut self, name: &CStr, value: &mut f32, default: f32) -> bool {
        let mut default = default;
        unsafe { HapAction_ReadFloatPropertyOrDefault(self, name.as_cptr(), value, &mut default) }
    }

    /// Reads the element `name` into `value` as an unsigned 32-bit id; a missing element sets `value` to `default` and still succeeds, false only when the element is there but does not read.
    pub fn read_id_property_or(&mut self, name: &CStr, value: &mut i32, default: i32) -> bool {
        let mut default = default;
        unsafe { HapAction_ReadIdPropertyOrDefault(self, name.as_cptr(), value, &mut default) }
    }

    /// Reads the `x`, `y` and `z` of the element `name` into `value` with `w` set to 1; a missing element sets `value` to `default` and still succeeds, false only when the element is there but does not read.
    pub fn read_vector_property_or(
        &mut self,
        name: &CStr,
        value: &mut Math::cVec4,
        default: Math::cVec4,
    ) -> bool {
        let mut default = default;
        unsafe { HapAction_ReadVectorPropertyOrDefault(self, name.as_cptr(), value, &mut default) }
    }

    /// Reads the `min` and `max` of the element `name` into `range`, each 0 when missing and the two swapped when `min` is the larger; a missing element sets `range` to `default` and still succeeds.
    pub fn read_int_range_property_or(
        &mut self,
        name: &CStr,
        range: &mut hap::IntRange,
        default: &mut hap::IntRange,
    ) -> bool {
        unsafe { HapAction_ReadIntRangePropertyOrDefault(self, name.as_cptr(), range, default) }
    }

    /// Reads the `min` and `max` of the element `name` into `range`, each 0 when missing and the two swapped when `min` is the larger; a missing element sets `range` to `default` and still succeeds.
    pub fn read_float_range_property_or(
        &mut self,
        name: &CStr,
        range: &mut hap::FloatRange,
        default: &mut hap::FloatRange,
    ) -> bool {
        unsafe { HapAction_ReadFloatRangePropertyOrDefault(self, name.as_cptr(), range, default) }
    }

    /// The `parent` element of a layout.
    pub fn read_parent_property_or(
        &mut self,
        name: &CStr,
        value: &mut MatrixPuid,
        default: &mut MatrixPuid,
    ) -> bool {
        unsafe { HapAction_ReadParentPropertyOrDefault(self, name.as_cptr(), value, default) }
    }

    /// Reads or writes a layout's named parameter block, applying the default when reading an absent block.
    pub fn read_param_property_or(
        &mut self,
        name: &CStr,
        value: &mut hap::MetaParamHandle,
        default: &mut hap::MetaParamHandle,
    ) -> bool {
        unsafe { HapAction_ReadParamPropertyOrDefault(self, name.as_cptr(), value, default) }
    }

    /// The `label` of a state, without its `value`.
    pub fn read_state_label_property_or(
        &mut self,
        name: &CStr,
        value: &mut hap::State,
        default: &mut hap::State,
    ) -> bool {
        unsafe { HapAction_ReadStateLabelPropertyOrDefault(self, name.as_cptr(), value, default) }
    }
}

/// Mixins parse themselves from the element already stepped into.
#[allow(deprecated)]
impl Archive {
    /// Reads an area set from the element already stepped into: its `layer` and its `link`, 0 and none when missing, and its list of shapes, which replaces the old one; false when one of them is there but does not read.
    pub fn read_areas(&mut self, areas: &mut hap::ActionAreas) -> bool {
        unsafe { hap_ActionAreas_ParseAreas(areas, self) }
    }

    /// Reads a location's `position`, `rotation` and `parent` from the element already stepped into; a missing one reads as zero or no parent, false when one is there but does not read.
    pub fn read_pos_rot(&mut self, location: &mut hap::LocationMixin) -> bool {
        unsafe { hap_LocationMixin_ParsePosRot(location, self) }
    }

    pub fn read_variables(&mut self, variables: &mut hap::ActionVariablesMixin) -> bool {
        unsafe { hap_ActionVariablesMixin_Parse(variables, self) }
    }

    /// Reads the `param` block of a parameter mixin from the element already stepped into; a missing `param` sets the empty block, false when it is there but does not read. An archive that writes writes the block instead.
    pub fn read_meta_param(&mut self, param: &mut hap::MetaParamMixin) -> bool {
        unsafe { hap_MetaParamMixin_Parse(param, self) }
    }

    /// Reads a bezier curve from the element already stepped into: its `attribute` and `parent`, then its `controls` and `nodes` lists.
    pub fn read_curve(
        &mut self,
        curve: &mut hap::BezierCurveMixinT_BezierCurveAction_MyNode,
    ) -> bool {
        unsafe { hap_BezierCurveMixinT_lt_hap_BezierCurveAction_MyNode_gt__Parse(curve, self) }
    }
}
