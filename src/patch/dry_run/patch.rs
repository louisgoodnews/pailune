//! Verifies one patch's intents and changes against the bytes of a game file.

use super::super::apply::Frame;
use super::DryRunStatus;
use super::PatchDryRun;
use super::RebaseSuggestion;
use super::check_insert;
use super::check_replace;
use crate::formats::change::{Anchor, Change, Edit, FilePatch};
use crate::formats::intent::Intent;
use crate::formats::source::TableSource;

/// The bytes a patch is checked against, and what the check needs to know about them.
pub(super) struct Target<'a> {
    pub(super) data: &'a [u8],
    pub(super) is_table: bool,
    pub(super) has_header: bool,
}

/// The spans already claimed in the file, and the rebase suggestions found so far.
#[derive(Default)]
pub(super) struct Claims {
    pub(super) occupied: Vec<(usize, usize)>,
    pub(super) rebases: std::collections::HashMap<usize, RebaseSuggestion>,
}

/// Verifies a patch in-memory against provided table/file bytes.
pub fn check_patch_data(
    patch: &FilePatch,
    header: Option<&[u8]>,
    data: &[u8],
    is_table: bool,
    source: &dyn TableSource,
) -> PatchDryRun {
    let target = Target {
        data,
        is_table,
        has_header: header.is_some(),
    };
    let mut claims = Claims::default();
    let intents: Vec<DryRunStatus> = patch
        .fields
        .iter()
        .map(|intent| check_intent(patch, header, intent, data, &mut claims.occupied, source))
        .collect();

    let frame = Frame::of(data, patch, header);
    let changes: Vec<DryRunStatus> = patch
        .changes
        .iter()
        .enumerate()
        .map(|(index, change)| match &frame {
            None => DryRunStatus::Failed("Anchor signature not found in file".into()),
            Some(f) => check_change(f, index, change, &target, &mut claims),
        })
        .collect();

    PatchDryRun {
        file_name: patch.game_file.clone(),
        file_found: true,
        changes,
        intents,
        rebases: claims.rebases,
    }
}

/// Whether the span `at..end` overlaps one of the spans already claimed.
pub(super) fn overlaps(occupied: &[(usize, usize)], at: usize, end: usize) -> bool {
    occupied.iter().any(|&(s, e)| at < e && s < end)
}

/// Verifies one format-3 field intent, and claims the spans its changes occupy.
fn check_intent(
    patch: &FilePatch,
    header: Option<&[u8]>,
    intent: &Intent,
    data: &[u8],
    occupied: &mut Vec<(usize, usize)>,
    source: &dyn TableSource,
) -> DryRunStatus {
    let Some(header_bytes) = header else {
        return DryRunStatus::Failed("Format-3 intent requires a staticinfo data table".into());
    };
    let (changes, errs) = source.resolve(
        &patch.game_file,
        header_bytes,
        data,
        std::slice::from_ref(intent),
    );
    if !errs.is_empty() || changes.is_empty() {
        let reason = match errs.is_empty() {
            true => "Record or field could not be resolved".to_string(),
            false => errs.join("; "),
        };
        return DryRunStatus::Failed(reason);
    }
    for c in &changes {
        let at = match &c.anchor {
            Anchor::Offset(o) => *o as usize,
            Anchor::Entry { .. } => 0,
        };
        let span_len = match &c.edit {
            Edit::Replace { original, patched } => {
                original.as_ref().map_or(patched.len(), Vec::len)
            }
            Edit::Insert { bytes } => bytes.len(),
        };
        let end = at.saturating_add(span_len);
        if end > data.len() {
            return DryRunStatus::Failed("Resolved offset beyond file bounds".into());
        }
        if overlaps(occupied, at, end) {
            return DryRunStatus::Failed("Overlaps an earlier change".into());
        }
        occupied.push((at, end));
    }
    DryRunStatus::Verified
}

/// Verifies one format-2 change against its frame, and claims the span it occupies.
fn check_change(
    frame: &Frame,
    index: usize,
    change: &Change,
    target: &Target,
    claims: &mut Claims,
) -> DryRunStatus {
    let Some(at) = frame.position(change) else {
        return DryRunStatus::Failed("Entry not found in table".into());
    };
    match &change.edit {
        Edit::Insert { .. } if target.is_table => {
            DryRunStatus::Failed("Inserts into data tables are not supported".into())
        }
        Edit::Insert { bytes } => check_insert(at, bytes.len(), target, &mut claims.occupied),
        Edit::Replace { original, patched } => check_replace(
            frame,
            at,
            (index, change),
            original.as_deref(),
            patched,
            target,
            claims,
        ),
    }
}
