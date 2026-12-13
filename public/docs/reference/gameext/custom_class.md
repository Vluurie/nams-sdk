# `nierbindings::gameext::custom_class`

_Generated from the comments in the source._

## `nierbindings::gameext::custom_class`

Vtable storage helpers shared by custom behavior and action classes.

Source: [mod.rs](../../../../nams/nierbindings/src/gameext/custom_class/mod.rs)

| Item | What it does |
| --- | --- |
| `struct ClassVTable` | A custom class's copy of its base class's vtable, and whether the class is registered. |
| `const fn ClassVTable::new() -> Self` | An empty vtable copy, not registered. |
| `fn ClassVTable::is_registered(&self) -> bool` | Whether the vtable copy is built and the class registered; false while the build is still running. |
