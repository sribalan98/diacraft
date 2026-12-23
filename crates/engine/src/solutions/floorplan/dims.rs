//! Dimensions tied to walls.
//!
//! **Add a Dimension** drops the Controller dimension of the wall's stencil (Walls, Doors and Windows for its walls; Walls, Shell and Structure for the others) and writes its ends
//! as formulas of the wall's (`Sheet.<id>!BeginX` and the rest), out from the wall's line to the left of its way by the band's side and one height of the dimension, and its pin,
//! width and angle as formulas of its own ends, as a one-dimensional shape of a file has them; its text is a field of its width. The wall then carries it: a move, a turn or a new
//! length of the wall moves the dimension, and its text shows the new length.
//!
//! **A length typed into it** (`shape.set_text`): a number and a length unit (`4 m`, `3500 mm`, `12 ft`, `96 in`), or a bare number in the page's drawing unit, more than 0. The
//! wall it is tied to takes that length (`shape.set_length`'s rule: the end that is not glued moves, along the wall's way), and the text the dimension shows is its field again.

use std::collections::HashSet;

use diacraft_doc::{CellAddr, Document, FormulaSlot, Owner, SheetRef};
use diacraft_units::{Measure, Unit, parse_unit};

use super::Kind;
use super::formula;
use super::kinds::kind_on_page;
use super::walls::digits;
use crate::draw::fields::{Env, insert_field, plan};
use crate::draw::{Follow, Problem, Reader, drop_shape_from, require_shape, set_length, settle, sheet_refs, write_cells};
use crate::stencil::{find_master, stencil_of_guid};

/// The longest text read as a length.
const MAX_TYPED: usize = 64;

/// The Controller dimension of the stencil of the wall at `at`, and that stencil.
fn dimension_master(doc: &Document, at: &diacraft_doc::ShapeRef) -> (&'static str, &'static str) {
    let stencil = doc
        .shape(at)
        .and_then(|s| s.master)
        .and_then(|m| doc.master(m))
        .and_then(|m| m.raw.get("BaseID").or(m.unique_id.as_deref()).and_then(stencil_of_guid));
    match stencil {
        Some("walls-doors-windows") => ("walls-doors-windows.controller-dimension", "walls-doors-windows"),
        _ => ("walls-shell-structure.controller-dimension", "walls-shell-structure"),
    }
}

/// Add a Dimension.
pub(super) fn add_dimension(doc: &mut Document, page: u32, id: u32) -> Result<(), Problem> {
    let at = require_shape(doc, page, id)?;
    let sheet = SheetRef::Shape(at.clone());
    let reader = Reader::new(doc);
    if !reader.is_one_d(&sheet) || at.path.len() != 1 {
        return Err(Problem::bad(format!("shape {id} is not a wall on the page drawn along a line")));
    }
    let number = |cell: &str| reader.number(&sheet, cell);
    let (bx, by, ex, ey, height, line_y) = (number("BeginX"), number("BeginY"), number("EndX"), number("EndY"), number("Height"), number("LocPinY"));
    if ![bx, by, ex, ey, height, line_y].iter().all(|v| v.is_finite()) {
        return Err(Problem::failed(format!("wall {id} has an end that is not a number")));
    }
    let (master_id, stencil) = dimension_master(doc, &at);
    let spec = find_master(master_id).ok_or_else(|| Problem::failed("the Controller dimension is not in the built-in stencils"))?;
    let before = doc.clone();
    let way = (ey - by).atan2(ex - bx);
    let dropped = drop_shape_from(doc, page, spec, ((bx + ex) / 2.0, (by + ey) / 2.0), 0, Follow::Page, Some(stencil))?;
    let dim = dropped.id;
    let dim_at = require_shape(doc, page, dim)?;
    let dim_sheet = SheetRef::Shape(dim_at.clone());
    // The dimension's line is one of its heights out from the band's left side.
    let out = dropped.height.max(0.0);
    let w = format!("Sheet.{id}!");
    let a = format!("ATAN2({w}EndY-{w}BeginY,{w}EndX-{w}BeginX)");
    let off = format!("({w}Height-{w}LocPinY+{})", digits(out));
    let off_value = height - line_y + out;
    let (sin, cos) = way.sin_cos();
    let (b, e) = ((bx - sin * off_value, by + cos * off_value), (ex - sin * off_value, ey + cos * off_value));
    let length = (e.0 - b.0).hypot(e.1 - b.1);
    // The lengths show in the page's drawing unit, and so does the field of the width: its picture casts the length to that unit (`<,MM>0.## u`).
    let unit = drawing_unit(doc, page).code();
    let writes = vec![
        (dim_sheet.clone(), CellAddr::direct("BeginX"), formula(&format!("{w}BeginX-SIN({a})*{off}"), b.0, unit)),
        (dim_sheet.clone(), CellAddr::direct("BeginY"), formula(&format!("{w}BeginY+COS({a})*{off}"), b.1, unit)),
        (dim_sheet.clone(), CellAddr::direct("EndX"), formula(&format!("{w}EndX-SIN({a})*{off}"), e.0, unit)),
        (dim_sheet.clone(), CellAddr::direct("EndY"), formula(&format!("{w}EndY+COS({a})*{off}"), e.1, unit)),
        (dim_sheet.clone(), CellAddr::direct("PinX"), formula("(BeginX+EndX)/2", (b.0 + e.0) / 2.0, unit)),
        (dim_sheet.clone(), CellAddr::direct("PinY"), formula("(BeginY+EndY)/2", (b.1 + e.1) / 2.0, unit)),
        (dim_sheet.clone(), CellAddr::direct("Width"), formula("SQRT((EndX-BeginX)*(EndX-BeginX)+(EndY-BeginY)*(EndY-BeginY))", length, unit)),
        (dim_sheet.clone(), CellAddr::direct("Angle"), formula("ATAN2(EndY-BeginY,EndX-BeginX)", way, "DEG")),
    ];
    write_cells(doc, writes)?;
    settle(doc, &before, page, &[dim], &[])?;
    let field = plan(doc, &dim_at, "geometry", Some("width"), None, Some(&format!("<,{unit}>0.## u")))?;
    insert_field(doc, page, dim, None, &field, &Env::none())?;
    Ok(())
}

/// After an edit: the text of each dimension of the page that shows a field is worked out again, so that a dimension a wall's change moved shows its new length (a field
/// is worked out by an edit only for the shapes whose cells the edit wrote).
pub(super) fn refresh(doc: &mut Document, page: u32, masters: &std::collections::HashMap<u32, Kind>) -> Result<(), Problem> {
    let dims: Vec<u32> = super::kinds::on_page(doc, page, masters)
        .into_iter()
        .filter(|(_, shape, kind)| *kind == Kind::Dimension && shape.text.is_some())
        .map(|(_, shape, _)| shape.id)
        .collect();
    if dims.is_empty() {
        return Ok(());
    }
    crate::draw::fields::refresh(doc, crate::draw::fields::Scope::Shapes(page, &dims), &Env::none(), false).map(|_| ())
}

/// The wall the dimension `id` is tied to: the shape its `BeginX` names, when that is a one-dimensional shape on the page.
fn tied_wall(doc: &Document, page: u32, id: u32) -> Option<u32> {
    let at = doc.find_shape(Owner::Page(page), id)?;
    let FormulaSlot::Local(formula) = &doc.shape(&at)?.sheet.cell("BeginX")?.formula else { return None };
    let named: HashSet<u32> = sheet_refs(&formula.source).into_iter().map(|(_, _, n)| n).collect();
    let reader = Reader::new(doc);
    named.into_iter().find(|n| doc.find_shape(Owner::Page(page), *n).is_some_and(|w| w.path.len() == 1 && reader.is_one_d(&SheetRef::Shape(w))))
}

/// The page's drawing unit: the unit its `DrawingScale` shows, else the inch.
fn drawing_unit(doc: &Document, page: u32) -> Unit {
    doc.page(page)
        .and_then(|p| p.sheet.cell("DrawingScale"))
        .and_then(|c| c.unit.as_deref())
        .and_then(parse_unit)
        .filter(|u| u.measure() == Measure::Length)
        .unwrap_or(Unit::Inch)
}

/// The length a text says, in inches of the drawing: a number, then a length unit or none (the page's drawing unit). `None` for anything else, a length that is not more than 0
/// among them.
pub(super) fn length_of(text: &str, unit: Unit) -> Option<f64> {
    let text = text.trim();
    if text.is_empty() || text.len() > MAX_TYPED {
        return None;
    }
    let split = text.find(|c: char| !(c.is_ascii_digit() || c == '.')).unwrap_or(text.len());
    let (number, rest) = text.split_at(split);
    let value: f64 = number.parse().ok()?;
    let unit = if rest.trim().is_empty() { unit } else { parse_unit(rest.trim()).filter(|u| u.measure() == Measure::Length)? };
    let inches = unit.to_internal(value);
    (inches.is_finite() && inches > 0.0).then_some(inches)
}

/// A length typed into a Controller dimension tied to a wall: the wall takes it, and `true` says the text was taken so; `false` for any other shape or text, which
/// the caller sets as text.
pub(crate) fn typed_length(doc: &mut Document, page: u32, id: u32, text: &str) -> Result<bool, Problem> {
    if kind_on_page(doc, page, id) != Some(Kind::Dimension) {
        return Ok(false);
    }
    let Some(wall) = tied_wall(doc, page, id) else { return Ok(false) };
    let Some(length) = length_of(text, drawing_unit(doc, page)) else { return Ok(false) };
    // The length is the wall's: a wall on a locked layer keeps it.
    crate::draw::layers::refuse_locked(doc, page, &[wall])?;
    set_length(doc, page, wall, length)?;
    Ok(true)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/solutions/floorplan/dims/unit_tests.rs"]
mod unit_tests;
