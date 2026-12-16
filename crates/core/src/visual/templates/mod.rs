//! Ready-made starter templates for the visual mod creator.
//!
//! Provides pre-wired graphs for common mod archetypes, allowing non-tech
//! creators to customize high-value game systems with a single click.

mod crate_coins;
mod loot;
mod mega;

pub use crate_coins::crate_coin_rewards;
pub use loot::loot_multiplier;
pub use mega::mega_stacks;
