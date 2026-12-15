//! Writes the README of a compiled mod from its details and notes.

/// The README text: the mod's details and a line for each action note.
pub(super) fn generate_readme(
    title: &str,
    author: &str,
    version: &str,
    description: &str,
    notes: &[String],
) -> String {
    let mut text = format!(
        "# {title}\n\n**Version:** {version}  \n**Author:** {author}  \n**Type:** Pailune Visual Mod\n\n## Description\n\n{description}\n\n## Applied Rules\n\n"
    );
    if notes.is_empty() {
        text.push_str("No active rules defined.\n");
    } else {
        for n in notes {
            text.push_str(&format!("- {n}\n"));
        }
    }
    text.push_str(
        "\n---\n*Created with [Pailune](https://github.com/louisgoodnews/pailune) Visual Mod Creator for Crimson Desert.*\n"
    );
    text
}
