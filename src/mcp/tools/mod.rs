//! MCP tool definitions and their mapping to [`Op`]s.

mod list;
mod op;
mod table;

pub use list::list;
pub use op::op;

#[cfg(test)]
pub use table::TOOLS;
