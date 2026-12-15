//! Field-name JSON mods ("format 3", `.field.json`): `set` by field name and
//! raw `old`/`new` within a record, resolved against the game's own table
//! and Pailune's derived layouts into ordinary verified byte changes.
//!
//! Only fields whose offset is proven and whose name is certain may be set;
//! other operations (`clone_record`, `new_record`, `delete_record`,
//! `array_append`, `scale`) are refused with a message.

mod change;
mod index;
mod matches;
mod names;
mod resolve;
mod target;
mod types;
mod wildcard;

pub(crate) use change::change;
pub use resolve::{resolve, with_fields};
pub use super::format3_read::{is_format3, parse};
pub use types::{FieldPatch, Intent};
