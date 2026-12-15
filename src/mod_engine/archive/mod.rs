//! Extracting `.zip`, `.7z` and `.rar` archives into a staging directory.
//!
//! Every entry path is checked before writing so archives cannot escape the
//! destination (`../`, absolute paths).

mod extract;
mod kind;
mod permissions;

pub use extract::extract;
pub use kind::ArchiveKind;
use kind::guard;
pub use kind::is_safe_entry;
pub use kind::kind_of;
pub use permissions::sanitize_permissions;

#[cfg(test)]
use std::fs;
#[cfg(test)]
use std::path::Path;

#[cfg(test)]
mod tests;

#[cfg(test)]
mod rar_tests;
