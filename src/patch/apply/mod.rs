//! Applying a file patch to plaintext game data.

mod frame;
mod header;
mod over;
mod spans;
mod verdict;

pub(crate) use frame::Frame;
use frame::Resolved;
use frame::describe;
pub use over::apply_over;
pub use spans::spans;

#[cfg(test)]
pub(crate) mod tests;
