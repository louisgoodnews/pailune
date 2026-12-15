//! Parses a patch and runs its operations on a document.

use super::Op;
use super::Outcome;
use super::dom;
use super::edit::{edit, splice};
use super::json_ops;
use super::merge;
use super::select::select;
use super::xml_ops;

/// Reads a patch file in either form.
pub fn parse_patch(patch: &str) -> Result<Vec<Op>, String> {
    let body = patch.trim_start_matches('\u{feff}').trim_start();
    match body.starts_with('{') {
        true => serde_json::from_str(body)
            .map_err(|e| e.to_string())
            .and_then(|v| json_ops(&v)),
        false => xml_ops(body),
    }
}

/// Applies operations one after another (later ones see earlier results).
pub fn apply_ops(base: &str, ops: &[Op]) -> Outcome {
    ops.iter().fold(
        Outcome {
            text: base.to_string(),
            ..Outcome::default()
        },
        |mut out, op| {
            let roots = dom::parse(&out.text);
            let found = select(&roots, &op.target);
            match found.is_empty() {
                true => out.missed.push(format!("{:?}", op.target)),
                false => {
                    let edits = found
                        .iter()
                        .map(|e| edit(&out.text, e, &op.action))
                        .collect();
                    out.text = splice(&out.text, edits);
                    out.applied += 1;
                }
            }
            out
        },
    )
}

/// Applies a `*.xml.patch` or `*.xml.merge` file (by its name) to `base`.
pub fn apply(base: &str, file_name: &str, patch: &str) -> Result<Outcome, String> {
    match file_name.to_lowercase().ends_with(".merge") {
        true => Ok(merge::merge(base, patch)),
        false => parse_patch(patch).map(|ops| apply_ops(base, &ops)),
    }
}
