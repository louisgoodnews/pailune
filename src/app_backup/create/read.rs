//! Reads a backup's manifest and info without extracting the archive.

use super::super::{BackupInfo, BackupKind, FORMAT};
use crate::error::IoContext;
use crate::error::{PailuneError, Result};
use serde_json::Value;
use std::fs;
use std::io::Read;
use std::path::Path;

/// Reads the manifest of a backup archive.
pub fn read_manifest(path: &Path) -> Result<Value> {
    let mut archive = zip::ZipArchive::new(fs::File::open(path).at(path)?)?;
    let mut text = String::new();
    archive
        .by_name("manifest.json")?
        .read_to_string(&mut text)
        .at(path)?;
    let manifest: Value = serde_json::from_str(&text)?;
    match manifest.get("format").and_then(Value::as_u64) {
        Some(FORMAT) => Ok(manifest),
        _ => Err(PailuneError::Invalid(format!(
            "{} is not a Pailune backup (or a newer format)",
            path.display()
        ))),
    }
}

/// Describes a backup archive, if it is one.
pub fn read_info(path: &Path) -> Option<BackupInfo> {
    let m = read_manifest(path).ok()?;
    Some(BackupInfo {
        path: path.to_path_buf(),
        created_at: m.get("created_at")?.as_i64()?,
        kind: BackupKind::parse(m.get("kind")?.as_str()?),
        label: m
            .get("label")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string(),
        mods: m.get("mods").and_then(Value::as_u64).unwrap_or(0) as usize,
        size: fs::metadata(path).map(|md| md.len()).unwrap_or(0),
        app_version: m
            .get("app_version")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string(),
    })
}
