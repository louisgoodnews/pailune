//! Parses the file and folder installs of an installer.

use super::super::FileInstall;
use super::attr;
use roxmltree::Node;

/// `<file>` and `<folder>` children.
pub(super) fn files(node: Option<Node>) -> Vec<FileInstall> {
    node.into_iter()
        .flat_map(|n| n.children().filter(|c| c.is_element()))
        .filter_map(|n| {
            let folder = match n.tag_name().name().to_lowercase().as_str() {
                "file" => false,
                "folder" => true,
                _ => return None,
            };
            Some(FileInstall {
                source: attr(n, "source"),
                destination: attr(n, "destination"),
                folder,
                priority: attr(n, "priority").parse().unwrap_or(0),
            })
        })
        .collect()
}
