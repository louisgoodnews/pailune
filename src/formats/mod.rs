//! Shared data formats: the change model of a JSON mod, its format-3 intents,
//! the hex notation, the table index form, and the [`source::TableSource`]
//! trait through which `patch` reaches the game's tables.
//!
//! `patch` and `tables` both depend on this module, and this module depends on
//! neither of them, so the two can no longer form a cycle.

pub mod change;
pub mod hex;
pub mod intent;
pub mod source;
pub mod table;
