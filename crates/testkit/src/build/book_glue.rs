//! The page of the vectors, built in code from the spec's words: shapes glued to others by their own formulas, with no `Connect` element
//! unless a vector adds one. A rectangle 1 (2 in by 1 in at (3 in, 5 in), Connection rows 1 to 4 at the midpoints of its left, top, right and bottom sides) and a 1-D rail 10 from
//! (1 in, 2 in) to (7 in, 2 in), `Height` 0.25 in, with Connection rows 1 to 3 at 0, 0.5 and 1 times its `Width` on its centre line; the line 2, the shape 20, the shape 30
//! and the shape 40. The page's `ID` is 1.

use crate::build::package::{PageSpec, VsdxBuilder, cell, cell_f, shape};

/// Rectangle 1: rows 1 to 4 at the left, top, right and bottom midpoints.
pub fn rectangle() -> String {
    let row = |ix: u32, x: &str, y: &str| format!(r#"<Row IX="{ix}"><Cell N="X" V="{x}" F="Width*{x}"/><Cell N="Y" V="{y}" F="Height*{y}"/></Row>"#);
    let rows = [row(0, "0", "0.5"), row(1, "0.5", "1"), row(2, "1", "0.5"), row(3, "0.5", "0")].concat();
    shape(
        1,
        &format!(
            "{}{}{}{}{}{}<Section N=\"Connection\">{rows}</Section>",
            cell("PinX", "3"),
            cell("PinY", "5"),
            cell("Width", "2"),
            cell("Height", "1"),
            cell("LocPinX", "1"),
            cell("LocPinY", "0.5")
        ),
    )
}

/// The cells a 1-D shape's frame follows its ends by: the pin in the middle, the width the distance, the angle the direction.
fn one_d_frame(pin: (&str, &str), width: &str) -> String {
    [
        cell_f("PinX", pin.0, "(BeginX+EndX)/2"),
        cell_f("PinY", pin.1, "(BeginY+EndY)/2"),
        cell_f("Width", width, "SQRT((EndX-BeginX)^2+(EndY-BeginY)^2)"),
        cell_f("Angle", "0", "ATAN2(EndY-BeginY,EndX-BeginX)"),
    ]
    .concat()
}

/// The path of a 1-D shape: a straight line from its begin to its end, along its own x axis at `y`.
fn one_d_path(y: &str) -> String {
    format!(
        r#"<Section N="Geometry" IX="0"><Row T="MoveTo" IX="1"><Cell N="X" V="0"/><Cell N="Y" V="{y}" F="Height*0.5"/></Row><Row T="LineTo" IX="2"><Cell N="X" V="0" F="Width"/><Cell N="Y" V="{y}" F="Height*0.5"/></Row></Section>"#
    )
}

/// Rail 10: 1-D, rows 1 to 3 at 0, 0.5 and 1 times its width, on its centre line.
pub fn rail() -> String {
    let row = |ix: u32, x: &str, f: &str| format!(r#"<Row IX="{ix}"><Cell N="X" V="{x}" F="{f}"/><Cell N="Y" V="0.125" F="Height*0.5"/></Row>"#);
    let rows = [row(0, "0", "Width*0"), row(1, "3", "Width*0.5"), row(2, "6", "Width*1")].concat();
    shape(
        10,
        &format!(
            "{}{}{}{}{}{}{}{}{}<Section N=\"Connection\">{rows}</Section>",
            one_d_frame(("4", "2"), "6"),
            one_d_path("0.125"),
            cell("Height", "0.25"),
            cell_f("LocPinX", "3", "Width*0.5"),
            cell_f("LocPinY", "0.125", "Height*0.5"),
            cell("BeginX", "1"),
            cell("BeginY", "2"),
            cell("EndX", "7"),
            cell("EndY", "2")
        ),
    )
}

/// Form (a): the glue formula of a 1-D end on row `row` of shape `target`.
pub fn par(target: u32, row: u32) -> String {
    format!("PAR(PNT(Sheet.{target}!Connections.X{row},Sheet.{target}!Connections.Y{row}))")
}

/// Form (b): the place of row `row` of shape `target` in the frame of the shape's parent, for a pin.
pub fn loc(target: u32, row: u32) -> String {
    format!("LOCTOPAR(PNT(Sheet.{target}!Connections.X{row},Sheet.{target}!Connections.Y{row}),Sheet.{target}!EventXFMod,EventXFMod)")
}

/// The line 2: its begin glued to row 1 of rectangle 1, its end to row 3.
pub fn line() -> String {
    line_to(1, 1, 3)
}

/// A line 2 whose begin is glued to row `begin` of shape `target` and whose end to row `end`.
pub fn line_to(target: u32, begin: u32, end: u32) -> String {
    shape(
        2,
        &[
            one_d_frame(("3", "5"), "2"),
            one_d_path("0"),
            cell("Height", "0"),
            cell_f("LocPinX", "1", "Width*0.5"),
            cell("LocPinY", "0"),
            cell_f("BeginX", "2", &par(target, begin)),
            cell_f("BeginY", "5", &par(target, begin)),
            cell_f("EndX", "4", &par(target, end)),
            cell_f("EndY", "5", &par(target, end)),
        ]
        .concat(),
    )
}

/// The shape 20: its pin glued to row 2 of the rail and its angle tied to it.
pub fn pinned() -> String {
    shape(
        20,
        &[
            cell_f("PinX", "4", &loc(10, 2)),
            cell_f("PinY", "2", &loc(10, 2)),
            cell("Width", "0.5"),
            cell_f("Height", "0.25", "Sheet.10!Height"),
            cell("LocPinX", "0.25"),
            cell("LocPinY", "0.125"),
            cell_f("Angle", "0", "ANGLETOPAR(0 deg,Sheet.10!EventXFMod,EventXFMod)"),
        ]
        .concat(),
    )
}

/// The shape 30: its pin half an inch right of row 3 of the rail, its angle free.
pub fn offset() -> String {
    shape(
        30,
        &[
            cell_f("PinX", "7.5", &format!("PNTX({})+0.5 in", loc(10, 3))),
            cell_f("PinY", "2", &format!("PNTY({})+0 in", loc(10, 3))),
            cell("Width", "0.5"),
            cell("Height", "0.25"),
            cell("LocPinX", "0.25"),
            cell("LocPinY", "0.125"),
            cell("Angle", "0"),
        ]
        .concat(),
    )
}

/// The shape 40: placed by the rail's pin, glued to nothing.
pub fn placed() -> String {
    shape(40, &[cell_f("PinX", "5", "Sheet.10!PinX+1 in"), cell("PinY", "2"), cell("Width", "0.5"), cell("Height", "0.25")].concat())
}

/// A one-page drawing (11 in by 8.5 in) of `shapes`, with the `Connect` rows `connects` when given.
pub fn drawing(shapes: &[String], connects: Option<&str>) -> Vec<u8> {
    let mut page = PageSpec::new(1, "Page-1").sheet(r#"<Cell N="PageWidth" V="11"/><Cell N="PageHeight" V="8.5"/>"#).shapes(&shapes.concat());
    if let Some(connects) = connects {
        page = page.connects(connects);
    }
    VsdxBuilder::new().page(page).build()
}
