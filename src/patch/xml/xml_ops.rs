//! Turns XML patch operations into the edits they make.

use super::Op;
use super::dom;
use super::edit::Action;
use super::xml_target;

/// Operations of an `<xml-patch>` file.
pub(super) fn xml_ops(text: &str) -> Result<Vec<Op>, String> {
    let roots = dom::parse(text);
    let root = roots
        .iter()
        .find(|e| e.name == "xml-patch")
        .ok_or("no <xml-patch> element")?;
    let reserved = [
        "target",
        "at",
        "find",
        "key",
        "attribute",
        "attr",
        "value",
        "name",
    ];
    root.children
        .iter()
        .map(|op| {
            let target = xml_target(op).ok_or_else(|| format!("<{}> has no target", op.name))?;
            let inner = op.inner(text).trim().to_string();
            let content = op.attr("value").map(str::to_string).unwrap_or(inner);
            let attr_name = op
                .attr("attribute")
                .or(op.attr("attr"))
                .or(op.attr("name"))
                .unwrap_or_default()
                .to_string();
            let actions: Vec<Action> = match op.name.as_str() {
                "set" if !attr_name.is_empty() => vec![Action::SetAttr(
                    attr_name,
                    op.attr("value").unwrap_or_default().to_string(),
                )],
                "set" => op
                    .attrs
                    .iter()
                    .filter(|a| !reserved.contains(&a.name.as_str()))
                    .map(|a| Action::SetAttr(a.name.clone(), a.value.clone()))
                    .collect(),
                "unset" if attr_name.is_empty() => {
                    return Err("<unset> needs an attribute".to_string());
                }
                "unset" => vec![Action::RemoveAttr(attr_name)],
                "insert" | "add" | "append" => vec![Action::Append(content)],
                "insert-before" => vec![Action::Before(content)],
                "insert-after" => vec![Action::After(content)],
                "replace" => vec![Action::Replace(content)],
                "delete" | "remove" => vec![Action::Remove],
                other => return Err(format!("unknown XML patch operation <{other}>")),
            };
            Ok(actions
                .into_iter()
                .map(|action| Op {
                    target: target.clone(),
                    action,
                })
                .collect::<Vec<_>>())
        })
        .collect::<Result<Vec<_>, _>>()
        .map(|ops| ops.into_iter().flatten().collect())
}
