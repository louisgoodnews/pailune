//! Extracts an archive into a folder, using the extractor for its format.

use super::ArchiveKind;
use super::guard;
use super::is_safe_entry;
use super::sanitize_permissions;
use crate::error::{PailuneError, Result};
use std::fs;
use std::path::{Path, PathBuf};

/// Extracts `archive` into the existing directory `dest`.
pub fn extract(archive: &Path, kind: ArchiveKind, dest: &Path) -> Result<()> {
    match kind {
        ArchiveKind::Zip => extract_zip(archive, dest),
        ArchiveKind::SevenZip => extract_7z(archive, dest),
        ArchiveKind::Rar => extract_rar(archive, dest),
    }?;
    sanitize_permissions(dest)
}

/// `zip` itself refuses entries escaping `dest`.
fn extract_zip(archive: &Path, dest: &Path) -> Result<()> {
    let file = fs::File::open(archive).map_err(|e| PailuneError::Archive(e.to_string()))?;
    zip::ZipArchive::new(file)?.extract(dest)?;
    Ok(())
}

/// Extracts a 7z archive, rejecting entries outside `dest`.
fn extract_7z(archive: &Path, dest: &Path) -> Result<()> {
    let root: PathBuf = dest.to_path_buf();
    sevenz_rust2::decompress_file_with_extract_fn(archive, dest, |entry, reader, target| {
        let inside = target.strip_prefix(&root).is_ok_and(is_safe_entry)
            && is_safe_entry(Path::new(entry.name()));
        match inside {
            true => sevenz_rust2::default_entry_extract_fn(entry, reader, target),
            false => Err(sevenz_rust2::Error::Other(
                format!("unsafe path in archive: {}", entry.name()).into(),
            )),
        }
    })?;
    Ok(())
}

/// Walks the RAR headers, extracting files and skipping everything else.
fn extract_rar(archive: &Path, dest: &Path) -> Result<()> {
    let mut cursor = unrar::Archive::new(archive).open_for_processing()?;
    while let Some(header) = cursor.read_header()? {
        let entry = header.entry();
        guard(&entry.filename)?;
        cursor = match entry.is_file() {
            true => header.extract_with_base(dest)?,
            false => header.skip()?,
        };
    }
    Ok(())
}
