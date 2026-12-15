//! HTML patch files (`*.html.patch`), §10.5 of `docs/paz-format.md`. Like
//! XML patches, edits are spliced into the original text.
//!
//! Two notations, usable together:
//! * elements in an `<html-patch>` root: `<set at="#btn" class="+a -b" title="x"/>`,
//!   `<remove at>`, `<replace at>…`, `<inner at>…`, `<append at>…`,
//!   `<prepend at>…`, `<before at>…`, `<after at>…`;
//! * comment directives: `<!-- @replace selector="…" -->…<!-- @end -->`,
//!   `<!-- @set-attr selector="…" name="…" value="…" -->`,
//!   `<!-- @add-class selector="…" class="…" -->`.

mod elements;
mod ops;
pub mod select;
#[cfg(test)]
pub(crate) mod tests;

use elements::classes;
use elements::element_ops;
use ops::HtmlAction;
use ops::Op;
use ops::comment_ops;

use crate::patch::xml::Outcome;
use crate::patch::xml::dom;
use crate::patch::xml::edit::{Action, edit, splice};

/// Applies an HTML patch to `base`.
pub fn apply(base: &str, patch: &str) -> Outcome {
    let ops: Vec<Op> = element_ops(patch)
        .into_iter()
        .chain(comment_ops(patch))
        .collect();
    ops.iter().fold(
        Outcome {
            text: base.to_string(),
            ..Outcome::default()
        },
        |mut out, op| {
            let roots = dom::parse_html(&out.text);
            let found = select::select(&roots, &op.selector);
            if found.is_empty() {
                out.missed.push(op.selector.clone());
                return out;
            }
            let edits = found
                .iter()
                .map(|e| match &op.action {
                    HtmlAction::Plain(action) => edit(&out.text, e, action),
                    HtmlAction::Classes(changes) => {
                        let value = classes(e.attr("class"), changes);
                        edit(&out.text, e, &Action::SetAttr("class".into(), value))
                    }
                })
                .collect();
            out.text = splice(&out.text, edits);
            out.applied += 1;
            out
        },
    )
}
