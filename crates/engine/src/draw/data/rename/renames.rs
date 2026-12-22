//! The renames of one edit: what read the renamed shapes by name is made to read them by `ID`, with one look at the drawing for the links and one pass for the names read.

use std::collections::HashSet;

use diacraft_doc::{CellAddr, Document, FormulaSlot, Owner, ShapeRef, SheetRef};

use super::named_links::NamedLinks;
use super::{Renaming, captured, counts, holder_of};
use crate::draw::change_ids::{self, Move};
use crate::draw::remap::cells;
use crate::draw::{Problem, settle_cells_on_pages};

/// The renames of one edit, a Replace All's or the one of `shape.rename`. [`Renames::plan`] looks at the drawing before a name is written, [`Renames::apply`] follows one rename once
/// its name is written, and [`Renames::finish`] does what the renames share.
#[derive(Default)]
pub(crate) struct Renames {
    /// The links of the drawing, found at the first plan.
    links: Option<NamedLinks>,
    /// The cells that read a name, found once, when the first rename is applied. A rename writes no formula that reads a name, so those of the later ones are among these.
    reading: Option<Reading>,
}

/// The cells of each page, in the order of the pages, whose formulas read a name.
type Reading = Vec<(u32, Vec<(SheetRef, CellAddr)>)>;

impl Renames {
    /// Looks at `doc` as it is before the shape at `at` of page `page` is named `name`.
    pub(crate) fn plan(&mut self, doc: &Document, page: u32, at: &ShapeRef, name: &str) -> Result<Renaming, Problem> {
        let shape = doc.shape(at).ok_or_else(|| Problem::failed("the shape went away"))?;
        let old = shape.name_u.clone().or_else(|| shape.name.clone());
        let stem = change_ids::stem_of(doc, shape);
        let moved = Move { at: at.clone(), was: shape.id, now: shape.id, name: old, stem };
        let asked: Vec<&str> = [shape.name_u.as_deref(), shape.name.as_deref(), Some(name)].into_iter().flatten().collect();
        let mut links = match self.links.take() {
            Some(links) => links,
            None => NamedLinks::of(doc)?,
        };
        links.ask(doc, page, &asked);
        self.links = Some(links);
        Ok(Renaming { page, moved, captured: captured(doc, at, name) })
    }

    /// Makes the formulas that read the shape of `renaming` by name read it by `ID`, in `doc`, whose shape holds the new name. The links and the names read wait for [`Renames::finish`].
    pub(crate) fn apply(&mut self, doc: &mut Document, renaming: Renaming) -> Result<(), Problem> {
        change_ids::follow_by_id(doc, renaming.page, &renaming.moved, renaming.captured)?;
        if self.reading.is_none() {
            self.reading = Some(reading_names(doc)?);
        }
        Ok(())
    }

    /// Makes the links that read a renamed shape by name read it by `ID`, and works out again the cells whose formulas read a name, with what reads them. `before` is the drawing
    /// before the first rename.
    pub(crate) fn finish(self, doc: &mut Document, before: &Document) -> Result<(), Problem> {
        let Some(mut reading) = self.reading else { return Ok(()) };
        if let Some(links) = &self.links {
            add(&mut reading, links.rewrite(doc)?);
        }
        reading.retain(|(_, found)| !found.is_empty());
        if reading.is_empty() { Ok(()) } else { settle_cells_on_pages(doc, before, reading) }
    }
}

/// The cells of the drawing whose formulas read a name (`NAME()`, `MASTERNAME()`), by page.
fn reading_names(doc: &Document) -> Result<Reading, Problem> {
    let mut pages = Vec::new();
    let owners: Vec<u32> = doc.pages.iter().map(|p| p.id).collect();
    for on in owners {
        let mut found: Vec<(SheetRef, CellAddr)> = Vec::new();
        change_ids::walk(doc, on, |path, sheet| {
            counts::name_read();
            let holder = holder_of(on, path);
            for (addr, cell) in cells(sheet) {
                if let FormulaSlot::Local(formula) = &cell.formula
                    && change_ids::holds(&formula.source, b"name(")
                {
                    found.push((holder.clone(), addr));
                }
            }
            None
        })?;
        pages.push((on, found));
    }
    Ok(pages)
}

/// Adds the links written as formulas (which read their page's name) to the cells of their pages that read a name.
fn add(reading: &mut Reading, written: Vec<(SheetRef, CellAddr)>) {
    if written.is_empty() {
        return;
    }
    let mut held: HashSet<(SheetRef, CellAddr)> = reading.iter().flat_map(|(_, found)| found.iter().cloned()).collect();
    for (sheet, addr) in written {
        let on = match &sheet {
            SheetRef::Page(page) => Some(*page),
            SheetRef::Shape(ShapeRef { owner: Owner::Page(page), .. }) => Some(*page),
            _ => None,
        };
        if let Some((_, found)) = reading.iter_mut().find(|(page, _)| Some(*page) == on)
            && held.insert((sheet.clone(), addr.clone()))
        {
            found.push((sheet, addr));
        }
    }
}
