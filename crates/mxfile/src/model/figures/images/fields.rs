//! What the fields of a draw.io file's pages show of the page, once the last page is read and the background pages are known: their number, their name
//! and the count of pages.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{Document, Shape, TextPart, Value};

use crate::error::DrawioError;
use crate::model::passes::cost::{self, Tally};
use crate::model::passes::fixups;
use crate::report::{Reading, Unit, page_case};

/// What the fields of one page are given.
#[derive(Clone, Copy)]
struct Seen<'a> {
    /// The page's own number: 0 for a background page.
    number: usize,
    count: usize,
    /// The number and the name of the first page that shows a background page's content, which is what its fields show.
    user: Option<&'a (usize, Arc<str>)>,
}

/// A page that became a background page is neither numbered nor counted, so the fields written when the page was read are given what the evaluator gives: their text
/// and their cached value. On a background page the text of `PAGENUMBER()` and `PAGENAME()` is what the first page that uses it, directly or through other backgrounds, would
/// show; `next` names the background of each page. One walk of the shapes, then one change of each shape that holds such a field.
pub(super) fn show(doc: &mut Document, next: &HashMap<u32, u32>, tally: &mut Tally, reading: &mut Reading<'_>) -> Result<(), DrawioError> {
    let users = users(doc, next, reading)?;
    let count = doc.pages.iter().filter(|p| !p.background).count();
    let mut place = 0usize;
    for at in 0..doc.pages.len() {
        let Some(page) = doc.pages.get(at) else { break };
        let number = if page.background {
            0
        } else {
            place = place.saturating_add(1);
            place
        };
        let seen = Seen { number, count, user: users.get(&page.id) };
        let page_name = page.name.to_string();
        let found = fixups::paths(page, reading, usize::MAX, |shape| shape.sheet.sections.iter().any(|s| s.name.as_str() == "Field"))?;
        for (_, path) in found {
            let Some(shape) = doc.pages.get_mut(at).and_then(|page| fixups::shape_at(Arc::make_mut(page), &path)) else { continue };
            if set(shape, seen, tally, reading)? {
                reading.note_lazy(crate::html::warn::LABEL_TOO_LONG, || page_case(&page_name, &shape.id.to_string()));
            }
        }
    }
    Ok(())
}

/// The number and the name of the first page that uses each background page. A walk stops at a background already named, whose own backgrounds are named with it.
fn users(doc: &Document, next: &HashMap<u32, u32>, reading: &mut Reading<'_>) -> Result<HashMap<u32, (usize, Arc<str>)>, DrawioError> {
    let mut users = HashMap::new();
    let mut place = 0usize;
    for page in doc.pages.iter().filter(|p| !p.background) {
        place = place.saturating_add(1);
        // One copy of the name, which every field that shows it shares.
        let name: Arc<str> = Arc::from(&*page.name);
        let mut at = page.id;
        while let Some(&back) = next.get(&at) {
            if users.contains_key(&back) {
                break;
            }
            reading.charge(Unit::ModelCells, 1)?;
            users.insert(back, (place, Arc::clone(&name)));
            at = back;
        }
    }
    Ok(users)
}

/// Gives the `PAGENUMBER()`, `PAGENAME()` and `PAGECOUNT()` fields of a shape what `seen` says, and says whether the label no longer fits its cap and was cut. A longer text is paid
/// for before it is put in.
fn set(shape: &mut Shape, seen: Seen<'_>, tally: &mut Tally, reading: &mut Reading<'_>) -> Result<bool, DrawioError> {
    let mut shown: HashMap<u32, Arc<str>> = HashMap::new();
    let sheet = Arc::make_mut(&mut shape.sheet);
    for section in sheet.sections.iter_mut().filter(|s| s.name.as_str() == "Field") {
        let rows = &mut Arc::make_mut(section).rows;
        reading.charge(Unit::ModelItems, u64::try_from(rows.len()).unwrap_or(u64::MAX))?;
        for row in rows.iter_mut() {
            let Some(ix) = row.ix else { continue };
            // The cached value stays the page's own, and a name field's is left as it was read.
            let (value, text) = match row.cells.get("Value").and_then(|c| c.formula.text()) {
                Some("PAGENUMBER()") => (seen.number, Arc::from(seen.user.map_or(seen.number, |user| user.0).to_string())),
                Some("PAGECOUNT()") => (seen.count, Arc::from(seen.count.to_string())),
                Some("PAGENAME()") => {
                    if let Some((_, name)) = seen.user {
                        shown.insert(ix, Arc::clone(name));
                    }
                    continue;
                }
                _ => continue,
            };
            shown.insert(ix, text);
            if let Some(cell) = Arc::make_mut(row).cells.get_mut("Value") {
                cell.value = Some(Value::number9(f64::from(u32::try_from(value).unwrap_or(u32::MAX))));
            }
        }
    }
    let Some(text) = shape.text.as_mut() else { return Ok(false) };
    let parts = &mut Arc::make_mut(text).parts;
    reading.charge(Unit::ModelItems, u64::try_from(parts.len()).unwrap_or(u64::MAX))?;
    for part in parts.iter_mut() {
        if let TextPart::Fld { ix, text } = part
            && let Some(now) = shown.get(ix)
        {
            tally.charge(cost::text_bytes(now.len()).saturating_sub(cost::text_bytes(text.len())))?;
            *text = Arc::clone(now);
        }
    }
    fixups::cut_label(parts, reading)
}
