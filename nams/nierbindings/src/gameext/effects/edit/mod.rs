//! Effect files, edited record by record.
//!
//! An effect file is the list of records one effect number plays. Each record fills some of 27
//! slots in a fixed order, and PART, MOVE, EMIF and TEX are in every record. Some optional slots
//! are read only while a bit in PART or MOVE announces them. An edited file goes into the editor
//! bank under a `<mod>:<name>` and replaces what that name played before; a mod ships it as
//! `effects/<name>.est`.

mod blank;
mod classes;
mod field;
mod fields;
mod file;
mod finalize;
mod problem;
pub mod slots;
mod templates;

pub use blank::{Blank, BlankSlot};
pub use fields::{FIELDS, FieldDef, FieldGroup, FieldName, FieldUnit};
pub use templates::Template;
pub use finalize::Finalize;
pub use classes::{ESP_CLASSES, EspClass, EspFamily, esp_class};
pub use field::{Field, FieldKind, Fields, Value};
pub use file::EffectFile;
pub use problem::Problem;
pub use slots::OptionalSlots;
