//! Diagnostics page: archive state, Proton hints, metadata backup health and
//! the locations of Pailune's files.
//!
//! `page` lays out the page. `archives` and `proton` report the game install,
//! `meta_backup` the metadata backup, and `plugins` the ASI plugins.

mod archives;
mod meta_backup;
mod page;
mod plugins;
mod proton;

pub use page::show;
