//! Installing, updating and deleting staged mods.

pub(super) mod register;
mod remove;

pub use register::import;
pub(super) use register::register;
pub use remove::purge_deleted;
pub use remove::remove;
pub use remove::restore_deleted;
