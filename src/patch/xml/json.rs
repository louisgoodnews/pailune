//! Turns JSON patch operations into the edits they make.

use super::Op;
use super::dom;
use super::edit::Action;
use super::select::Target;
use serde_json::Value;

/// Operations of a JSON patch file.
pub(super) fn json_ops(value: &Value) -> Result<Vec<Op>, String> {
    let ops = value
        .get("operations")
        .and_then(Value::as_array)
        .ok_or("a JSON XML patch needs an \"operations\" list")?;
    ops.iter()
        .map(|op| {
            let text = |k: &str| {
                op.get(k)
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_string()
            };
            let at = ["xpath", "target", "at"]
                .iter()
                .map(|k| text(k))
                .find(|t| !t.is_empty())
                .ok_or("an operation has no xpath")?;
            let op = text("op");
            if matches!(op.as_str(), "set-attr" | "remove-attr") && text("attribute").is_empty() {
                return Err("set-attr/remove-attr needs an \"attribute\"".into());
            }
            let action = match op.as_str() {
                "replace" => Action::Replace(text("value")),
                "add" | "append" => Action::Append(text("value")),
                "add-before" | "insert-before" => Action::Before(text("value")),
                "add-after" | "insert-after" => Action::After(text("value")),
                "remove" | "delete" => Action::Remove,
                "set-attr" => Action::SetAttr(text("attribute"), text("value")),
                "remove-attr" => Action::RemoveAttr(text("attribute")),
                other => return Err(format!("unknown XML patch operation \"{other}\"")),
            };
            Ok(Op {
                target: Target::parse(&at),
                action,
            })
        })
        .collect()
}

/// The target named by an `<xml-patch>` operation element.
pub(super) fn xml_target(op: &dom::Element) -> Option<Target> {
    let get = |k: &str| op.attr(k).map(str::to_string);
    match (get("target"), get("at"), get("find"), get("key")) {
        (Some(path), _, _, _) => Some(Target::XPath(path)),
        (_, Some(at), _, _) => Some(Target::parse(&at)),
        (_, _, Some(tag), Some(key)) => Some(Target::Find { tag, key }),
        _ => None,
    }
}
