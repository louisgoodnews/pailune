//! Resolves file and folder names from the name trie of a group index.

use super::varint;
use crate::error::{PailuneError, Result};
use crate::paz::reader::Reader;

/// "No node" marker in name tries and folder records.
const NONE: u32 = 0xFFFF_FFFF;

/// Encoding of one name-trie block. Chosen per block by `detect`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TrieFormat {
    /// Parent offset (u32), length (u8), fragment. Games up to 2.3.2.
    Legacy,
    /// LEB128 parent delta, length (u8), fragment. Current game builds.
    Varint,
}

/// Resolves a node of a name trie by concatenating its ancestors.
pub(crate) fn full_name(block: &[u8], offset: u32, depth: usize) -> Result<String> {
    if offset == NONE {
        return Ok(String::new());
    }
    if depth > 512 {
        return Err(PailuneError::Archive(
            "pamt name trie too deep (cycle?)".into(),
        ));
    }
    let mut r = Reader::at(block, offset as usize);
    let parent = r.u32()?;
    let len = r.u8()? as usize;
    let fragment = String::from_utf8_lossy(r.bytes(len)?).into_owned();
    Ok(full_name(block, parent, depth + 1)? + &fragment)
}

/// Resolves the node at `offset` in a block encoded as `format`. The
/// "no node" marker resolves to the empty name in both formats.
pub(crate) fn resolve_name(block: &[u8], format: TrieFormat, offset: u32) -> Result<String> {
    if offset == NONE {
        return Ok(String::new());
    }
    match format {
        TrieFormat::Legacy => full_name(block, offset, 0),
        TrieFormat::Varint => varint::full_name(block, offset as usize),
    }
}
