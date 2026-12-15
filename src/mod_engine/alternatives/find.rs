//! Finds the alternative mods for a given mod, using the summaries and the natural order.

use super::super::placement::{Placement, placement};
use super::Summary;
use super::natural_key;
use super::summary;
use std::collections::BTreeMap;
use std::path::Path;
use walkdir::WalkDir;

/// The alternative JSON files of a staged mod (paths relative to its root,
/// `/`-separated, in natural order) with their titles. Empty unless one
/// set of at least two files overlaps; with several such sets nothing is
/// offered (the choice would be ambiguous).
pub fn alternatives(mod_root: &Path) -> Vec<(String, String)> {
    let files: Vec<(String, Summary)> = WalkDir::new(mod_root)
        .sort_by_file_name()
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().is_file())
        .filter_map(|e| {
            let rel = e.path().strip_prefix(mod_root).ok()?.to_path_buf();
            (placement(&rel) == Placement::JsonPatch).then_some(())?;
            let key = rel.to_string_lossy().replace('\\', "/");
            summary(e.path()).map(|s| (key, s))
        })
        .collect();
    // Connected sets of files that share a changed place.
    let mut group: Vec<usize> = (0..files.len()).collect();
    fn root(group: &mut [usize], i: usize) -> usize {
        match group[i] == i {
            true => i,
            false => {
                let r = root(group, group[i]);
                group[i] = r;
                r
            }
        }
    }
    for a in 0..files.len() {
        let overlapping =
            (a + 1..files.len()).filter(|&b| !files[a].1.places.is_disjoint(&files[b].1.places));
        for b in overlapping {
            let (ra, rb) = (root(&mut group, a), root(&mut group, b));
            group[ra] = rb;
        }
    }
    let mut sets: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    (0..files.len()).for_each(|i| sets.entry(root(&mut group, i)).or_default().push(i));
    let mut overlapping = sets.into_values().filter(|s| s.len() > 1);
    let (Some(set), None) = (overlapping.next(), overlapping.next()) else {
        return Vec::new();
    };
    let mut found: Vec<(String, String)> = set
        .into_iter()
        .map(|i| (files[i].0.clone(), files[i].1.title.clone()))
        .collect();
    found.sort_by_key(|(path, _)| natural_key(path));
    found
}
