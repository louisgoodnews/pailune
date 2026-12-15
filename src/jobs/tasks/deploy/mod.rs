//! Exclusive jobs touching the game directory.

mod archives;
mod clean;
mod inplace_rollback;
pub(super) mod redeploy;
mod summary;
#[cfg(test)]
mod tests;

use archives::deploy_archives;
use archives::position;
pub use clean::clean_slate;
pub use clean::refresh_backup;
pub use clean::restore_overlays;
pub use clean::unlink_all;
pub use inplace_rollback::rollback_inplace;
pub use redeploy::apply;
pub(super) use redeploy::redeploy;
use summary::summarise;
