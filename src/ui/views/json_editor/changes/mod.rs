//! The table of a JSON mod's changes: one row per change, its new bytes
//! editable as hex or as the number they encode; format-3 rows edit the
//! field's new value. Every edit rewrites the draft text at once.
//!
//! `table` lays out the grids, `byte_row` and `intent_row` draw the rows,
//! `widgets` holds the shared cells, `columns` the widths and labels, and
//! `edits` writes typed values back into the draft.

mod byte_row;
mod columns;
mod edits;
mod intent_row;
mod table;
mod widgets;

pub use table::show;
