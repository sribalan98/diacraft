//! The House of Quality's matrices, label blocks and roof.
//!
//! * Our rule: "a resize of a house or a block changes its count of rows or columns, never the size of a cell": a part with columns holds `User.numCols` and draws that
//!   many cells of `User.wCol`, and its `Width` is `User.numCols*User.wCol`. A resize writes a number into `Width` in place of the formula; `User.ColFit` depends on `Width` and sets the count
//!   to the whole number of cells nearest that width (`SETF`, at least 1 and at most [`MAX_CELLS`]) and gives `Width` its formula back, so the width is again a whole number of cells. Rows are
//!   the same with `numRows`, `hRow`, `Height` and `RowFit`. Add Row, Subtract Row, Add Column and Subtract Column step the count (the `Step`), and the size follows. A cell's size is
//!   the part's `wCol` and `hRow`, which no resize writes. One edit is one undo step.
//! * **One member** (ours, M18): the cells, the label blocks and the roof are one member of rules drawn from those counts: a rule past the count lies on the edge, so the part shows exactly its
//!   cells. The row labels stand left of the matrix, as wide as its handle `wRowLabels` says, and the column labels above it, as high as `hColLabels` says, as the spec places those handles.

use std::sync::Arc;

use diacraft_doc::{Cell, Section, Shape, ShapeList, ShapeType, Sheet};

use super::finish::{controls_section, hide_data, length_of};
use super::spec::{Extra, MAX_CELLS};
use crate::stencil::{MASTER_SHAPE_ID, flagged_section, plain, put, row};

/// A part of the house: what its member draws.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::stencil) enum Part {
    /// Complete: the matrix, both label blocks and the roof.
    Complete,
    /// Matrix: the cells alone.
    Matrix,
    /// Rows and columns: the matrix and both label blocks.
    RowsAndColumns,
    /// Row block: the matrix and the row labels.
    RowBlock,
    /// Column block: the matrix and the column labels above it (the reference turns a row block on drop, M8; DiaCraft draws it upright, so that an `.odg` save writes it).
    ColumnBlock,
    /// Row labels: a stack of label boxes.
    RowLabels,
    /// Column labels, upright (`false`) or slanted.
    ColumnLabels,
    /// Correlation matrix: the roof alone.
    Roof,
    /// A row of cells with its label box at the left.
    Row,
    /// A column: a row of cells with its label box above it (the reference turns a row on drop, M8; DiaCraft draws it upright).
    Column,
}

/// One stroke from `a` to `b`, each a pair of formulas.
type Stroke = [(String, String); 2];

impl Part {
    fn has_rows(self) -> bool {
        matches!(self, Part::Complete | Part::Matrix | Part::RowsAndColumns | Part::RowBlock | Part::ColumnBlock | Part::RowLabels)
    }

    fn has_columns(self) -> bool {
        !matches!(self, Part::RowLabels)
    }

    fn grid(self) -> bool {
        matches!(self, Part::Complete | Part::Matrix | Part::RowsAndColumns | Part::RowBlock | Part::ColumnBlock | Part::Row | Part::Column)
    }
}

/// A formula of the group's `User` cell `name`, read from a member.
fn user(name: &str) -> String {
    format!("Sheet.5!User.{name}")
}

/// The group's `User` rows that make it grow by whole cells, beside the spec's: a resize writes a number into `Width` or `Height` in place of its formula, and the row that
/// depends on it sets the count to the whole number of cells nearest that size and gives the cell its formula back.
fn growth_rows(part: Part) -> Vec<(&'static str, String)> {
    let mut fits = Vec::new();
    if part.has_columns() {
        fits.push((
            "ColFit",
            format!("DEPENDSON(Width)+SETF(GETREF(User.numCols),MAX(1,MIN({MAX_CELLS},ROUND(Width/User.wCol,0))))+SETF(GETREF(Width),\"User.numCols*User.wCol\")"),
        ));
    }
    if part.has_rows() {
        fits.push((
            "RowFit",
            format!("DEPENDSON(Height)+SETF(GETREF(User.numRows),MAX(1,MIN({MAX_CELLS},ROUND(Height/User.hRow,0))))+SETF(GETREF(Height),\"User.numRows*User.hRow\")"),
        ));
    }
    fits
}

/// Puts `rows` into the `User` section, after the spec's rows, and the spec's row of the same name is replaced.
fn put_user(sheet: &mut Sheet, rows: Vec<(&'static str, String)>) {
    let at = match sheet.sections.iter().position(|s| s.name.as_str() == "User" && s.ix.is_none()) {
        Some(at) => at,
        None => sheet.insert_section(usize::MAX, Arc::new(Section::new("User", None))),
    };
    let Some(section) = sheet.sections.get_mut(at).map(Arc::make_mut) else { return };
    for (name, formula) in rows {
        let cell = Cell::with_formula(&formula, None);
        let mut made = diacraft_doc::Row { name: Some(Arc::from(name)), ..diacraft_doc::Row::default() };
        put(&mut made.cells, "Value", cell);
        let made = Arc::new(made);
        match section.rows.iter().position(|r| r.name.as_deref() == Some(name)) {
            Some(found) => {
                if let Some(kept) = section.rows.get_mut(found) {
                    *kept = made;
                }
            }
            None => section.append_row(made),
        }
    }
}

/// The rules of the part, in the member's frame (the group's box).
fn strokes(part: Part) -> Vec<Stroke> {
    let (w, h, cols, rows) = (user("wCol"), user("hRow"), user("numCols"), user("numRows"));
    // A rule past the count is drawn as nothing: both its ends at its start.
    let while_k = |k: u16, count: &str, value: &str, none: &str| format!("IF({k}<{count},{value},{none})");
    let mut out: Vec<Stroke> = Vec::new();
    let level = |y: String, x0: String, x1: String| -> Stroke { [(x0, y.clone()), (x1, y)] };
    let upright = |x: String, y0: String, y1: String| -> Stroke { [(x.clone(), y0), (x, y1)] };
    let n = MAX_CELLS;
    if part.grid() {
        out.push(level("0".into(), "0".into(), "Width".into()));
        out.push(level("Height".into(), "0".into(), "Width".into()));
        out.push(upright("0".into(), "0".into(), "Height".into()));
        out.push(upright("Width".into(), "0".into(), "Height".into()));
        for k in 1..n {
            out.push(upright(format!("MIN(Width,{k}*{w})"), "0".into(), while_k(k, &cols, "Height", "0")));
            if part.has_rows() {
                out.push(level(format!("MAX(0,Height-{k}*{h})"), "0".into(), while_k(k, &rows, "Width", "0")));
            }
        }
    }
    // The row labels: from the place of the label handle to the matrix's left edge.
    let left = match part {
        Part::Complete | Part::RowsAndColumns | Part::RowBlock => Some("Sheet.5!Controls.wRowLabels"),
        Part::Row => Some("Sheet.5!Controls.wRowLabel"),
        _ => None,
    };
    if let Some(left) = left {
        let left = left.to_owned();
        out.push(level("0".into(), left.clone(), "0".into()));
        out.push(level("Height".into(), left.clone(), "0".into()));
        out.push(upright(left.clone(), "0".into(), "Height".into()));
        if part.has_rows() {
            for k in 1..n {
                out.push(level(format!("MAX(0,Height-{k}*{h})"), while_k(k, &rows, &left, "0"), "0".into()));
            }
        }
    }
    // The column labels above the matrix: as high as the handle `hColLabels` says, or, for a column block and a column (which the reference turns on drop and DiaCraft draws upright),
    // as high as their label handle is far left of the matrix.
    let top = match part {
        Part::Complete | Part::RowsAndColumns => Some("Sheet.5!Controls.hColLabels.Y".to_owned()),
        Part::ColumnBlock => Some("Height-Sheet.5!Controls.wRowLabels".to_owned()),
        Part::Column => Some("Height-Sheet.5!Controls.wRowLabel".to_owned()),
        _ => None,
    };
    if let Some(top) = top {
        out.push(level(top.clone(), "0".into(), "Width".into()));
        out.push(upright("0".into(), "Height".into(), top.clone()));
        out.push(upright("Width".into(), "Height".into(), top.clone()));
        for k in 1..n {
            out.push(upright(format!("MIN(Width,{k}*{w})"), "Height".into(), while_k(k, &cols, &top, "Height")));
        }
        if part == Part::Complete {
            // The roof over the column labels: a triangle of diamond cells, its sides at 45°.
            roof(&mut out, &top, &w, &cols);
        }
    }
    match part {
        Part::RowLabels => {
            out.push(level("0".into(), "0".into(), "Width".into()));
            out.push(level("Height".into(), "0".into(), "Width".into()));
            out.push(upright("0".into(), "0".into(), "Height".into()));
            out.push(upright("Width".into(), "0".into(), "Height".into()));
            for k in 1..n {
                out.push(level(format!("MAX(0,Height-{k}*{h})"), "0".into(), while_k(k, &rows, "Width", "0")));
            }
        }
        Part::ColumnLabels => {
            // Boxes leaning by the angle `User.angSkew` makes with the base.
            let lean = format!("Height*COS({})/SIN({})", user("angSkew"), user("angSkew"));
            out.push(level("0".into(), "0".into(), "Width".into()));
            out.push(level("Height".into(), lean.clone(), format!("Width+{lean}")));
            for k in 0..n {
                let x = format!("MIN(Width,{k}*{w})");
                let end_x = format!("IF({k}<={cols},{x}+{lean},{x})");
                out.push([(x.clone(), "0".into()), (end_x, format!("IF({k}<={cols},Height,0)"))]);
            }
        }
        Part::Roof => roof(&mut out, "0", &w, &cols),
        _ => {}
    }
    out
}

/// The roof's rules: the two sides of a triangle on the base at `base` (a formula of y) as wide as the part, and the rules that make its diamond cells, one pair for each column but the last.
fn roof(out: &mut Vec<Stroke>, base: &str, w: &str, cols: &str) {
    let y = |up: String| if base == "0" { up } else { format!("{base}+{up}") };
    out.push([("0".into(), y("0".into())), ("Width*0.5".into(), y("Width*0.5".into()))]);
    out.push([("Width".into(), y("0".into())), ("Width*0.5".into(), y("Width*0.5".into()))]);
    for k in 1..MAX_CELLS {
        let a = format!("MIN(Width,{k}*{w})");
        let end = |value: String, none: &str| format!("IF({k}<{cols},{value},{none})");
        out.push([(a.clone(), y("0".into())), (end(format!("(Width+{a})*0.5"), &a), y(end(format!("(Width-{a})*0.5"), "0")))]);
        out.push([(a.clone(), y("0".into())), (end(format!("{a}*0.5"), &a), y(end(format!("{a}*0.5"), "0")))]);
    }
}

/// The member that draws the part's rules: the group's whole box.
fn grid_member(id: u32, part: Part) -> Shape {
    let mut sheet = Sheet { links: diacraft_doc::Links { line: Some(0), fill: Some(0), text: Some(0) }, ..Sheet::default() };
    let cells = &mut sheet.cells;
    for (name, text) in [("PinX", "Sheet.5!Width*0.5"), ("PinY", "Sheet.5!Height*0.5"), ("Width", "Sheet.5!Width"), ("Height", "Sheet.5!Height")] {
        put(cells, name, length_of(&format!("GUARD({text})")));
    }
    put(cells, "LocPinX", length_of("Width*0.5"));
    put(cells, "LocPinY", length_of("Height*0.5"));
    for flat in ["Angle", "FlipX", "FlipY", "ResizeMode"] {
        put(cells, flat, plain(0.0));
    }
    put(cells, "Rounding", plain(0.0));
    // The cells' paper behind the rules, where the part has cells.
    let mut paper = flagged_section(0, true);
    put(&mut paper.cells, "NoLine", plain(1.0));
    for (n, (x, y)) in [("0", "0"), ("Width", "0"), ("Width", "Height"), ("0", "Height"), ("0", "0")].iter().enumerate() {
        let kind = if n == 0 { "MoveTo" } else { "LineTo" };
        paper.append_row(row(u32::try_from(n + 1).unwrap_or(1), Some(kind), vec![("X", length_of(x)), ("Y", length_of(y))]));
    }
    sheet.insert_section(usize::MAX, Arc::new(paper));
    let mut section = flagged_section(1, false);
    let mut ix = 0u32;
    for [(x0, y0), (x1, y1)] in strokes(part) {
        for (kind, x, y) in [("MoveTo", x0, y0), ("LineTo", x1, y1)] {
            ix += 1;
            section.append_row(row(ix, Some(kind), vec![("X", length_of(&x)), ("Y", length_of(&y))]));
        }
    }
    sheet.insert_section(usize::MAX, Arc::new(section));
    let name: Arc<str> = Arc::from("Cells");
    Shape { id, name: Some(Arc::clone(&name)), name_u: Some(name), kind: ShapeType::Shape, sheet: Arc::new(sheet), ..Shape::new(id) }
}

/// The part's shape: a group of the rules' member and the words' member, sized by its counts.
pub(super) fn finish(part: Part, extra: &Extra, (w, h): (f64, f64), shape: &mut Shape) {
    let sheet = Arc::make_mut(&mut shape.sheet);
    put_user(sheet, growth_rows(part));
    if part.has_columns() {
        put(&mut sheet.cells, "Width", length_of("User.numCols*User.wCol"));
    }
    if part.has_rows() {
        put(&mut sheet.cells, "Height", length_of("User.numRows*User.hRow"));
    }
    put(&mut sheet.cells, "IsTextEditTarget", plain(0.0));
    if !extra.handles.is_empty() {
        sheet.insert_section(usize::MAX, Arc::new(controls_section(extra.handles, (w, h))));
    }
    sheet.remove_sections(|s| matches!(s.name.as_str(), "Character" | "Paragraph"));
    let grid = grid_member(MASTER_SHAPE_ID + 1, part);
    let words = super::pictures::text_member(MASTER_SHAPE_ID + 2, extra);
    *shape = Shape { kind: ShapeType::Group, children: ShapeList::from_vec(vec![Arc::new(grid), Arc::new(words)]), text: None, ..shape.clone() };
    hide_data(extra.hidden_data, shape);
}
