//! Mod management: staging, archives, classification, load order,
//! deployment planning, conflict analysis and mod details.

pub mod alternatives;
pub mod archive;
pub mod classify;
pub mod conflicts;
pub mod info;
pub mod install;
pub mod model;
pub mod package;
pub mod placement;
pub mod plan;
pub mod plugins;
pub mod registry;
pub mod requirements;
pub mod trash;
pub mod variants;

#[cfg(test)]
pub(crate) mod tests;
