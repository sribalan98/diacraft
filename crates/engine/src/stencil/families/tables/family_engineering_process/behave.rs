//! What the mechanical and process engineering masters do besides their look: the Shape Data rows the specs keep hidden or hold as lengths, a
//! fastener drawn to its thread, a label that grows to its text, and the picture of a report master.
//!
//! The rules are (M10), (the proportions each standard size gives are not known,
//! Q5, so the drop's stand); Resize Shape with Text is on [`after`].

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, RowKey, Shape, Sheet, Value};

use super::look::Eng;
use crate::stencil::MasterSpec;
use crate::stencil::family_general::figure::{Facts, Kind, Pen, apply};
use crate::stencil::meta::Units;
use crate::stencil::number_text;

const MM_PER_INCH: f64 = 25.4;

/// The facts a report master's picture is drawn with: no points, handles or rows of its own.
static REPORT: Facts = Facts {
    id: "",
    name: "",
    imported: "",
    place: 0,
    reference_place: 0,
    kind: Kind::TwoD,
    metric_mm: (40.0, 20.0),
    us_in: None,
    vector_mm: None,
    points: &[],
    handles: &[],
    locks: &[],
    actions: &[],
    user: &[],
    search: "",
};

/// The table a report master's tile shows: a frame, a heading row and three columns of rows.
const TABLE: &str = "R 0 0 1 1; M 0 .78 L 1 .78; M 0 .56 L 1 .56; M 0 .34 L 1 .34; M 0 .12 L 1 .12; M .3 0 L .3 1; M .65 0 L .65 1";

/// Writes a cell of a master being built. The names are the builder's own, so the model refuses none.
fn put(sheet: &mut Sheet, addr: &CellAddr, cell: Cell) {
    let written = sheet.set_cell(addr, cell);
    debug_assert!(written.is_ok(), "{written:?}");
}

/// The US data of the two assembly masters whose US variant the part and assembly pages measured: row and inches.
fn us_rows(id: &str) -> &'static [(&'static str, f64)] {
    match id {
        "me-fasteners-1.hex-head" => &[("Diameter", 0.25), ("Length", 0.75), ("ThreadLen", 0.625)],
        "me-springs-bearings.helical-spring" => &[("Diam", 1.0), ("Diam1", 0.75), ("Len", 1.5)],
        _ => &[],
    }
}

/// The formulas of a fastener drawn from its data: the chosen thread's diameter (`User.SizeD`, inches), and the height and width that follow it and the length row, times
/// the factor of a drop beyond the range of eight. `None` for a master with no metric thread list.
fn size_formulas(eng: &Eng, data: &[crate::stencil::dress::FieldDef]) -> Option<Vec<(CellAddr, String, Option<&'static str>)>> {
    use crate::stencil::dress::FieldKind;
    use crate::stencil::group_master::{Factor, drop_factor};
    let thread = data.iter().find(|f| matches!(f.kind, FieldKind::FixedList(items) if items.starts_with('M')))?;
    let FieldKind::FixedList(items) = thread.kind else { return None };
    let sizes: Vec<f64> = items.split(';').map(|t| t.trim().trim_start_matches('M').parse::<f64>().unwrap_or(f64::NAN)).collect();
    if sizes.iter().any(|v| !v.is_finite() || *v <= 0.0) {
        return None;
    }
    let chosen = sizes.iter().position(|mm| format!("M{}", number_text(*mm)) == thread.value)?;
    let d0 = sizes.get(chosen).copied()? / MM_PER_INCH;
    let at = format!("LOOKUP(Prop.{},\"{}\")", thread.row, items.replace('"', ""));
    // The diameter of the chosen size in inches: the list's numbers are millimetres; a value not in the list keeps the drop's.
    let mut d = number_text(d0);
    for (k, mm) in sizes.iter().enumerate().rev() {
        d = format!("IF({at}={k},{},{d})", number_text(mm / MM_PER_INCH));
    }
    let factor = drop_factor(Factor::Shape);
    let (w0, h0) = (eng.facts.metric_mm.0 / MM_PER_INCH, eng.facts.metric_mm.1 / MM_PER_INCH);
    let mut out = vec![
        (CellAddr::in_row("User", None, RowKey::name("SizeD"), "Value"), d, None),
        (CellAddr::direct("Height"), format!("User.SizeD*{}*{factor}", number_text(h0 / d0)), Some("IN")),
    ];
    let length = super::tables::length_rows(eng.facts.id).iter().find(|(row, _)| *row == "Length").copied();
    let width = match length {
        Some((row, l0)) if l0 > 0.0 => format!("Prop.{row}*{}*{factor}", number_text(w0 / (l0 / MM_PER_INCH))),
        _ => format!("User.SizeD*{}*{factor}", number_text(w0 / d0)),
    };
    out.push((CellAddr::direct("Width"), width, Some("IN")));
    // The number row of the thread's diameter, where the part has one, follows the choice.
    if let Some(row) = data.iter().find(|f| matches!(f.kind, FieldKind::Number) && f.label == thread.label) {
        out.push((CellAddr::in_row("Property", None, RowKey::name(row.row), "Value"), "User.SizeD".to_owned(), Some("MM")));
    }
    Some(out)
}

/// What the family writes after the look.
///
/// **Fit to text** (ours): a bubble or label whose menu has Resize Shape with Text grows to its text while that item is ticked
/// (`User.ResizeWithText`): its width is the text's width, never less than the drop's, and a round bubble keeps its height equal to its width.
/// Unticked, the shape keeps the size it has.
pub(in crate::stencil) fn after(spec: &MasterSpec, eng: &Eng, units: Units, shape: &mut Shape) {
    let id = eng.facts.id;
    let data = spec.catalog().map_or(&[][..], |c| c.data);
    // The US file of a measured assembly master holds inch rows, which no metric thread list draws.
    let sized = if units == Units::Us && !us_rows(id).is_empty() { None } else { size_formulas(eng, data) };
    let sheet = Arc::make_mut(&mut shape.sheet);
    for row in super::tables::hidden_rows(id) {
        put(sheet, &CellAddr::in_row("Property", None, RowKey::name(row), "Invisible"), Cell::constant(Value::from_text("1")).with_unit("BOOL"));
    }
    for (row, millimetres) in super::tables::length_rows(id) {
        let inches = millimetres / MM_PER_INCH;
        let value = Value::from_number(inches).unwrap_or_else(|| Value::from_text("0"));
        put(sheet, &CellAddr::in_row("Property", None, RowKey::name(row), "Value"), Cell::constant(value).with_unit("MM"));
    }
    if units == Units::Us {
        for (row, inches) in us_rows(id) {
            let value = Value::from_number(*inches).unwrap_or_else(|| Value::from_text("0"));
            put(sheet, &CellAddr::in_row("Property", None, RowKey::name(row), "Value"), Cell::constant(value).with_unit("IN"));
        }
    }
    // The shape follows its text while the menu's tick is on.
    let fit = spec.catalog().and_then(|c| {
        c.actions.iter().find_map(|a| match a.does {
            Some(crate::draw::actions::Behaviour::Toggle { cell: crate::draw::actions::Local::User(name) })
                if name.trim_start_matches('_') == "ResizeWithText" =>
            {
                Some(name)
            }
            _ => None,
        })
    });
    if let Some(cell) = fit {
        let (w, h) = (eng.facts.metric_mm.0 / MM_PER_INCH, eng.facts.metric_mm.1 / MM_PER_INCH);
        let wide = format!("MAX(TEXTWIDTH(TheText),{})", super::look::fixed(w));
        let tall = if (w - h).abs() < 1e-9 { format!("+SETF(GETREF(Height),{wide})") } else { String::new() };
        let formula = format!("IF(User.{cell},SETF(GETREF(Width),{wide}){tall},0)");
        put(sheet, &CellAddr::in_row("User", None, RowKey::name("FitText"), "Value"), Cell::with_formula(&formula, None));
    }
    for (addr, formula, unit) in sized.into_iter().flatten() {
        let cell = Cell::with_formula(&formula, None);
        put(sheet, &addr, unit.map_or(cell.clone(), |u| cell.with_unit(u)));
    }
}

/// Draws a report master's picture over its placeholder.
pub(in crate::stencil) fn report_picture(shape: &mut Shape) {
    let mut pen = Pen::new(&REPORT);
    for path in super::kit::paths(TABLE, 2.0) {
        pen.path(path);
    }
    pen.line_points(0.5);
    apply(pen, shape);
}
