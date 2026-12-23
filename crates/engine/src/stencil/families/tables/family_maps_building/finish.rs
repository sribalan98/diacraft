//! The finisher of the Building Plan stencils: what a master's shape holds besides what the generic build gives it (its outline, its connection
//! points, its dress and its catalogue rows).
//!
//! The rules are (M10), (M11: a menu item that mirrors the drawing turns a `User` cell over, which
//! `FlipX` or `FlipY` reads) and (item 7: a stair, a lift or the L-shaped countertop sizes itself from its Shape
//! Data, and a drop never writes over it); the text block is on [`block_cells`] and the handles on [`controls_section`].

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Row, RowKey, Section, Shape, Value};

use super::spec::{Extra, Handle, Sized};
use crate::stencil::{MasterSpec, Units, number_text, put};

/// The factor of the drop scale on the shape itself.
const FACTOR: &str = "IF(DropOnPageScale>0,DropOnPageScale,1)";

fn constant(text: &str) -> Cell {
    Cell::constant(Value::from_text(text))
}

fn points(pt: f64) -> Cell {
    Cell::constant(Value::from_text(&number_text(pt / 72.0))).with_unit("PT")
}

fn length_of(text: &str) -> Cell {
    Cell::with_formula(text, None).with_unit("IN")
}

fn string(text: &str) -> Cell {
    Cell::constant(Value::from_text(text)).with_unit("STR")
}

/// A number written with every digit, so that a formula's constant is what it says (a nine-place cache never recalculates).
fn digits(n: f64) -> String {
    let text = format!("{n}");
    if text.contains('e') { number_text(n) } else { text }
}

/// What a master of this family holds besides the generic build.
pub(super) fn finish(spec: &MasterSpec, extra: &Extra, units: Units, shape: &mut Shape) {
    let one_d = spec.is_fixed_1d();
    if !one_d {
        text_cells(extra, shape);
        block_cells(extra, shape);
    }
    if !extra.handles.is_empty() {
        let size = spec.size_in(units);
        let paper = spec.master_scale(units);
        let section = controls_section(extra.handles, size, |inches| paper.drawing_of(inches));
        Arc::make_mut(&mut shape.sheet).insert_section(usize::MAX, Arc::new(section));
    }
    hide_data(extra.hidden_data, shape);
    if let Some(sized) = extra.sized {
        self_sized(&sized, units, shape);
    }
    if extra.measure {
        super::evidence::finish(shape);
    }
    let sheet = Arc::make_mut(&mut shape.sheet);
    if let Some(cell) = extra.flip_x {
        put(&mut sheet.cells, "FlipX", Cell::with_formula(&format!("User.{cell}"), None).with_unit("BOOL"));
    }
    if let Some(cell) = extra.flip_y {
        put(&mut sheet.cells, "FlipY", Cell::with_formula(&format!("User.{cell}"), None).with_unit("BOOL"));
    }
}

/// Margins and alignment.
fn text_cells(extra: &Extra, shape: &mut Shape) {
    let sheet = Arc::make_mut(&mut shape.sheet);
    for (name, pt) in ["LeftMargin", "RightMargin", "TopMargin", "BottomMargin"].into_iter().zip(extra.margins) {
        put(&mut sheet.cells, name, points(pt));
    }
    put(&mut sheet.cells, "VerticalAlign", constant(&extra.align.1.to_string()));
    let mut row = Row { ix: Some(0), ..Row::default() };
    put(&mut row.cells, "HorzAlign", constant(&extra.align.0.to_string()));
    let mut section = Section::new("Paragraph", None);
    section.append_row(Arc::new(row));
    sheet.remove_sections(|s| s.name.as_str() == "Paragraph");
    sheet.insert_section(usize::MAX, Arc::new(section));
}

/// The text block as shares of the box (ours, M6): with the margins and the alignment the spec gives ([`text_cells`]), the
/// block where the spec gives one, written as formulas so that it follows a resize, and never narrower than the words it holds (`TEXTWIDTH`, which
/// reads the master's scale).
fn block_cells(extra: &Extra, shape: &mut Shape) {
    let Some([x, y, w, h]) = extra.block else { return };
    let cells = &mut Arc::make_mut(&mut shape.sheet).cells;
    for (name, text) in [
        ("TxtPinX", format!("Width*{}", digits(x))),
        ("TxtPinY", format!("Height*{}", digits(y))),
        // The block the spec gives is the empty one: words typed widen it, as the reference's measure of its text does (a block of a thousandth of an inch would put one letter on a line).
        ("TxtWidth", format!("MAX(TEXTWIDTH(TheText),Width*{})", digits(w))),
        ("TxtHeight", format!("MAX(TEXTHEIGHT(TheText,TxtWidth),Height*{})", digits(h))),
        ("TxtLocPinX", "TxtWidth*0.5".to_owned()),
        ("TxtLocPinY", "TxtHeight*0.5".to_owned()),
    ] {
        put(cells, name, length_of(&text));
    }
}

/// The formula of a handle's place on one axis: `of` is `Width` or `Height`, `share` its place, `size` the master's size on that axis in drawing units and `code`
/// its behaviour.
fn place(of: &str, share: f64, size: f64, code: u8) -> String {
    match code % 5 {
        2 => format!("{}*{FACTOR}", digits(share * size)),
        3 => format!("{of}*0.5+{}*{FACTOR}", digits((share - 0.5) * size)),
        4 => format!("{of}-{}*{FACTOR}", digits((1.0 - share) * size)),
        _ => format!("{of}*{}", digits(share)),
    }
}

/// The `Control` section (the element's name; a formula spells it `Controls`). `drawing` turns a length on the master's paper into its drawing units.
///
/// **Handles** (ours, M8): each handle the spec counts, in its row, at its place, with its two behaviour codes. Its place is a share
/// of the box for codes 0, 1, 5 and 6 and a length from the edge the code names otherwise, in the master's drawing units times
/// the drop factor. What a drag does was not seen: a handle moves nothing of the drawing.
fn controls_section(handles: &[Handle], (w, h): (f64, f64), drawing: impl Fn(f64) -> f64) -> Section {
    let mut section = Section::new("Control", None);
    for handle in handles {
        let x = place("Width", handle.x, w, handle.xcon);
        let y = if handle.y_inches { format!("{}*{FACTOR}", digits(drawing(handle.y))) } else { place("Height", handle.y, h, handle.ycon) };
        let mut row = Row { name: Some(Arc::from(handle.row)), ..Row::default() };
        for (cell, value) in [
            ("X", length_of(&x)),
            ("Y", length_of(&y)),
            ("XDyn", length_of(&format!("Controls.{}", handle.row))),
            ("YDyn", length_of(&format!("Controls.{}.Y", handle.row))),
            ("XCon", constant(&handle.xcon.to_string())),
            ("YCon", constant(&handle.ycon.to_string())),
            ("CanGlue", constant(if handle.glue { "1" } else { "0" })),
            ("Prompt", string(handle.tip)),
        ] {
            put(&mut row.cells, cell, value);
        }
        section.append_row(Arc::new(row));
    }
    section
}

/// A length of `mm` millimetres as a cell that shows millimetres.
fn millimetres(mm: f64) -> Cell {
    Cell::constant(Value::from_number(mm / 25.4).unwrap_or_else(|| Value::from_text("0"))).with_unit("MM")
}

/// The width and height of a master sized by its data, and the rows' defaults as lengths.
fn self_sized(sized: &Sized, units: Units, shape: &mut Shape) {
    let sheet = Arc::make_mut(&mut shape.sheet);
    // The US variant stands for the size its own file holds (a public sample's).
    let size_mm = match (units, sized.us_in) {
        (Units::Us, Some((w, h))) => (w * 25.4, h * 25.4),
        _ => sized.size_mm,
    };
    let rows = [(sized.width_row, size_mm.0)].into_iter().chain(sized.height_row.map(|row| (row, size_mm.1)));
    for (row, mm) in rows {
        let addr = CellAddr::in_row("Property", None, RowKey::name(row), "Value");
        if sheet.set_cell(&addr, millimetres(mm)).is_err() {
            debug_assert!(false, "no Shape Data row {row}");
        }
    }
    let side = |row: Option<&str>, mm: f64, least: f64| {
        let asked = row.map_or_else(|| digits(mm / 25.4), |row| format!("Prop.{row}"));
        format!("GUARD(MAX({asked}*{FACTOR},{}))", digits(least / 25.4))
    };
    put(&mut sheet.cells, "Width", length_of(&side(Some(sized.width_row), size_mm.0, sized.least_mm.0)));
    put(&mut sheet.cells, "Height", length_of(&side(sized.height_row, size_mm.1, sized.least_mm.1)));
}

/// `Invisible` 1 on the Shape Data rows the spec marks hidden.
fn hide_data(rows: &[&str], shape: &mut Shape) {
    if rows.is_empty() {
        return;
    }
    let sheet = Arc::make_mut(&mut shape.sheet);
    for section in sheet.sections.iter_mut().filter(|s| s.name.as_str() == "Property") {
        let section = Arc::make_mut(section);
        for held in section.rows.iter_mut() {
            if held.name.as_deref().is_some_and(|n| rows.contains(&n)) {
                put(&mut Arc::make_mut(held).cells, "Invisible", constant("1").with_unit("BOOL"));
            }
        }
    }
}
