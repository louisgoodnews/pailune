//! Tests that a graph title becomes a safe project folder name.

use crate::visual::project::project_folder_name;

/// Ordinary titles keep their letters, digits, spaces and dashes.
#[test]
fn plain_titles_are_kept() {
    assert_eq!(
        project_folder_name("Crate Coin Rewards"),
        "Crate Coin Rewards"
    );
    assert_eq!(project_folder_name("mod-2_v1"), "mod-2_v1");
    assert_eq!(project_folder_name("Mod v1.0"), "Mod v1.0");
}

/// Path separators and other punctuation cannot add folders.
#[test]
fn separators_and_punctuation_become_underscores() {
    assert_eq!(
        project_folder_name("Hunting & Animal/Yields"),
        "Hunting _ Animal_Yields"
    );
    assert_eq!(project_folder_name("..\\evil"), "_evil");
}

/// Dots and spaces at the ends are trimmed, so the name is never `.` or `..`.
#[test]
fn dots_and_spaces_at_the_ends_are_trimmed() {
    assert_eq!(project_folder_name(".."), "untitled");
    assert_eq!(project_folder_name("  name.  "), "name");
}

/// A title with nothing usable falls back to `untitled`.
#[test]
fn empty_title_falls_back_to_untitled() {
    assert_eq!(project_folder_name(""), "untitled");
    assert_eq!(project_folder_name("   "), "untitled");
}
