//! Tests for resolving an installer's choices into files.

use crate::fomod::parse::parse;

use super::super::resolve::default_selection;
use super::super::*;
use super::XML;
use super::dests;
use super::write_mod;
use std::fs;

/// Defaults, choices, flags and step visibility follow the installer's rules.
#[test]
fn defaults_choices_flags_and_visibility() {
    let dir = tempfile::tempdir().unwrap();
    write_mod(dir.path());
    let config = load(dir.path())
        .unwrap()
        .expect("installer found in any case");
    assert_eq!(
        (config.name.as_str(), config.steps.len()),
        ("Better Things", 2)
    );
    // Untouched: the recommended 4K, no patch, so the second step is hidden.
    assert_eq!(
        dests(&resolve(dir.path(), &config, None)),
        [
            "bin64/core.asi <- core/core.asi",
            "files/0012/a.dds <- tex/4k/a.dds"
        ]
    );
    // 2K + patch: the hidden step appears and defaults to its first option
    // (no `order` attribute, so ascending: "Mild" before "Strong").
    let picks = |items: &[(&str, &str, &str)]| Selection {
        picks: items
            .iter()
            .map(|(s, g, p)| (s.to_string(), g.to_string(), p.to_string()))
            .collect(),
        at: Vec::new(),
    };
    let chosen = picks(&[
        ("Textures", "Resolution", "2K"),
        ("Textures", "Extras", "Patch"),
    ]);
    assert_eq!(
        dests(&resolve(dir.path(), &config, Some(&chosen))),
        [
            "bin64/core.asi <- core/core.asi",
            "bin64/patch.asi <- extra/patch.asi",
            "bin64/patch.ini <- extra/mild.ini",
            "docs/patch.txt <- extra/readme_patch.txt",
            "files/0012/a.dds <- tex/2k/a.dds",
        ]
    );
    let strong = picks(&[
        ("Textures", "Resolution", "2K"),
        ("Textures", "Extras", "Patch"),
        ("Patch settings", "Mode", "Strong"),
    ]);
    let resolved = dests(&resolve(dir.path(), &config, Some(&strong)));
    assert!(resolved.contains(&"bin64/patch.ini <- extra/strong.ini".to_string()));
    // Choices survive the variant field round trip.
    assert_eq!(Selection::decode(Some(&strong.encode())), Some(strong));
    assert_eq!(Selection::decode(Some("Red")), None);
    assert_eq!(default_selection(&config).picks.len(), 1);
}

/// Paths that leave the mod or the game folder are ignored.
#[test]
fn paths_leaving_the_mod_or_game_folder_are_ignored() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("mod");
    fs::create_dir_all(root.join("fomod")).unwrap();
    fs::write(root.join("x.asi"), "x").unwrap();
    fs::write(dir.path().join("secret.txt"), "outside").unwrap();
    let xml = r#"<config><requiredInstallFiles>
        <file source="x.asi" destination="bin64\..\..\..\.config\autostart\x.desktop"/>
        <file source="..\secret.txt" destination="bin64\secret.txt"/>
        <folder source="..\.." destination="bin64"/>
        <file source="x.asi" destination="C:\Windows\x.asi"/>
        <file source="x.asi" destination="bin64\ok.asi"/>
    </requiredInstallFiles></config>"#;
    fs::write(root.join("fomod/ModuleConfig.xml"), xml).unwrap();
    let config = load(&root).unwrap().unwrap();
    let files: Vec<String> = resolve(&root, &config, None)
        .iter()
        .map(|(_, d)| d.display().to_string())
        .collect();
    assert_eq!(files, ["bin64/ok.asi"]);
}

/// Plugins that share a name are told apart, and deep conditions are bounded.
#[test]
fn plugins_sharing_a_name_are_told_apart_and_deep_conditions_are_bounded() {
    let twins = XML.replacen(r#"<plugin name="2K">"#, r#"<plugin name="4K">"#, 1);
    let config = parse(&twins).unwrap();
    let first = resolve::selection_of(&config, &[(0, 0, 0)]);
    let stored = Selection::decode(Some(&first.encode())).unwrap();
    let picks = resolve::walk(&config, Some(&stored)).picks;
    assert!(
        picks.contains(&(0, 0, 0)) && !picks.contains(&(0, 0, 1)),
        "{picks:?}"
    );

    let deep = format!(
        "{}<flagDependency flag=\"x\" value=\"y\"/>{}",
        "<dependencies>".repeat(5000),
        "</dependencies>".repeat(5000)
    );
    let hostile = XML.replacen(
        r#"<installStep name="Textures">"#,
        &format!(r#"<installStep name="Textures"><visible>{deep}</visible>"#),
        1,
    );
    // Parsing either refuses the document or bounds the nesting; neither crashes.
    if let Ok(config) = parse(&hostile) {
        assert!(!resolve::walk(&config, None).visible.is_empty());
    }
}
