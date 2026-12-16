//! Reads the raw header and body bytes of a table, and parses its records.

use crate::error::{PailuneError, Result};
use crate::paz::{extract, pamt};
use crate::tables::{Record, records};
use std::fs;
use std::path::Path;

/// Reads the unparsed header and body bytes for a table from archive group 0008.
pub fn read_table_raw(game_dir: &Path, stem: &str) -> Result<(Vec<u8>, Vec<u8>)> {
    let group_dir = game_dir.join("0008");
    let pamt_path = group_dir.join("0.pamt");
    let pamt_bytes = fs::read(&pamt_path)
        .map_err(|e| PailuneError::Invalid(format!("could not read 0.pamt: {e}")))?;
    let index = pamt::parse("0008", &pamt_bytes)?;

    let body_path = format!("gamedata/binarystaticinfo__/bin/{stem}.staticinfobody");
    let header_path = format!("gamedata/binarystaticinfo__/bin/{stem}.staticinfoheader");

    let body_record = index
        .files
        .get(&body_path)
        .ok_or_else(|| PailuneError::Invalid(format!("table {stem} body not in 0.pamt")))?;
    let header_record = index
        .files
        .get(&header_path)
        .ok_or_else(|| PailuneError::Invalid(format!("table {stem} header not in 0.pamt")))?;

    let body_bytes = extract::extract(&group_dir, &body_path, body_record)?;
    let header_bytes = extract::extract(&group_dir, &header_path, header_record)?;
    Ok((header_bytes, body_bytes))
}

/// Reads the header and body for a table from 0008, and parses its records.
pub fn read_table(game_dir: &Path, stem: &str) -> Result<(Vec<Record>, Vec<u8>)> {
    let (header_bytes, body_bytes) = read_table_raw(game_dir, stem)?;
    let recs = records(&header_bytes, &body_bytes)?;
    Ok((recs, body_bytes))
}
