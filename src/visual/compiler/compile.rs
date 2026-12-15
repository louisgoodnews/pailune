//! Compiles a graph: works out the mod's target details and collects its intents.

use super::super::graph::{Graph, NodeCategory, NodeType};
use super::Collected;
use super::CompiledMod;
use super::add_node_intents;
use super::generate_readme;
use crate::error::Result;
use crate::tables::format3::FieldPatch;

/// Compiles a `Graph` into ready-to-deploy mod artifacts.
pub fn compile(graph: &Graph) -> Result<CompiledMod> {
    let (title, author, version, description) = target_info(graph);
    let mod_name = if title.trim().is_empty() {
        "Custom_Mod".into()
    } else {
        title.replace(['/', '\\', ':', '*', '?', '"', '<', '>', '|'], "_")
    };

    let mut collected = Collected::default();
    for node in &graph.nodes {
        add_node_intents(graph, node, &mut collected);
    }

    let field_patches = collected
        .groups
        .into_iter()
        .map(|(target, intents)| FieldPatch { target, intents })
        .collect();

    let graph_json = serde_json::to_string_pretty(graph)?;
    let readme = generate_readme(&title, &author, &version, &description, &collected.notes);

    Ok(CompiledMod {
        mod_name,
        title,
        version,
        author,
        description,
        field_patches,
        graph_json,
        readme,
    })
}

/// The title, author, version and description of a graph: from its mod target
/// node when it has one, otherwise from the graph itself.
fn target_info(graph: &Graph) -> (String, String, String, String) {
    let target_node = graph
        .nodes
        .iter()
        .find(|n| n.category == NodeCategory::Target);
    match target_node.map(|n| &n.node_type) {
        Some(NodeType::ModTarget {
            title,
            author,
            version,
            description,
        }) => (
            title.clone(),
            author.clone(),
            version.clone(),
            description.clone(),
        ),
        _ => (
            graph.title.clone(),
            "Pailune Visual Creator".into(),
            graph.version.clone(),
            format!("Created with Pailune Visual Mod Creator: {}", graph.title),
        ),
    }
}
