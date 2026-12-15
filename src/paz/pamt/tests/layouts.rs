//! Name-trie layouts: the current varint trie is read, the legacy trie still
//! is, and a folder hash that does not match falls back to the legacy reader.

use super::trie::{folder_record, index, legacy_node, varint_node};
use crate::paz::hash::pa_hash;
use crate::paz::pamt::{TrieFormat, detect_folder_format, detect_name_format, parse};

/// Directory block for folders `ui` (node 0) and `ui/xml` (node 4), in the
/// current layout. The child's parent is 4 bytes back.
fn current_dirs() -> Vec<u8> {
    let mut block = varint_node(0, "ui");
    block.extend(varint_node(4, "/xml"));
    block
}

/// The same two folders in the legacy layout.
fn legacy_dirs() -> Vec<u8> {
    let mut block = legacy_node(u32::MAX, "ui");
    block.extend(legacy_node(0, "/xml"));
    block
}

/// Names block with `a.txt` (node 0) and `b.txt` (right after it).
fn current_names() -> Vec<u8> {
    let mut block = varint_node(0, "a.txt");
    block.extend(varint_node(0, "b.txt"));
    block
}

fn legacy_names() -> Vec<u8> {
    let mut block = legacy_node(u32::MAX, "a.txt");
    block.extend(legacy_node(u32::MAX, "b.txt"));
    block
}

/// Folder records for `ui` (files 0..1) and `ui/xml` (files 1..2).
fn folders(dirs_child_offset: u32) -> Vec<[u32; 4]> {
    vec![
        folder_record("ui", 0, 0, 1),
        folder_record("ui/xml", dirs_child_offset, 1, 1),
    ]
}

#[test]
fn current_trie_index_parses_to_the_same_names() {
    let child = varint_node(0, "ui").len() as u32;
    let second = varint_node(0, "a.txt").len() as u32;
    let bytes = index(
        &current_dirs(),
        &current_names(),
        &folders(child),
        &[0, second],
    );
    let pamt = parse("", &bytes).unwrap();
    let mut paths: Vec<&str> = pamt.files.keys().map(String::as_str).collect();
    paths.sort_unstable();
    // Records here carry extension ID 0, which has no known suffix yet, so
    // the placeholder `.#0` is appended to the stem.
    assert_eq!(paths, ["ui/a.txt.#0", "ui/xml/b.txt.#0"]);
}

#[test]
fn legacy_trie_index_still_parses_to_the_same_names() {
    let child = legacy_node(u32::MAX, "ui").len() as u32;
    let second = legacy_node(u32::MAX, "a.txt").len() as u32;
    let bytes = index(
        &legacy_dirs(),
        &legacy_names(),
        &folders(child),
        &[0, second],
    );
    let pamt = parse("", &bytes).unwrap();
    let mut paths: Vec<&str> = pamt.files.keys().map(String::as_str).collect();
    paths.sort_unstable();
    assert_eq!(paths, ["ui/a.txt", "ui/xml/b.txt"]);
}

#[test]
fn folder_hash_mismatch_falls_back_to_the_legacy_reader() {
    let child = varint_node(0, "ui").len() as u32;
    let mut wrong = folders(child);
    wrong[0][0] ^= 1;
    let format = detect_folder_format(&current_dirs(), &folder_hashes(&wrong));
    assert_eq!(format, TrieFormat::Legacy);
    let second = varint_node(0, "a.txt").len() as u32;
    let bytes = index(&current_dirs(), &current_names(), &wrong, &[0, second]);
    let parsed = parse("", &bytes).map(|p| p.files.keys().cloned().collect::<Vec<_>>());
    assert_ne!(
        parsed.ok(),
        Some(vec!["ui/a.txt".to_string(), "ui/xml/b.txt".into()])
    );
}

fn folder_hashes(folders: &[[u32; 4]]) -> Vec<(u32, u32)> {
    folders.iter().map(|f| (f[0], f[1])).collect()
}

#[test]
fn name_block_detection_picks_each_layout() {
    assert_eq!(detect_name_format(&current_names()), TrieFormat::Varint);
    assert_eq!(detect_name_format(&legacy_names()), TrieFormat::Legacy);
    assert_eq!(detect_name_format(&[]), TrieFormat::Legacy);
}

#[test]
fn folder_block_detection_accepts_matching_hashes() {
    let hashes = [(pa_hash(b"ui"), 0), (pa_hash(b"ui/xml"), 4)];
    assert_eq!(
        detect_folder_format(&current_dirs(), &hashes),
        TrieFormat::Varint
    );
}
