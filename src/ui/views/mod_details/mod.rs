//! Right-hand panel for the selected mod: actions, info, conflicts, files.
//!
//! `page` lays out the panel. `info_grid` shows the mod's facts and `conflicts`
//! lists the files it wins or loses against other mods.

mod conflicts;
mod info_grid;
mod page;

pub use page::show;
