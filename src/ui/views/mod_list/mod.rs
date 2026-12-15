//! Central table of staged mods: selection, activation, order, status.
//!
//! `page` lays out the view: the toolbar, the filter, and either the empty-state
//! prompt or the table. `table` and `row` draw the mods, `status_cell` their
//! badges, and `trash` the recently deleted mods.

mod empty_state;
mod page;
mod row;
mod status_cell;
mod table;
mod toolbar;
mod trash;

pub use page::show;
