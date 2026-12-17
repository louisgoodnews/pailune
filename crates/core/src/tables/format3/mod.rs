//! Field-name JSON mods ("format 3", `.field.json`): `set` by field name and
//! raw `old`/`new` within a record, resolved against the game's own table
//! and Pailune's derived layouts into ordinary verified byte changes.
//!
//! Only fields whose offset is proven and whose name is certain may be set.
//! `new_record` adds a copy of a template record, applied before the other
//! intents; other operations (`clone_record`, `delete_record`, `array_append`,
//! `scale`) are refused with a message.

mod change;
mod index;
mod insert;
mod insert_patch;
mod insert_spec;
mod matches;
mod names;
mod resolve;
mod target;
#[cfg(test)]
pub(crate) mod tests;
mod wildcard;

pub use crate::formats::intent::{FieldPatch, Intent};
pub use insert::{Inserted, insert_records};
pub use resolve::{resolve, with_fields};
