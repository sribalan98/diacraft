//! What waits for the last page: the pages of a file are read one at a time, so a link to a page that comes later has no name to give, and the count of pages a
//! `%pagecount%` field shows is not known until the last page is. Each of them is written with a stand-in, put in a list with the shape it is in, and made right when the file is read.
//!
//! * **A page link** is the `SubAddress` of the shape's `Hyperlink` row: a reference to the page that has the id the link names. A link to an id that no page has loses its row, and
//!   is counted with the links that were refused (`drawio_link_dropped`). A link to a page already read is made at once and is never in the list.
//! * **A page count** is the text of the `fld` of a `PAGECOUNT()` field and the value its `Field` row caches.
//!
//! **The work is one walk of each page that waits for something**, in the order the fixups were made: the shapes of the page are walked once, by an explicit stack, each charged as a
//! cell of the model, to find the path of each shape a fixup names; then each shape is changed once, by its path, with all that waits in it, so that a shape that holds a thousand page
//! counts has its text walked once. Nothing recurses, and a path is made of the places of the walk, never of a number the file gave.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, MAX_SHAPE_DEPTH, Page, Shape, ShapeList, TextPart, Value};

use crate::error::DrawioError;
use crate::model::contents;
use crate::report::{Reading, Unit};

/// What a shape is waiting for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::model) enum What {
    /// The `SubAddress` of its `Hyperlink` row: a reference to the page that has this id.
    Link(Box<str>),
    /// The page count that its field of this `IX` shows.
    PageCount(u32),
    /// The reader already counted this label as too long before its page counts were known.
    LabelCutReported,
}

/// A shape of a page, and what it waits for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::model) struct Fixup {
    /// The `id` of the page in the drawing.
    pub(in crate::model) page: u32,
    /// The `ID` of the shape on that page.
    pub(in crate::model) shape: u32,
    pub(in crate::model) what: What,
}

/// What a fixup in the list holds, in bytes: the record, and the id of a link's page.
pub(in crate::model) fn bytes(what: &What) -> usize {
    let held = match what {
        What::Link(id) => id.len(),
        What::PageCount(_) | What::LabelCutReported => 0,
    };
    std::mem::size_of::<Fixup>().saturating_add(held)
}

/// The `ID` and the path (the places in the lists from the page's down) of each shape of `page` that `wanted` takes, by one walk in the order of the page, each shape charged as a
/// cell of the model. The walk stops after `most` of them. Nothing recurses, and no list past the model's depth is entered.
pub(in crate::model) fn paths(
    page: &Page,
    reading: &mut Reading<'_>,
    most: usize,
    mut wanted: impl FnMut(&Shape) -> bool,
) -> Result<Vec<(u32, Vec<usize>)>, DrawioError> {
    let mut found = Vec::new();
    let mut frames: Vec<(&ShapeList, usize)> = vec![(&page.shapes, 0)];
    while let Some(&(list, next)) = frames.last() {
        let Some(shape) = list.get(next) else {
            frames.pop();
            continue;
        };
        if let Some(top) = frames.last_mut() {
            top.1 = next.saturating_add(1);
        }
        reading.charge(Unit::ModelCells, 1)?;
        if wanted(shape) {
            found.push((shape.id, frames.iter().map(|(_, n)| n.saturating_sub(1)).collect()));
            if found.len() >= most {
                break;
            }
        }
        if !shape.children.is_empty() && frames.len() <= MAX_SHAPE_DEPTH {
            frames.push((&shape.children, 0));
        }
    }
    Ok(found)
}

/// The shape of `page` at the places `path`, to change: each step made unique where it is shared.
pub(in crate::model) fn shape_at<'a>(page: &'a mut Page, path: &[usize]) -> Option<&'a mut Shape> {
    let (first, rest) = path.split_first()?;
    let mut shape = Arc::make_mut(page.shapes.get_mut(*first)?);
    for step in rest {
        shape = Arc::make_mut(shape.children.get_mut(*step)?);
    }
    Some(shape)
}

/// Gives the `Hyperlink` row of the shape the `SubAddress` cell of its page, or takes the row away: `true` when the link was kept.
fn set_link(shape: &mut Shape, sub_address: Option<&Cell>) -> bool {
    let sheet = Arc::make_mut(&mut shape.sheet);
    let Some(at) = sheet.sections.iter().position(|s| s.name.as_str() == "Hyperlink" && s.ix.is_none()) else { return true };
    let Some(sub_address) = sub_address else {
        sheet.sections.remove(at);
        return false;
    };
    if let Some(section) = sheet.sections.get_mut(at)
        && let Some(row) = Arc::make_mut(section).rows.first_mut()
    {
        Arc::make_mut(row).cells.put("SubAddress", sub_address.clone());
    }
    true
}

/// Gives the fields of the shape that read the page count its text and its value: `ixs` are the `IX` of the fields, in a set (a field is looked for once, and not in a list that is walked for each
/// part: a thousand fields in a text of a thousand are a million looks). One pass over the parts, one over the rows. Returns whether the final display was cut.
fn set_count(shape: &mut Shape, ixs: &HashSet<u32>, count: usize, reading: &mut Reading<'_>) -> Result<bool, DrawioError> {
    let shown: Arc<str> = Arc::from(count.to_string());
    let mut cut = false;
    if let Some(parts) = shape.text.as_mut() {
        let parts = &mut Arc::make_mut(parts).parts;
        reading.charge(Unit::ModelItems, u64::try_from(parts.len()).unwrap_or(u64::MAX))?;
        for part in parts.iter_mut() {
            if let TextPart::Fld { ix, text } = part
                && ixs.contains(ix)
            {
                *text = Arc::clone(&shown);
            }
        }
        cut = cut_label(parts, reading)?;
    }
    let sheet = Arc::make_mut(&mut shape.sheet);
    for section in sheet.sections.iter_mut().filter(|s| s.name.as_str() == "Field") {
        let rows = &mut Arc::make_mut(section).rows;
        reading.charge(Unit::ModelItems, u64::try_from(rows.len()).unwrap_or(u64::MAX))?;
        for row in rows.iter_mut() {
            if row.ix.is_some_and(|ix| ixs.contains(&ix))
                && let Some(cell) = Arc::make_mut(row).cells.get_mut(&CellName::new("Value"))
            {
                cell.value = Some(Value::number9(f64::from(u32::try_from(count).unwrap_or(u32::MAX))));
            }
        }
    }
    Ok(cut)
}

/// Cuts a label whose fields a late value made longer to the read's cap of a label, and says whether it cut any of it.
pub(in crate::model) fn cut_label(parts: &mut [TextPart], reading: &mut Reading<'_>) -> Result<bool, DrawioError> {
    let mut room = reading.limits.max_label_bytes;
    let mut cut = false;
    for part in parts {
        let (TextPart::Fld { text, .. } | TextPart::Chars(text)) = part else { continue };
        let kept = contents::lookup::cut(text, room);
        room -= kept.len();
        if kept.len() < text.len() {
            reading.charge(Unit::LabelSteps, u64::try_from(kept.len()).unwrap_or(u64::MAX))?;
            *text = Arc::from(kept);
            cut = true;
        }
    }
    Ok(cut)
}

/// Makes right what the shapes of one page wait for.
fn page(
    doc: &mut Document,
    at: usize,
    group: &[Fixup],
    (names, count): (&HashMap<String, Arc<str>>, usize),
    refs: &mut HashMap<Arc<str>, Cell>,
    reading: &mut Reading<'_>,
) -> Result<(), DrawioError> {
    // The fixups of each shape, by place in the group: the ids a link names are not copied again.
    let mut wanted: HashMap<u32, Vec<usize>> = HashMap::new();
    reading.charge(Unit::ModelItems, u64::try_from(group.len()).unwrap_or(u64::MAX))?;
    for (k, fixup) in group.iter().enumerate() {
        wanted.entry(fixup.shape).or_default().push(k);
    }
    let Some(here) = doc.pages.get(at) else { return Ok(()) };
    let page_name = here.name.to_string();
    // The `ID`s not found yet: a shape is looked for in a set, once, and not in the list of what was found (a list that is walked for each shape found is the square of them).
    let mut left: HashSet<u32> = wanted.keys().copied().collect();
    let found = paths(here, reading, left.len(), |shape| left.remove(&shape.id))?;
    for (id, path) in found {
        let Some(places) = wanted.get(&id) else { continue };
        reading.charge(Unit::ModelItems, u64::try_from(places.len()).unwrap_or(u64::MAX))?;
        let Some(shape) = doc.pages.get_mut(at).and_then(|page| shape_at(Arc::make_mut(page), &path)) else { continue };
        let mut counts = HashSet::new();
        let mut cut_reported = false;
        for fixup in places.iter().filter_map(|k| group.get(*k)) {
            match &fixup.what {
                What::PageCount(ix) => {
                    counts.insert(*ix);
                }
                What::LabelCutReported => cut_reported = true,
                What::Link(target) => {
                    let sub_address =
                        names.get(&**target).map(|name| refs.entry(Arc::clone(name)).or_insert_with(|| contents::data::page_ref_cell(name)).clone());
                    if !set_link(shape, sub_address.as_ref()) {
                        reading.note_lazy(contents::data::warn::LINK_DROPPED, || crate::report::page_case(&page_name, &id.to_string()));
                    }
                }
            }
        }
        if !counts.is_empty() && set_count(shape, &counts, count, reading)? && !cut_reported {
            reading.note_lazy(crate::html::warn::LABEL_TOO_LONG, || crate::report::page_case(&page_name, &id.to_string()));
        }
    }
    Ok(())
}

/// Makes right what the shapes wait for, now that every page is in `doc`: `names` are the pages by the id the file gave them.
///
/// # Errors
/// The work of a walk is past the read's budget.
pub(in crate::model) fn apply(
    doc: &mut Document,
    list: &[Fixup],
    names: &HashMap<String, Arc<str>>,
    reading: &mut Reading<'_>,
) -> Result<(), DrawioError> {
    let count = doc.pages.len();
    let mut refs: HashMap<Arc<str>, Cell> = HashMap::new();
    let mut start = 0;
    while let Some(first) = list.get(start) {
        let len = list.get(start..).map_or(0, |rest| rest.iter().take_while(|f| f.page == first.page).count()).max(1);
        let end = start.saturating_add(len).min(list.len());
        if let (Some(at), Some(group)) = (doc.pages.iter().position(|p| p.id == first.page), list.get(start..end)) {
            page(doc, at, group, (names, count), &mut refs, reading)?;
        }
        start = end;
    }
    Ok(())
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/mxfile/src/model/passes/fixups/tests.rs"]
mod tests;
