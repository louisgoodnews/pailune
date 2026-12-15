//! Recoverable deletes: removed mods move to a trash folder with their
//! metadata and can be restored until the trash is pruned.

mod item;
mod ops;

#[cfg(test)]
use super::model::{ModEntry, NexusRef};
pub use item::TrashItem;
use item::metadata;
use item::read_item;
pub use ops::list;
pub use ops::move_to_trash;
pub use ops::prune;
pub use ops::purge;
pub use ops::restore;
#[cfg(test)]
use std::fs;

#[cfg(test)]
pub(crate) mod tests;
