//! CSS patch and merge files (`*.css.patch`, `*.css.merge`), §10.5.
//!
//! Directives in comments switch the mode for the rules that follow:
//! `/* @merge */` (default: property by property), `/* @replace */`
//! (whole rule), `/* @add */` (append) and `/* @remove ".sel" */`.
//! Untouched parts of the original stylesheet are kept byte for byte.

mod ops;
mod split;
#[cfg(test)]
pub(crate) mod tests;
mod types;

pub use ops::apply;
use split::declarations;
use split::normalise;
use split::split;
use types::Mode;
use types::Op;
use types::Rule;
