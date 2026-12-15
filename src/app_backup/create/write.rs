//! Writes a backup archive: adds the files and staging folder, then creates it.

use super::super::{BackupInfo, BackupKind, FORMAT};
use super::read_info;
use crate::config::paths::DataPaths;
use crate::error::IoContext;
use crate::error::{PailuneError, Result};
use crate::mod_engine::install::unique_suffix;
use rusqlite::{Connection, MAIN_DB};
use serde_json::json;
use std::fs;
use std::io::Write;
use std::path::Path;
use walkdir::WalkDir;
use zip::write::SimpleFileOptions;

/// Adds one file to the archive.
pub(crate) fn add_file(zip: &mut zip::ZipWriter<fs::File>, name: &str, path: &Path) -> Result<()> {
    zip.start_file(name, SimpleFileOptions::default())?;
    let mut source = fs::File::open(path).at(path)?;
    std::io::copy(&mut source, zip).at(path).map(drop)
}

/// Adds every staged mod file (hidden work folders are skipped).
fn add_staging(zip: &mut zip::ZipWriter<fs::File>, staging: &Path) -> Result<()> {
    WalkDir::new(staging)
        .min_depth(1)
        .into_iter()
        .filter_entry(|e| !e.file_name().to_string_lossy().starts_with(".pailune"))
        .filter(|e| e.as_ref().map_or(true, |e| e.file_type().is_file()))
        .try_for_each(|entry| {
            let entry = entry?;
            let rel = entry.path().strip_prefix(staging).unwrap_or(entry.path());
            add_file(
                zip,
                &format!("staging/{}", rel.to_string_lossy().replace('\\', "/")),
                entry.path(),
            )
        })
}

/// Writes a backup into `paths.backups`; the database is copied with
/// SQLite's online backup, so a running Pailune is captured consistently.
pub fn create(
    paths: &DataPaths,
    conn: &Connection,
    kind: BackupKind,
    label: &str,
    now: i64,
) -> Result<BackupInfo> {
    fs::create_dir_all(&paths.backups).at(&paths.backups)?;
    let snapshot = paths.backups.join(format!(".snapshot-{}", unique_suffix()));
    conn.backup(MAIN_DB, &snapshot, None::<fn(rusqlite::backup::Progress)>)?;
    let mods = crate::db::mods::load(conn)?.mods.len();
    let target = paths.backups.join(format!(
        "pailune-{now}-{}-{}.zip",
        kind.as_str(),
        unique_suffix()
    ));
    let part = target.with_extension("zip.part");
    let manifest = json!({
        "format": FORMAT, "created_at": now, "kind": kind.as_str(), "label": label,
        "mods": mods, "app_version": env!("CARGO_PKG_VERSION"),
    });
    let written = (|| {
        let mut zip = zip::ZipWriter::new(fs::File::create(&part).at(&part)?);
        zip.start_file("manifest.json", SimpleFileOptions::default())?;
        zip.write_all(manifest.to_string().as_bytes()).at(&part)?;
        add_file(&mut zip, "pailune.sqlite3", &snapshot)?;
        if paths.config_file.is_file() {
            add_file(&mut zip, "config.toml", &paths.config_file)?;
        }
        if kind == BackupKind::Full {
            add_staging(&mut zip, &paths.staging)?;
        }
        zip.finish()?;
        fs::rename(&part, &target).at(&target)
    })();
    let _ = fs::remove_file(&snapshot);
    if written.is_err() {
        let _ = fs::remove_file(&part);
    }
    written?;
    read_info(&target).ok_or_else(|| PailuneError::Invalid("backup written but unreadable".into()))
}
