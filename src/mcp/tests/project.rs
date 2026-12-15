//! Tests for the mod project tools: spawning, exporting, building and reading the log.

use super::super::*;
use super::call;
use super::server;
use crate::mod_engine::tests::fixture;

/// The server spawns a mod project and exports it.
#[test]
fn mcp_spawns_and_exports_mod_project() {
    let fx = fixture();
    let mut server = server(&fx);
    let temp = tempfile::tempdir().unwrap();
    let projects_dir = temp.path().join("projects");
    let exports_dir = temp.path().join("exports");

    let spawn = call(
        &mut server,
        "spawn_mod_project",
        json!({
            "name": "McpStamina",
            "location": projects_dir.to_str().unwrap(),
            "mod_type": "json",
            "author": "McpAuthor",
            "version": "1.0",
            "description": "Infinite stamina via MCP"
        }),
    );
    assert_eq!(spawn["isError"], false, "{spawn}");
    assert!(
        projects_dir
            .join("McpStamina")
            .join("McpStamina.field.json")
            .is_file()
    );

    let export = call(
        &mut server,
        "export_mod_project",
        json!({
            "project_path": projects_dir.join("McpStamina").to_str().unwrap(),
            "output_path": exports_dir.to_str().unwrap(),
            "stage": true
        }),
    );
    assert_eq!(export["isError"], false, "{export}");
    assert!(exports_dir.join("McpStamina-v1.0.zip").is_file());
    assert!(
        server
            .paths
            .staging
            .join("McpStamina/McpStamina.field.json")
            .is_file()
    );
}

/// The server builds a plugin and reads its log.
#[test]
fn mcp_builds_and_reads_plugin_log() {
    let fx = fixture();
    let mut server = server(&fx);
    let temp = tempfile::tempdir().unwrap();
    let project_dir = temp.path().join("McpAsi");
    std::fs::create_dir_all(&project_dir).unwrap();
    std::fs::write(
        project_dir.join("modinfo.json"),
        r#"{"name": "McpAsi", "type": "asi"}"#,
    )
    .unwrap();
    std::fs::write(project_dir.join("config.ini"), "[Settings]\nSpeed=2.0\n").unwrap();
    let build_dir = project_dir.join("build");
    std::fs::create_dir_all(&build_dir).unwrap();
    std::fs::write(build_dir.join("McpAsi.asi"), b"MZ_MOCK_ASI").unwrap();
    std::fs::write(project_dir.join("Makefile"), "all:\n").unwrap();

    let staged = crate::sdk::stage_built_project(
        &project_dir,
        &build_dir.join("McpAsi.asi"),
        &server.paths.staging,
    )
    .unwrap();
    assert!(staged.join("bin64/McpAsi.asi").is_file());

    let bin64 = fx.config.game.dir.join("bin64");
    std::fs::create_dir_all(&bin64).unwrap();
    std::fs::write(bin64.join("McpAsi.log"), "Init\nHooked\nRunning\n").unwrap();

    let log_call = call(
        &mut server,
        "read_plugin_log",
        json!({
            "name": "McpAsi",
            "limit": 2
        }),
    );
    assert_eq!(log_call["isError"], false, "{log_call}");
    let lines = log_call["structuredContent"]["data"]["lines"]
        .as_array()
        .unwrap();
    assert_eq!(lines.len(), 2);
    assert_eq!(lines[0], "Hooked");
    assert_eq!(lines[1], "Running");
}
