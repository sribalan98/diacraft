//! **The frames after an `.odg` reopen**: a drawing from a format that keeps a plant's or a bed's size as numbers has lost the master's formulas of it, so a change of spacing or
//! of the bed's length or width would leave the box as it was. The rule then clears the shape's own frame cells, so that the master's formulas show again; for a part whose master is not
//! in the drawing, it writes the sizes itself.

use diacraft_doc::{CellAddr, CellEdit, CellWrite, Document, FormulaSlot, Owner, Resolver, Shape, ShapeRef, SheetRef, WriteOrigin};

use super::Cells;
use crate::draw::{Problem, Reader};
use crate::schedule::parts::length;

/// The cells of a member's frame, which the rule clears or writes.
const MEMBER_FRAME: [&str; 6] = ["Width", "Height", "PinX", "PinY", "LocPinX", "LocPinY"];

/// A part whose size the edit's data changed, with the place of its shape among the page's top-level ones.
#[derive(Clone, Copy, Debug)]
pub(super) enum Resized {
    /// A plant whose spacing is `inches` now (`None` for none).
    Plant { id: u32, index: u32, spacing: Option<f64> },
    /// A bed whose length and width are these now, where its rows hold positive numbers.
    Bed { id: u32, index: u32, length: Option<f64>, width: Option<f64> },
}

/// Whether the shape's own cell `name` is a value with no formula: a constant that stands in the way of the master's formula.
fn is_constant(shape: &Shape, name: &str) -> bool {
    shape.sheet.cell(name).is_some_and(|c| matches!(c.formula, FormulaSlot::Absent | FormulaSlot::NoFormula) && c.value.is_some())
}

/// Whether the master shape of the shape at `at` holds a formula in the cell `name`.
fn master_has_formula(res: &Resolver<'_>, at: &ShapeRef, name: &str) -> bool {
    let Ok(Some(step)) = res.master_step(at) else { return false };
    res.shape(&step.shape).and_then(|m| m.sheet.cell(name)).is_some_and(|c| matches!(c.formula, FormulaSlot::Local(_)))
}

/// The cells to clear on a part that has a master: the group's size, and its members' frames, where its own cells hide a formula of the master. Empty for a part that is already
/// driven by the formulas.
fn clears(res: &Resolver<'_>, at: &ShapeRef, group: &Shape) -> Vec<(ShapeRef, &'static str)> {
    if !(is_constant(group, "Width") && master_has_formula(res, at, "Width")) {
        return Vec::new();
    }
    let mut out: Vec<(ShapeRef, &'static str)> = ["Width", "Height"]
        .into_iter()
        .filter(|name| is_constant(group, name) && master_has_formula(res, at, name))
        .map(|name| (at.clone(), name))
        .collect();
    for (k, member) in group.children.iter().enumerate() {
        let Ok(k) = u32::try_from(k) else { break };
        let child = at.child(k);
        out.extend(
            MEMBER_FRAME
                .into_iter()
                .filter(|name| is_constant(member, name) && master_has_formula(res, &child, name))
                .map(|name| (child.clone(), name)),
        );
    }
    out
}

/// Clears the cells so that the master's formulas show again, and works out what reads them, all in one step.
fn clear(doc: &mut Document, page: u32, cells: Vec<(ShapeRef, &'static str)>) -> Result<(), Problem> {
    let mut batch = Vec::with_capacity(cells.len());
    let mut changed = Vec::with_capacity(cells.len());
    for (at, name) in cells {
        let (sheet, addr) = (SheetRef::Shape(at), CellAddr::direct(name));
        changed.push((sheet.clone(), addr.clone()));
        batch.push((sheet, CellWrite { addr, edit: CellEdit::ClearFormula, origin: WriteOrigin::AutomationForce }));
    }
    if batch.is_empty() {
        return Ok(());
    }
    doc.write_batch(batch).map_err(|e| Problem::failed(format!("a part's frame could not be restored: {e}")))?;
    crate::draw::drop_scale::recalculate(doc, page, changed)
}

/// Where a member of a plant stands in its group by the shares: `(PinX, PinY, Width, Height)` as shares of the group's size. The first member is the footprint, the last
/// the dates, the others the art.
fn plant_shares(at: usize, members: usize) -> (f64, f64, f64, f64) {
    if at == 0 && members > 1 {
        (0.5, 0.5, 1.0, 1.0)
    } else if at + 1 == members && members > 1 {
        (0.5, 0.2, 1.0, 0.4)
    } else {
        (0.5, 0.5, 0.6, 0.6)
    }
}

/// Queues the size of a part that has no master: the group's box as numbers, and its members by their shares of it.
fn sizes(reader: &Reader<'_>, doc: &Document, at: &ShapeRef, part: Resized, cells: &mut Cells) {
    let (id, want) = match part {
        Resized::Plant { id, spacing, .. } => (id, spacing.map(|s| (s, s))),
        Resized::Bed { id, length, width, .. } => (id, length.zip(width)),
    };
    let (Some((w, h)), Some(group)) = (want, doc.shape(at)) else { return };
    let sheet = SheetRef::Shape(at.clone());
    let (old_w, old_h) = (reader.number(&sheet, "Width"), reader.number(&sheet, "Height"));
    let mut put = |target: u32, shape: &Shape, name: &str, value: f64| {
        if is_constant(shape, name) && value.is_finite() {
            cells.put(target, CellAddr::direct(name), length(value));
        }
    };
    for (name, value) in [("Width", w), ("Height", h), ("LocPinX", w * 0.5), ("LocPinY", h * 0.5)] {
        put(id, group, name, value);
    }
    let (sx, sy) = (w / old_w, h / old_h);
    let members = group.children.iter().count();
    for (k, member) in group.children.iter().enumerate() {
        let (px, py, mw, mh) = match part {
            Resized::Plant { .. } => {
                let (px, py, mw, mh) = plant_shares(k, members);
                (px * w, py * h, mw * w, mh * h)
            }
            Resized::Bed { .. } => {
                let Ok(k) = u32::try_from(k) else { break };
                let inner = SheetRef::Shape(at.child(k));
                let n = |name: &str| reader.number(&inner, name);
                (n("PinX") * sx, n("PinY") * sy, n("Width") * sx, n("Height") * sy)
            }
        };
        for (name, value) in [("PinX", px), ("PinY", py), ("Width", mw), ("Height", mh), ("LocPinX", mw * 0.5), ("LocPinY", mh * 0.5)] {
            put(member.id, member, name, value);
        }
    }
}

/// Restores or writes the frames of the parts whose sizing data an edit changed. The writes count against what the edit may write.
pub(super) fn follow(doc: &mut Document, page: u32, parts: &[Resized], cells: &mut Cells) -> Result<(), Problem> {
    let mut cleared: Vec<(ShapeRef, &'static str)> = Vec::new();
    {
        let reader = Reader::new(doc);
        let res = Resolver::new(doc);
        for part in parts {
            let index = match *part {
                Resized::Plant { index, .. } | Resized::Bed { index, .. } => index,
            };
            let at = ShapeRef::top(Owner::Page(page), index);
            let Some(group) = doc.shape(&at) else { continue };
            if matches!(res.master_step(&at), Ok(Some(_))) {
                let more = clears(&res, &at, group);
                if cells.spend(more.len()) {
                    cleared.extend(more);
                }
            } else if is_constant(group, "Width") {
                sizes(&reader, doc, &at, *part, cells);
            }
        }
    }
    clear(doc, page, cleared)?;
    cells.commit(doc, page)?;
    Ok(())
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/solutions/garden/frames/tests.rs"]
mod tests;
