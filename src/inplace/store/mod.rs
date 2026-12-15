//! The backup store of the in-place route (D-14): one **base** (the vanilla
//! index files of the game build) and numbered **versions** (the index
//! files Pailune wrote at each Apply). Restoring either puts exactly those
//! bytes back; hashes in every manifest prove what was stored.

mod archives;
mod hash;
mod layout;
mod types;

pub use hash::sha256;
pub use hash::sha256_file;
pub use hash::write_atomic;
pub use types::Fingerprint;
pub use types::Manifest;
pub use types::Snapshot;
pub use types::Store;
pub use types::Stored;
