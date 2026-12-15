//! Read-only checks of the overlay Pailune deployed into the local game, and of
//! the installed game's tables and mods. Each check is an ignored test that
//! reads the local game installation.

mod conflicts;
mod deployed;
mod dry_run;
mod pac_storage;
