//! Parses the vanilla table and checks it against the archives on disk, and
//! finds the vanilla files a build needs.

use super::types::{Vanilla, Wanted};
use crate::error::{IoContext, PailuneError, Result};
use crate::paz::{pamt, papgt};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

/// Extension of a virtual path (without the dot).
pub(super) fn extension(vpath: &str) -> String {
    vpath
        .rsplit_once('.')
        .map(|(_, e)| e.to_string())
        .unwrap_or_default()
}

/// Parses the vanilla table and checks it against the archives on disk:
/// every present group's index must match the checksum the table records.
/// Only then is it safe to base a rebuilt table on it.
pub fn load(game_dir: &Path, papgt_bytes: &[u8], wanted: &Wanted) -> Result<Vanilla> {
    let table = papgt::parse(papgt_bytes)?;
    let mut flags = HashMap::new();
    let mut located = HashMap::new();
    let mut counts: HashMap<(String, u16), usize> = HashMap::new();
    table.groups.iter().try_for_each(|group| {
        let path = game_dir.join(&group.name).join("0.pamt");
        let data = match (fs::read(&path), group.is_optional) {
            (Ok(data), _) => data,
            (Err(_), true) => return Ok(()),
            (Err(err), false) => return Err(err).at(&path),
        };
        let index = pamt::parse(&group.name, &data)?;
        if index.crc != group.pamt_crc {
            return Err(PailuneError::Invalid(format!(
                "the metadata backup does not match archive group {} — the game was probably \
                 updated; refresh the backup first",
                group.name
            )));
        }
        index.files.iter().for_each(|(vpath, record)| {
            *counts.entry((extension(vpath), record.flags)).or_default() += 1;
        });
        // First group in table order wins, like the game.
        index
            .files
            .iter()
            .filter(|(vpath, _)| wanted.paths.contains(*vpath))
            .for_each(|(vpath, record)| {
                flags.entry(vpath.clone()).or_insert(record.flags);
            });
        index
            .files
            .iter()
            .filter(|(vpath, _)| {
                wanted.paths.contains(*vpath)
                    || wanted
                        .names
                        .contains(vpath.rsplit('/').next().unwrap_or(vpath))
            })
            .for_each(|(vpath, record)| {
                located
                    .entry(vpath.clone())
                    .or_insert_with(|| (group.name.clone(), *record));
            });
        Ok(())
    })?;
    let by_extension = counts.into_iter().fold(
        HashMap::<String, (u16, usize)>::new(),
        |mut best, ((ext, f), n)| {
            let entry = best.entry(ext).or_insert((f, 0));
            if n > entry.1 {
                *entry = (f, n);
            }
            best
        },
    );
    Ok(Vanilla {
        papgt: table,
        located,
        flags,
        by_extension: by_extension.into_iter().map(|(e, (f, _))| (e, f)).collect(),
    })
}
