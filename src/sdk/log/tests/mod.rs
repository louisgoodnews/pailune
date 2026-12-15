use super::*;

#[test]
fn reads_plugin_log_tail() {
    let tmp = tempfile::tempdir().unwrap();
    let bin64 = tmp.path().join("bin64");
    std::fs::create_dir_all(&bin64).unwrap();
    let log_path = bin64.join("my_mod.log");
    std::fs::write(&log_path, "Line 1\nLine 2\nLine 3\nLine 4\nLine 5\n").unwrap();

    let lines = read_plugin_log(tmp.path(), "my_mod", 3).unwrap();
    assert_eq!(lines, vec!["Line 3", "Line 4", "Line 5"]);

    let missing = read_plugin_log(tmp.path(), "non_existent", 10).unwrap();
    assert!(missing.is_empty());
}
