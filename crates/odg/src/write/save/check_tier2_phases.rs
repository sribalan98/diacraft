//! The phases of the read-back check of tier 2: each page indexed once, and each page's glue rows prepared once.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Document, Shape};

use crate::ReadReport;
use crate::write::{WriteError, WriteWork};

/// A page read again, indexed by element ordinal and by shape ID.
pub(in crate::write) type PageIndex<'a> = (HashMap<u32, u32>, HashMap<u32, &'a Shape>);

/// The `Connect` rows of a page, by what a glued end of a segment held as a polyline is carried as.
pub(in crate::write) type GlueKey<'a> = (u32, bool, u32, Option<u32>, Option<u32>, &'a str);

/// Indexes a page read again once: the `ID` of each element ordinal, and each shape by its `ID`, members of a group included.
///
/// Each page read again is indexed once: the `ID` of each element ordinal, and each shape by its `ID`, members of a group included (the security review: a
/// search of the page for each shape that carries tier 2 was a pass over the page for each of them, counted and not held to a cap).
pub(in crate::write) fn page_index<'a>(
    doc: &'a Document,
    report: &ReadReport,
    page_at: usize,
    work: &mut WriteWork,
) -> Result<PageIndex<'a>, WriteError> {
    let failed = |words: &str| WriteError::SelfCheck(words.to_owned());
    let shapes = report.index.page(page_at).ok_or_else(|| failed("a page whose shape carries tier 2 is not read again"))?;
    let page = doc.pages.get(page_at).ok_or_else(|| failed("a page whose shape carries tier 2 is not read again"))?;
    let held = shapes.ordinal_map().len();
    work.order_steps = work.order_steps.saturating_add(held as u64);
    work.charge_steps(held.saturating_mul(2))?;
    let ids: HashMap<u32, u32> = shapes.ordinal_map().iter().map(|(id, o)| (*o, *id)).collect();
    let mut by_id: HashMap<u32, &Shape> = HashMap::new();
    let mut stack: Vec<&Arc<Shape>> = page.shapes.iter().collect();
    while let Some(shape) = stack.pop() {
        by_id.entry(shape.id).or_insert(&**shape);
        stack.extend(shape.children.iter());
    }
    Ok((ids, by_id))
}

/// Makes the `Connect` rows of a page, by what a glued end of a segment held as a polyline is carried as.
///
/// The `Connect` rows of a page, by what a glued end of a segment held as a polyline is carried as: made once for a page that has such a shape.
pub(in crate::write) fn glue_rows<'a>(doc: &'a Document, page_at: usize, work: &mut WriteWork) -> Result<HashSet<GlueKey<'a>>, WriteError> {
    let failed = |words: &str| WriteError::SelfCheck(words.to_owned());
    let page = doc.pages.get(page_at).ok_or_else(|| failed("a page whose shape carries tier 2 is not read again"))?;
    work.charge_steps(page.connects.len())?;
    let set = page
        .connects
        .iter()
        .map(|c| {
            (c.from_sheet, c.from_cell.as_deref() == Some("BeginX"), c.to_sheet, c.to_part, c.from_part, c.to_cell.as_deref().unwrap_or_default())
        })
        .collect();
    Ok(set)
}
