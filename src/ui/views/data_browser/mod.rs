//! Read-only Game Data Browser view: table list, record search, and field inspector.
//!
//! `page` lays out the view. Each column has its own module, and the inspector
//! is split into one module per section it shows.

mod edit_actions;
mod edit_panel;
mod fields;
mod inspector;
mod page;
mod raw_payload;
mod record_row;
mod records;
mod states;
mod table_row;
mod tables;
mod target;

pub use page::show;
