pub use nams_sdk_derive::Abi;

/// A field as `(name, offset, type)`, or an enum variant as `(name, value, "=")`.
pub type AbiField = (&'static str, usize, &'static str);

/// A type that crosses between NAMS and a plugin.
pub trait Abi {
    const FIELDS: &'static [AbiField];
}
