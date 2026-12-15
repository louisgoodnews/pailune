//! Unit tests for the `trash` module.

use crate::mod_engine::model::{ModEntry, NexusRef};
use std::fs;

use super::*;
use crate::mod_engine::model::ModKind;

/// Deleted mods can be restored.
#[test]
fn deleted_mods_can_be_restored() {
    let tmp = tempfile::tempdir().unwrap();
    let (staging, trash) = (tmp.path().join("staging"), tmp.path().join("trash"));
    fs::create_dir_all(staging.join("Camera")).unwrap();
    fs::write(staging.join("Camera/cam.asi"), "x").unwrap();
    let entry = ModEntry {
        name: "Camera".into(),
        kind: ModKind::Asi,
        enabled: true,
        file_count: 1,
        paz_files: 0,
        installed_at: 1,
        source: "nexus:x".into(),
        nexus: Some(NexusRef {
            mod_id: 4,
            file_id: 40,
            version: "2".into(),
        }),
        variant: Some("Wide".into()),
    };
    let item = move_to_trash(&staging, &trash, &entry, 100).unwrap();
    assert!(!staging.join("Camera").exists());
    assert_eq!(
        (
            item.nexus.as_ref().map(|n| n.file_id),
            item.variant.as_deref()
        ),
        (Some(40), Some("Wide"))
    );
    fs::create_dir_all(staging.join("Camera")).unwrap();
    let (name, restored) = restore(&trash, &staging, &item.id).unwrap();
    assert_eq!(
        (name.as_str(), restored.source.as_str()),
        ("Camera (2)", "nexus:x")
    );
    assert!(staging.join("Camera (2)/cam.asi").is_file());
    assert!(list(&trash).is_empty());
    (0..5).for_each(|i| {
        fs::create_dir_all(staging.join(format!("M{i}"))).unwrap();
        move_to_trash(
            &staging,
            &trash,
            &ModEntry {
                name: format!("M{i}"),
                ..entry.clone()
            },
            i,
        )
        .unwrap();
    });
    assert_eq!(prune(&trash, 2).unwrap(), 3);
    assert_eq!(
        list(&trash)
            .iter()
            .map(|i| i.name.as_str())
            .collect::<Vec<_>>(),
        ["M4", "M3"]
    );
}
