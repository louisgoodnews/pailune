//! Resolves the intents of a table file into changes, and the intents of a
//! patch into the patch's changes.

use super::change::change;
use super::matches::filter_by_matches;
use crate::formats::change::{Change, FilePatch};
use crate::formats::intent::Intent;
use crate::tables::{records, verify};
use std::collections::HashMap;

/// Why Pailune cannot carry out an intent of a newer format revision yet.
fn unsupported(_i: &Intent) -> Option<String> {
    None
}

/// The changes that one intent makes, and the reasons it fails.
fn resolve_one(
    layout: &std::result::Result<&crate::tables::Table, String>,
    body: &[u8],
    all: &[crate::tables::Record],
    by_key: &HashMap<u64, Vec<&crate::tables::Record>>,
    by_name: &HashMap<&str, Vec<&crate::tables::Record>>,
    i: &Intent,
) -> (Vec<Change>, Vec<String>) {
    if let Some(why) = unsupported(i) {
        return (Vec::new(), vec![why]);
    }
    let candidates: Vec<&crate::tables::Record> = match (i.key, i.entry.as_deref(), &i.matches) {
        (Some(key), _, _) => by_key.get(&key).into_iter().flatten().copied().collect(),
        (None, Some(name), _) => by_name.get(name).into_iter().flatten().copied().collect(),
        (None, None, Some(_)) => all.iter().collect(),
        (None, None, None) => Vec::new(),
    };
    let mut found: Vec<&crate::tables::Record> = candidates
        .into_iter()
        .filter(|r| i.entry.as_deref().is_none_or(|e| r.name == e))
        .collect();
    if let Some(pattern) = &i.matches {
        match filter_by_matches(layout, body, &found, pattern) {
            Ok(filtered) => found = filtered,
            Err(why) => return (Vec::new(), vec![why]),
        }
    }
    if found.is_empty() {
        let why = match &i.matches {
            Some(m) => format!("no records matched the predicate {:?}", m),
            None => format!("record {:?} / key {:?} not found", i.entry, i.key),
        };
        return (Vec::new(), vec![why]);
    }
    let outcomes: Vec<Result<Vec<Change>, String>> = match (i.matches.is_some(), found.as_slice()) {
        (true, _) => found.iter().map(|r| change(layout, body, r, i)).collect(),
        (false, [one]) => vec![change(layout, body, one, i)],
        (false, _) => {
            return (
                Vec::new(),
                vec![format!(
                    "{:?}: {} records share this name; add its \"key\"",
                    i.entry.as_deref().unwrap_or_default(),
                    found.len()
                )],
            );
        }
    };
    let (mut changes, mut reasons) = (Vec::new(), Vec::new());
    for outcome in outcomes {
        match outcome {
            Ok(cs) => changes.extend(cs),
            Err(why) => reasons.push(why),
        }
    }
    (changes, reasons)
}

/// The verified layout of a table, or why there is none for this build.
pub(super) fn layout_of(
    table_file: &str,
    header: &[u8],
    body: &[u8],
) -> std::result::Result<&'static crate::tables::Table, String> {
    match crate::tables::table(table_file) {
        None => Err(format!(
            "{table_file}: no verified layout for this table yet (raw old/new changes work)"
        )),
        Some(table) => verify(table, header, body)
            .map(|()| table)
            .map_err(|e| e.to_string()),
    }
}

/// Resolves intents for a table into changes; failures are explained. `new_record` intents are
/// skipped here: [`insert_records`](super::insert_records) adds those records first.
pub fn resolve(
    table_file: &str,
    header: &[u8],
    body: &[u8],
    intents: &[Intent],
) -> (Vec<Change>, Vec<String>) {
    let layout = layout_of(table_file, header, body);
    let all = match records(header, body) {
        Ok(all) => all,
        Err(err) => return (Vec::new(), vec![err.to_string()]),
    };
    // Records by key and by name: mods like Fat Stacks carry thousands of
    // intents against thousands of records.
    let mut by_key: HashMap<u64, Vec<&crate::tables::Record>> = HashMap::new();
    let mut by_name: HashMap<&str, Vec<&crate::tables::Record>> = HashMap::new();
    all.iter().for_each(|r| {
        by_key.entry(r.key).or_default().push(r);
        by_name.entry(r.name.as_str()).or_default().push(r);
    });
    intents.iter().filter(|i| i.op != "new_record").fold(
        (Vec::new(), Vec::new()),
        |(mut ok, mut failed), i| {
            let (changes, reasons) = resolve_one(&layout, body, &all, &by_key, &by_name, i);
            ok.extend(changes);
            failed.extend(reasons);
            (ok, failed)
        },
    )
}

/// Resolves format-3 intents into byte changes against the current table.
pub fn with_fields(
    p: &FilePatch,
    vpath: &str,
    header: Option<&[u8]>,
    data: &[u8],
) -> (FilePatch, Vec<String>) {
    if p.fields.is_empty() {
        return (p.clone(), Vec::new());
    }
    let Some(header) = header else {
        return (p.clone(), vec!["field changes need a data table".into()]);
    };
    let (changes, failed) = resolve(vpath, header, data, &p.fields);
    let mut patch = p.clone();
    patch.changes.extend(changes);
    (patch, failed)
}
