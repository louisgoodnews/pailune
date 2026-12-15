//! Encodes the name and folder tries of a group index, and splits virtual paths
//! into folder and file name.

use std::collections::BTreeMap;

/// "No node" marker in name tries.
pub(super) const NONE: u32 = 0xFFFF_FFFF;

/// Appends a little-endian u32.
pub(super) fn le(out: &mut Vec<u8>, v: u32) {
    out.extend(v.to_le_bytes());
}

/// Splits a virtual path into folder and file name.
pub(super) fn split(vpath: &str) -> (&str, &str) {
    vpath.rsplit_once('/').unwrap_or(("", vpath))
}

/// Adds the path segment `segments[i]` to the folder trie, unless its path is already in `offsets`.
/// The node stores its parent's offset and its own name fragment.
fn add_segment(
    block: &mut Vec<u8>,
    offsets: &mut BTreeMap<String, u32>,
    segments: &[&str],
    i: usize,
) {
    let path = segments[..=i].join("/");
    if offsets.contains_key(&path) {
        return;
    }
    let parent = match i {
        0 => NONE,
        _ => offsets[&segments[..i].join("/")],
    };
    let fragment = match i {
        0 => segments[0].to_string(),
        _ => format!("/{}", segments[i]),
    };
    offsets.insert(path, block.len() as u32);
    le(block, parent);
    block.push(fragment.len() as u8);
    block.extend(fragment.as_bytes());
}

/// Folder-name trie with one node per path segment; returns path → offset.
pub(super) fn folder_trie(folders: &[&str]) -> (Vec<u8>, BTreeMap<String, u32>) {
    folders.iter().fold(
        (Vec::new(), BTreeMap::new()),
        |(mut block, mut offsets), folder| {
            let segments: Vec<&str> = folder.split('/').filter(|s| !s.is_empty()).collect();
            (0..segments.len()).for_each(|i| add_segment(&mut block, &mut offsets, &segments, i));
            (block, offsets)
        },
    )
}
