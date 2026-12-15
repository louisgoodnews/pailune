//! Alternative JSON files: mods like *Fat Stacks* ship one JSON file per
//! choice (`…_2x.field.json`, `…_10x.field.json`) in one folder. Files that
//! change the same place of the same game file cannot all apply — the last
//! would silently win — so they are offered as options like variant
//! folders. Files that change different places stay independent.

mod find;
mod order;
mod summary;

pub use find::alternatives;
pub use order::natural_key;
use summary::Summary;
use summary::summary;

#[cfg(test)]
pub(crate) mod tests;
