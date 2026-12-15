//! Writes the files of a JSON project: its modinfo, field patch file and docs.

use super::json_dev_doc;
use super::json_readme;
use crate::error::IoContext;
use crate::error::Result;
use std::fs;
use std::path::Path;

/// Writes the files of a JSON project into its folder.
pub(super) fn scaffold_json(
    project_dir: &Path,
    clean_name: &str,
    version_str: &str,
    author_str: &str,
    desc_str: &str,
    files_created: &mut Vec<String>,
) -> Result<()> {
    // 1. modinfo.json
    let modinfo = serde_json::json!({
        "name": clean_name,
        "version": version_str,
        "author": author_str,
        "description": desc_str,
        "type": "json"
    });
    let p = project_dir.join("modinfo.json");
    fs::write(&p, serde_json::to_string_pretty(&modinfo)?).at(&p)?;
    files_created.push("modinfo.json".into());

    // 2. {name}.field.json (Format-3 template)
    let field_json = serde_json::json!({
        "format": 3,
        "modinfo": {
            "title": clean_name,
            "version": version_str,
            "author": author_str,
            "description": desc_str
        },
        "targets": [
            {
                "file": "gamedata/binarystaticinfo__/bin/iteminfo.staticinfobody",
                "intents": [
                    {
                        "comment": "Example: Set maximum stack count on an item by name or key",
                        "entry": "Item_Arrow_01",
                        "field": "_maxStackCount",
                        "op": "set",
                        "new": 999
                    }
                ]
            }
        ]
    });
    let p = project_dir.join(format!("{clean_name}.field.json"));
    fs::write(&p, serde_json::to_string_pretty(&field_json)?).at(&p)?;
    files_created.push(format!("{clean_name}.field.json"));

    // 3. README.md
    let readme = json_readme(clean_name, version_str, author_str, desc_str);
    let p = project_dir.join("README.md");
    fs::write(&p, readme).at(&p)?;
    files_created.push("README.md".into());

    // 4. DEVELOPMENT.md
    let dev_doc = json_dev_doc(clean_name);
    let p = project_dir.join("DEVELOPMENT.md");
    fs::write(&p, dev_doc).at(&p)?;
    files_created.push("DEVELOPMENT.md".into());
    Ok(())
}
