//! The read-only MCP tool that reports which table layouts still match the game.

use super::Tool;

/// The `layout_report` tool, as offered to MCP clients.
pub(super) const LAYOUT_REPORT: Tool = Tool {
    name: "layout_report",
    description: "Each data-table layout and whether it still matches the installed game build (read-only). A mismatch means table changes for that table are refused.",
    params: &[],
    read_only: true,
    destructive: false,
};
