//! The dry run of the repairs: says what `repair` would do, and changes nothing.

use super::Finding;

/// One sentence per step `repair` would take for `findings`: one unlink per
/// orphan link, then at most one `0.papgt` restore. Empty when nothing is repairable.
pub fn plan(findings: &[Finding]) -> Vec<String> {
    let unlinks = findings.iter().filter_map(|finding| match finding {
        Finding::OrphanLink { target, .. } => Some(format!("unlink {}", target.display())),
        _ => None,
    });
    let papgt = findings
        .iter()
        .any(|finding| matches!(finding, Finding::PapgtMismatch { .. }))
        .then(|| {
            "restore 0.papgt from its metadata snapshot, if that snapshot is sound".to_string()
        });
    unlinks.chain(papgt).collect()
}
