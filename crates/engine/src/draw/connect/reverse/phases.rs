//! The phases of `reverse_ends`: the swap, its settlement, the carried frame and the written paths.

use std::collections::HashSet;

use diacraft_calc::Changes;
use diacraft_doc::{CellAddr, CellEdit, CellWrite, Document, SectionKey, SheetRef, WriteOrigin, WriteOutcome};

use super::{Path, Plan, Reversal, Written, follow_connectors_glued_to_them, label_writes, reversed_path, swap_connects, transfer};
use crate::draw::Problem;
use crate::draw::connectors::write_section;
use crate::draw::hand;
use crate::draw::label;
use crate::draw::read::Reader;
use crate::draw::settle::{recalculate_sections, settle_kept};

/// Swaps the ends of the shapes in `plans`, with their formulas and values, in one batch of cell writes, and their `Connect` rows.
pub(super) fn swap_end_cells(doc: &mut Document, page: u32, plans: &[Plan], reversed: &HashSet<u32>) -> Result<Vec<(SheetRef, CellAddr)>, Problem> {
    let writes: Vec<(SheetRef, CellWrite)> = plans
        .iter()
        .flat_map(|plan| {
            plan.cells.iter().map(|(name, cell)| {
                (plan.sheet.clone(), CellWrite { addr: CellAddr::direct(name), edit: CellEdit::Cell(cell.clone()), origin: WriteOrigin::Drawing })
            })
        })
        .collect();
    let changed: Vec<(SheetRef, CellAddr)> = writes.iter().map(|(sheet, write)| (sheet.clone(), write.addr.clone())).collect();
    if !writes.is_empty() {
        let outcomes = doc.write_batch(writes)?;
        if outcomes.contains(&WriteOutcome::KeptGuarded) {
            return Err(Problem::failed("a cell of an end is protected by GUARD and cannot be swapped"));
        }
    }
    swap_connects(doc, page, reversed)?;
    Ok(changed)
}

/// Works out again what reads the ends, and nothing else: no end is placed by the engine's rule and no route is made again.
pub(super) fn settle_end_readers(doc: &mut Document, page: u32, changed: Vec<(SheetRef, CellAddr)>) -> Result<(), Problem> {
    settle_kept(doc, page, &Changes { cells: changed, ..Changes::default() })
}

/// Carries the path and the label of each shape to the frame the recalculation made it.
pub(super) fn carry_to_frame(doc: &Document, plans: &[Plan]) -> Vec<Written> {
    let reader = Reader::new(doc);
    plans
        .iter()
        .map(|plan| {
            let new = reader.pose(&plan.sheet);
            let map = transfer(&plan.pose, &new);
            let (sections, kept) = match &plan.path {
                Path::Sections(sections) => match reversed_path(plan, sections, map) {
                    Some(done) => (done, false),
                    None => (Vec::new(), true),
                },
                Path::Kept => (Vec::new(), true),
            };
            let mut label =
                if kept { Vec::new() } else { plan.label.as_ref().map(|l| label_writes(plan, l, map, &new, &reader)).unwrap_or_default() };
            // The saved places of a label go with the ends, and so does the station of a collapsed bend.
            if let Some(shape) = reader.doc().shape(&plan.at) {
                label.extend(label::turned_over(&plan.sheet, &shape.sheet));
            }
            label.extend(hand::bend_write(&reader, &plan.at, hand::bend_fraction(&reader, &plan.at).map(|station| 1.0 - station)));
            Written { path: plan.at.path.clone(), sections, label, kept }
        })
        .collect()
}

/// Writes the sections of the paths, works out what reads them, writes the labels and places the connectors glued to the shapes.
pub(super) fn write_reversed_paths(
    doc: &mut Document,
    before: &Document,
    page: u32,
    reversed: &HashSet<u32>,
    plans: &[Plan],
    written: Vec<Written>,
    out: &mut Reversal,
) -> Result<(), Problem> {
    let mut label_cells: Vec<(SheetRef, CellAddr)> = Vec::new();
    let mut label_batch: Vec<(SheetRef, CellWrite)> = Vec::new();
    let mut rewritten: Vec<(SheetRef, SectionKey)> = Vec::new();
    for (plan, w) in plans.iter().zip(written) {
        rewritten.extend(w.sections.iter().map(|section| (plan.sheet.clone(), SectionKey::new("Geometry", section.ix))));
        for section in w.sections {
            write_section(doc, page, &w.path, section.ix, section.rows, &section.inherited)?;
        }
        label_cells.extend(w.label.iter().map(|(sheet, write)| (sheet.clone(), write.addr.clone())));
        label_batch.extend(w.label);
        out.reversed.push(plan.id);
        if w.kept {
            out.geometry_kept.push(plan.id);
        }
    }
    if !label_batch.is_empty() {
        // A label cell a `GUARD` pins stays where it is, and the edit goes on (`label::write`).
        doc.write_batch(label_batch)?;
    }
    if !rewritten.is_empty() || !label_cells.is_empty() {
        // The cells that read the paths written and the label cells written, and what reads those, in one commit that is none when nothing reads them.
        recalculate_sections(doc, page, rewritten, label_cells.clone())?;
        crate::draw::fields::refresh_changed(doc, page, &label_cells);
    }
    follow_connectors_glued_to_them(doc, before, page, reversed, plans)?;
    Ok(())
}
