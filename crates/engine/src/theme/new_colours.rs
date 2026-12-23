//! The colours a new shape reads through the theme by formula (`docs/commands/themes.md`).
//!
//! A built-in master whose fill is a formula of `THEMEVAL` (a C4 element's accent) is built with no theme, so its cached colour is the default, and
//! an instance linked to the `Theme` style ([`super::apply::follow_page_theme`]) would show the default until something recalculated it. So once the
//! links are made, [`settle`] works out the cells of the shape's masters that ask the theme, for the instance and the members it lists, and writes
//! each result that differs as the result of an evaluation (`Inh`). A shape made while Apply Theme to New Shapes is off finds
//! no theme and reads the formula's default; a cell that is no colour is the recalculation's.
//!
//! **Bounded.** At most [`MAX_SHAPES`] shapes and [`MAX_CELLS`] cells of each master shape, one evaluator with the default budget; a budget that runs
//! out refuses the drop in words.

use diacraft_calc::{Budget, CellAddress, EvalCtx, Evaluator, Value as Calc};
use diacraft_doc::{
    CachedUnit, Cell, CellAddr, CellEdit, CellWrite, Document, FormulaSlot, MAX_SHAPE_DEPTH, Resolver, RowKey, Shape, ShapeRef, Sheet, SheetRef,
    Value, WriteOrigin,
};

use crate::draw::Problem;

/// The most shapes (an instance and the members it lists) whose masters' colours are worked out for one new shape.
const MAX_SHAPES: usize = 256;

/// The most cells of one master shape that ask the theme and are worked out.
const MAX_CELLS: usize = 64;

/// The cells of a sheet whose formula asks the theme (`THEMEVAL`, `THEMEPROP`): the sheet's own, and those of the rows of its sections, at most [`MAX_CELLS`].
fn cells_that_read_the_theme(sheet: &Sheet) -> Vec<CellAddr> {
    let reads = |cell: &Cell| matches!(&cell.formula, FormulaSlot::Local(f) if f.source.contains("THEMEVAL") || f.source.contains("THEMEPROP"));
    let mut found: Vec<CellAddr> = sheet.cells.iter().filter(|(_, cell)| reads(cell)).map(|(name, _)| CellAddr::direct(name.as_str())).collect();
    for section in &sheet.sections {
        let name = section.name.as_str();
        found.extend(section.cells.iter().filter(|(_, cell)| reads(cell)).map(|(cell, _)| CellAddr::in_section(name, section.ix, cell.as_str())));
        for row in &section.rows {
            let key = match (&row.name, row.ix) {
                (Some(named), _) => RowKey::name(named),
                (None, Some(ix)) => RowKey::Ix(ix),
                (None, None) => continue,
            };
            found.extend(
                row.cells.iter().filter(|(_, cell)| reads(cell)).map(|(cell, _)| CellAddr::in_row(name, section.ix, key.clone(), cell.as_str())),
            );
        }
        if found.len() >= MAX_CELLS {
            break;
        }
    }
    found.truncate(MAX_CELLS);
    found
}

/// The places of a shape and of the shapes inside it, the shape first, at most [`MAX_SHAPES`] and no deeper than the model allows.
fn places(at: &ShapeRef, shape: &Shape) -> Vec<ShapeRef> {
    let mut out = vec![at.clone()];
    let mut work: Vec<(ShapeRef, &Shape, usize)> = vec![(at.clone(), shape, 1)];
    while let Some((place, parent, depth)) = work.pop() {
        if depth > MAX_SHAPE_DEPTH {
            continue;
        }
        for (k, child) in parent.children.iter().enumerate() {
            let Ok(k) = u32::try_from(k) else { break };
            if out.len() >= MAX_SHAPES {
                return out;
            }
            let here = place.child(k);
            out.push(here.clone());
            work.push((here, child, depth + 1));
        }
    }
    out
}

/// Works out for the new shape `id` of `page`, and the members it lists, what its masters give by a formula that asks the theme, now that what the shape reads of the page's theme is set.
pub(super) fn settle(doc: &mut Document, page: u32, id: u32) -> Result<(), Problem> {
    let Some(top) = crate::draw::page_index::find_shape(doc, page, id) else { return Ok(()) };
    let Some(shape) = doc.shape(&top) else { return Ok(()) };
    // First the cells that read the theme, by the masters alone: a shape whose masters have none (nearly every shape) costs no evaluator.
    let reading: Vec<(ShapeRef, Vec<CellAddr>)> = {
        let res = Resolver::new(doc);
        places(&top, shape)
            .into_iter()
            .filter_map(|at| {
                let step = res.master_step(&at).ok().flatten()?;
                let cells = cells_that_read_the_theme(&doc.shape(&step.shape)?.sheet);
                (!cells.is_empty()).then_some((at, cells))
            })
            .collect()
    };
    if reading.is_empty() {
        return Ok(());
    }
    let mut writes: Vec<(SheetRef, CellWrite)> = Vec::new();
    // The cells whose result is no colour, which the recalculation works out.
    let mut others: Vec<(SheetRef, CellAddr)> = Vec::new();
    let mut ctx = EvalCtx::new(crate::measure::eval_options(), Budget::default());
    {
        let res = Resolver::new(doc);
        let mut ev = Evaluator::new(doc, &mut ctx);
        for (at, cells) in reading {
            for addr in cells {
                let held = res.resolve(&SheetRef::Shape(at.clone()), &addr).and_then(|found| found.value.cell?.value.clone());
                let Calc::Color(rgb) = ev.evaluate(&CellAddress::new(SheetRef::Shape(at.clone()), addr.clone())) else {
                    // A number saved as the theme's marker stays the file's: whatever draws the cell works it out.
                    if !held.is_some_and(|held| held.is_themed()) {
                        others.push((SheetRef::Shape(at.clone()), addr));
                    }
                    continue;
                };
                let text = format!("#{:02x}{:02x}{:02x}", rgb.r, rgb.g, rgb.b);
                if held.is_some_and(|held| held.text().eq_ignore_ascii_case(&text)) {
                    continue;
                }
                let edit = CellEdit::Cached { value: Value::from_text(&text), error: None, unit: CachedUnit::Keep };
                writes.push((SheetRef::Shape(at.clone()), CellWrite { addr, edit, origin: WriteOrigin::Evaluation }));
            }
        }
    }
    if ctx.stats.budget_exhausted || ctx.stats.memory_exhausted {
        return Err(Problem::failed("the page is too large to work out the new shape's theme colours"));
    }
    if !writes.is_empty() {
        doc.write_batch(writes).map(|_| ()).map_err(|e| Problem::failed(e.to_string()))?;
    }
    crate::draw::drop_scale::recalculate(doc, page, others)
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/engine/src/theme/new_colours/tests.rs"]
mod tests;
