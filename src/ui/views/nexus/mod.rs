//! Nexus page: account, nxm handler, mod lookup and downloads.
//!
//! `page` lays out the view. `account` holds the key and handler section,
//! `lookup` the mod search, and `details` the fetched mod and its files.

mod account;
mod details;
mod intents;
mod lookup;
mod page;

pub use page::show;
