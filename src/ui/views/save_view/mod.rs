//! Viewer and editor of a save slot (B-07): every object the save holds as
//! a collapsible tree with a search box; fixed-size values are text fields,
//! written together with "Save changes" after a confirmation.
//!
//! `page` lays out the panel. `tree` draws the nested nodes, `value_field` one
//! editable value, `edit_bar` the save controls, `hits` and `cache` the search.

mod cache;
mod edit_bar;
mod hits;
mod page;
mod tree;
mod value_field;

pub use page::{panel, slot_title};
