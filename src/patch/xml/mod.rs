//! XML patch and merge files (`*.xml.patch`, `*.xml.merge`), §10.5 of
//! `docs/paz-format.md`. The game's XML is edited in place: only the
//! changed spans are rewritten, everything else stays byte for byte.
//!
//! Patch files come in two forms:
//! * JSON: `{"operations": [{"op", "xpath", "value", "attribute"}]}` with
//!   `replace`, `add`, `add-before`, `add-after`, `remove`, `set-attr`,
//!   `remove-attr`;
//! * XML: `<xml-patch>` with `<set>`, `<unset>`, `<insert>`/`<add>`,
//!   `<insert-before>`, `<insert-after>`, `<replace>`, `<delete>`/`<remove>`,
//!   targeted by `target="xpath"`, `at="#id"`/`".cls"`, or `find="tag" key="K"`.

pub mod dom;
pub mod edit;
mod json;
pub mod merge;
mod run;
pub mod select;
mod tests;
mod types;
mod xml_ops;

use json::json_ops;
use json::xml_target;
pub use run::apply;
pub use run::apply_ops;
pub use run::parse_patch;
pub use types::Op;
pub use types::Outcome;
use xml_ops::xml_ops;

use edit::edit;
use select::select;
