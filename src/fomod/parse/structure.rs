//! Parses the groups and steps of an installer, and the installer as a whole.

use super::super::{Condition, ConditionalInstall, Config, Group, GroupKind, Step};
use super::attr;
use super::child;
use super::children;
use super::condition;
use super::files;
use super::ordered;
use super::plugin;
use crate::error::{PailuneError, Result};
use roxmltree::{Document, Node};

/// One option group on a page, with its kind and its plugins.
fn group(node: Node) -> Group {
    let kind = match attr(node, "type").as_str() {
        "SelectExactlyOne" => GroupKind::ExactlyOne,
        "SelectAtMostOne" => GroupKind::AtMostOne,
        "SelectAtLeastOne" => GroupKind::AtLeastOne,
        "SelectAll" => GroupKind::All,
        _ => GroupKind::Any,
    };
    let list = child(node, "plugins");
    let plugins = list.map_or_else(Vec::new, |l| {
        ordered(l, children(l, "plugin").map(plugin).collect(), |p| {
            p.name.clone()
        })
    });
    Group {
        name: attr(node, "name"),
        kind,
        plugins,
    }
}

/// One install step, a wizard page shown when its condition holds.
fn step(node: Node) -> Step {
    let list = child(node, "optionalFileGroups");
    Step {
        name: attr(node, "name"),
        visible: child(node, "visible").map(condition),
        groups: list.map_or_else(Vec::new, |l| {
            ordered(l, children(l, "group").map(group).collect(), |g| {
                g.name.clone()
            })
        }),
    }
}

/// Parses the text of a `ModuleConfig.xml`.
pub fn parse(text: &str) -> Result<Config> {
    let doc = Document::parse(text)
        .map_err(|e| PailuneError::Invalid(format!("FOMOD ModuleConfig.xml is invalid: {e}")))?;
    let root = doc.root_element();
    let steps = child(root, "installSteps").map_or_else(Vec::new, |s| {
        ordered(s, children(s, "installStep").map(step).collect(), |s| {
            s.name.clone()
        })
    });
    let conditional = child(root, "conditionalFileInstalls")
        .and_then(|c| child(c, "patterns"))
        .into_iter()
        .flat_map(|p| children(p, "pattern"))
        .map(|p| ConditionalInstall {
            condition: child(p, "dependencies").map_or(Condition::Always, condition),
            files: files(child(p, "files")),
        })
        .collect();
    Ok(Config {
        name: child(root, "moduleName")
            .and_then(|n| n.text())
            .unwrap_or_default()
            .trim()
            .to_string(),
        required: files(child(root, "requiredInstallFiles")),
        steps,
        conditional,
    })
}
