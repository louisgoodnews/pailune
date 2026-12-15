//! Repairs of `meta/0.papgt`: restored only from a snapshot that is current and sound.

use super::{Install, install, manifest, papgt_bytes, record, write_group};
use crate::doctor::Finding;
use crate::doctor::repair::{Confirmed, PapgtOutcome, repair};
use crate::symlink::Manifest;
use crate::symlink::journal::Journal;
use std::fs;

/// Journal that does nothing; these repairs never unlink.
#[derive(Clone, Copy)]
struct Silent;

impl Journal for Silent {
    fn link_planned(&mut self, _: &crate::symlink::LinkRecord) -> crate::error::Result<()> {
        Ok(())
    }
    fn link_stamped(
        &mut self,
        _: &std::path::Path,
        _: &crate::symlink::FileStamp,
    ) -> crate::error::Result<()> {
        Ok(())
    }
    fn link_reverted(&mut self, _: &std::path::Path) -> crate::error::Result<()> {
        Ok(())
    }
    fn dir_planned(&mut self, _: &std::path::Path) -> crate::error::Result<()> {
        Ok(())
    }
    fn dirs_cleared(&mut self) -> crate::error::Result<()> {
        Ok(())
    }
}

/// Writes a `0.papgt` whose checksum disagrees with group `0000`, and returns the good bytes.
fn broken_papgt(fx: &Install, snapshot: Option<Vec<u8>>, paver_now: &str) -> Vec<u8> {
    let crc = write_group(&fx.info.game_dir, "0000");
    let good = papgt_bytes(&[("0000", crc)]);
    let meta = &fx.info.meta_dir;
    fs::write(meta.join("0.papgt"), papgt_bytes(&[("0000", crc + 1)])).unwrap();
    fs::write(meta.join("0.paver"), paver_now).unwrap();
    fs::write(meta.join("0.paver.bak"), "1.0").unwrap();
    if let Some(bytes) = snapshot {
        fs::write(meta.join("0.papgt.bak"), bytes).unwrap();
    }
    good
}

fn papgt_finding() -> Vec<Finding> {
    vec![Finding::PapgtMismatch {
        problems: vec!["group 0000 index differs from 0.papgt".into()],
    }]
}

fn repair_papgt(fx: &Install, links: Manifest) -> PapgtOutcome {
    let mut links = links;
    repair(
        &fx.info,
        &mut links,
        &mut Silent,
        &papgt_finding(),
        Confirmed,
    )
    .unwrap()
    .papgt
}

#[test]
fn papgt_is_restored_from_a_current_sound_snapshot() {
    let fx = install();
    let good = broken_papgt(&fx, Some(Vec::new()), "1.0");
    fs::write(fx.info.meta_dir.join("0.papgt.bak"), &good).unwrap();
    assert_eq!(
        repair_papgt(&fx, manifest(Vec::new())),
        PapgtOutcome::Restored
    );
    assert_eq!(fs::read(fx.info.meta_dir.join("0.papgt")).unwrap(), good);
}

#[test]
fn papgt_is_not_restored_while_links_are_deployed() {
    let fx = install();
    let good = broken_papgt(&fx, Some(Vec::new()), "1.0");
    fs::write(fx.info.meta_dir.join("0.papgt.bak"), &good).unwrap();
    let deployed = manifest(vec![record(
        fx.info.game_dir.join("bin64/a.dll"),
        fx.info.game_dir.join("staging/a.dll"),
        None,
    )]);
    let outcome = repair_papgt(&fx, deployed);
    assert!(matches!(outcome, PapgtOutcome::Skipped(ref why) if why.contains("unlink all")));
}

#[test]
fn papgt_is_not_restored_without_a_snapshot() {
    let fx = install();
    broken_papgt(&fx, None, "1.0");
    let outcome = repair_papgt(&fx, manifest(Vec::new()));
    assert!(matches!(outcome, PapgtOutcome::Skipped(_)), "{outcome:?}");
}

#[test]
fn papgt_is_not_restored_from_an_outdated_snapshot() {
    let fx = install();
    let good = broken_papgt(&fx, Some(Vec::new()), "2.0");
    fs::write(fx.info.meta_dir.join("0.papgt.bak"), &good).unwrap();
    let outcome = repair_papgt(&fx, manifest(Vec::new()));
    assert!(matches!(outcome, PapgtOutcome::Skipped(_)), "{outcome:?}");
}

#[test]
fn papgt_is_not_restored_from_a_snapshot_that_fails_the_check() {
    let fx = install();
    let crc = write_group(&fx.info.game_dir, "0000");
    let bad_snapshot = papgt_bytes(&[("0000", crc + 9)]);
    broken_papgt(&fx, Some(bad_snapshot.clone()), "1.0");
    let outcome = repair_papgt(&fx, manifest(Vec::new()));
    assert!(matches!(outcome, PapgtOutcome::Skipped(ref why) if why.contains("snapshot itself")));
    assert_eq!(
        fs::read(fx.info.meta_dir.join("0.papgt.bak")).unwrap(),
        bad_snapshot
    );
}
