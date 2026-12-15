//! Field names and field paths: name comparison, and the segments of a dotted
//! path such as `items[*].name`.

/// `_maxStackCount`, `maxStackCount` and `max_stack_count` compare equal.
pub(super) fn same_name(a: &str, b: &str) -> bool {
    let norm = |s: &str| {
        s.chars()
            .filter(|c| *c != '_')
            .flat_map(char::to_lowercase)
            .collect::<String>()
    };
    norm(a) == norm(b)
}

/// Which elements of a list field a path segment selects.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Selector {
    None,
    Wildcard,
    Index(usize),
}

/// One dot-separated part of a field path, with the selector in its brackets.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Segment {
    pub(super) field_name: String,
    pub(super) selector: Selector,
}

/// The selector in the brackets of a segment: `*` is a wildcard, a number an index, anything else none.
fn selector_of(idx_str: &str) -> Selector {
    if idx_str == "*" {
        Selector::Wildcard
    } else if let Ok(idx) = idx_str.parse::<usize>() {
        Selector::Index(idx)
    } else {
        Selector::None
    }
}

/// Splits a field path such as `items[*].name` into its segments.
pub(super) fn parse_segments(path: &str) -> Vec<Segment> {
    path.split('.')
        .filter(|p| !p.is_empty())
        .map(|part| {
            if let Some(open) = part.find('[')
                && let Some(close) = part.find(']')
                && close > open
            {
                let name = &part[..open];
                let idx_str = &part[open + 1..close];
                let selector = selector_of(idx_str);
                Segment {
                    field_name: name.to_string(),
                    selector,
                }
            } else {
                Segment {
                    field_name: part.to_string(),
                    selector: Selector::None,
                }
            }
        })
        .collect()
}
