//! Unit tests for the `dry_run` module.

use crate::patch::FilePatch;

use super::*;
use crate::patch::{Anchor, Change, Edit};

/// Test format2 dry run success and mismatch.
#[test]
fn test_format2_dry_run_success_and_mismatch() {
    let original_data = vec![0x10, 0x20, 0x30, 0x40, 0x50, 0x60];
    let patch = FilePatch {
        game_file: "test.bin".into(),
        signature: None,
        changes: vec![
            Change {
                anchor: Anchor::Offset(1),
                edit: Edit::Replace {
                    original: Some(vec![0x20, 0x30]),
                    patched: vec![0xaa, 0xbb],
                },
                label: "valid replace".into(),
            },
            Change {
                anchor: Anchor::Offset(4),
                edit: Edit::Replace {
                    original: Some(vec![0xff]), // mismatch!
                    patched: vec![0xee],
                },
                label: "mismatched replace".into(),
            },
        ],
        fields: Vec::new(),
    };

    let res = check_patch_data(
        &patch,
        None,
        &original_data,
        false,
        &crate::tables::GameTables,
    );
    assert_eq!(res.changes.len(), 2);
    assert_eq!(res.changes[0], DryRunStatus::Verified);
    assert!(matches!(res.changes[1], DryRunStatus::Failed(_)));
}

/// Test format2 dry run detects overlap.
#[test]
fn test_format2_dry_run_detects_overlap() {
    let original_data = vec![0x10, 0x20, 0x30, 0x40];
    let patch = FilePatch {
        game_file: "test.bin".into(),
        signature: None,
        changes: vec![
            Change {
                anchor: Anchor::Offset(0),
                edit: Edit::Replace {
                    original: Some(vec![0x10, 0x20]),
                    patched: vec![0xaa, 0xbb],
                },
                label: "first".into(),
            },
            Change {
                anchor: Anchor::Offset(1),
                edit: Edit::Replace {
                    original: Some(vec![0x20, 0x30]),
                    patched: vec![0xcc, 0xdd],
                },
                label: "overlapping second".into(),
            },
        ],
        fields: Vec::new(),
    };

    let res = check_patch_data(
        &patch,
        None,
        &original_data,
        false,
        &crate::tables::GameTables,
    );
    assert_eq!(res.changes.len(), 2);
    assert_eq!(res.changes[0], DryRunStatus::Verified);
    assert_eq!(
        res.changes[1],
        DryRunStatus::Failed("Overlaps an earlier change".into())
    );
}
