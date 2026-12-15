//! The scan over a real (temporary) game directory.

use super::{install, manifest, papgt_bytes, record, write_group};
use crate::doctor::{Finding, scan};
use std::fs;
use std::path::{Path, PathBuf};

/// Every regular file and symlink below `dir`, with its contents, for comparing before and after.
fn snapshot(dir: &Path) -> Vec<(PathBuf, String)> {
    walkdir::WalkDir::new(dir)
        .into_iter()
        .filter_map(Result::ok)
        .map(|entry| {
            let text = fs::read_link(entry.path())
                .map(|link| link.display().to_string())
                .or_else(|_| fs::read_to_string(entry.path()))
                .unwrap_or_default();
            (entry.path().to_path_buf(), text)
        })
        .collect()
}

#[test]
fn a_sound_installation_reports_nothing() {
    let fx = install();
    let crc = write_group(&fx.info.game_dir, "0000");
    fs::write(
        fx.info.meta_dir.join("0.papgt"),
        papgt_bytes(&[("0000", crc)]),
    )
    .unwrap();
    assert!(scan(&fx.info, &manifest(Vec::new())).is_empty());
}

#[test]
fn scan_finds_an_orphan_link_a_stale_bak_and_a_mismatched_papgt() {
    let fx = install();
    let game = fx.info.game_dir.clone();
    let crc = write_group(&game, "0000");
    fs::write(
        fx.info.meta_dir.join("0.papgt"),
        papgt_bytes(&[("0000", crc + 1)]),
    )
    .unwrap();
    let target = game.join("bin64/winmm.dll");
    fs::create_dir_all(target.parent().unwrap()).unwrap();
    fs::write(&target, "placed").unwrap();
    fs::write(game.join("bin64/old.dll.bak"), "stale").unwrap();
    let links = manifest(vec![record(
        target.clone(),
        fx.info.game_dir.join("missing-staging/winmm.dll"),
        None,
    )]);
    let findings = scan(&fx.info, &links);
    assert!(findings.iter().any(|f| matches!(
        f,
        Finding::OrphanLink { target: t, .. } if *t == target
    )));
    assert!(findings.iter().any(|f| matches!(
        f,
        Finding::StaleBak { path, .. } if path.ends_with("old.dll.bak")
    )));
    assert!(
        findings
            .iter()
            .any(|f| matches!(f, Finding::PapgtMismatch { .. }))
    );
}

#[test]
fn an_unreadable_papgt_is_a_mismatch() {
    let fx = install();
    fs::write(fx.info.meta_dir.join("0.papgt"), b"not a table").unwrap();
    let findings = scan(&fx.info, &manifest(Vec::new()));
    assert!(matches!(
        findings.as_slice(),
        [Finding::PapgtMismatch { problems }] if problems[0].contains("cannot be read")
    ));
}

#[test]
fn bak_files_in_the_metadata_folder_are_not_walked_as_stray() {
    let fx = install();
    let crc = write_group(&fx.info.game_dir, "0000");
    fs::write(
        fx.info.meta_dir.join("0.papgt"),
        papgt_bytes(&[("0000", crc)]),
    )
    .unwrap();
    fs::write(fx.info.meta_dir.join("0.pathc.bak"), "snapshot").unwrap();
    assert!(scan(&fx.info, &manifest(Vec::new())).is_empty());
}

#[cfg(unix)]
#[test]
fn an_unrecorded_dangling_symlink_is_reported() {
    let fx = install();
    let game = fx.info.game_dir.clone();
    fs::create_dir_all(game.join("bin64")).unwrap();
    let link = game.join("bin64/gone.dll");
    std::os::unix::fs::symlink(game.join("nowhere.dll"), &link).unwrap();
    let findings = scan(&fx.info, &manifest(Vec::new()));
    assert!(findings.iter().any(|f| matches!(
        f,
        Finding::DanglingLink { target } if *target == link
    )));
}

#[test]
fn scanning_changes_nothing_on_disk() {
    let fx = install();
    let game = fx.info.game_dir.clone();
    let crc = write_group(&game, "0000");
    fs::write(
        fx.info.meta_dir.join("0.papgt"),
        papgt_bytes(&[("0000", crc + 1)]),
    )
    .unwrap();
    fs::write(game.join("stale.bak"), "stale").unwrap();
    let before = snapshot(&game);
    let _ = scan(&fx.info, &manifest(Vec::new()));
    assert_eq!(snapshot(&game), before);
}
