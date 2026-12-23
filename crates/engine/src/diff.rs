//! Compare Drawings: the changes between **this** drawing and **another** one, as a list of
//! items a person or a program reads.
//!
//! **It changes nothing**: no undo step, no unsaved mark, and no file but the results file a caller asks for ([`crate::cmd`], `drawing.compare`).
//! `docs/commands/review.md`, "Compare Drawings", states the rules: what is paired, and nothing by guess; what counts
//! as a change, judged by value, a group's members in its own coordinates; and the walk charged against
//! `check::compare::budget`, with at most [`MOST_ITEMS`] items listed. Which drawing is older decides the words: `was`
//! is always the older drawing's value and `now` the newer one's, and a shape only in the newer drawing is added.

mod answer;
mod drawing;
mod item;
mod kind;
mod mark_style;
mod org;
mod request;
mod sheets;
mod show;
mod walk;
mod walk_part;

pub use answer::Answer;
pub use item::{Item, Mark, OtherAt, PageRef, ShapeFacts};
pub use kind::{ALL, GROUPS, Group, Kind, group_of};
pub use mark_style::MarkStyle;
pub use request::Request;

use std::cell::OnceCell;

use diacraft_doc::{Document, Resolver};
pub(crate) use walk_part::Walk;

use crate::check::cells::{ColourTable, FaceTable};

/// The most items an answer lists.
pub const MOST_ITEMS: usize = 10_000;

/// What one drawing of the two holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Counts {
    pub name: String,
    pub pages: usize,
    pub shapes: usize,
}

/// One drawing of the pair, with the lookups a walk of it keeps.
pub(crate) struct Side<'d> {
    pub(crate) doc: &'d Document,
    pub(crate) resolver: Resolver<'d>,
    pub(crate) faces: OnceCell<FaceTable<'d>>,
    pub(crate) colours: OnceCell<ColourTable<'d>>,
    /// The comments of the drawing by (page, shape), made when the first shape asks.
    pub(crate) comments: OnceCell<CommentIndex<'d>>,
    /// The reader that tells where a shape is on its page, made when the first item that has a mark asks.
    pub(crate) reader: OnceCell<crate::draw::Reader<'d>>,
}

/// The comments of a drawing by the page and the shape they are on (`None`: on the page itself).
pub(crate) type CommentIndex<'d> = std::collections::HashMap<(u32, Option<u32>), Vec<&'d std::sync::Arc<diacraft_doc::Comment>>>;

impl<'d> Side<'d> {
    fn new(doc: &'d Document) -> Side<'d> {
        Side {
            doc,
            resolver: Resolver::new(doc),
            faces: OnceCell::new(),
            colours: OnceCell::new(),
            comments: OnceCell::new(),
            reader: OnceCell::new(),
        }
    }
}

/// The count of pages and shapes a drawing holds, shapes down every group (a shape marked deleted is none).
fn count_of(doc: &Document, name: &str) -> Counts {
    let mut shapes = 0usize;
    let mut lists: Vec<&diacraft_doc::ShapeList> = doc.pages.iter().map(|page| &page.shapes).collect();
    // A bounded pass: a list is looked at once and a group's members are pushed, so the work is the number of shapes the drawing holds.
    let mut guard = 0usize;
    while let Some(list) = lists.pop() {
        guard = guard.saturating_add(list.len().saturating_add(1));
        if guard > 50_000_000 {
            break;
        }
        for shape in list.iter() {
            if !shape.del {
                shapes = shapes.saturating_add(1);
            }
            if !shape.children.is_empty() {
                lists.push(&shape.children);
            }
        }
    }
    Counts { name: name.to_owned(), pages: doc.pages.len(), shapes }
}

/// Compares **this** drawing with **other** (`names` are what the two are called, for the answer's head).
///
/// The answer lists what changed between the older and the newer of the two, which `request.this_is_newer` says: items are in the page order and shape order of this drawing, then the
/// shapes only the other holds, then the drawing's masters, styles, layers, properties, macro project and pictures. Never panics, and is held to the check's budget.
pub fn compare(this: &Document, other: &Document, names: (&str, &str), request: &Request) -> Answer {
    compare_within(this, other, names, request, crate::check::compare::budget(this, other))
}

/// [`compare`] held to `max` steps.
pub(crate) fn compare_within(this: &Document, other: &Document, names: (&str, &str), request: &Request, max: u64) -> Answer {
    let (old, new) = if request.this_is_newer { (other, this) } else { (this, other) };
    let walk = Walk::new(old, new, request, max);
    let stopped = if request.org { walk.run_org().is_err() } else { walk.run().is_err() };
    if stopped {
        walk.note("The drawings were too large to compare all through: what is listed is what was found before the comparison stopped.");
    }
    let out = walk.out.take();
    let mut notes = walk.notes.take();
    let cut = out.cut || stopped;
    if out.cut {
        notes.push(format!("Only the first {} items are listed; the counts hold every change that was found.", request.limit.clamp(1, MOST_ITEMS)));
    }
    Answer {
        this: count_of(this, names.0),
        other: count_of(other, names.1),
        this_is_newer: request.this_is_newer,
        same: out.total == 0 && !stopped,
        total: out.total,
        counts: out.counts.into_iter().collect(),
        items: out.items,
        cut,
        notes,
    }
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/engine/src/diff/tests.rs"]
mod tests;
