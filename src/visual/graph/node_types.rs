//! The categories, match modes, math operators and types of graph nodes.

use serde::{Deserialize, Serialize};

/// Broad category of a node's function in the graph.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NodeCategory {
    /// Data sources: items, drop sets, game tables, constants.
    Source,
    /// Transforms: multipliers, math, filters, conditions.
    Operator,
    /// Mutations: set stack limits, modify drop rates, alter prices.
    Action,
    /// Output targets: metadata, package output.
    Target,
}

/// Matching rule for item queries.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ItemMatchMode {
    /// Exact match on the item entry name.
    Exact,
    /// Matches any item whose name contains the substring (case-insensitive).
    Contains,
    /// Matches all items in the table.
    All,
}

/// Mathematical operations supported by operator nodes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MathOp {
    Multiply,
    Add,
    Subtract,
    ClampMin,
    ClampMax,
}

/// Specific behavior and parameters of a node.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum NodeType {
    /// Queries items from `iteminfo`.
    ItemSource {
        item_name: String,
        match_mode: ItemMatchMode,
    },
    /// Queries drop sets from `dropsetinfo`.
    DropSetSource {
        table_name: String,
        item_filter: Option<String>,
    },
    /// Queries bounty prices from `wantedinfo`.
    WantedPriceSource { record_name: String },
    /// Constant numeric value.
    NumberConstant { value: f64 },
    /// Mathematical transformation on input.
    MathOperation { op: MathOp, operand: f64 },
    /// Modifies `_maxStackCount` in `iteminfo`.
    SetItemStackLimit { max_stack: u64 },
    /// Modifies `_dropRate` in `DropSetInfo` (0.0 to 100.0 percent).
    SetDropRate { rate_percent: f64 },
    /// Modifies `_minDropCount` and `_maxDropCount` in `DropSetInfo`.
    SetDropQuantity { min_amount: u64, max_amount: u64 },
    /// Modifies `_increasePrice` in `wantedinfo`.
    SetBountyPrice { price: i64 },
    /// Mod target and metadata configuration.
    ModTarget {
        title: String,
        author: String,
        version: String,
        description: String,
    },
}
