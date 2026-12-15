//! The compiled mod artifact: its fields and how its files are saved to staging.

use crate::error::{PailuneError, Result};
use crate::tables::format3::FieldPatch;
use serde_json::{Value, json};
use std::fs;
use std::path::{Path, PathBuf};

/// A fully compiled mod generated from a visual graph.
#[derive(Debug, Clone, PartialEq)]
pub struct CompiledMod {
    pub mod_name: String,
    pub title: String,
    pub version: String,
    pub author: String,
    pub description: String,
    pub field_patches: Vec<FieldPatch>,
    pub graph_json: String,
    pub readme: String,
}

impl CompiledMod {
    /// Saves the compiled mod files directly into a staging folder.
    pub fn save_to_staging(&self, staging_root: &Path) -> Result<PathBuf> {
        let mod_dir = staging_root.join(&self.mod_name);
        fs::create_dir_all(&mod_dir).map_err(|e| {
            PailuneError::Invalid(format!(
                "could not create mod directory {}: {e}",
                mod_dir.display()
            ))
        })?;

        // 1. Write modinfo.json
        let modinfo = json!({
            "name": self.mod_name,
            "title": self.title,
            "version": self.version,
            "author": self.author,
            "description": self.description,
            "type": "json"
        });
        let modinfo_path = mod_dir.join("modinfo.json");
        fs::write(&modinfo_path, serde_json::to_string_pretty(&modinfo)?)
            .map_err(|e| PailuneError::Invalid(format!("failed to write modinfo.json: {e}")))?;

        // 2. Write graph.json for round-trip editing in the visual creator
        let graph_path = mod_dir.join("graph.json");
        fs::write(&graph_path, &self.graph_json)
            .map_err(|e| PailuneError::Invalid(format!("failed to write graph.json: {e}")))?;

        // 3. Write README.md
        let readme_path = mod_dir.join("README.md");
        fs::write(&readme_path, &self.readme)
            .map_err(|e| PailuneError::Invalid(format!("failed to write README.md: {e}")))?;

        // 4. Write format-3 patch file: <mod_name>.field.json
        if !self.field_patches.is_empty() {
            let targets_json: Vec<Value> = self
                .field_patches
                .iter()
                .map(|p| {
                    let intents_json: Vec<Value> = p
                        .intents
                        .iter()
                        .map(|i| {
                            let mut obj = serde_json::Map::new();
                            if let Some(entry) = &i.entry {
                                obj.insert("entry".into(), json!(entry));
                            }
                            if let Some(key) = i.key {
                                obj.insert("key".into(), json!(key));
                            }
                            if let Some(field) = &i.field {
                                obj.insert("field".into(), json!(field));
                            }
                            obj.insert("op".into(), json!(i.op));
                            obj.insert("new".into(), i.new.clone());
                            if let Some(old) = &i.old {
                                obj.insert("old".into(), json!(old));
                            }
                            if let Some(matches) = &i.matches {
                                obj.insert("match".into(), matches.clone());
                            }
                            Value::Object(obj)
                        })
                        .collect();

                    json!({
                        "target": p.target,
                        "intents": intents_json
                    })
                })
                .collect();

            let doc = json!({
                "format": 3,
                "targets": targets_json
            });

            let patch_filename = format!(
                "{}.field.json",
                self.mod_name.to_lowercase().replace(' ', "_")
            );
            let patch_path = mod_dir.join(patch_filename);
            fs::write(&patch_path, serde_json::to_string_pretty(&doc)?)
                .map_err(|e| PailuneError::Invalid(format!("failed to write patch file: {e}")))?;
        }

        Ok(mod_dir)
    }
}
