//! Read-only data table browser: listing available tables from the game's
//! archives, extracting table headers and bodies, and decoding record fields.

mod inspect;
mod listing;
mod read;
#[cfg(test)]
pub(crate) mod tests;
mod types;

pub use inspect::inspect_record;
pub use listing::list_tables;
pub use read::{read_table, read_table_raw};
pub use types::{DecodedField, InspectedRecord, TableSummary};
