//! Writes the files of an ASI project: its Cargo files, plugin source, config, modinfo and docs.

use super::asi_cargo_toml;
use super::asi_config_ini;
use super::asi_dev_doc;
use super::asi_lib_rs;
use super::asi_readme;
use crate::error::IoContext;
use crate::error::Result;
use std::fs;
use std::path::Path;

/// Writes the files of an ASI project into its folder.
pub(super) fn scaffold_asi(
    project_dir: &Path,
    clean_name: &str,
    version_str: &str,
    author_str: &str,
    desc_str: &str,
    files_created: &mut Vec<String>,
) -> Result<()> {
    // 1. Cargo.toml
    let cargo_toml = asi_cargo_toml(clean_name, version_str, author_str, desc_str);
    let p = project_dir.join("Cargo.toml");
    fs::write(&p, cargo_toml).at(&p)?;
    files_created.push("Cargo.toml".into());

    // 2. .cargo/config.toml (Cross-compilation for Windows from Linux)
    let cargo_config_dir = project_dir.join(".cargo");
    fs::create_dir_all(&cargo_config_dir).at(&cargo_config_dir)?;
    let cargo_config = r#"[build]
target = "x86_64-pc-windows-gnu"

[target.x86_64-pc-windows-gnu]
rustflags = ["-C", "target-feature=+crt-static"]
"#;
    let p = cargo_config_dir.join("config.toml");
    fs::write(&p, cargo_config).at(&p)?;
    files_created.push(".cargo/config.toml".into());

    // 3. src/lib.rs
    let src_dir = project_dir.join("src");
    fs::create_dir_all(&src_dir).at(&src_dir)?;
    let lib_rs = asi_lib_rs(clean_name);
    let p = src_dir.join("lib.rs");
    fs::write(&p, lib_rs).at(&p)?;
    files_created.push("src/lib.rs".into());

    // 4. config.ini
    let config_ini = asi_config_ini(clean_name);
    let p = project_dir.join("config.ini");
    fs::write(&p, config_ini).at(&p)?;
    files_created.push("config.ini".into());

    // 5. modinfo.json
    let modinfo = serde_json::json!({
        "name": clean_name,
        "version": version_str,
        "author": author_str,
        "description": desc_str,
        "type": "asi"
    });
    let p = project_dir.join("modinfo.json");
    fs::write(&p, serde_json::to_string_pretty(&modinfo)?).at(&p)?;
    files_created.push("modinfo.json".into());

    // 6. README.md
    let readme = asi_readme(clean_name, version_str, author_str, desc_str);
    let p = project_dir.join("README.md");
    fs::write(&p, readme).at(&p)?;
    files_created.push("README.md".into());

    // 7. DEVELOPMENT.md
    let dev_doc = asi_dev_doc(clean_name);
    let p = project_dir.join("DEVELOPMENT.md");
    fs::write(&p, dev_doc).at(&p)?;
    files_created.push("DEVELOPMENT.md".into());
    Ok(())
}
