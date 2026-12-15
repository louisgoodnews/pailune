//! Summaries of a mod's JSON patches: the places they touch and the bytes they change.

use crate::patch::{Anchor, JsonMod};
use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::SystemTime;

/// One changed place: game file stem and record/offset/field.
type Place = (String, String);

/// What a JSON file reads as: its title and the places it changes.
#[derive(Clone)]
pub(super) struct Summary {
    pub(super) title: String,
    pub(super) places: BTreeSet<Place>,
}

/// The game file without folders and extension (`iteminfo`), so old and
/// new extensions and short or full paths compare equal.
fn stem(game_file: &str) -> String {
    let name = game_file.rsplit(['/', '\\']).next().unwrap_or(game_file);
    name.split('.').next().unwrap_or(name).to_lowercase()
}

/// Summarises one mod's JSON patches into the places they touch and the bytes they change.
fn summarize(json: &JsonMod) -> Summary {
    let places = json.patches.iter().flat_map(|p| {
        let file = stem(&p.game_file);
        let bytes = p.changes.iter().map(|c| match &c.anchor {
            Anchor::Offset(o) => format!("@{o}"),
            Anchor::Entry { name, rel_offset } => format!("{name}+{rel_offset}"),
        });
        let fields = p.fields.iter().map(|i| {
            let record = i
                .key
                .map_or(i.entry.clone().unwrap_or_default(), |k| k.to_string());
            let what = i.field.clone().or(i.old.clone()).unwrap_or_default();
            format!("{record}.{}", what.to_lowercase().replace('_', ""))
        });
        bytes.chain(fields).map(move |place| (file.clone(), place))
    });
    Summary {
        title: json.title.clone(),
        places: places.collect(),
    }
}

/// The summary of a JSON file, cached by path, size and modification time
/// (these files can be large and are looked at on every plan).
pub(super) fn summary(path: &Path) -> Option<Summary> {
    type Cache = HashMap<PathBuf, (u64, SystemTime, Option<Summary>)>;
    static CACHE: OnceLock<Mutex<Cache>> = OnceLock::new();
    let meta = std::fs::metadata(path).ok()?;
    let stamp = (meta.len(), meta.modified().ok()?);
    let mut cache = CACHE.get_or_init(Default::default).lock().ok()?;
    if let Some((len, time, cached)) = cache.get(path)
        && (*len, *time) == stamp
    {
        return cached.clone();
    }
    let parsed = std::fs::read_to_string(path)
        .ok()
        .and_then(|text| crate::patch::parse::parse(&text).ok())
        .map(|json| summarize(&json));
    cache.insert(path.to_path_buf(), (stamp.0, stamp.1, parsed.clone()));
    parsed
}
