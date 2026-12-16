//! Layouts of the game's data tables (`*.staticinfobody`), derived from the
//! game itself (`docs/research/table-layouts.md`), and an exact decoder.
//!
//! A layout is trusted only after it decodes **every record** of the
//! installed table with no byte left over ([`verify`]); otherwise its table
//! is treated as unknown for this game build. A *partial* layout lists only
//! a table's leading fields; it is trusted when those decode on every record. Each field records whether its
//! offset is proven (every exact fit agrees) and whether its name is certain
//! (no other field of the class has the same shape, so names cannot swap).

pub mod browser;
pub mod format3;
pub mod layout_report;
mod source;
pub mod value;

mod records;
mod registry;
mod schema;
mod spans;
#[cfg(test)]
pub(crate) mod tests;
mod verify;

pub use source::GameTables;

pub use records::{Record, records};
pub use registry::layouts;
pub use registry::table;
pub use schema::{Field, Table};
pub use spans::{skip, skip_field, spans, u32_at};
pub use verify::verify;
