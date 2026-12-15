//! Building and deploying in-place archives and index redirections (D-14).
//!
//! Patched files reach the engine through the index (`0.pamt`) of the group
//! holding the vanilla file. Large vanilla `.paz` archives are never touched;
//! Pailune packs new entries into a symlinked `<k>.paz` for each affected group,
//! redirects records in `0.pamt`, and updates `0.papgt`.
//!
//! A base backup of all vanilla index files is created on first run, and every
//! change is stored as a versioned snapshot for safe rollback and restore.

mod base;
#[allow(clippy::module_inception)]
mod build;
mod pack;
mod plan;
mod rollback;

pub use base::ensure_base_backup;
pub use base::revert;
pub use build::build;
use pack::group_candidates;
use pack::pack_entries;
use pack::verify_redirects;
pub use plan::InPlacePlan;
pub use rollback::rollback;
