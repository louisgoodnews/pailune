use super::*;

#[test]
fn round_trips_and_fills_defaults() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.toml");
    let created = load_or_create(&path).unwrap();
    assert_eq!(created.nexus.domain, "crimsondesert");
    fs::write(&path, "[game]\napp_id = 7\n").unwrap();
    let partial = load_or_create(&path).unwrap();
    assert_eq!(partial.game.app_id, 7);
    assert_eq!(partial.nexus.domain, Config::default().nexus.domain);
    fs::write(&path, "[game\nbroken").unwrap();
    let (recovered, notice) = load_or_recover(&path);
    assert_eq!(recovered, Config::default());
    assert!(notice.is_some());
    assert_eq!(
        fs::read_to_string(path.with_extension("toml.invalid")).unwrap(),
        "[game\nbroken"
    );
}
