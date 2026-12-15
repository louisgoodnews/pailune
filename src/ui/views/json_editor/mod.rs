//! Viewing and editing a mod's JSON patches in its details panel: a table
//! of the changes (new bytes editable as hex or as a number) and the raw
//! JSON, both checked live the way Apply reads them. Unsaved text lives in
//! egui's memory per file, like the plugin settings editor.
//!
//! `page` lays out the section, `editor` handles one file, `buttons` and
//! `summary` are the controls above the table, and `changes` draws the table.

mod buttons;
mod changes;
mod draft;
mod editor;
mod page;
mod summary;

pub use page::show;
