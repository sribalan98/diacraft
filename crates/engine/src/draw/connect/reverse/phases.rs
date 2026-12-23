//! The phases of `reverse_ends`: the swap, its settlement, the carried frame and the written paths.

use std::collections::{BTreeSet, HashMap, HashSet};

use diacraft_calc::Changes;
use diacraft_doc::{CellAddr, CellEdit, CellWrite, Document, SectionKey, SheetRef, WriteOrigin, WriteOutcome};

use super::{Plan, Reversal, Written, follow_connectors_glued_to_them, label_writes, reversed_path, swap_connects};
use crate::draw::Problem;
use crate::draw::carried::{Path, transfer};
use crate::draw::connector_glue::{MAX_ROUNDS, changes_of, place_again};
use crate::draw::connectors::{TO_PART_BASE, write_section};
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

/// Carries the path and the label of each shape to the frame the recalculation made it, writes them and places the connectors glued to the shapes: **a shape after the
/// shapes of the swap it is glued to**. The frame of a connector glued to a point of a reversed one is where that point is, and the point is put back on the path
/// before the follower's path is carried. A loop a file holds, and a chain past [`MAX_ROUNDS`], is carried together.
pub(super) fn carry_in_glue_order(
    doc: &mut Document,
    before: &Document,
    page: u32,
    reversed: &HashSet<u32>,
    plans: &[Plan],
    out: &mut Reversal,
) -> Result<(), Problem> {
    // The shapes that wait for each reversed shape (their ends are glued to it), how many each waits for, and every shape some end is glued to by a point.
    let mut held: HashMap<u32, Vec<u32>> = HashMap::new();
    let mut need: HashMap<u32, usize> = HashMap::new();
    let mut glued_to: HashSet<u32> = HashSet::new();
    for c in doc.page(page).into_iter().flat_map(|p| p.connects.iter()) {
        if c.to_part.is_some_and(|part| part >= TO_PART_BASE) {
            glued_to.insert(c.to_sheet);
            if c.from_sheet != c.to_sheet && reversed.contains(&c.from_sheet) && reversed.contains(&c.to_sheet) {
                held.entry(c.to_sheet).or_default().push(c.from_sheet);
                *need.entry(c.from_sheet).or_default() += 1;
            }
        }
    }
    let mut left: Vec<&Plan> = plans.iter().collect();
    let mut kept: HashSet<u32> = HashSet::new();
    let mut round = 0_usize;
    while !left.is_empty() {
        let (mut ready, later): (Vec<&Plan>, Vec<&Plan>) = left.into_iter().partition(|plan| need.get(&plan.id).is_none_or(|n| *n == 0));
        left = later;
        round += 1;
        if ready.is_empty() || round >= MAX_ROUNDS {
            ready.append(&mut left);
        }
        let written = carry_to_frame(doc, &ready);
        kept.extend(ready.iter().zip(&written).filter(|(_, w)| w.kept).map(|(plan, _)| plan.id));
        write_round(doc, page, &ready, written)?;
        // The rows of plain values that ends are glued to are placed again on the reversed path, so that a glued end stays where it is on the page.
        let targets: BTreeSet<u32> = ready.iter().map(|plan| plan.id).filter(|id| glued_to.contains(id)).collect();
        let rows = place_again(doc, before, page, &targets)?;
        if !rows.is_empty() {
            settle_kept(doc, page, &changes_of(rows))?;
        }
        for follower in ready.iter().filter_map(|plan| held.get(&plan.id)).flatten() {
            if let Some(n) = need.get_mut(follower) {
                *n = n.saturating_sub(1);
            }
        }
    }
    out.reversed.extend(plans.iter().map(|plan| plan.id));
    out.geometry_kept.extend(plans.iter().map(|plan| plan.id).filter(|id| kept.contains(id)));
    follow_connectors_glued_to_them(doc, before, page, reversed, plans)
}

/// Carries the path and the label of each shape to the frame the recalculation made it.
fn carry_to_frame(doc: &Document, plans: &[&Plan]) -> Vec<Written> {
    let reader = Reader::new(doc);
    plans
        .iter()
        .map(|&plan| {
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

/// Writes the sections of the paths, works out what reads them and writes the labels.
fn write_round(doc: &mut Document, page: u32, plans: &[&Plan], written: Vec<Written>) -> Result<(), Problem> {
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
    Ok(())
}
