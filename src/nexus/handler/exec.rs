//! The Exec line of a desktop entry: escaping, splitting and expanding its arguments.

/// Quotes one `Exec` argument per the Desktop Entry specification.
pub fn escape_exec_arg(arg: &str) -> String {
    let escaped: String = arg
        .chars()
        .map(|c| match c {
            '"' | '`' | '$' | '\\' => format!("\\{c}"),
            '%' => "%%".into(),
            c => c.to_string(),
        })
        .collect();
    format!("\"{escaped}\"")
}

/// Splits an `Exec` value into arguments (quotes and backslash escapes).
pub(super) fn split_exec(exec: &str) -> Vec<String> {
    let (mut args, current, _, _) = exec.chars().fold(
        (Vec::new(), None::<String>, false, false),
        |(mut args, current, quoted, escaped), c| match (quoted, escaped, c) {
            (_, true, c) => (
                args,
                Some(current.unwrap_or_default() + &c.to_string()),
                quoted,
                false,
            ),
            (true, false, '\\') => (args, current, true, true),
            (_, false, '"') => (args, Some(current.unwrap_or_default()), !quoted, false),
            (false, false, c) if c.is_whitespace() => {
                args.extend(current);
                (args, None, false, false)
            }
            (_, false, c) => (
                args,
                Some(current.unwrap_or_default() + &c.to_string()),
                quoted,
                false,
            ),
        },
    );
    args.extend(current);
    args
}

/// Expands field codes: `%u %U %f %F` become the URL, others are dropped.
pub(super) fn expand_exec(args: Vec<String>, url: &str) -> Vec<String> {
    args.into_iter()
        .filter_map(|arg| match arg.as_str() {
            "%u" | "%U" | "%f" | "%F" => Some(url.to_string()),
            "%i" | "%c" | "%k" => None,
            _ => Some(arg.replace("%%", "%")),
        })
        .collect()
}
