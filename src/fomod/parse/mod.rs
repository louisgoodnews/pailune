//! Reading `ModuleConfig.xml` (FOMOD schema 5.0, tolerant of older files).

mod conditions;
mod files;
mod options;
mod structure;
mod xml;

use conditions::condition;
use files::files;
use options::plugin;
pub use structure::parse;
use xml::attr;
use xml::child;
use xml::children;
use xml::ordered;
