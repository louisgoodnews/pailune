//! The Cargo, config and documentation templates of an ASI project.

/// The `cargo_toml` file of the asi project template.
pub(super) fn asi_cargo_toml(
    clean_name: &str,
    version_str: &str,
    author_str: &str,
    desc_str: &str,
) -> String {
    format!(
        r#"[package]
name = "{clean_name}"
version = "{version_str}"
edition = "2021"
authors = ["{author_str}"]
description = "{desc_str}"

[lib]
crate-type = ["cdylib"]
name = "{clean_name}"

[dependencies]
windows-sys = {{ version = "0.59", features = [
    "Win32_Foundation",
    "Win32_System_SystemServices",
    "Win32_System_LibraryLoader",
    "Win32_System_Memory",
    "Win32_UI_WindowsAndMessaging",
    "Win32_System_Threading",
] }}

[profile.release]
opt-level = 3
lto = true
strip = true
panic = "abort"
"#
    )
}

/// The `config_ini` file of the asi project template.
pub(super) fn asi_config_ini(clean_name: &str) -> String {
    format!(
        r#"# {clean_name} Configuration
# Managed by Pailune Mod Manager

[General]
Enabled = 1
LogLevel = info

[Settings]
# Add custom plugin settings here
Multiplier = 1.0
"#
    )
}

/// The `readme` file of the asi project template.
pub(super) fn asi_readme(
    clean_name: &str,
    version_str: &str,
    author_str: &str,
    desc_str: &str,
) -> String {
    format!(
        r#"# {clean_name}

**Version:** {version_str}  
**Author:** {author_str}  
**Type:** ASI Native Plugin (Rust cdylib)  

{desc_str}

## Building

Build the 64-bit Windows DLL using the MinGW cross-compiler target:

```bash
cargo build --release --target x86_64-pc-windows-gnu
```

The compiled library will be at:
`target/x86_64-pc-windows-gnu/release/{clean_name}.dll`

## Deploying with Pailune

Use Pailune's built-in build runner or export tool:
```bash
pailune build-project .
```
"#
    )
}

/// The `dev_doc` file of the asi project template.
pub(super) fn asi_dev_doc(clean_name: &str) -> String {
    format!(
        r#"# {clean_name} — Development Guide

## Architecture

Crimson Desert loads ASI plugins via the proxy loader (`winmm.dll`). When the game launches:
1. `winmm.dll` initializes and scans `bin64/` for `.asi` binaries.
2. `DllMain` is called with `DLL_PROCESS_ATTACH`.
3. To prevent deadlocks in `DllMain`, all heavy initialization occurs in a spawned background thread.

## Pattern Scanning & Hooks

Use `find_pattern` to scan `BlackSpace64.exe` for instruction signatures, and `patch_memory` to write byte overrides or detour jumps safely.

## Debugging

Log output is written to `{clean_name}.log` in the game directory. Use Pailune's Log tab to view real-time events.
"#
    )
}
