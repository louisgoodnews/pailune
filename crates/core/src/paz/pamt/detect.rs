//! Chooses the encoding of a name-trie block. The current layout is used only
//! when the block parses exactly and, for folders, every folder hash matches;
//! anything else is read with the legacy layout, as before.

use super::names::{TrieFormat, resolve_name};
use super::varint;
use crate::paz::hash::pa_hash;

/// Format of the file-name block. A legacy trie's first node is always a root
/// whose parent is the "no node" marker, which the current layout cannot
/// decode, so a legacy block never passes the exact-parse check.
pub(crate) fn detect_name_format(block: &[u8]) -> TrieFormat {
    match !block.is_empty() && varint::is_exact(block) {
        true => TrieFormat::Varint,
        false => TrieFormat::Legacy,
    }
}

/// Format of the folder block, given each folder record's `(hash, name offset)`.
/// The current layout is chosen only if every folder resolves to a path whose
/// hash matches the record.
pub(crate) fn detect_folder_format(block: &[u8], folders: &[(u32, u32)]) -> TrieFormat {
    if detect_name_format(block) == TrieFormat::Legacy {
        return TrieFormat::Legacy;
    }
    let hashes_match = folders.iter().all(|(hash, offset)| {
        resolve_name(block, TrieFormat::Varint, *offset)
            .is_ok_and(|path| pa_hash(path.as_bytes()) == *hash)
    });
    match hashes_match {
        true => TrieFormat::Varint,
        false => TrieFormat::Legacy,
    }
}
