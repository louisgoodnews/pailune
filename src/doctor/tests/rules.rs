//! The pure rules, tested without a filesystem.

use super::record;
use crate::doctor::Finding;
use crate::doctor::rules::{Entry, orphan_links, stray_entry};
use std::collections::HashSet;
use std::path::{Path, PathBuf};

fn entry(path: &str, symlink: bool, file: bool, resolves: bool) -> Entry {
    Entry {
        path: PathBuf::from(path),
        symlink,
        file,
        resolves,
    }
}

#[test]
fn orphan_links_are_records_whose_source_is_gone() {
    let links = vec![
        record("g/a.dll".into(), "/staging/a.dll".into(), None),
        record("g/b.dll".into(), "/staging/b.dll".into(), None),
    ];
    let found = orphan_links(&links, |source| source == Path::new("/staging/a.dll"));
    assert_eq!(
        found,
        vec![Finding::OrphanLink {
            target: "g/b.dll".into(),
            source: "/staging/b.dll".into(),
        }]
    );
}

#[test]
fn recorded_entries_are_never_stray() {
    let recorded: HashSet<&Path> = [Path::new("g/a.dll")].into_iter().collect();
    let referenced = HashSet::new();
    let found = stray_entry(
        &entry("g/a.dll", true, false, false),
        &recorded,
        &referenced,
    );
    assert_eq!(found, None);
}

#[test]
fn unrecorded_dangling_symlink_is_reported() {
    let none = HashSet::new();
    let found = stray_entry(&entry("g/x.dll", true, false, false), &none, &none);
    assert_eq!(
        found,
        Some(Finding::DanglingLink {
            target: "g/x.dll".into()
        })
    );
}

#[test]
fn unrecorded_resolving_symlink_is_left_alone() {
    let none = HashSet::new();
    assert_eq!(
        stray_entry(&entry("g/x.dll", true, false, true), &none, &none),
        None
    );
}

#[test]
fn unreferenced_bak_file_is_stale() {
    let none = HashSet::new();
    let found = stray_entry(&entry("g/x.dll.bak", false, true, false), &none, &none);
    assert!(matches!(found, Some(Finding::StaleBak { .. })), "{found:?}");
}

#[test]
fn referenced_bak_file_is_not_stale() {
    let referenced: HashSet<&Path> = [Path::new("g/x.dll.bak")].into_iter().collect();
    let none = HashSet::new();
    let found = stray_entry(
        &entry("g/x.dll.bak", false, true, false),
        &none,
        &referenced,
    );
    assert_eq!(found, None);
}

#[test]
fn ordinary_files_and_bak_directories_are_not_stale() {
    let none = HashSet::new();
    let plain = stray_entry(&entry("g/x.dll", false, true, false), &none, &none);
    let folder = stray_entry(&entry("g/0036.bak", false, false, false), &none, &none);
    assert_eq!((plain, folder), (None, None));
}
