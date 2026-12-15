//! Test helpers for applying file patches.

use super::apply_over;
use crate::patch::{ApplyReport, FilePatch};

/// Applies `patch` with the default options (no table, no partial apply).
pub(crate) fn apply(
    data: &mut Vec<u8>,
    patch: &FilePatch,
    header: Option<&[u8]>,
    is_table: bool,
    allow_partial: bool,
) -> ApplyReport {
    apply_over(data, patch, header, is_table, allow_partial, None)
}
