//! Checks that a table's layout decodes every record of the installed body.

use super::records::records;
use super::registry::layouts;
use super::schema::Table;
use super::spans::spans;
use crate::error::{PailuneError, Result};

/// Whether `table` decodes every record of this body exactly.
pub fn verify(table: &Table, header: &[u8], body: &[u8]) -> Result<()> {
    let key_size = crate::formats::table::parse_index(header, body).map(|i| i.key_size);
    if key_size != Some(table.key_size) {
        return Err(PailuneError::Invalid(format!(
            "the index of {} changed in this game build; format-3 changes to it are disabled",
            table.class
        )));
    }
    let records = records(header, body)?;
    let bad = records
        .iter()
        .filter(|r| spans(table, &body[r.payload..r.end]).is_none())
        .count();
    match bad {
        0 => Ok(()),
        n => Err(PailuneError::Invalid(format!(
            "the layout of {} (derived from game {}, {} records) does not match this game \
             build ({n} of {} records); format-3 changes to it are disabled",
            table.class,
            layouts().game_version,
            table.records,
            records.len()
        ))),
    }
}
