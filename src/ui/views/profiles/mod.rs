//! Profiles page: installation sets with their own launch options.
//!
//! `page` lays out the view. `toolbar` holds the save, import and mod-list
//! controls, and `card` draws one profile.

mod card;
mod page;
mod toolbar;

pub use page::show;
