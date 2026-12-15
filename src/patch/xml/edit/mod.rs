//! Text edits on the original XML: splices by byte position, so untouched
//! parts stay byte for byte as the game shipped them.

mod apply;
mod text;
mod types;

pub use apply::edit;
pub use apply::splice;
pub use text::eol;
use text::escape;
use text::indent;
use text::line_start;
use text::whole_lines;
pub use types::Action;
pub use types::Edit;
