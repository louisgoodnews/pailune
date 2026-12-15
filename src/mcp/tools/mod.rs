//! MCP tool definitions and their mapping to [`Op`]s.

mod list;
mod op;
mod table;
#[cfg(test)]
pub(crate) mod tests;

pub use list::list;
pub use op::op;
