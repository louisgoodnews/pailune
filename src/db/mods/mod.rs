//! The `mods` table: load order, enabled flags and install metadata.

mod codec;
mod pending;
mod revision;
mod store;

use codec::entry_from_row;
pub(crate) use codec::kind_to_str;
pub use pending::pending;
pub use pending::record_install;
use revision::DEPLOYED_KEY;
use revision::REVISION_KEY;
pub use revision::bump_revision;
pub use revision::load_with_revision;
use revision::revision;
pub use revision::set_deployed_revision;
pub use store::load;
pub use store::update;
