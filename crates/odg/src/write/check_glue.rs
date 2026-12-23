//! The check of the glue a save made: the file is read again, and each end the save glued is held to what the model says.

use std::collections::HashMap;

use diacraft_doc::Document;

use super::markup::scan::PartKind;
use super::save::made_file::MadeFile;
use super::{PartOut, WriteError, WriteWork, changes, too_much_memory};
use crate::limits::Limits;

/// What the file made says of the glue of one page: the `ID` each element ordinal reads as, and the page's glue by the connector's `ID` and the end (the begin first): the shape's
/// `ID` and the part.
type PageGlue = (HashMap<u32, u32>, HashMap<(u32, bool), (u32, u32)>);

/// The glue of the page at `page_at` of the file made, indexed once: one pass over the page's shapes and connections, counted.
fn page_glue(doc: &Document, report: &crate::ReadReport, page_at: usize, limits: &Limits, work: &mut WriteWork) -> Result<PageGlue, WriteError> {
    let failed = |words: &str| WriteError::SelfCheck(words.to_owned());
    let shapes = report.index.page(page_at).ok_or_else(|| failed("a page whose connector was glued is not read again"))?;
    let page = doc.pages.get(page_at).ok_or_else(|| failed("a page whose connector was glued is not read again"))?;
    work.charge_steps(shapes.ordinal_map().len().saturating_add(page.connects.len()))?;
    let ids: HashMap<u32, u32> = shapes.ordinal_map().iter().map(|(id, ord)| (*ord, *id)).collect();
    let mut glue: HashMap<(u32, bool), (u32, u32)> = HashMap::new();
    glue.try_reserve(page.connects.len()).map_err(|_| too_much_memory(limits))?;
    for c in page.connects.iter() {
        if let (Some(start), Some(part)) = (changes::compare::end_named(c.from_cell.as_deref()), c.to_part) {
            glue.entry((c.from_sheet, start)).or_insert((c.to_sheet, part));
        }
    }
    Ok((ids, glue))
}

/// Reads the file made again and holds each end the save glued to what the model says: the connector has a connection for the end, to the shape and the part the
/// save named, or has none when the end was taken off its shape. **This is what makes a glue the save numbered wrongly (a point of a shape the file numbers another way) a refused save and
/// never a connector glued to another point.** A package past the most the read back reads is left unchecked, as the other checks leave it.
pub(super) fn check_glue(made: &mut MadeFile<'_>, outs: &[(PartKind, PartOut)], limits: &Limits, work: &mut WriteWork) -> Result<(), WriteError> {
    use std::collections::hash_map::Entry;
    if !outs.iter().any(|(_, out)| !out.glued.is_empty()) || made.is_past_the_most() {
        return Ok(());
    }
    let failed = |words: &str| WriteError::SelfCheck(words.to_owned());
    let (doc, report) = made.get(limits, work)?;
    // The rows the elements say, each in the reader's form, as the save compared them.
    let split = crate::ext::connects::take_counted(doc, work);
    let doc = split.as_ref().map_or(doc, |(doc, _)| doc);
    // Each page asked about is indexed once.
    let mut pages: HashMap<usize, PageGlue> = HashMap::new();
    for (_, out) in outs {
        for g in &out.glued {
            work.charge_steps(1)?;
            let (ids, glue) = match pages.entry(g.page_at) {
                Entry::Occupied(held) => held.into_mut(),
                Entry::Vacant(room) => room.insert(page_glue(doc, report, g.page_at, limits, work)?),
            };
            let connector = ids.get(&g.connector).ok_or_else(|| failed("a connector the save glued is not read again"))?;
            let want = match g.to {
                None => None,
                Some((ordinal, part)) => {
                    Some((*ids.get(&ordinal).ok_or_else(|| failed("a shape the save glued a connector to is not read again"))?, part))
                }
            };
            if glue.get(&(*connector, g.start)).copied() != want {
                return Err(failed(
                    "a connector end the save glued is not read back glued as the model has it (to the shape and the point the save named): the glue point the file numbers it by is another",
                ));
            }
        }
    }
    Ok(())
}
