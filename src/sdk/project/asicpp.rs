//! Writes the files of a C++ ASI project: its makefile, source, config, modinfo and docs.

use super::asicpp_config_ini;
use super::asicpp_cpp_code;
use super::asicpp_dev_doc;
use super::asicpp_makefile;
use super::asicpp_readme;
use crate::error::IoContext;
use crate::error::Result;
use std::fs;
use std::path::Path;

/// Writes the files of a C++ ASI project into its folder.
pub(super) fn scaffold_asicpp(
    project_dir: &Path,
    clean_name: &str,
    version_str: &str,
    author_str: &str,
    desc_str: &str,
    files_created: &mut Vec<String>,
) -> Result<()> {
    // 1. Makefile
    let makefile = asicpp_makefile(clean_name);
    let p = project_dir.join("Makefile");
    fs::write(&p, makefile).at(&p)?;
    files_created.push("Makefile".into());

    // 2. src/main.cpp
    let src_dir = project_dir.join("src");
    fs::create_dir_all(&src_dir).at(&src_dir)?;
    let cpp_code = asicpp_cpp_code(clean_name);
    let p = src_dir.join("main.cpp");
    fs::write(&p, cpp_code).at(&p)?;
    files_created.push("src/main.cpp".into());

    // 3. config.ini
    let config_ini = asicpp_config_ini(clean_name);
    let p = project_dir.join("config.ini");
    fs::write(&p, config_ini).at(&p)?;
    files_created.push("config.ini".into());

    // 4. modinfo.json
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

    // 5. README.md
    let readme = asicpp_readme(clean_name, version_str, author_str, desc_str);
    let p = project_dir.join("README.md");
    fs::write(&p, readme).at(&p)?;
    files_created.push("README.md".into());

    // 6. DEVELOPMENT.md
    let dev_doc = asicpp_dev_doc(clean_name);
    let p = project_dir.join("DEVELOPMENT.md");
    fs::write(&p, dev_doc).at(&p)?;
    files_created.push("DEVELOPMENT.md".into());
    Ok(())
}
