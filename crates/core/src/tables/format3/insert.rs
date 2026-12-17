//! Adds the records of a table's `new_record` intents, before its other intents are resolved.

use super::insert_patch::patched_payload;
use super::insert_spec::{Template, read_spec};
use super::resolve::layout_of;
use crate::formats::intent::Intent;
use crate::formats::table::{NewRecord, insert_record};
use crate::tables::{Record, records};

/// A table after its `new_record` intents: its header and body, how many records were added, and
/// the reason each refused intent failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Inserted {
    pub header: Option<Vec<u8>>,
    pub body: Vec<u8>,
    pub count: usize,
    pub failed: Vec<String>,
}

/// Adds the records of the `new_record` intents of one table, in order. Each record is a copy of
/// its template with its field sets applied, and it is appended after the last record. A refused
/// intent leaves the table as it was and is reported; the others still apply.
pub fn insert_records(
    table_file: &str,
    header: Option<Vec<u8>>,
    body: Vec<u8>,
    intents: &[Intent],
) -> Inserted {
    let start = Inserted {
        header,
        body,
        count: 0,
        failed: Vec::new(),
    };
    intents
        .iter()
        .filter(|i| i.op == "new_record")
        .fold(start, |mut out, i| {
            match insert_one(table_file, out.header.as_deref(), &out.body, i) {
                Ok((header, body)) => {
                    out.header = Some(header);
                    out.body = body;
                    out.count += 1;
                }
                Err(why) => out.failed.push(why),
            }
            out
        })
}

/// The header and body of a table after one `new_record` intent.
fn insert_one(
    table_file: &str,
    header: Option<&[u8]>,
    body: &[u8],
    i: &Intent,
) -> Result<(Vec<u8>, Vec<u8>), String> {
    let header = header.ok_or("new records need a data table")?;
    let spec = read_spec(i)?;
    let all = records(header, body).map_err(|e| e.to_string())?;
    let template = find_template(&all, &spec.template)?;
    let copy = body[template.payload..template.end].to_vec();
    let payload = match spec.patches.is_empty() {
        true => copy,
        false => patched_payload(
            layout_of(table_file, header, body),
            &spec.name,
            copy,
            &spec.patches,
        )
        .map_err(|why| format!("{}: {why}", spec.name))?,
    };
    insert_record(
        header,
        body,
        NewRecord {
            position: all.len(),
            key: spec.key,
            name: &spec.name,
            payload: &payload,
        },
    )
    .map_err(|why| format!("{}: {why}", spec.name))
}

/// The record a `new_record` intent copies. A key is matched first, then a name.
fn find_template<'a>(all: &'a [Record], template: &Template) -> Result<&'a Record, String> {
    let found = all.iter().find(|r| match template {
        Template::Key(key) => r.key == *key,
        Template::Name(name) => r.name == *name,
    });
    found.ok_or_else(|| match template {
        Template::Key(key) => format!("template record with key {key} not found"),
        Template::Name(name) => format!("template record {name:?} not found"),
    })
}
