//! The current name-trie layout: nodes packed back to back, each a LEB128
//! parent delta, a length byte and a UTF-8 fragment (`docs/paz-format.md` §5.2).

use crate::error::{PailuneError, Result};

/// Longest parent chain accepted when resolving a name, a guard against
/// corrupt tries.
const MAX_CHAIN: usize = 512;

/// Reads a LEB128 value at `pos`; returns it and the position after it.
fn read_varint(block: &[u8], pos: usize) -> Option<(usize, usize)> {
    let mut value = 0usize;
    let mut shift = 0u32;
    let mut at = pos;
    loop {
        let byte = *block.get(at)?;
        at += 1;
        let bits = usize::from(byte & 0x7F).checked_shl(shift)?;
        value |= bits;
        shift += 7;
        if byte < 0x80 {
            return Some((value, at));
        }
    }
}

/// Decodes the node at `start`: its parent (`None` for a root), its fragment
/// and the position of the next node.
fn decode(block: &[u8], start: usize) -> Option<(Option<usize>, &[u8], usize)> {
    let (delta, after_delta) = read_varint(block, start)?;
    let len = usize::from(*block.get(after_delta)?);
    let fragment_end = after_delta + 1 + len;
    let fragment = block.get(after_delta + 1..fragment_end)?;
    let parent = match delta {
        0 => None,
        delta => Some(start.checked_sub(delta)?),
    };
    Some((parent, fragment, fragment_end))
}

/// Position after the node at `pos`, when that node is well-formed: its
/// parent lies before it and its fragment is UTF-8.
fn exact_node_end(block: &[u8], pos: usize) -> Option<usize> {
    let (parent, fragment, next) = decode(block, pos)?;
    let parent_ok = parent.is_none_or(|p| p < pos);
    (parent_ok && std::str::from_utf8(fragment).is_ok()).then_some(next)
}

/// True when the block is exactly a chain of well-formed nodes.
pub(super) fn is_exact(block: &[u8]) -> bool {
    let mut pos = 0;
    while pos < block.len() {
        let Some(next) = exact_node_end(block, pos) else {
            return false;
        };
        pos = next;
    }
    true
}

/// The full name of the node at `offset`, by joining its ancestors' fragments.
pub(super) fn full_name(block: &[u8], offset: usize) -> Result<String> {
    let mut fragments = Vec::new();
    let mut at = Some(offset);
    while let Some(start) = at {
        if fragments.len() > MAX_CHAIN {
            return Err(PailuneError::Archive(
                "pamt name trie too deep (cycle?)".into(),
            ));
        }
        let (parent, fragment, _) = decode(block, start)
            .ok_or_else(|| PailuneError::Archive("pamt name trie node out of range".into()))?;
        fragments.push(fragment);
        at = parent;
    }
    Ok(fragments
        .iter()
        .rev()
        .map(|fragment| String::from_utf8_lossy(fragment))
        .collect())
}
