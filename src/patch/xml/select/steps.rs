//! The steps of a selection path, and how each step is split from the path.

/// One XPath step: descendant axis, name test, predicates.
pub(super) struct Step {
    pub(super) descendant: bool,
    pub(super) name: String,
    pub(super) predicates: Vec<String>,
}

/// Splits a selection path into its steps.
pub(super) fn steps(path: &str) -> Vec<Step> {
    let mut out = Vec::new();
    let mut descendant = !path.starts_with('/');
    let mut rest = path.trim_start_matches('/');
    if path.starts_with("//") {
        descendant = true;
    }
    while !rest.is_empty() {
        let (part, next) = split_step(rest);
        let name_end = part.find('[').unwrap_or(part.len());
        let predicates = part[name_end..]
            .split(']')
            .filter_map(|p| p.trim().strip_prefix('[').map(str::to_string))
            .collect();
        out.push(Step {
            descendant,
            name: part[..name_end].trim().to_string(),
            predicates,
        });
        descendant = next.starts_with("//");
        rest = next.trim_start_matches('/');
    }
    out
}

/// Splits off the first step, ignoring `/` inside predicates.
fn split_step(path: &str) -> (&str, &str) {
    let mut depth = 0;
    for (i, c) in path.char_indices() {
        if c == '[' {
            depth += 1;
        } else if c == ']' {
            depth -= 1;
        } else if c == '/' && depth == 0 {
            return (&path[..i], &path[i..]);
        }
    }
    (path, "")
}
