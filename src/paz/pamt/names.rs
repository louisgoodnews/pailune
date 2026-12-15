//! Resolves file and folder names from the name trie of a group index.

use crate::error::{PailuneError, Result};
use crate::paz::reader::Reader;

/// "No node" marker in name tries and folder records.
const NONE: u32 = 0xFFFF_FFFF;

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
