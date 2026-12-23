//! The ties that name a shape that is gone, or one that was not copied, taken out of the shapes that stay (the
//! rules are in `docs/commands/containers.md`, "Membership and what follows").
//!
//! A tie is a shape's `ID` in a `Relationships` cell, and an `ID` can come back: a new shape takes the highest one that is free. So **no tie names a shape
//! that is gone**, on the page and inside its groups, whatever took the shape away: every delete passes [`release`] (`draw/shapes/forget.rs`), and so does a
//! group that is taken apart or loses its last member (`group::release_groups`). A callout whose target goes is tied to nothing, the end of its leader where
//! it stands. A formula that is no plain list of ties is left as it is.

use std::collections::{BTreeSet, HashSet};

use diacraft_doc::{Cell, CellAddr, Document, FormulaSlot, MAX_SHAPE_DEPTH, Owner, Shape, ShapeList, ShapeRef, SheetRef, Value};

use super::cycles;
use super::page::Work;
use crate::draw::callouts::{holds_tip, tip_addr};
use crate::draw::remap::sheet_refs;
use crate::draw::ties::{MEMBERS, TARGET, Ties};
use crate::draw::{Problem, Reader, shape_mut};
use crate::stencil::free_tip_cells;

/// A shape whose ties change: where it is, the ties it is left with, and where the end of its leader stands when its callout lost what it points at.
pub(super) struct Hit {
    path: Vec<u32>,
    ties: Ties,
    tip: Option<(f64, f64)>,
}

impl Hit {
    /// The shape `shape` at `path` left with `ties`. `freed` says that it is a callout that lost its target.
    pub(super) fn new(doc: &Document, page: u32, path: &[u32], shape: &Shape, ties: Ties, freed: bool) -> Hit {
        let tip = freed
            .then(|| {
                let at = ShapeRef { owner: Owner::Page(page), path: path.to_vec() };
                if !holds_tip(doc, &at, shape) {
                    return None;
                }
                let (reader, sheet) = (Reader::new(doc), SheetRef::Shape(at));
                Some((reader.addr_number(&sheet, &tip_addr("X")), reader.addr_number(&sheet, &tip_addr("Y"))))
            })
            .flatten();
        Hit { path: path.to_vec(), ties, tip }
    }

    /// The shape at place `at` of the page's own list left with `ties`.
    pub(super) fn of_page(at: usize, ties: Ties) -> Result<Hit, Problem> {
        let at = u32::try_from(at).map_err(|_| Problem::failed("a shape's place is out of range"))?;
        Ok(Hit { path: vec![at], ties, tip: None })
    }
}

/// Calls `visit` with each shape of page `page` that has a `Relationships` formula of its own, inside groups too, and with where it is, in one walk of the page.
fn each_tied(doc: &Document, page: u32, mut visit: impl FnMut(&[u32], &Shape, &Cell) -> Result<(), Problem>) -> Result<(), Problem> {
    let Some(p) = doc.page(page) else { return Ok(()) };
    let mut stack: Vec<(&ShapeList, Vec<u32>)> = vec![(&p.shapes, Vec::new())];
    while let Some((list, base)) = stack.pop() {
        for (at, shape) in list.iter().enumerate() {
            let cell = shape.sheet.cell("Relationships").filter(|cell| matches!(cell.formula, FormulaSlot::Local(_)));
            let deeper = !shape.children.is_empty() && base.len() < MAX_SHAPE_DEPTH;
            if cell.is_none() && !deeper {
                continue;
            }
            let mut path = base.clone();
            path.push(u32::try_from(at).map_err(|_| Problem::failed("a shape's place is out of range"))?);
            if let Some(cell) = cell {
                visit(&path, shape, cell)?;
            }
            if deeper {
                stack.push((&shape.children, path));
            }
        }
    }
    Ok(())
}

/// Writes the ties of the shapes at `hits`. A shape left with no ties holds no `Relationships` cell of its own; a container's list of members stays, empty: it says the shape is one.
pub(super) fn write_back(doc: &mut Document, page: u32, hits: Vec<Hit>) -> Result<(), Problem> {
    let addr = CellAddr::direct("Relationships");
    for Hit { path, mut ties, tip } in hits {
        ties.drop_emptied(&[MEMBERS]);
        let source = ties.print();
        let shape = shape_mut(doc, page, &path).ok_or_else(|| Problem::failed("a shape went away"))?;
        let mut counted = shape.counted_sheet();
        if source == "SUM()" {
            counted.remove_cell(&addr);
        } else {
            let old = counted.sheet.cell("Relationships").cloned();
            let mut cell = Cell::with_formula(&source, Some(Value::from_text("0")));
            cell.unit = old.and_then(|c| c.unit);
            counted.set_cell(&addr, cell).map_err(|e| Problem::failed(e.to_string()))?;
        }
        for (name, cell) in tip.map(free_tip_cells).into_iter().flatten() {
            counted.set_cell(&tip_addr(name), cell).map_err(|e| Problem::failed(e.to_string()))?;
        }
    }
    Ok(())
}

/// Takes out every tie that names a shape in `gone`, on the shapes that stay, inside groups too, so that a new shape never takes a gone one's place in a container. One walk of the page.
pub(crate) fn release(doc: &mut Document, page: u32, gone: &BTreeSet<u32>) -> Result<(), Problem> {
    if gone.is_empty() {
        return Ok(());
    }
    let gone_set: HashSet<u32> = gone.iter().copied().collect();
    let mut hits: Vec<Hit> = Vec::new();
    each_tied(doc, page, |path, shape, cell| {
        if !cell.formula.text().is_some_and(|text| sheet_refs(text).iter().any(|(_, _, id)| gone.contains(id))) {
            return Ok(());
        }
        // A formula that is not a list of ties is left as it is.
        let mut ties = Ties::of_cell(Some(cell));
        let targets = ties.count(TARGET);
        if ties.is_rewritable() && ties.forget_many(&gone_set) {
            let freed = ties.count(TARGET) < targets;
            hits.push(Hit::new(doc, page, path, shape, ties, freed));
        }
        Ok(())
    })?;
    write_back(doc, page, hits)
}

/// After a paste: the ties of the copies name only copies. A copy's ties were renumbered where they named a shape that was copied too (`remap`); a tie to a shape that was not
/// copied is taken out. `copies` is the `ID`s of the copies. The copies then join the container they were put inside (`arrive`). **A loop among the copies is broken**
/// (the copies of a tree are a tree, and a loop a library caller wrote by hand is not copied as one), and the notes say so; the copies are looked at again only
/// when some of them tie others. → the notes.
pub(crate) fn repair_copies(doc: &mut Document, page: u32, copies: &HashSet<u32>) -> Result<Vec<String>, Problem> {
    let mut hits: Vec<Hit> = Vec::new();
    let mut linked = false;
    let work = Work::new();
    each_tied(doc, page, |path, shape, cell| {
        if !copies.contains(&shape.id) {
            return Ok(());
        }
        work.charge(1 + cell.formula.text().map_or(0, str::len) / 64)?;
        let mut ties = Ties::of_cell(Some(cell));
        if !ties.is_rewritable() {
            return Ok(());
        }
        let all = ties.all_ids();
        let outside: HashSet<u32> = all.iter().copied().filter(|id| !copies.contains(id)).collect();
        // A copy that names a copy.
        linked |= all.len() > outside.len();
        if !outside.is_empty() && ties.forget_many(&outside) {
            hits.push(Hit::new(doc, page, path, shape, ties, false));
        }
        Ok(())
    })?;
    write_back(doc, page, hits)?;
    if !linked {
        return Ok(Vec::new());
    }
    let broken = cycles::untangle_page(doc, page, Some(copies))?;
    Ok(if broken.is_empty() { Vec::new() } else { vec![cycles::loop_words(page, &broken)] })
}
