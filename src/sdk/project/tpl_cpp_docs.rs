//! The config and documentation templates of a C++ ASI project.

/// The `config_ini` file of the asicpp project template.
pub(super) fn asicpp_config_ini(clean_name: &str) -> String {
    format!(
        r#"# {clean_name} Configuration
# Managed by Pailune Mod Manager

[General]
Enabled = 1
LogLevel = info

[Settings]
# Custom settings for C++ ASI plugin
Multiplier = 1.0
"#
    )
}

/// The `readme` file of the asicpp project template.
pub(super) fn asicpp_readme(
    clean_name: &str,
    version_str: &str,
    author_str: &str,
    desc_str: &str,
) -> String {
    format!(
        r#"# {clean_name}

**Version:** {version_str}  
**Author:** {author_str}  
**Type:** ASI Native Plugin (C++ MinGW)  

{desc_str}

## Building

Compile using MinGW cross-compiler:
```bash
make
```

The output library will be at `build/{clean_name}.asi`.
"#
    )
}

/// The `dev_doc` file of the asicpp project template.
pub(super) fn asicpp_dev_doc(clean_name: &str) -> String {
    format!(
        r#"# {clean_name} — Development Guide

## Architecture

Loaded via Ultimate ASI Loader into `BlackSpace64.exe`. Initialization executes on a detached worker thread to preserve Windows loader integrity.

## Utilities

`FindPattern` and `PatchMemory` are bundled in `src/main.cpp` for safe pattern scanning and in-memory function patching.
"#
    )
}
