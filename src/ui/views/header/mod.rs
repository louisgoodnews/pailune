//! Top bar: title, indicators, page tabs and the main action buttons.
//!
//! `page` lays out the bar. Its two rows are `title_row` and `tabs`. The status
//! badges live in `indicators` and the game-folder buttons in `folder_actions`.

mod folder_actions;
mod indicators;
mod page;
mod tabs;
mod title_row;

pub use page::show;
