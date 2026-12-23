//! What a row of the model comes to as a style: the attributes of its properties element, the faces it names, and whether it is a list's.

use crate::write::paragraphs::runs::ListSpec;
use crate::write::paragraphs::runs::Part;
use crate::write::styling::stylemap::Op;

/// What a row of the model comes to as a style: the attributes of its properties element, the faces it names, and whether it is a list's.
#[derive(Debug, PartialEq)]
pub(crate) struct Props {
    /// Every cell the row holds, as a text that tells two rows with one set of cells from two with another (`name=value|unit;`, the names in order).
    pub key: String,
    /// The attributes, each on the properties element its `prop` says (1 paragraph, 2 text), a length as `Val::Length` (the page's unit) or text.
    pub ops: Vec<Op>,
    /// The faces a run names: the local name of the attribute (`font-name`, `font-name-asian`, `font-name-complex`) and the family the cell holds.
    pub faces: Vec<(&'static str, String)>,
    /// A paragraph row that makes a list item (its `Bullet` is not 0).
    pub bullet: bool,
    /// What the cells of the bullet say, for the list style of a list the writer makes; `Some` exactly when `bullet`.
    pub list: Option<ListSpec>,
    /// The same attributes and faces, in the groups of cells they come from, in the order of `ops` and `faces`: what a row that changed in some of its cells
    /// writes again, and what it leaves as the file has it (a value no cell maps is kept, and so is each value whose own cells are unchanged).
    pub parts: Vec<Part>,
}

impl Props {
    /// Whether the row writes any attribute or names any face: a row with nothing to write is no style at all.
    pub(crate) fn writes(&self) -> bool {
        !self.ops.is_empty() || !self.faces.is_empty()
    }

    /// What a row with no cell comes to: nothing to write (a paragraph or a run of the file whose style says nothing a cell reads).
    pub(crate) fn nothing() -> Props {
        Props { key: String::new(), ops: Vec::new(), faces: Vec::new(), bullet: false, list: None, parts: Vec::new() }
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/paragraphs/runs/props/tests.rs"]
mod tests;
