//! Packages a mod's files into a distributable archive.

use super::PackageMetadata;
use super::PackageResult;
use crate::error::IoContext;
use crate::error::{PailuneError, Result};
use std::fs;
use std::path::Path;
use walkdir::WalkDir;
use zip::write::SimpleFileOptions;

/// Writes `version` into the `modinfo` object of every JSON file in `dir` except `skip`.
fn bump_field_versions(dir: &Path, skip: &Path, version: &str) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let p = entry.path();
        if p.extension().is_some_and(|e| e == "json")
            && p != skip
            && let Ok(text) = fs::read_to_string(&p)
            && let Ok(mut doc) = serde_json::from_str::<serde_json::Value>(&text)
            && let Some(info) = doc.get_mut("modinfo").and_then(|i| i.as_object_mut())
        {
            info.insert("version".into(), serde_json::json!(version));
            let Ok(updated) = serde_json::to_string_pretty(&doc) else {
                continue;
            };
            let _ = fs::write(&p, updated + "\n");
        }
    }
}

/// Packages a staged mod into an installable distribution zip archive.
pub fn package_mod(
    staging_dir: &Path,
    mod_name: &str,
    export_dir: &Path,
    meta: &PackageMetadata,
) -> Result<PackageResult> {
    let mod_dir = staging_dir.join(mod_name);
    if !mod_dir.is_dir() {
        return Err(PailuneError::Invalid(format!(
            "Mod '{mod_name}' not found in staging"
        )));
    }

    fs::create_dir_all(export_dir).at(export_dir)?;

    let clean_ver = meta.version.trim().replace(' ', "_");
    let version_str = match clean_ver.is_empty() {
        true => "1.0".to_string(),
        false => clean_ver,
    };

    // 1. Update or write modinfo.json in the mod directory
    let modinfo_path = mod_dir.join("modinfo.json");
    let modinfo = serde_json::json!({
        "name": meta.name.trim(),
        "version": version_str,
        "author": meta.author.trim(),
        "description": meta.description.trim()
    });
    fs::write(&modinfo_path, serde_json::to_string_pretty(&modinfo)?).at(&modinfo_path)?;

    // 2. Also update version in any .field.json if present
    bump_field_versions(&mod_dir, &modinfo_path, &version_str);

    // 3. Ensure README.md exists
    let readme_path = mod_dir.join("README.md");
    if !readme_path.exists() {
        let content = format!(
            "# {}\n\n**Version:** {}\n**Author:** {}\n\n{}\n\n## Installation\n\nInstall using the **Pailune** mod manager or extract directly into your Crimson Desert installation.\n",
            meta.name.trim(),
            version_str,
            if meta.author.trim().is_empty() {
                "Unknown"
            } else {
                meta.author.trim()
            },
            meta.description.trim()
        );
        fs::write(&readme_path, content).at(&readme_path)?;
    }

    // 4. Create the distribution zip archive
    let sanitized_name = crate::mod_engine::install::sanitize_name(mod_name);
    let archive_name = format!("{sanitized_name}-v{version_str}.zip");
    let archive_path = export_dir.join(&archive_name);

    let file = fs::File::create(&archive_path).at(&archive_path)?;
    let mut zip = zip::ZipWriter::new(file);

    let mut file_count = 0;
    for entry in WalkDir::new(&mod_dir).min_depth(1).into_iter().flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }

        let rel = path
            .strip_prefix(&mod_dir)
            .map_err(|e| PailuneError::Invalid(e.to_string()))?;
        let rel_str = rel.to_string_lossy().replace('\\', "/");

        // Skip internal/temporary files
        if rel_str.starts_with(".pailune") || rel_str.ends_with(".tmp") {
            continue;
        }

        zip.start_file(&rel_str, SimpleFileOptions::default())?;
        let mut source = fs::File::open(path).at(path)?;
        std::io::copy(&mut source, &mut zip).at(path)?;
        file_count += 1;
    }

    zip.finish()?;

    let total_bytes = fs::metadata(&archive_path).map(|m| m.len()).unwrap_or(0);

    Ok(PackageResult {
        archive_path,
        file_count,
        total_bytes,
    })
}
