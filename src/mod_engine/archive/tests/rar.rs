//! Unit tests for the `archive` module.

use std::path::Path;

use super::super::*;

/// `tests/fixtures/sample.rar` (from the MIT/Apache `unrar` crate) holds `.gitignore`.
#[test]
fn extracts_a_rar_archive() {
    let archive = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/sample.rar");
    let dest = tempfile::tempdir().unwrap();
    extract(&archive, ArchiveKind::Rar, dest.path()).unwrap();
    assert!(dest.path().join(".gitignore").is_file());
}
