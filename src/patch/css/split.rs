//! Splits CSS into rules and declarations, and normalises their whitespace.

use super::Rule;

/// Selector with whitespace collapsed, for comparisons.
pub(super) fn normalise(selector: &str) -> String {
    selector.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Splits text into top-level rules and the text between them.
pub(super) fn split(text: &str) -> (Vec<String>, Vec<Rule>) {
    let mut scan = Scan {
        gaps: vec![String::new()],
        rules: Vec::new(),
        depth: 0,
        start: 0,
        open: 0,
    };
    let mut i = 0;
    while i < text.len() {
        i = step(&mut scan, text, i);
    }
    scan.gaps
        .last_mut()
        .unwrap()
        .push_str(&text[scan.start.min(text.len())..]);
    (scan.gaps, scan.rules)
}

/// The state of [`split`]: the text between rules, the rules found, the brace depth, the start of
/// the current run of text, and the index of the open brace of the current rule.
struct Scan {
    gaps: Vec<String>,
    rules: Vec<Rule>,
    depth: usize,
    start: usize,
    open: usize,
}

/// Consumes the token at `i` and returns the index of the next one.
fn step(scan: &mut Scan, text: &str, i: usize) -> usize {
    let bytes = text.as_bytes();
    match bytes[i] {
        b'/' if bytes.get(i + 1) == Some(&b'*') => comment(scan, text, i),
        b'{' => {
            open_block(scan, text, i);
            i + 1
        }
        b'}' if scan.depth > 0 => {
            close_block(scan, text, i);
            i + 1
        }
        _ if scan.depth == 0 && scan.start == i && bytes[i].is_ascii_whitespace() => {
            scan.gaps.last_mut().unwrap().push(bytes[i] as char);
            scan.start = i + 1;
            i + 1
        }
        _ => i + 1,
    }
}

/// Skips the comment that starts at `i`, keeping it in the gap text when outside rules. Returns the
/// index after the comment.
fn comment(scan: &mut Scan, text: &str, i: usize) -> usize {
    let end = text[i + 2..]
        .find("*/")
        .map_or(text.len(), |e| i + 2 + e + 2);
    if scan.depth == 0 {
        scan.gaps.last_mut().unwrap().push_str(&text[i..end]);
        scan.start = end;
    }
    end
}

/// Handles a `{` at `i`: it opens a rule when no block is open.
fn open_block(scan: &mut Scan, text: &str, i: usize) {
    if scan.depth == 0 {
        let lead = leading_ws(&text[scan.start..i]);
        scan.gaps
            .last_mut()
            .unwrap()
            .push_str(&text[scan.start..scan.start + lead]);
        scan.open = i;
    }
    scan.depth += 1;
}

/// Handles a `}` at `i`: when the outermost block closes, the rule is recorded.
fn close_block(scan: &mut Scan, text: &str, i: usize) {
    scan.depth -= 1;
    if scan.depth == 0 {
        let prelude_start = scan.start + leading_ws(&text[scan.start..scan.open]);
        scan.rules.push(Rule {
            selector: normalise(&text[prelude_start..scan.open]),
            body: text[scan.open + 1..i].to_string(),
            raw: text[prelude_start..=i].to_string(),
        });
        scan.gaps.push(String::new());
        scan.start = i + 1;
    }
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
