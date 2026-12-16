//! Works out the operations of a patch and applies them to a stylesheet.

use super::Mode;
use super::Op;
use super::Rule;
use super::declarations;
use super::normalise;
use super::split;

/// Reads the operations of a patch file.
fn operations(patch: &str, default: Mode) -> Vec<Op> {
    let (gaps, rules) = split(patch);
    let mut mode = default;
    let mut ops = Vec::new();
    gaps.iter()
        .zip(rules.iter().map(Some).chain(std::iter::once(None)))
        .for_each(|(gap, rule)| {
            gap.split("/*")
                .skip(1)
                .filter_map(|c| c.split("*/").next())
                .map(str::trim)
                .for_each(|directive| match directive.split_whitespace().next() {
                    Some("@merge") => mode = Mode::Merge,
                    Some("@replace") => mode = Mode::Replace,
                    Some("@add") => mode = Mode::Add,
                    Some("@remove") => {
                        let target = directive
                            .trim_start_matches("@remove")
                            .trim()
                            .trim_matches(['"', '\'']);
                        ops.push(Op::Remove(normalise(target)));
                    }
                    _ => {}
                });
            if let Some(rule) = rule {
                ops.push(Op::Rule(mode.clone(), rule.clone()));
            }
        });
    ops
}

/// The text of a rule once `mode` is applied to the existing rule: a replacement keeps only the new
/// text, any other mode merges the two.
fn rule_text(mode: Mode, existing: &Rule, rule: &Rule) -> String {
    match mode {
        Mode::Replace => rule.raw.clone(),
        _ => merged(existing, rule),
    }
}

/// A merged rule: the original's properties (overridden in place) plus new ones.
fn merged(base: &Rule, patch: &Rule) -> String {
    let changes = declarations(&patch.body);
    let mut decls = declarations(&base.body);
    changes
        .iter()
        .for_each(|(k, v)| match decls.iter_mut().find(|(bk, _)| bk == k) {
            Some(existing) => existing.1 = v.clone(),
            None => decls.push((k.clone(), v.clone())),
        });
    let body: Vec<String> = decls.iter().map(|(k, v)| format!("{k}: {v};")).collect();
    format!("{} {{ {} }}", base.selector, body.join(" "))
}

/// Applies a patch to a stylesheet. Merging is the default mode, which is
/// also all a `.css.merge` file does.
pub fn apply(base: &str, patch: &str) -> String {
    let default = Mode::Merge;
    let (gaps, mut rules) = split(base);
    let mut texts: Vec<Option<String>> = rules.iter().map(|r| Some(r.raw.clone())).collect();
    let mut appended: Vec<String> = Vec::new();
    operations(patch, default)
        .into_iter()
        .for_each(|op| match op {
            Op::Remove(selector) => rules
                .iter()
                .enumerate()
                .filter(|(_, r)| r.selector == selector)
                .for_each(|(i, _)| texts[i] = None),
            Op::Rule(Mode::Add, rule) => appended.push(rule.raw),
            Op::Rule(mode, rule) => match rules.iter().position(|r| r.selector == rule.selector) {
                Some(i) => {
                    let text = rule_text(mode, &rules[i], &rule);
                    rules[i].body = text[text.find('{').map_or(0, |b| b + 1)
                        ..text.rfind('}').unwrap_or(text.len())]
                        .to_string();
                    texts[i] = Some(text);
                }
                None => appended.push(rule.raw),
            },
        });
    let newline = if base.contains("\r\n") { "\r\n" } else { "\n" };
    let mut out: String = gaps
        .iter()
        .zip(texts.iter().map(Some).chain(std::iter::once(None)))
        .fold(String::new(), |mut out, (gap, text)| {
            out.push_str(gap);
            if let Some(Some(text)) = text {
                out.push_str(text);
            }
            out
        });
    appended.iter().for_each(|rule| {
        if !out.ends_with(newline) {
            out.push_str(newline);
        }
        out.push_str(rule);
        out.push_str(newline);
    });
    out
}
