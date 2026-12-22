use std::ffi::CStr;
use std::fmt;
use std::mem::{MaybeUninit, zeroed};

use crate::bindings::Hw::cVec3;
use crate::bindings::Math::cVec4;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::hap_ActionAreaMixin_vFree;
use crate::bindings::hap::Actions::Mixins::ActionAreaMixin;
use crate::bindings::hap::{Action, FloatRange, HashedString, IntRange, Puid, State};
use crate::bindings::lib::Archive;
use crate::gameext::HashedStr;
use crate::gameext::document_archivez_ext::TYPE_NODE;

/// A field the package did not hold in a readable form, by its XML name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ParseError {
    pub field: &'static str,
}

impl ParseError {
    /// The error for the field `name`; a name that is not UTF-8 reads as `<non-utf8 field name>`.
    pub fn at(name: &'static CStr) -> Self {
        Self {
            field: name.to_str().unwrap_or("<non-utf8 field name>"),
        }
    }
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "field `{}` could not be read", self.field)
    }
}

/// A value a custom action reads from its package.
///
/// `#[derive(CustomAction)]` and `#[derive(ActionRecord)]` build the parser of an action from the
/// `ActionField` of each `#[field]`.
pub trait ActionField: Sized {
    /// The field links itself to the action in `init`, so it cannot start from a given value.
    const LINKED: bool = false;

    /// Writes the field's first value where the action holds it. The action's base is already
    /// constructed; a mixin links itself to `action` and names itself `label`.
    fn init(slot: &mut MaybeUninit<Self>, action: &mut Action, label: &'static CStr);

    /// Reads the element `name`; a missing element leaves the value as it is. While the archive
    /// writes, writes the value into `name` and leaves it as it is.
    ///
    /// `initial` is the field's `default = ..`, `None` when the field starts from what `init`
    /// writes. A field read with a default reads a missing element as its initial value, and a
    /// write without defaults leaves out a value equal to it.
    fn read(
        &mut self,
        archive: &mut Archive,
        name: &'static CStr,
        initial: Option<&Self>,
    ) -> Result<(), ParseError>;

    /// Whether the value lies in `min..=max`, for `#[field(range = ..)]`.
    fn in_range(&self, _min: f64, _max: f64) -> bool {
        true
    }

    /// Gives back what the engine holds for the field (strings, arrays, the mixin's link to the
    /// action) before the action is freed; Rust's own drop runs after it.
    fn release(&mut self) {}
}

fn read_with(name: &'static CStr, read: impl FnOnce(&CStr) -> bool) -> Result<(), ParseError> {
    if read(name) {
        Ok(())
    } else {
        Err(ParseError::at(name))
    }
}

/// A missing element (`None`) leaves the value as it is; a present one that does not read fails.
pub(super) fn read_if_present(name: &'static CStr, read: Option<bool>) -> Result<(), ParseError> {
    match read {
        Some(false) => Err(ParseError::at(name)),
        _ => Ok(()),
    }
}

impl ActionField for i32 {
    fn init(slot: &mut MaybeUninit<Self>, _action: &mut Action, _label: &'static CStr) {
        slot.write(0);
    }

    fn read(
        &mut self,
        archive: &mut Archive,
        name: &'static CStr,
        _initial: Option<&Self>,
    ) -> Result<(), ParseError> {
        read_with(name, |name| archive.read_int_property(name, self))
    }

    fn in_range(&self, min: f64, max: f64) -> bool {
        (min..=max).contains(&f64::from(*self))
    }
}

impl ActionField for f32 {
    fn init(slot: &mut MaybeUninit<Self>, _action: &mut Action, _label: &'static CStr) {
        slot.write(0.0);
    }

    fn read(
        &mut self,
        archive: &mut Archive,
        name: &'static CStr,
        _initial: Option<&Self>,
    ) -> Result<(), ParseError> {
        read_with(name, |name| archive.read_float_property(name, self))
    }

    fn in_range(&self, min: f64, max: f64) -> bool {
        (min..=max).contains(&f64::from(*self))
    }
}

/// Stored as `0`/`1` in the package.
impl ActionField for bool {
    fn init(slot: &mut MaybeUninit<Self>, _action: &mut Action, _label: &'static CStr) {
        slot.write(false);
    }

    fn read(
        &mut self,
        archive: &mut Archive,
        name: &'static CStr,
        _initial: Option<&Self>,
    ) -> Result<(), ParseError> {
        read_with(name, |name| archive.read_bool_property(name, self))
    }
}

/// An `<area>` list, linked to the action as one of its mixins.
impl ActionField for ActionAreaMixin {
    const LINKED: bool = true;

    fn init(slot: &mut MaybeUninit<Self>, action: &mut Action, label: &'static CStr) {
        let area = slot.write(unsafe { zeroed() });
        // SAFETY: `slot` is where `action` holds the field, which lives and stays put with it.
        unsafe { area.init(label, action) };
    }

    fn read(
        &mut self,
        archive: &mut Archive,
        name: &'static CStr,
        _initial: Option<&Self>,
    ) -> Result<(), ParseError> {
        read_with(name, |name| archive.read_area_property(name, self))
    }

    #[allow(deprecated)]
    fn release(&mut self) {
        unsafe { hap_ActionAreaMixin_vFree(self, 0) };
    }
}

/// A struct read from one `value` element of a list, or from a nested node.
pub trait ActionRecord: Sized {
    /// The record before anything is read into it.
    fn new() -> Self;

    /// Reads the record's fields from the element the archive stands in, or writes them into it
    /// while the archive writes.
    fn read_fields(&mut self, archive: &mut Archive) -> Result<(), ParseError>;
}

/// Reads a record from the node `name`; a missing node leaves the record as it is. While the
/// archive writes, writes the record into the node.
pub fn read_record<R: ActionRecord>(
    record: &mut R,
    archive: &mut Archive,
    name: &'static CStr,
) -> Result<(), ParseError> {
    if !archive.find_node(name, TYPE_NODE) {
        return Ok(());
    }
    let read = record.read_fields(archive);
    archive.end_section(name, TYPE_NODE);
    read
}

/// A `<size>`-prefixed list: one record per `value` element. A missing list reads as empty.
impl<T: ActionRecord> ActionField for Vec<T> {
    fn init(slot: &mut MaybeUninit<Self>, _action: &mut Action, _label: &'static CStr) {
        slot.write(Vec::new());
    }

    fn read(
        &mut self,
        archive: &mut Archive,
        name: &'static CStr,
        _initial: Option<&Self>,
    ) -> Result<(), ParseError> {
        let reading = archive.has_data();
        if reading {
            self.clear();
        }
        if !archive.find_node(name, TYPE_NODE) {
            return Ok(());
        }
        let read = if reading {
            read_items(self, archive)
        } else {
            write_items(self, archive)
        };
        archive.end_section(name, TYPE_NODE);
        read.map_err(|error| error.unwrap_or(ParseError::at(name)))
    }
}

/// The items of the list element the archive stands in; `Err(None)` for a bad count or a
/// missing `value`.
fn read_items<T: ActionRecord>(
    items: &mut Vec<T>,
    archive: &mut Archive,
) -> Result<(), Option<ParseError>> {
    let mut count = 0i32;
    if !archive.read_int_element(c"size", &mut count) {
        return Err(None);
    }
    let count = usize::try_from(count).map_err(|_| None)?;
    for _ in 0..count {
        if !archive.find_node(c"value", TYPE_NODE) {
            return Err(None);
        }
        let mut item = T::new();
        let read = item.read_fields(archive);
        archive.end_section(c"value", TYPE_NODE);
        read.map_err(Some)?;
        items.push(item);
    }
    Ok(())
}

/// Writes `size` and one `value` element per item into the list element the archive stands in;
/// `Err(None)` when the count or a `value` is not written.
fn write_items<T: ActionRecord>(
    items: &mut [T],
    archive: &mut Archive,
) -> Result<(), Option<ParseError>> {
    let mut count = i32::try_from(items.len()).map_err(|_| None)?;
    if !archive.read_int_element(c"size", &mut count) {
        return Err(None);
    }
    for item in items {
        if !archive.find_node(c"value", TYPE_NODE) {
            return Err(None);
        }
        let written = item.read_fields(archive);
        archive.end_section(c"value", TYPE_NODE);
        written.map_err(Some)?;
    }
    Ok(())
}

/// What `init` writes for the fields read with a default.
const ID_START: u32 = 0;
const VEC4_START: cVec4 = cVec4::new(0.0, 0.0, 0.0, 1.0);
const VEC3_START: cVec3 = cVec3::new(0.0, 0.0, 0.0);
const INT_RANGE_START: IntRange = IntRange { min: 0, max: 0 };
const FLOAT_RANGE_START: FloatRange = FloatRange { min: 0.0, max: 0.0 };

/// An `id`/hex value.
impl ActionField for u32 {
    fn init(slot: &mut MaybeUninit<Self>, _action: &mut Action, _label: &'static CStr) {
        slot.write(ID_START);
    }

    fn read(
        &mut self,
        archive: &mut Archive,
        name: &'static CStr,
        initial: Option<&Self>,
    ) -> Result<(), ParseError> {
        let default = initial.copied().unwrap_or(ID_START).cast_signed();
        let mut raw = self.cast_signed();
        read_with(name, |name| {
            archive.read_id_property_or(name, &mut raw, default)
        })?;
        *self = raw.cast_unsigned();
        Ok(())
    }

    fn in_range(&self, min: f64, max: f64) -> bool {
        (min..=max).contains(&f64::from(*self))
    }
}

/// `x`/`y`/`z` of a vector element; reading sets `w` to `1.0`.
impl ActionField for cVec4 {
    fn init(slot: &mut MaybeUninit<Self>, _action: &mut Action, _label: &'static CStr) {
        slot.write(VEC4_START);
    }

    fn read(
        &mut self,
        archive: &mut Archive,
        name: &'static CStr,
        initial: Option<&Self>,
    ) -> Result<(), ParseError> {
        let default = initial.copied().unwrap_or(VEC4_START);
        read_with(name, |name| {
            archive.read_vector_property_or(name, self, default)
        })
    }
}

/// A position, angle or direction: `x`/`y`/`z` of a vector element.
impl ActionField for cVec3 {
    fn init(slot: &mut MaybeUninit<Self>, _action: &mut Action, _label: &'static CStr) {
        slot.write(VEC3_START);
    }

    fn read(
        &mut self,
        archive: &mut Archive,
        name: &'static CStr,
        initial: Option<&Self>,
    ) -> Result<(), ParseError> {
        let initial = initial.copied().unwrap_or(VEC3_START);
        let default = cVec4::new(initial.x, initial.y, initial.z, 1.0);
        let mut read = cVec4::new(self.x, self.y, self.z, 1.0);
        read_with(name, |name| {
            archive.read_vector_property_or(name, &mut read, default)
        })?;
        if archive.has_data() {
            *self = cVec3::new(read.x, read.y, read.z);
        }
        Ok(())
    }
}

/// `min` and `max` children.
impl ActionField for IntRange {
    fn init(slot: &mut MaybeUninit<Self>, _action: &mut Action, _label: &'static CStr) {
        slot.write(INT_RANGE_START);
    }

    fn read(
        &mut self,
        archive: &mut Archive,
        name: &'static CStr,
        initial: Option<&Self>,
    ) -> Result<(), ParseError> {
        let mut default = initial.map_or(INT_RANGE_START, |range| IntRange {
            min: range.min,
            max: range.max,
        });
        read_with(name, |name| {
            archive.read_int_range_property_or(name, self, &mut default)
        })
    }
}

/// `min` and `max` children.
impl ActionField for FloatRange {
    fn init(slot: &mut MaybeUninit<Self>, _action: &mut Action, _label: &'static CStr) {
        slot.write(FLOAT_RANGE_START);
    }

    fn read(
        &mut self,
        archive: &mut Archive,
        name: &'static CStr,
        initial: Option<&Self>,
    ) -> Result<(), ParseError> {
        let mut default = initial.map_or(FLOAT_RANGE_START, |range| FloatRange {
            min: range.min,
            max: range.max,
        });
        read_with(name, |name| {
            archive.read_float_range_property_or(name, self, &mut default)
        })
    }
}

/// A scene state: `label` and an optional `value`.
impl ActionField for State {
    fn init(slot: &mut MaybeUninit<Self>, _action: &mut Action, _label: &'static CStr) {
        slot.write(unsafe { zeroed() });
    }

    fn read(
        &mut self,
        archive: &mut Archive,
        name: &'static CStr,
        _initial: Option<&Self>,
    ) -> Result<(), ParseError> {
        read_if_present(name, archive.read_state_element_if_present(name, self))
    }
}

/// A `puid`: the `code` of an object and its `id`.
impl ActionField for Puid {
    fn init(slot: &mut MaybeUninit<Self>, _action: &mut Action, _label: &'static CStr) {
        slot.write(unsafe { zeroed() });
    }

    fn read(
        &mut self,
        archive: &mut Archive,
        name: &'static CStr,
        _initial: Option<&Self>,
    ) -> Result<(), ParseError> {
        read_if_present(name, archive.read_puid_element_if_present(name, self))
    }
}

/// Text kept as an engine string.
impl ActionField for HashedString {
    fn init(slot: &mut MaybeUninit<Self>, _action: &mut Action, _label: &'static CStr) {
        slot.write(HashedStr::new("").map_or_else(HashedString::empty, HashedStr::into_handle));
    }

    /// A missing element leaves the text as it is.
    fn read(
        &mut self,
        archive: &mut Archive,
        name: &'static CStr,
        _initial: Option<&Self>,
    ) -> Result<(), ParseError> {
        if !archive.has_data() {
            return read_with(name, |name| archive.read_hashed_string_element(name, self));
        }
        archive.read_hashed_string_element(name, self);
        Ok(())
    }
}

/// Text kept as a Rust string.
impl ActionField for String {
    fn init(slot: &mut MaybeUninit<Self>, _action: &mut Action, _label: &'static CStr) {
        slot.write(String::new());
    }

    /// A missing element leaves the text as it is.
    fn read(
        &mut self,
        archive: &mut Archive,
        name: &'static CStr,
        _initial: Option<&Self>,
    ) -> Result<(), ParseError> {
        if !archive.has_data() {
            let mut text =
                HashedStr::new(self).map_or_else(HashedString::empty, HashedStr::into_handle);
            return read_with(name, |name| {
                archive.read_hashed_string_element(name, &mut text)
            });
        }
        let mut text = HashedStr::new("").map_or_else(HashedString::empty, HashedStr::into_handle);
        if archive.read_hashed_string_element(name, &mut text) {
            *self = text.to_string();
        }
        Ok(())
    }
}
