//! "How do I…" topics: short, task-oriented answers (minimalist
//! instruction, R-20), and the search over them.

mod support;
mod tasks;
#[cfg(test)]
pub(crate) mod tests;

use self::support::SUPPORT;
use self::tasks::TASKS;

/// One guide entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Topic {
    pub title: &'static str,
    /// Extra words people may search for.
    pub keywords: &'static str,
    /// Short paragraphs or steps.
    pub body: &'static [&'static str],
}

/// Whether every word of `query` appears in the topic (case-insensitive).
fn matches(topic: &Topic, words: &[String]) -> bool {
    let text = format!(
        "{} {} {}",
        topic.title,
        topic.keywords,
        topic.body.join(" ")
    )
    .to_lowercase();
    words.iter().all(|w| text.contains(w.as_str()))
}

/// Topics matching the search text; all topics for an empty query.
pub fn search(query: &str) -> Vec<&'static Topic> {
    let words: Vec<String> = query.split_whitespace().map(str::to_lowercase).collect();
    TASKS
        .iter()
        .chain(SUPPORT)
        .filter(|t| matches(t, &words))
        .collect()
}
