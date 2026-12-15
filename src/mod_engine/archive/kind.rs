//! Recognises an archive's format and checks that its entries are safe to extract.

use crate::error::{PailuneError, Result};
use std::path::{Component, Path};

/// Supported archive formats.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArchiveKind {
    Zip,
    SevenZip,
    Rar,
}

/// Detects the archive format from the file extension.
pub fn kind_of(path: &Path) -> Option<ArchiveKind> {
    let ext = path.extension()?.to_string_lossy().to_lowercase();
    match ext.as_str() {
        "zip" => Some(ArchiveKind::Zip),
        "7z" => Some(ArchiveKind::SevenZip),
        "rar" => Some(ArchiveKind::Rar),
        _ => None,
    }
}

/// Whether an entry path stays inside the extraction root.
pub fn is_safe_entry(entry: &Path) -> bool {
    entry
        .components()
        .all(|c| matches!(c, Component::Normal(_) | Component::CurDir))
}

/// Rejects an unsafe entry with a descriptive error.
pub(super) fn guard(entry: &Path) -> Result<()> {
    match is_safe_entry(entry) {
        true => Ok(()),
        false => Err(PailuneError::Archive(format!(
            "unsafe path in archive: {}",
            entry.display()
        ))),
    }
}
