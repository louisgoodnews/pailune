//! Redirects refuse an index in the current name-trie layout, rather than
//! writing a legacy index the game would reject.

use super::*;
use crate::paz::pamt::tests::trie::{folder_record, index, varint_node};

#[test]
fn rewriting_a_current_layout_index_is_refused() {
    let dirs = varint_node(0, "ui");
    let names = varint_node(0, "a.txt");
    let bytes = index(&dirs, &names, &[folder_record("ui", 0, 0, 1)], &[0]);
    let added = AddedPaz { crc: 1, size: 2 };
    let err = redirect(&bytes, added, &BTreeMap::new())
        .unwrap_err()
        .to_string();
    assert!(err.contains("current name-trie layout"), "{err}");
}
