//! Splits CSS into rules and declarations, and normalises their whitespace.

use super::Rule;

/// Selector with whitespace collapsed, for comparisons.
pub(super) fn normalise(selector: &str) -> String {
    selector.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Splits text into top-level rules and the text between them.
pub(super) fn split(text: &str) -> (Vec<String>, Vec<Rule>) {
    let mut gaps = vec![String::new()];
    let mut rules = Vec::new();
    let (mut depth, mut start, mut open) = (0usize, 0usize, 0usize);
    let bytes = text.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'/' if bytes.get(i + 1) == Some(&b'*') => {
                let end = text[i + 2..]
                    .find("*/")
                    .map_or(bytes.len(), |e| i + 2 + e + 2);
                if depth == 0 {
                    gaps.last_mut().unwrap().push_str(&text[i..end]);
                    start = end;
                }
                i = end;
                continue;
            }
            b'{' => {
                if depth == 0 {
                    gaps.last_mut()
                        .unwrap()
                        .push_str(&text[start..start + leading_ws(&text[start..i])]);
                    open = i;
                }
                depth += 1;
            }
            b'}' if depth > 0 => {
                depth -= 1;
                if depth == 0 {
                    let prelude_start = start + leading_ws(&text[start..open]);
                    rules.push(Rule {
                        selector: normalise(&text[prelude_start..open]),
                        body: text[open + 1..i].to_string(),
                        raw: text[prelude_start..=i].to_string(),
                    });
                    gaps.push(String::new());
                    start = i + 1;
                }
            }
            _ if depth == 0 && start == i && bytes[i].is_ascii_whitespace() => {
                gaps.last_mut().unwrap().push(bytes[i] as char);
                start = i + 1;
            }
            _ => {}
        }
        i += 1;
    }
    gaps.last_mut()
        .unwrap()
        .push_str(&text[start.min(text.len())..]);
    (gaps, rules)
}

/// Bytes of leading whitespace (a BOM counts, so it stays outside selectors).
fn leading_ws(s: &str) -> usize {
    s.len()
        - s.trim_start_matches(|c: char| c.is_whitespace() || c == '\u{feff}')
            .len()
}

/// `name: value` declarations of a rule body, in order.
pub(super) fn declarations(body: &str) -> Vec<(String, String)> {
    body.split(';')
        .filter_map(|d| d.split_once(':'))
        .map(|(k, v)| (k.trim().to_string(), v.trim().to_string()))
        .filter(|(k, _)| !k.is_empty())
        .collect()
}
