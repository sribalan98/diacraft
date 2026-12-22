//! Portable text on DiaCraft's glued bends. See N5.
//! A reader can reroute the bend into a level frame with a signed height. Keep a displaced, chord-aligned
//! label's direction in the parent and its original block size while leaving its pin and live route alone.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{CellAddr, Document, FormulaSlot, Lookup, OdfShape, RowKey, SectionKey, Shape};

use super::hold::rewrite_list;
use super::{MAX_STEPS, TOO_BIG};

/// Only a numeric local angle of zero on a tilted chord belongs to this representation. Other turns are authored local rotations.
fn chord_heading(shape_angle: f64, text_angle: f64) -> Option<f64> {
    (text_angle == 0.0 && shape_angle != 0.0 && shape_angle.abs() <= std::f64::consts::PI).then_some(shape_angle)
}

/// A missing lookup is an unusable cell. A present numeric cell can itself have no formula.
fn has_native_text_cells<'a>(formula_at: impl Fn(&str) -> Option<Option<&'a str>>) -> bool {
    [
        ("Angle", Some("ATAN2(EndY-BeginY,EndX-BeginX)")),
        ("TxtWidth", Some("Width*1")),
        ("TxtHeight", Some("Height*1")),
        ("TxtLocPinX", Some("TxtWidth*0.5")),
        ("TxtLocPinY", Some("TxtHeight*0.5")),
        ("TxtPinX", None),
        ("TxtPinY", None),
        ("TxtAngle", None),
    ]
    .into_iter()
    .all(|(name, formula)| formula_at(name) == Some(formula))
}

fn fit_bend(shape: &Shape, marker: &CellAddr) -> Option<Shape> {
    let sheet = &shape.sheet;
    if shape.del
        || shape.master.is_some()
        || shape.master_shape.is_some()
        || shape.text.as_ref()?.parts.is_empty()
        || shape.ext.get().is_some_and(|ext| ext.odf != OdfShape::default())
        || !matches!(sheet.lookup(marker), Lookup::Found(cell) if cell.value.as_ref().and_then(diacraft_doc::Value::number) == Some(1.0))
        || sheet.cell("FlipX").is_some()
        || sheet.cell("FlipY").is_some()
    {
        return None;
    }
    let geometry = sheet.section(&SectionKey::new("Geometry", Some(0)))?;
    if geometry.del || geometry.rows.len() < 3 || !geometry.rows.iter().skip(1).all(|row| row.row_type.as_deref() == Some("LineTo")) {
        return None;
    }
    // Match the native connector defaults exactly. A guarded, inherited or edited formula is the author's to keep.
    let numeric_cell = |name: &str| {
        let cell = sheet.cell(name)?;
        cell.error.is_none().then_some(())?;
        let value = cell.value.as_ref()?.number().filter(|v| v.is_finite())?;
        Some((cell, value))
    };
    if !has_native_text_cells(|name| numeric_cell(name).map(|(cell, _)| cell.formula.text())) {
        return None;
    }
    let number = |name| numeric_cell(name).map(|(_, value)| value);
    if number("Height")? != 0.0 || number("TxtHeight")? != 0.0 || number("TxtWidth")? != number("Width")? {
        return None;
    }
    if number("TxtPinX")? == number("LocPinX")? && number("TxtPinY")? == number("LocPinY")? {
        return None;
    }
    let heading = chord_heading(number("Angle")?, number("TxtAngle")?)?;
    let mut copy = shape.clone();
    let cells = &mut Arc::make_mut(&mut copy.sheet).cells;
    cells.get_mut("TxtAngle")?.formula = FormulaSlot::Local(Arc::new(diacraft_formula::parse(&format!("({heading} rad)-Angle"))));
    cells.get_mut("TxtWidth")?.formula = FormulaSlot::Absent;
    cells.get_mut("TxtHeight")?.formula = FormulaSlot::Absent;
    Some(copy)
}

/// Fit only shapes with both native endpoint links. Page and shape IDs remain local to each page.
pub(crate) fn for_vsdx(doc: &Document, rewrite_pages: bool) -> Result<Option<Document>, &'static str> {
    if !rewrite_pages {
        return Ok(None);
    }
    let marker = CellAddr::in_row("User", None, RowKey::name("DiaCraftRoute"), "Value");
    let mut out: Option<Document> = None;
    let mut steps = 0u64;
    for (at, page) in doc.pages.iter().enumerate() {
        steps = steps.saturating_add(page.connects.len() as u64);
        if steps > MAX_STEPS {
            return Err(TOO_BIG);
        }
        let mut ends = HashMap::<u32, u8>::new();
        for link in page.connects.iter() {
            let end = match link.from_cell.as_deref() {
                Some("BeginX") => 1,
                Some("EndX") => 2,
                _ => continue,
            };
            *ends.entry(link.from_sheet).or_default() |= end;
        }
        if ends.is_empty() {
            continue;
        }
        let mut fit = |shape: &Shape| {
            if ends.get(&shape.id) != Some(&3) {
                return None;
            }
            fit_bend(shape, &marker)
        };
        if let Some(shapes) = rewrite_list(&page.shapes, &mut fit, &mut steps, 0)? {
            let mut page = (**page).clone();
            page.shapes = shapes;
            // `at` is an existing index in the shared page list of the copy.
            let _ = out.get_or_insert_with(|| doc.clone()).pages.set(at, Arc::new(page));
        }
    }
    Ok(out)
}

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/engine/src/io/across/connector_text/kani_proofs.rs"]
mod kani_proofs;
