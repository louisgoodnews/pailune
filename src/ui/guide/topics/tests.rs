//! Tests for the guide search.

use super::*;

#[test]
fn search_uses_every_word() {
    assert_eq!(search("").len(), TASKS.len() + SUPPORT.len());
    let found: Vec<_> = search("UNDO trash").iter().map(|t| t.title).collect();
    assert_eq!(found, ["Undo a delete"]);
    assert!(search("no such words here").is_empty());
}
