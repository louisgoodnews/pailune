//! Packaging staged mods for distribution on Nexus Mods.
//!
//! Creates installable `.zip` archives containing mod files, metadata
//! (`modinfo.json`), and documentation (`README.md`).

mod metadata;
mod pack;

pub use metadata::PackageMetadata;
pub use metadata::PackageResult;
pub use metadata::bump_version_string;
pub use pack::package_mod;
#[cfg(test)]
use std::fs;

#[cfg(test)]
pub(crate) mod tests;
