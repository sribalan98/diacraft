//! The phases of a merged sheet: the old shape's cells over the new instance's, its pin and sections, and the sheet made again.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Cells, Links, MAX_SECTIONS_PER_SHEET, Origin, Passthrough, Section, Sheet, Value};

use super::{EPS, Locks, Old, is_format, is_local, marker_free, note_step, number_of, put_cell, replaced, size_by_master};
use crate::draw::Problem;

/// A shape sized by its masters ((a)) takes its size from [`size_by_master`], and its local pin from the new master.
pub(super) fn copy_old_cells(
    cells: &mut Cells,
    old: &Old,
    base: Option<&Sheet>,
    new_numbers: &HashMap<&'static str, f64>,
    locks: Locks,
    keeps: (bool, bool),
) -> Result<(), Problem> {
    let held = &old.shape.sheet;
    let superseded = |name: &str| old.by_master.is_some() && matches!(name, "Width" | "Height" | "LocPinX" | "LocPinY");
    for (name, cell) in &held.cells {
        if cell.origin() != Origin::Local || (locks.format && is_format(name.as_str())) || superseded(name.as_str()) {
            continue;
        }
        put_cell(cells, name.clone(), cell.clone())?;
    }
    if let Some(at_master) = old.by_master {
        size_by_master(cells, old, base, new_numbers, keeps, at_master)?;
    }
    for (name, cell) in old.frozen.iter().filter(|(name, _)| !superseded(name)) {
        // A size the new master keeps as a formula under its lock (a group of compartments is as tall as its text) is the master's, whatever the old shape's was.
        if (*name == "Width" && keeps.0) || (*name == "Height" && keeps.1) {
            continue;
        }
        // A frame cell the old master supplied is written when the new master would give another result; the pin and the ends of a line always.
        let always = old.one_d || matches!(*name, "PinX" | "PinY");
        let differs = number_of(cell).zip(new_numbers.get(name)).is_none_or(|(was, now)| (was - now).abs() > EPS);
        if always || differs {
            put_cell(cells, CellName::new(name), cell.clone())?;
        }
    }
    Ok(())
}

/// What a changed shape holds of sections and style links of its own: the sections of the old shape that stay, then those of the new master's sheet that it has none of, and the links, which
/// are the new master's where the format is locked. It first works the pin of a group master's instance out as a number at the middle of its box, which follows the size the shape was given,
/// when the shape has no pin of its own to keep: it had none, or the new master's takes its place (`superseded`).
pub(super) fn pin_and_sections(cells: &mut Cells, old: &Old, base: Option<&Sheet>, locks: Locks) -> Result<(Vec<Arc<Section>>, Links), Problem> {
    let held = &old.shape.sheet;
    let superseded = |name: &str| old.by_master.is_some() && matches!(name, "Width" | "Height" | "LocPinX" | "LocPinY");
    for (pin, size, of) in [("LocPinX", "Width", "Width*0.5"), ("LocPinY", "Height", "Height*0.5")] {
        if let Some(b) = base
            && (superseded(pin) || !is_local(held, pin))
            && b.cell(pin).is_some_and(|c| !c.owns_formula())
            && let Some(length) = cells.get(size).and_then(number_of)
        {
            let mut half = Cell::with_formula(of, Some(Value::from_text(&crate::stencil::number_text(length / 2.0))));
            half.unit = Some(Arc::from("IN"));
            put_cell(cells, CellName::new(pin), half)?;
        }
    }
    let skip = |section: &Section| replaced(old, locks, section);
    let mut sections: Vec<Arc<Section>> = Vec::new();
    let mut seen: HashSet<(&str, Option<u32>)> = HashSet::new();
    for section in held.sections.iter().inspect(|_| note_step()).filter(|s| !skip(s)) {
        seen.insert((section.name.as_str(), section.ix));
        // The points a two-dimensional shape took from the new master are originals, so the marker of the points a doubling made (a row of its own `User`
        // section) goes with the points it named; the rest of the section stays.
        match marker_free(section, old.one_d) {
            Some(Some(without)) => sections.push(Arc::new(without)),
            Some(None) => {}
            None => sections.push(Arc::clone(section)),
        }
    }
    if let Some(b) = base {
        for section in b.sections.iter().inspect(|_| note_step()) {
            if seen.insert((section.name.as_str(), section.ix)) {
                if sections.len() >= MAX_SECTIONS_PER_SHEET {
                    return Err(Problem::failed(format!(
                        "the changed shape would hold more than {MAX_SECTIONS_PER_SHEET} sections of its own, the most a sheet holds: use a master with fewer, or take sections off the shape first"
                    )));
                }
                sections.push(Arc::clone(section));
            }
        }
    }
    let links = if locks.format {
        base.map(|b| b.links).unwrap_or_default()
    } else {
        let from = base.map(|b| b.links).unwrap_or_default();
        diacraft_doc::Links { line: held.links.line.or(from.line), fill: held.links.fill.or(from.fill), text: held.links.text.or(from.text) }
    };
    Ok((sections, links))
}

/// The sheet is made again from the shape's: each unknown node of the sheet stays after the cell or the section it followed (the sections the new master gives are new, whatever the
/// old ones were called).
pub(super) fn assemble_sheet(old: &Old, locks: Locks, cells: Cells, sections: Vec<Arc<Section>>, links: Links) -> Result<Sheet, Problem> {
    let held = &old.shape.sheet;
    let mut sheet = Sheet { links, cells, sections, raw: held.raw.clone(), passthrough: Passthrough::new(), ext: held.ext.clone() };
    sheet.take_places_of_where(held, |section| !replaced(old, locks, section));
    sheet.check_limits().map_err(|e| Problem::failed(format!("the changed shape would break a limit of a sheet: {e}")))?;
    Ok(sheet)
}
