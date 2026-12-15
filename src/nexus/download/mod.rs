//! Resolving download links and streaming archives to disk.

mod counting;
mod fetch;
mod types;
mod verify;

pub use fetch::fetch;
pub use types::DownloadJob;
pub use types::Fetched;
pub use types::Progress;
pub use verify::Integrity;
use verify::verify;
