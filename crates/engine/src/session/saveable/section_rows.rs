//! **No file holds a section of more than [`MAX_ROWS_PER_SECTION`] rows**, and every save refuses it in words, so a drawing with one has no type it can be saved as. An edit that
//! would leave more rows past that than the drawing it started from had is refused, with nothing changed: nothing is written, and there is no undo step.
//!
//! Every command and every paste makes its edit in a copy of the drawing and passes here before the copy becomes the drawing (`Session::admit`), so a section that is written whole,
//! row by row or as a list of rows meets it. The rows are counted in that copy, whatever the drawing was read from. What the edit left as it was is passed over by the pointer it
//! shares, so the count costs what the edit copied and not the drawing.

use std::sync::Arc;

use diacraft_doc::{DocError, Document, MAX_ROWS_PER_SECTION, ShapeList, SharedVec, Sheet};

/// The rows past the most a section holds, in the sheets an edit changed: of the drawing before it and of the one after.
#[derive(Default)]
struct Past {
    before: u64,
    after: u64,
}

impl Past {
    fn sheet(&mut self, before: Option<&Arc<Sheet>>, after: Option<&Arc<Sheet>>) {
        if let (Some(before), Some(after)) = (before, after)
            && Arc::ptr_eq(before, after)
        {
            return;
        }
        self.before = self.before.saturating_add(before.map_or(0, |sheet| rows_past(sheet)));
        self.after = self.after.saturating_add(after.map_or(0, |sheet| rows_past(sheet)));
    }
}

/// The words of the refusal of the edit that made `next` of `before`, or `None` when it puts no more rows past the most a section holds than `before` had.
pub(crate) fn section_rows_refusal(before: &Document, next: &Document) -> Option<String> {
    let mut past = Past::default();
    past.sheet(Some(&before.sheet), Some(&next.sheet));
    // The shapes of every page and master, and of every group in them: a stack of lists, so that nothing recurses on the depth of a drawing.
    let mut shapes: Vec<(Option<&ShapeList>, Option<&ShapeList>)> = Vec::new();
    changed(Some(&before.styles), Some(&next.styles), |was, is| past.sheet(was.map(|s| &s.sheet), is.map(|s| &s.sheet)));
    changed(Some(&before.pages), Some(&next.pages), |was, is| {
        past.sheet(was.map(|p| &p.sheet), is.map(|p| &p.sheet));
        shapes.push((was.map(|p| &p.shapes), is.map(|p| &p.shapes)));
    });
    changed(Some(&before.masters), Some(&next.masters), |was, is| {
        past.sheet(was.map(|m| &m.sheet), is.map(|m| &m.sheet));
        shapes.push((was.map(|m| &m.shapes), is.map(|m| &m.shapes)));
    });
    while let Some((was, is)) = shapes.pop() {
        changed(was, is, |was, is| {
            past.sheet(was.map(|s| &s.sheet), is.map(|s| &s.sheet));
            let (was, is) = (was.map(|s| &s.children), is.map(|s| &s.children));
            if was.is_some_and(|c| !c.is_empty()) || is.is_some_and(|c| !c.is_empty()) {
                shapes.push((was, is));
            }
        });
    }
    (past.after > past.before).then(|| {
        let limit = DocError::Limit { what: "rows in a section", max: MAX_ROWS_PER_SECTION };
        format!("the edit was not made, because {limit}. Nothing was changed")
    })
}

/// How many rows the sections of `sheet` have past the most one holds.
fn rows_past(sheet: &Sheet) -> u64 {
    sheet
        .sections
        .iter()
        .map(|section| u64::try_from(section.rows.len().saturating_sub(MAX_ROWS_PER_SECTION)).unwrap_or(u64::MAX))
        .fold(0, u64::saturating_add)
}

/// Gives `each` the elements of the two lists that are not the same allocation in the same place: the one of `before` with the one of `after` at its place, and each element one list
/// has beyond the other alone. A chunk of the lists that is the very same allocation is passed over whole. Every other element is given once, so what `each` counts of the elements
/// of `after` and of `before` differs by what the edit changed, however they are paired.
fn changed<'a, T>(
    before: Option<&'a SharedVec<Arc<T>>>,
    after: Option<&'a SharedVec<Arc<T>>>,
    mut each: impl FnMut(Option<&'a Arc<T>>, Option<&'a Arc<T>>),
) {
    if before.zip(after).is_some_and(|(before, after)| before.is_same_list_as(after)) {
        return;
    }
    let before = before.map_or(&[][..], SharedVec::chunk_arcs);
    let after = after.map_or(&[][..], SharedVec::chunk_arcs);
    for at in 0..before.len().max(after.len()) {
        let (was, is) = (before.get(at), after.get(at));
        if let (Some(was), Some(is)) = (was, is)
            && Arc::ptr_eq(was, is)
        {
            continue;
        }
        let was = was.map_or(&[][..], |chunk| chunk.as_slice());
        let is = is.map_or(&[][..], |chunk| chunk.as_slice());
        for i in 0..was.len().max(is.len()) {
            let (was, is) = (was.get(i), is.get(i));
            if let (Some(was), Some(is)) = (was, is)
                && Arc::ptr_eq(was, is)
            {
                continue;
            }
            each(was, is);
        }
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/session/saveable/section_rows/tests.rs"]
mod tests;
