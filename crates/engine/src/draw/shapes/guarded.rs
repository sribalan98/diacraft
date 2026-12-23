//! The shapes that a move leaves where they are because a `GUARD` protects the cells it would write, and the words of the answer that names them.

use std::collections::HashSet;

use diacraft_doc::{Cell, CellAddr, Document, SheetRef};

use super::moved_cells;
use crate::draw::callouts::Following;
use crate::draw::read::Reader;

/// The shapes of `follow` whose move a `GUARD` refuses, each with the first cell of its move that one protects: the cells `write_moves` would write.
pub(super) fn guarded_followers(doc: &Document, page: u32, follow: &Following) -> Vec<(u32, &'static str)> {
    let reader = Reader::new(doc);
    let mut out: Vec<(u32, &'static str)> = Vec::new();
    let mut looked: HashSet<u32> = HashSet::new();
    for ((id, at, d), lock) in follow.shapes.iter().zip(&follow.locks) {
        if *d == (0.0, 0.0) || !looked.insert(*id) {
            continue;
        }
        let sheet = SheetRef::Shape(at.clone());
        let guarded = |name: &str| {
            reader.resolver().resolve(&sheet, &CellAddr::direct(name)).is_some_and(|found| found.formula.cell.is_some_and(Cell::is_guarded))
        };
        let written = moved_cells(doc, page, &reader, *id, &sheet).into_iter().flat_map(|(x, y)| [(!lock.x).then_some(x), (!lock.y).then_some(y)]);
        if let Some(cell) = written.flatten().find(|name| guarded(name)) {
            out.push((*id, cell));
        }
    }
    out
}

/// The words of a move's answer for the followers it left: up to five named, each with its cell, and how many more. What was left and why come first, since the
/// window's status bar shows the start of a long note.
pub(crate) fn left_words(left: &[(u32, &'static str)]) -> Option<String> {
    const NAMED: usize = 5;
    match left {
        [] => None,
        [(id, cell)] => Some(format!(
            "shape {id} was left where it was: a GUARD protects its cell `{cell}`, which the move would write (it follows the shapes moved, as a member of a container or a callout)"
        )),
        _ => {
            let named: Vec<String> = left.iter().take(NAMED).map(|(id, cell)| format!("shape {id} (`{cell}`)")).collect();
            let more = left.len().saturating_sub(NAMED);
            let tail = if more > 0 { format!(", and {more} more") } else { String::new() };
            Some(format!(
                "{} shapes were left where they were: a GUARD protects a cell the move of each would write, {}{tail} (they follow the shapes moved, as members of a container or callouts)",
                left.len(),
                named.join(", ")
            ))
        }
    }
}
