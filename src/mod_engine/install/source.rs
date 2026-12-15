//! Recognises what kind of source a mod is, and names the mod from it.

use super::super::archive;
use super::super::archive::ArchiveKind;
use crate::error::{PailuneError, Result};
use std::path::Path;

/// What kind of source the user picked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum SourceKind {
    Directory,
    Archive(ArchiveKind),
    LooseFile,
}

/// Makes an arbitrary title safe to use as a staging directory name.
pub fn sanitize_name(raw: &str) -> String {
    let cleaned: String = raw
        .chars()
        .map(|c| match c {
            '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => '_',
            c if c.is_control() => '_',
            c => c,
        })
        .collect();
    match cleaned.trim().trim_start_matches('.') {
        "" => "Unnamed mod".to_string(),
        name => name.to_string(),
    }
}

/// Classifies what the user picked by type and extension.
pub(super) fn source_kind(source: &Path) -> SourceKind {
    match (source.is_dir(), archive::kind_of(source)) {
        (true, _) => SourceKind::Directory,
        (false, Some(kind)) => SourceKind::Archive(kind),
        (false, None) => SourceKind::LooseFile,
    }
}

/// Derives a mod name from the file or folder name (without archive suffix).
pub(super) fn mod_name(source: &Path) -> Result<String> {
    let raw = match source_kind(source) {
        SourceKind::Directory => source.file_name(),
        _ => source.file_stem(),
    };
    raw.map(|n| n.to_string_lossy().trim().to_string())
        .filter(|n| !n.is_empty() && !n.starts_with('.'))
        .ok_or_else(|| PailuneError::Invalid(format!("cannot name mod from {}", source.display())))
}
