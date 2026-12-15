//! Finding elements: an XPath subset (`/a/b`, `//a`, `*`, `[@k='v']`,
//! `[@k]`, `[n]`), `#id`, `.class`, and `find`/`key` identity lookups.

mod filter;
mod steps;
mod target;

use filter::all;
use filter::apply;
use steps::Step;
use steps::steps;
pub use target::IDENTITY;
pub use target::Target;
pub use target::identity;

use super::dom::Element;

/// The elements a target names, in document order, without duplicates.
pub fn select<'d>(roots: &'d [Element], target: &Target) -> Vec<&'d Element> {
    let mut found: Vec<&Element> = match target {
        Target::Id(id) => all(roots)
            .into_iter()
            .filter(|e| ["id", "Id", "ID"].iter().any(|k| e.attr(k) == Some(id)))
            .collect(),
        Target::Class(class) => all(roots)
            .into_iter()
            .filter(|e| {
                e.attr("class")
                    .is_some_and(|c| c.split_whitespace().any(|w| w == class))
            })
            .collect(),
        Target::Find { tag, key } => all(roots)
            .into_iter()
            .filter(|e| e.name == *tag && identity(e).is_some_and(|(_, v)| v == key))
            .collect(),
        Target::XPath(path) => steps(path)
            .iter()
            .fold(vec![None], |ctx, step| {
                apply(roots, &ctx, step).into_iter().map(Some).collect()
            })
            .into_iter()
            .flatten()
            .collect(),
    };
    found.sort_by_key(|e| e.start);
    found.dedup_by_key(|e| e.start);
    found
}
