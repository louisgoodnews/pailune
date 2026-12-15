//! Turns the values typed in the save viewer into checked save edits.

use crate::error::{IoContext, PailuneError, Result};
use crate::savefile::edit::{SaveEdit, parse_value};
use crate::savefile::view::{Editable, Node};
use crate::ui::state::SaveView;

/// Every editable value of a tree, by body offset.
fn editables(nodes: &[Node], out: &mut Vec<Editable>) {
    nodes.iter().for_each(|n| {
        out.extend(n.edit.clone());
        editables(&n.children, out);
    });
}

/// The typed values of an open save as changes; values typed back to what
/// the save holds are left out. The first invalid value is the error.
pub fn changes(view: &SaveView) -> Result<Vec<SaveEdit>> {
    let mut values = Vec::new();
    editables(&view.tree, &mut values);
    let mut out: Vec<SaveEdit> = view
        .edits
        .iter()
        .filter_map(|(at, text)| values.iter().find(|v| v.at == *at).map(|v| (v, text)))
        .map(|(value, text)| {
            let new = parse_value(&value.type_name, value.bytes.len(), text)
                .map_err(|e| PailuneError::Invalid(format!("{}: {e}", value.field)))?;
            Ok(SaveEdit {
                at: value.at,
                old: value.bytes.clone(),
                new,
                label: format!("{} = {}", value.field, text.trim()),
            })
        })
        .filter(|edit| edit.as_ref().map_or(true, |e| e.new != e.old))
        .collect::<Result<Vec<_>>>()?;

    if !view.list_ops.is_empty() {
        let path = view.dir.join("save.save");
        let bytes = std::fs::read(&path).at(&path)?;
        let save = crate::savefile::decode(&bytes)?;
        let list_edits = view
            .list_ops
            .iter()
            .map(|op| match op {
                crate::ui::state::ListOp::Delete { list_at, index, .. } => {
                    crate::savefile::edit::delete_list_item_edits(&save.body, *list_at, *index)
                }
                crate::ui::state::ListOp::Duplicate { list_at, index, .. } => {
                    crate::savefile::edit::duplicate_list_item_edits(&save.body, *list_at, *index)
                }
            })
            .collect::<Result<Vec<_>>>()?;
        out.extend(list_edits.into_iter().flatten());
    }

    Ok(out)
}
