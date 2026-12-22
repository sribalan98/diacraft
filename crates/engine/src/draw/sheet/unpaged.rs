//! The sheets no page works out: the document's sheet, a style's, a master's page sheet and the shapes of a master that no page holds an instance of
//! (`docs/commands/sheet.md` "The recalculation after a write", `docs/recalculation.md`).
//!
//! A command's recalculation is by page (`crate::draw::settle`) and never works out a cell of those sheets themselves. So [`work_out`] compares them
//! with the document as the call found it, cell by cell, and hands the cells that differ to [`diacraft_calc::commit_changed`], before the pages are
//! worked out. A sheet that holds no formula is handed on only when a sheet no page holds can read what was written
//! ([`diacraft_calc::read_off_the_pages`]). The comparison is by reference (`Arc::ptr_eq`) wherever the call did not write, so it costs what the call
//! wrote.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_calc::Changes;
use diacraft_doc::{
    Cell, CellAddr, Cells, Document, FormulaSlot, MAX_SHAPE_DEPTH, Master, Owner, Row, RowKey, Section, ShapeList, ShapeRef, Sheet, SheetRef,
};

use crate::draw::Problem;
use crate::draw::sheet::pages_using_master;

/// Whether a sheet holds a formula of its own or one it takes from the sheet it is based on: a sheet that holds none has no cell a write can leave stale.
fn holds_formula(sheet: &Sheet) -> bool {
    let formula = |cell: &Cell| matches!(cell.formula, FormulaSlot::Local(_) | FormulaSlot::Inherit);
    sheet.cells.values().any(formula)
        || sheet.sections.iter().any(|s| s.cells.values().any(formula) || s.rows.iter().any(|r| r.cells.values().any(formula)))
}

/// What the cells of one place are now against what they were: the addresses of those that were written, added or taken away. `at` gives the address of a cell by its name.
fn cells_changed(old: &Cells, new: &Cells, at: &dyn Fn(&str) -> CellAddr, sheet: &SheetRef, out: &mut Vec<(SheetRef, CellAddr)>) {
    for (name, cell) in new {
        if old.get(name) != Some(cell) {
            out.push((sheet.clone(), at(name.as_str())));
        }
    }
    for name in old.keys().filter(|name| !new.contains_key(*name)) {
        out.push((sheet.clone(), at(name.as_str())));
    }
}

/// The cells of the rows of a section that differ: a row is found by its key, and a row that has another type or is deleted now counts every cell it holds.
fn rows_changed(old: &Section, new: &Section, sheet: &SheetRef, out: &mut Vec<(SheetRef, CellAddr)>) {
    let (name, ix) = (new.name.as_str(), new.ix);
    let was: HashMap<RowKey, &Arc<Row>> = old.rows.iter().filter_map(|r| Some((r.key(name)?, r))).collect();
    let mut now: HashSet<RowKey> = HashSet::new();
    let empty = Cells::new();
    for row in new.rows.iter() {
        let Some(key) = row.key(name) else { continue };
        let at = |cell: &str| CellAddr::in_row(name, ix, key.clone(), cell);
        match was.get(&key) {
            Some(old_row) if Arc::ptr_eq(old_row, row) => {}
            Some(old_row) if old_row.del != row.del || old_row.row_type != row.row_type => {
                cells_changed(&empty, &old_row.cells, &at, sheet, out);
                cells_changed(&empty, &row.cells, &at, sheet, out);
            }
            Some(old_row) => cells_changed(&old_row.cells, &row.cells, &at, sheet, out),
            None => cells_changed(&empty, &row.cells, &at, sheet, out),
        }
        now.insert(key);
    }
    for (key, old_row) in was.iter().filter(|(key, _)| !now.contains(*key)) {
        let at = |cell: &str| CellAddr::in_row(name, ix, (*key).clone(), cell);
        cells_changed(&old_row.cells, &empty, &at, sheet, out);
    }
}

/// The cells of one section that differ, those under the section and those in its rows.
fn section_changed(old: &Section, new: &Section, sheet: &SheetRef, out: &mut Vec<(SheetRef, CellAddr)>) {
    let (name, ix) = (new.name.as_str(), new.ix);
    cells_changed(&old.cells, &new.cells, &|cell| CellAddr::in_section(name, ix, cell), sheet, out);
    rows_changed(old, new, sheet, out);
}

/// The cells of a sheet that differ from what they were.
fn sheet_changed(old: &Sheet, new: &Sheet, sheet: &SheetRef, out: &mut Vec<(SheetRef, CellAddr)>) {
    cells_changed(&old.cells, &new.cells, &CellAddr::direct, sheet, out);
    let same = |a: &Section, b: &Section| a.name == b.name && a.ix == b.ix;
    for section in &new.sections {
        match old.sections.iter().find(|s| same(s, section)) {
            Some(was) if Arc::ptr_eq(was, section) => {}
            Some(was) => section_changed(was, section, sheet, out),
            None => section_changed(&Section::new(section.name.as_str(), section.ix), section, sheet, out),
        }
    }
    for gone in old.sections.iter().filter(|g| !new.sections.iter().any(|s| same(g, s))) {
        section_changed(gone, &Section::new(gone.name.as_str(), gone.ix), sheet, out);
    }
}

/// Notes the cells that differ between two copies of a sheet that is not the same allocation, when whether the sheet holds a formula is `formulas`.
fn note(old: &Arc<Sheet>, new: &Arc<Sheet>, sheet: &SheetRef, formulas: bool, out: &mut Vec<(SheetRef, CellAddr)>) {
    if !Arc::ptr_eq(old, new) && holds_formula(new) == formulas {
        sheet_changed(old, new, sheet, out);
    }
}

/// The shapes of a master part, the old and the new list side by side by place: the cells that differ on those that are not the same allocation. A part whose shapes are not the same
/// in number is left alone: no `sheet.*` command adds or takes out a shape.
fn shapes_changed(owner: Owner, old: &ShapeList, new: &ShapeList, path: &mut Vec<u32>, formulas: bool, out: &mut Vec<(SheetRef, CellAddr)>) {
    if old.len() != new.len() || path.len() >= MAX_SHAPE_DEPTH {
        return;
    }
    for (at, (was, now)) in old.iter().zip(new.iter()).enumerate() {
        let Ok(place) = u32::try_from(at) else { return };
        path.push(place);
        note(&was.sheet, &now.sheet, &SheetRef::Shape(ShapeRef { owner, path: path.clone() }), formulas, out);
        if !now.children.is_empty() {
            shapes_changed(owner, &was.children, &now.children, path, formulas, out);
        }
        path.pop();
    }
}

/// The cells of a master that differ: its page sheet, and its shapes when no page holds an instance of it.
fn master_changed(doc: &Document, old: &Master, new: &Master, formulas: bool, out: &mut Vec<(SheetRef, CellAddr)>) {
    note(&old.sheet, &new.sheet, &SheetRef::Master(new.id), formulas, out);
    if old.shapes != new.shapes && pages_using_master(doc, new.id).is_empty() {
        shapes_changed(Owner::Master(new.id), &old.shapes, &new.shapes, &mut Vec::new(), formulas, out);
    }
}

/// The cells of the sheets no page works out that differ between `before` and `doc`, as sheet and address: those of the sheets that hold a formula, or with `formulas` false those of
/// the sheets that hold none.
fn differ(before: &Document, doc: &Document, formulas: bool) -> Vec<(SheetRef, CellAddr)> {
    let mut out = Vec::new();
    note(&before.sheet, &doc.sheet, &SheetRef::Document, formulas, &mut out);
    for (old, new) in before.styles.iter().zip(doc.styles.iter()).filter(|(old, new)| old.id == new.id) {
        note(&old.sheet, &new.sheet, &SheetRef::Style(new.id), formulas, &mut out);
    }
    for (old, new) in before.masters.iter().zip(doc.masters.iter()).filter(|(old, new)| old.id == new.id) {
        master_changed(doc, old, new, formulas, &mut out);
    }
    out
}

/// The cells of the sheets no page works out that differ and have a cell of their sheet to work out: [`differ`] for the sheets that hold a formula.
pub(in crate::draw) fn changes(before: &Document, doc: &Document) -> Vec<(SheetRef, CellAddr)> {
    differ(before, doc, true)
}

/// Works out what a call left stale on the sheets no page works out ([`changes`]) and what reads it on those sheets, before the pages are worked out. A drawing with no page has none to
/// read them and nothing to do.
pub(in crate::draw) fn work_out(doc: &mut Document, before: &Document) -> Result<(), Problem> {
    work_out_written(doc, before, &[])
}

/// [`work_out`] for a call that wrote `written` cells (as sheet and address, in the order of the call): **the cells of those that are on a master (its page sheet or its shapes) are worked out as
/// changed, whether or not the sheet holds a formula, when some sheet names a master** (`Masters[..]!`, [`diacraft_calc::masters_are_named`]): a number written to a master's shape that
/// no page holds an instance of is read by the pages that name the master, which no pass over the pages that hold an instance reaches. (The document's sheet and the styles are not asked: a write
/// to either works every page out whole, the cells that read it with them.) A drawing in which no sheet names a master costs the listing, which the next commit finds kept.
pub(in crate::draw) fn work_out_written(doc: &mut Document, before: &Document, written: &[(SheetRef, CellAddr)]) -> Result<(), Problem> {
    let mut noted = changes(before, doc);
    // A sheet that holds no formula has nothing of its own to work out, and its cells are handed on when a sheet no page holds can read them: the pages are worked out next.
    let plain = differ(before, doc, false);
    if !plain.is_empty() && !doc.pages.is_empty() && crate::calc_index::read_off_the_pages(doc, &plain) {
        noted.extend(plain);
    }
    let on_a_master =
        |sheet: &SheetRef| matches!(sheet, SheetRef::Master(_)) || matches!(sheet, SheetRef::Shape(at) if matches!(at.owner, Owner::Master(_)));
    if written.iter().any(|(sheet, _)| on_a_master(sheet)) && crate::calc_index::masters_are_named(doc) {
        let mut known: HashSet<(SheetRef, CellAddr)> = noted.iter().cloned().collect();
        for (sheet, addr) in written.iter().filter(|(sheet, _)| on_a_master(sheet)) {
            if known.insert((sheet.clone(), addr.clone())) {
                noted.push((sheet.clone(), addr.clone()));
            }
        }
    }
    let (Some(page), false) = (doc.pages.iter().next().map(|p| p.id), noted.is_empty()) else { return Ok(()) };
    // The call works out next, whole, every page whose shapes take a cell written here: the pages that use a master written, and every page for the document's sheet or a style
    // (`sheet.rs`, `sheet_rows.rs`).
    let every_page = noted.iter().any(|(sheet, _)| matches!(sheet, SheetRef::Document | SheetRef::Style(_)));
    let changes = Changes { cells: noted, heirs_worked: true, other_pages_worked: every_page, ..Changes::default() };
    // The cells of the pages that read these (`TheDoc!`, `Styles!`, `Masters[..]!`) are worked out in the same commit, on whatever page, and the connectors glued to their shapes are routed again as
    // after any command.
    crate::draw::settle::commit_reaching_all(doc, page, &changes).map_err(|problem| {
        if !problem.past_steps {
            return problem;
        }
        Problem::failed("the sheet is too large to work out again after this edit: nothing was changed")
    })
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/sheet/unpaged/tests.rs"]
mod tests;
