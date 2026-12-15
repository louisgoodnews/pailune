//! The current name trie's node decoder: multi-byte deltas, exact-parse
//! rejection and ancestor joining.

use super::trie::varint_node;
use crate::paz::pamt::{TrieFormat, detect_name_format, resolve_name};

#[test]
fn joins_ancestors_across_a_two_byte_delta() {
    let mut block = varint_node(0, "dir");
    let child_at = block.len();
    block.extend(varint_node(child_at, "/sub"));
    assert_eq!(
        resolve_name(&block, TrieFormat::Varint, child_at as u32).unwrap(),
        "dir/sub"
    );
}

#[test]
fn a_delta_of_two_hundred_is_read_as_two_bytes() {
    let mut block = varint_node(0, &"x".repeat(200));
    let child_at = block.len();
    block.extend(varint_node(child_at, "y"));
    assert_eq!(
        resolve_name(&block, TrieFormat::Varint, child_at as u32).unwrap(),
        format!("{}y", "x".repeat(200))
    );
}

#[test]
fn a_trailing_partial_node_is_not_an_exact_trie() {
    let mut block = varint_node(0, "abc");
    block.push(0x05);
    assert_eq!(detect_name_format(&block), TrieFormat::Legacy);
}

#[test]
fn a_parent_before_the_block_is_not_an_exact_trie() {
    let block = varint_node(9, "abc");
    assert_eq!(detect_name_format(&block), TrieFormat::Legacy);
}

#[test]
fn invalid_utf8_is_not_an_exact_trie() {
    let mut block = varint_node(0, "ab");
    block[2] = 0xFF;
    assert_eq!(detect_name_format(&block), TrieFormat::Legacy);
}

#[test]
fn the_no_node_marker_resolves_to_the_empty_name() {
    assert_eq!(resolve_name(&[], TrieFormat::Varint, u32::MAX).unwrap(), "");
}
