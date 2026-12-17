//! Reads a `new_record` intent into its parts: the template, the new key and name, and the field sets.

use crate::formats::intent::Intent;
use serde_json::Value;

/// Where the template record of a new record is found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Template {
    Key(u64),
    Name(String),
}

/// A `new_record` intent read into its parts.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Spec {
    pub(super) template: Template,
    pub(super) key: u64,
    pub(super) name: String,
    /// `(field, new)` sets applied to the copied payload, in order.
    pub(super) patches: Vec<(String, Value)>,
}

/// A number given as a JSON number or as a string of digits.
fn as_u64(v: &Value) -> Option<u64> {
    v.as_u64()
        .or_else(|| v.as_str().and_then(|s| s.parse().ok()))
}

/// Reads the spec. The intent's `new` holds the whole object: `template_key` (or `source_key`,
/// or the intent's `key`), `template` (or the intent's `entry`), `new_key`, `new_name` and `patches`.
pub(super) fn read_spec(i: &Intent) -> Result<Spec, String> {
    let spec = &i.new;
    let num = |k: &str| spec.get(k).and_then(as_u64);
    let text = |k: &str| spec.get(k).and_then(Value::as_str).map(str::to_string);
    let template = num("template_key")
        .or_else(|| num("source_key"))
        .or(i.key)
        .map(Template::Key)
        .or_else(|| {
            text("template")
                .or_else(|| i.entry.clone())
                .map(Template::Name)
        })
        .ok_or("new_record: no template record (template_key or template)")?;
    let key = num("new_key").ok_or("new_record: no new_key")?;
    let name = text("new_name").ok_or("new_record: no new_name")?;
    let patches = match spec.get("patches") {
        None => Vec::new(),
        Some(list) => list
            .as_array()
            .ok_or("new_record: patches must be a list")?
            .iter()
            .map(read_patch)
            .collect::<Result<Vec<_>, String>>()?,
    };
    Ok(Spec {
        template,
        key,
        name,
        patches,
    })
}

/// One `{field, new}` set of a new record's `patches`.
fn read_patch(p: &Value) -> Result<(String, Value), String> {
    let field = p
        .get("field")
        .and_then(Value::as_str)
        .ok_or("new_record: a patch has no field")?;
    let new = p.get("new").cloned().unwrap_or(Value::Null);
    Ok((field.to_string(), new))
}
