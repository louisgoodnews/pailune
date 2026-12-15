//! Command-line interface (board item B-14): `pailune <command>` manages mods
//! without the window; `pailune mcp` serves the same operations to AI agents
//! over the Model Context Protocol. Without a command the window opens.

mod args;
mod dispatch;
pub mod engine;
pub mod ops;
pub mod read;
mod saves;

pub use args::Cli;
use args::Command;
use args::ProfileCommand;
pub use args::parse;
#[cfg(test)]
use dispatch::op;
pub use dispatch::run;
#[cfg(test)]
use ops::Op;

#[cfg(test)]
pub(crate) mod tests;
