//! A lenient XML reader that keeps byte positions, for editing the game's
//! files in place. Accepts what the game ships: fragments with several root
//! elements, a byte-order mark, comments, and the `</>` shorthand that
//! closes the innermost open element. Never re-serialises.

mod parse;
mod tags;
mod types;

pub use parse::parse;
pub use parse::parse_html;
use tags::VOID;
use tags::attributes;
use tags::close;
use tags::find;
use tags::tag_end;
pub use types::Attr;
pub use types::Element;
