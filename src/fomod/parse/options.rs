//! Parses plugins (the options of a group) and their plugin types.

use super::super::{Plugin, PluginKind};
use super::attr;
use super::child;
use super::children;
use super::condition;
use super::files;
use roxmltree::Node;

/// A `<type name>` value.
fn plugin_kind(name: &str) -> PluginKind {
    match name {
        "Required" => PluginKind::Required,
        "Recommended" => PluginKind::Recommended,
        "NotUsable" => PluginKind::NotUsable,
        "CouldBeUsable" => PluginKind::CouldBeUsable,
        _ => PluginKind::Optional,
    }
}

/// One option of a group, with its files, flags and type.
pub(super) fn plugin(node: Node) -> Plugin {
    let descriptor = child(node, "typeDescriptor");
    let simple = descriptor
        .and_then(|d| child(d, "type"))
        .map(|t| attr(t, "name"));
    let dependency = descriptor.and_then(|d| child(d, "dependencyType"));
    let default = dependency
        .and_then(|d| child(d, "defaultType"))
        .map(|t| attr(t, "name"));
    let kind_rules = dependency
        .and_then(|d| child(d, "patterns"))
        .into_iter()
        .flat_map(|p| children(p, "pattern"))
        .filter_map(|p| {
            let when = child(p, "dependencies").map(condition)?;
            let kind = child(p, "type").map(|t| plugin_kind(&attr(t, "name")))?;
            Some((when, kind))
        })
        .collect();
    Plugin {
        name: attr(node, "name"),
        description: child(node, "description")
            .and_then(|d| d.text())
            .unwrap_or_default()
            .trim()
            .to_string(),
        image: child(node, "image")
            .map(|i| attr(i, "path"))
            .filter(|p| !p.is_empty()),
        files: files(child(node, "files")),
        flags: child(node, "conditionFlags")
            .into_iter()
            .flat_map(|f| children(f, "flag"))
            .map(|f| {
                (
                    attr(f, "name"),
                    f.text().unwrap_or_default().trim().to_string(),
                )
            })
            .collect(),
        kind: plugin_kind(&simple.or(default).unwrap_or_default()),
        kind_rules,
    }
}
