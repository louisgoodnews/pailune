//! Guide window: the getting-started checklist and the "How do I…" topics.
//!
//! A normal window rather than a modal, so users can act while reading
//! (learning by doing, R-16). `window` lays out the window, and
//! `getting_started` and `topic_list` hold its two pages.

mod getting_started;
mod topic_list;
mod window;

pub use window::show;
