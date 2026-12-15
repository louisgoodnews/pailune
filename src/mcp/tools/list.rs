//! Lists the tools and their descriptions for the MCP client.

use serde_json::{Value, json};

pub use super::table::TOOLS;

/// The JSON schema of one tool parameter: arrays hold strings, other kinds are used as given.
fn param_schema(kind: &str, description: &str) -> Value {
    match kind {
        "array" => {
            json!({"type": "array", "items": {"type": "string"}, "description": description})
        }
        kind => json!({"type": kind, "description": description}),
    }
}

/// The tool list as `tools/list` returns it.
pub fn list() -> Value {
    let tools: Vec<Value> = TOOLS
        .iter()
        .map(|t| {
            let properties: serde_json::Map<String, Value> = t
                .params
                .iter()
                .map(|(name, kind, description)| (name.to_string(), param_schema(kind, description)))
                .collect();
            let required: Vec<&str> = t
                .params
                .iter()
                .filter(|(_, _, d)| !d.starts_with("Optional"))
                .map(|(n, _, _)| *n)
                .collect();
            json!({
                "name": t.name,
                "description": t.description,
                "inputSchema": {"type": "object", "properties": properties, "required": required},
                "annotations": {"readOnlyHint": t.read_only, "destructiveHint": t.destructive, "openWorldHint": false},
            })
        })
        .collect();
    json!({ "tools": tools })
}
