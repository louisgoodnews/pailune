//! The README and development guide templates of a JSON project.

/// The `readme` file of the json project template.
pub(super) fn json_readme(
    clean_name: &str,
    version_str: &str,
    author_str: &str,
    desc_str: &str,
) -> String {
    format!(
        r#"# {clean_name}

**Version:** {version_str}  
**Author:** {author_str}  
**Type:** JSON Patch (Format 3)  

{desc_str}

## Editing with Pailune

1. Open Pailune and navigate to the **Data Browser** tab to inspect table records and verified fields.
2. Select any field, click **✏ Edit**, and target `{clean_name}` to inject new modifications with live original byte verification.
3. Use the in-editor **⚡ Apply** and **▶ Test** controls to immediately verify changes in game!
"#
    )
}

/// The `dev_doc` file of the json project template.
pub(super) fn json_dev_doc(clean_name: &str) -> String {
    format!(
        r#"# {clean_name} — Format 3 Patch Guide

## Specification

Format 3 (`.field.json`) defines intent-based patches resolved against Crimson Desert's data tables:
- `entry`: Record name
- `key`: Record key (u64 / numeric ID)
- `field`: Verified field name (e.g. `_maxStackCount`, `_increasePrice`, `_isBlocked`)
- `op`: `"set"` (field replacement) or `"replace"` (raw byte replacement)
- `new`: New value (scalar number, string, boolean, or hex)
- `match`: (Optional) Predicate selector to match multiple records by field values.

## Table Archive Layout

Table headers and bodies are stored in archive group `0008`:
- `gamedata/binarystaticinfo__/bin/<table_name>.staticinfoheader`
- `gamedata/binarystaticinfo__/bin/<table_name>.staticinfobody`

Pailune packs overlay replacements directly into group `0100`+ ensuring compatibility across game updates.
"#
    )
}
