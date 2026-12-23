//! The automatic styles the model writer has written under the names the file gave them.

use std::collections::HashSet;

use crate::write::markup::scan::{Fam, PartKind};

/// The automatic styles the model writer wrote **under the names the file gave them**, each with the part it is in. The styles of the file the model holds that are not among them are still
/// unwritten, and the note says so. Empty for a save into a file.
#[derive(Clone, Debug, Default)]
pub(crate) struct WrittenStyles {
    /// Those that paragraphs and runs name: `(part, is a text style, name)`.
    pub(crate) texts: HashSet<(PartKind, bool, String)>,
    /// The graphic styles whose kept attributes (the ones no cell reads) were written with the style.
    pub(crate) graphics: HashSet<(PartKind, String)>,
    /// Those written after every other style of the part because they repeat the name of one.
    pub(crate) repeats: Vec<(PartKind, Fam, String)>,
}
