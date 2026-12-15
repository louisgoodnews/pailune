//! Resolves the intents of a table file into changes, and the intents of a
//! patch into the patch's changes.

use super::change::change;
use super::matches::filter_by_matches;
use super::types::Intent;
use crate::patch::{Change, FilePatch};
use crate::tables::{records, verify};
use std::collections::HashMap;

/// Why Pailune cannot carry out an intent of a newer format revision yet.
fn unsupported(_i: &Intent) -> Option<String> {
    None
}

/// Resolves intents for a table into changes; failures are explained.
pub fn resolve(
    table_file: &str,
    header: &[u8],
    body: &[u8],
    intents: &[Intent],
) -> (Vec<Change>, Vec<String>) {
    let layout = match crate::tables::table(table_file) {
        None => Err(format!(
            "{table_file}: no verified layout for this table yet (raw old/new changes work)"
        )),
        Some(table) => verify(table, header, body)
            .map(|()| table)
            .map_err(|e| e.to_string()),
    };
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
    intents
        .iter()
        .fold((Vec::new(), Vec::new()), |(mut ok, mut failed), i| {
            if let Some(why) = unsupported(i) {
                failed.push(why);
                return (ok, failed);
            }
            let candidates: Vec<&crate::tables::Record> =
                match (i.key, i.entry.as_deref(), &i.matches) {
                    (Some(key), _, _) => by_key.get(&key).into_iter().flatten().copied().collect(),
                    (None, Some(name), _) => {
                        by_name.get(name).into_iter().flatten().copied().collect()
                    }
                    (None, None, Some(_)) => all.iter().collect(),
                    (None, None, None) => Vec::new(),
                };
            let mut found: Vec<&crate::tables::Record> = candidates
                .into_iter()
                .filter(|r| i.entry.as_deref().is_none_or(|e| r.name == e))
                .collect();
            if let Some(pattern) = &i.matches {
                match filter_by_matches(&layout, body, &found, pattern) {
                    Ok(filtered) => found = filtered,
                    Err(why) => {
                        failed.push(why);
                        return (ok, failed);
                    }
                }
            }
            if found.is_empty() {
                if let Some(m) = &i.matches {
                    failed.push(format!("no records matched the predicate {:?}", m));
                } else {
                    failed.push(format!("record {:?} / key {:?} not found", i.entry, i.key));
                }
                return (ok, failed);
            }
            if i.matches.is_some() {
                for r in found {
                    match change(&layout, body, r, i) {
                        Ok(cs) => ok.extend(cs),
                        Err(why) => failed.push(why),
                    }
                }
            } else {
                match found.as_slice() {
                    [one] => match change(&layout, body, one, i) {
                        Ok(cs) => ok.extend(cs),
                        Err(why) => failed.push(why),
                    },
                    _ => failed.push(format!(
                        "{:?}: {} records share this name; add its \"key\"",
                        i.entry.as_deref().unwrap_or_default(),
                        found.len()
                    )),
                }
            }
            (ok, failed)
        })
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
