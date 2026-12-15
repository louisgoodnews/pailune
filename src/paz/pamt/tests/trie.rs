//! Synthetic group indexes in both trie layouts. The helpers build bytes in
//! test code only; no game file is read.

use crate::paz::hash::pa_hash;

/// LEB128 encoding of `value`.
fn leb(mut value: usize) -> Vec<u8> {
    let mut out = Vec::new();
    loop {
        let byte = (value & 0x7F) as u8;
        value >>= 7;
        if value == 0 {
            out.push(byte);
            return out;
        }
        out.push(byte | 0x80);
    }
}

/// One current-layout node: parent delta, length byte, fragment.
pub(crate) fn varint_node(delta: usize, fragment: &str) -> Vec<u8> {
    let mut out = leb(delta);
    out.push(fragment.len() as u8);
    out.extend(fragment.as_bytes());
    out
}

/// One legacy node: parent offset (`u32::MAX` for none), length byte, fragment.
pub(crate) fn legacy_node(parent: u32, fragment: &str) -> Vec<u8> {
    let mut out = parent.to_le_bytes().to_vec();
    out.push(fragment.len() as u8);
    out.extend(fragment.as_bytes());
    out
}

/// A folder record for `path`, pointing at `name_offset` in the directory block.
pub(crate) fn folder_record(path: &str, name_offset: u32, first: u32, count: u32) -> [u32; 4] {
    [pa_hash(path.as_bytes()), name_offset, first, count]
}

/// Appends a little-endian u32.
fn push(out: &mut Vec<u8>, value: u32) {
    out.extend(value.to_le_bytes());
}

/// A complete group index with one archive. `file_names` are offsets into
/// `names`; every file record is zeroed apart from its name.
pub(crate) fn index(
    dirs: &[u8],
    names: &[u8],
    folders: &[[u32; 4]],
    file_names: &[u32],
) -> Vec<u8> {
    let mut out = Vec::new();
    push(&mut out, 0);
    [1, 0, 0, 0, 0].into_iter().for_each(|v| push(&mut out, v));
    push(&mut out, dirs.len() as u32);
    out.extend(dirs);
    push(&mut out, names.len() as u32);
    out.extend(names);
    push(&mut out, folders.len() as u32);
    folders.iter().flatten().for_each(|v| push(&mut out, *v));
    push(&mut out, file_names.len() as u32);
    file_names.iter().for_each(|name| {
        push(&mut out, *name);
        out.extend([0u8; 16]);
    });
    let crc = pa_hash(&out[12..]);
    out[..4].copy_from_slice(&crc.to_le_bytes());
    out
}
