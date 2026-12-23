//! The drawing in the form a file holds it: its pages in the order a file reads them, and a root style sheet at the head of its list.
//!
//! **A file read again always has a root**, the style sheet of the `ID` 0 at the first place (`read::styling::sheets`), and the writer numbers the style sheets of the drawing against it. A
//! drawing need not have one: a `.diacraft` file may hold no style sheet at all, or a list with no `ID` 0. The writer is given a copy with a root that states what the program assumes where
//! nothing says (`diacraft_doc::root_text`), so the file reads as the drawing looks, here and in another program. The save after it makes the same copy, so the root is no edit.

use std::sync::Arc;

use diacraft_doc::root_text::{Scope, complete};
use diacraft_doc::{Document, SharedVec, Style};

use super::structure::file_order;

/// The name of the root style sheet a drawing without one is written with: the one a new drawing's root has.
const ROOT_NAME: &str = "No Style";

/// The drawing as a file holds it, or `None` when it is in that form already: the pages in the order of [`file_order`], and the root style sheet first ([`rooted`]).
pub(in crate::write) fn file_form(doc: &Document) -> Option<Document> {
    let ordered = file_order(doc);
    rooted(ordered.as_ref().unwrap_or(doc)).or(ordered)
}

/// The drawing with the style sheet of the `ID` 0 at the first place, moved there or made ([`assumed_root`]), or `None` when it is there. A look at the `ID` of each style sheet, and a copy of the
/// list of pointers when it changes.
fn rooted(doc: &Document) -> Option<Document> {
    let at = doc.styles.iter().position(|style| style.id == 0);
    if at == Some(0) {
        return None;
    }
    let root = at.and_then(|at| doc.styles.get(at)).cloned().unwrap_or_else(|| Arc::new(assumed_root()));
    let rest = doc.styles.iter().enumerate().filter(|(place, _)| Some(*place) != at).map(|(_, style)| Arc::clone(style));
    let styles: Vec<Arc<Style>> = std::iter::once(root).chain(rest).collect();
    let mut model = doc.clone();
    model.styles = SharedVec::from_vec(styles);
    Some(model)
}

/// The root style sheet of the text cells the program assumes, each with the value it assumes, and of no other cell.
fn assumed_root() -> Style {
    let bare = Style { id: 0, name: Some(Arc::from(ROOT_NAME)), name_u: Some(Arc::from(ROOT_NAME)), ..Style::default() };
    complete(&bare, Scope::Whole).unwrap_or(bare)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/write/changes/file_form/tests.rs"]
mod tests;
