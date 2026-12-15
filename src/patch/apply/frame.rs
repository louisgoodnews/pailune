//! The resolved patch target and the frame it is applied in, with how they are described and found.

use super::super::table::TableIndex;
use super::super::{Anchor, Change, FilePatch};
use std::collections::HashMap;

/// A change resolved to an absolute offset.
pub(super) struct Resolved<'a> {
    pub(super) at: usize,
    pub(super) change: &'a Change,
}

/// Label of a change for reports (its label, else its offset).
pub(super) fn describe(change: &Change, at: Option<usize>) -> String {
    match (change.label.is_empty(), at) {
        (false, _) => change.label.clone(),
        (true, Some(at)) => format!("offset {at:#x}"),
        (true, None) => "change".into(),
    }
}

/// Finds the first occurrence of `needle` in `haystack`.
fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack
        .windows(needle.len().max(1))
        .position(|w| w == needle)
}

/// Where a patch's changes start: the signature's end (if any) and the
/// table's record anchors. `None` when the signature is missing.
pub(crate) struct Frame {
    pub(crate) base: usize,
    pub(crate) anchors: Option<HashMap<String, usize>>,
}

impl Frame {
    pub(crate) fn of(data: &[u8], patch: &FilePatch, header: Option<&[u8]>) -> Option<Self> {
        let base = match &patch.signature {
            Some(sig) => find(data, sig)? + sig.len(),
            None => 0,
        };
        let anchors = header
            .and_then(|h| super::super::table::parse_index(h, data))
            .map(|i: TableIndex| i.name_anchors(data));
        Some(Self { base, anchors })
    }

    /// Absolute offset of a change.
    pub(crate) fn position(&self, change: &Change) -> Option<usize> {
        match &change.anchor {
            Anchor::Offset(o) => usize::try_from(*o)
                .ok()
                .and_then(|o| self.base.checked_add(o)),
            Anchor::Entry { name, rel_offset } => self
                .anchors
                .as_ref()
                .and_then(|a| a.get(name))
                .and_then(|a| {
                    usize::try_from(*rel_offset)
                        .ok()
                        .and_then(|r| a.checked_add(r))
                }),
        }
    }
}
