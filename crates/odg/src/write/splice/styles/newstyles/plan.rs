//! What a save does about the document's style sheets: the ones it adds, the ones it takes out, the ones of the file whose cells it carries, and the names the file holds every style by (for the parents of shapes).

use crate::write::splice::styles::newstyles::NewStyle;
use std::collections::{HashMap, HashSet};

/// What a save does about the document's style sheets: the ones it adds, the ones it takes out, the ones of the file whose cells it carries, and the names the file holds
/// every style by (for the parents of shapes).
#[derive(Debug, Default)]
pub(crate) struct Plan {
    pub new: Vec<NewStyle>,
    /// The `style:name` of each style sheet of the file that the model no longer has: taken out of `office:styles`.
    pub gone: Vec<String>,
    /// The places of the style sheets of the file whose cells and sections changed, and which the document file carries.
    pub changed: Vec<u32>,
    /// The `style:name` of each style sheet of the model by its ID, made only when a shape's parent changes (it is the names a parent is written with).
    pub names: HashMap<u32, String>,
    /// The IDs of the style sheets the file holds as paragraph styles, the only ones a shape's paragraph style can name as its parent; made with `names`.
    pub paragraph: HashSet<u32>,
}

impl Plan {
    /// Whether the save does nothing about style sheets.
    pub(crate) fn is_empty(&self) -> bool {
        self.new.is_empty() && self.gone.is_empty() && self.changed.is_empty()
    }
}
