//! **The finisher of the software icon and cursor stencils**: the picture as editable geometry, its line, the locks, the text block and, on the
//! Wireframe masters, the Reposition Text handle.
//!
//! The picture is fitted to the box and written as relative rows by the Icons family's finisher pieces (`family_icons::build`): one
//! factor for both sides, centred, every point a cell. No section of an icon is filled, the line is the set's stroke at the drop
//! size with round ends, and its colour follows the theme; a grouped master's picture is its members (`group.rs`), whose body
//! alone is filled. The text as each folder's spec places it.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, RowKey, Shape, ShapeList, ShapeType, Sheet, Value};

use super::Kind;
use super::masters::FLYOUT;
use crate::stencil::family_icons::art::Glyph;
use crate::stencil::family_icons::build::{Fit, sections};
use crate::stencil::group_master::{Factor, drop_factor};
use crate::stencil::{number_text, put};

/// The line colour of the Software folder's masters and of the Wireframe folder's, with no theme (#595959; #606771).
const SOFTWARE_LINE: &str = "THEMEVAL(\"LineColor\",RGB(89,89,89))";
const WIREFRAME_LINE: &str = "THEMEVAL(\"LineColor\",RGB(96,103,113))";
/// The Wireframe masters' text colour, with no theme (#7B818E).
const WIREFRAME_TEXT: &str = "THEMEVAL(\"TextColor\",RGB(123,129,142))";
/// The width of a label or a caption on the master's paper, in inches (DiaCraft's: the observed blocks are a third of the icon, or no width).
const LABEL_WIDTH: f64 = 1.0;
/// The height of a Wireframe master's caption block on the master's paper, in inches ("0 × 0.2 in").
const CAPTION_HEIGHT: f64 = 0.2;
/// The text size of an icon of the Software folder, in points, and its margins (2 pt) and the Wireframe masters' (0 pt).
const ICON_TEXT_PT: f64 = 8.0;
const ICON_MARGIN_PT: f64 = 2.0;

/// A number cell.
fn plain(n: f64) -> Cell {
    Cell::constant(Value::from_text(&number_text(n)))
}

/// A formula cell, worked out by the build.
fn formula(text: &str) -> Cell {
    Cell::with_formula(text, None)
}

/// Writes a cell of a master being built. The names are the builder's own, so the model refuses none.
fn set(sheet: &mut Sheet, addr: &CellAddr, cell: Cell) {
    let written = sheet.set_cell(addr, cell);
    debug_assert!(written.is_ok(), "{written:?}");
}

/// A cell of the shape's first `Character` or `Paragraph` row.
fn first_row(section: &str, cell: &str) -> CellAddr {
    CellAddr::in_row(section, None, RowKey::Ix(0), cell)
}

/// The four margins of the text block, in points.
fn margins(sheet: &mut Sheet, points: f64) {
    for name in ["LeftMargin", "RightMargin", "TopMargin", "BottomMargin"] {
        set(sheet, &CellAddr::direct(name), plain(points / 72.0).with_unit("PT"));
    }
}

/// Writes the picture of `glyph` on the master's `shape` of `size` inches, dressed for `kind`; `below` is where a Wireframe master's caption and
/// handle sit under it, as a share of its height. A `grouped` master (a cursor or a Wireframe master) draws its picture in members
/// of its own parts; an icon of the Software folder is one shape. A glyph that draws nothing leaves the shape as the catalogue built it.
pub(super) fn finish(glyph: &Glyph, kind: Kind, below: Option<f64>, grouped: bool, size: (f64, f64), shape: &mut Shape) {
    let Some(fit) = Fit::of(glyph, size) else { return };
    crate::stencil::work::geometry();
    let line = if kind == Kind::Wireframe { WIREFRAME_LINE } else { SOFTWARE_LINE };
    let weight = glyph.stroke * fit.inches;
    let members = grouped.then(|| super::group::members(glyph, &fit, line, weight));
    let sheet = Arc::make_mut(&mut shape.sheet);
    sheet.remove_sections(|s| s.name.as_str() == "Geometry");
    if members.is_none() {
        // An outline icon: no part of the picture is filled.
        for (at, mut section) in sections(glyph, &fit).into_iter().enumerate() {
            put(&mut section.cells, "NoFill", plain(1.0));
            sheet.insert_section(at, Arc::new(section));
        }
        let direct = |name: &str| CellAddr::direct(name);
        set(sheet, &direct("LineWeight"), Cell::constant(Value::from_text(&number_text(weight))).with_unit("IN"));
        set(sheet, &direct("LineCap"), plain(0.0));
        set(sheet, &direct("LinePattern"), plain(1.0));
        set(sheet, &direct("LineColor"), formula(line));
    }
    set(sheet, &CellAddr::direct("LockAspect"), plain(1.0));
    let menu = shape_has_menu(sheet);
    if kind == Kind::Cursor {
        cursor_cells(sheet, menu);
    }
    if kind == Kind::Wireframe {
        handle_cells(sheet, below.unwrap_or(0.0));
        set(sheet, &CellAddr::direct("LockGroup"), plain(1.0));
    }
    let Some(members) = members else {
        // One shape holds its own words.
        match kind {
            Kind::Icon => label_cells(sheet, drop_factor(Factor::Shape)),
            Kind::Wireframe => caption_cells(sheet, drop_factor(Factor::Shape)),
            Kind::Cursor => {}
        }
        return;
    };
    // The group holds its own words: it is the text edit target, so typing on it stays on it, and no part holds a text block. A Wireframe master's
    // caption reads the group's own Reposition Text handle and angle; a cursor's text is the whole shape, as its default block is.
    match kind {
        Kind::Wireframe => caption_cells(sheet, drop_factor(Factor::Shape)),
        Kind::Cursor | Kind::Icon => {}
    }
    *shape = Shape { kind: ShapeType::Group, children: ShapeList::from_vec(members), ..shape.clone() };
}

/// `ObjType` as the master's spec states it (M12).
pub(super) fn object_type(shape: &mut Shape, value: u8) {
    set(Arc::make_mut(&mut shape.sheet), &CellAddr::direct("ObjType"), plain(f64::from(value)));
}

/// Whether the shape holds the cursors' Cursor Type submenu: a master of seventeen menu rows; the Tooltip holds one.
fn shape_has_menu(sheet: &Sheet) -> bool {
    sheet.sections.iter().any(|s| s.name.as_str() == "Actions" && s.rows.len() > FLYOUT.len())
}

/// A cursor: its text the whole shape, locked but on the Tooltip, and the kinds of pointer in the Cursor Type submenu.
fn cursor_cells(sheet: &mut Sheet, menu: bool) {
    if !menu {
        return;
    }
    set(sheet, &CellAddr::direct("LockTextEdit"), plain(1.0));
    for row in FLYOUT {
        set(sheet, &CellAddr::in_row("Actions", None, RowKey::name(row), "FlyoutChild"), plain(1.0).with_unit("BOOL"));
    }
}

/// An icon of the Software folder: a label to its right, its pin at the middle of the right side, left aligned, 8 pt, 2 pt margins.
fn label_cells(sheet: &mut Sheet, factor: &str) {
    for (name, text) in [
        ("TxtPinX", "Width".to_owned()),
        ("TxtPinY", "Height*0.5".to_owned()),
        ("TxtWidth", format!("{}*{factor}", number_text(LABEL_WIDTH))),
        ("TxtHeight", "Height".to_owned()),
        ("TxtLocPinX", "0".to_owned()),
        ("TxtLocPinY", "TxtHeight*0.5".to_owned()),
    ] {
        set(sheet, &CellAddr::direct(name), formula(&text).with_unit("IN"));
    }
    set(sheet, &CellAddr::direct("VerticalAlign"), plain(1.0));
    set(sheet, &first_row("Paragraph", "HorzAlign"), plain(0.0));
    set(sheet, &first_row("Character", "Size"), plain(ICON_TEXT_PT / 72.0).with_unit("PT"));
    margins(sheet, ICON_MARGIN_PT);
}

/// A Wireframe master's Reposition Text handle: `below` of the height under the middle of its bottom side, with the observed behaviours.
fn handle_cells(sheet: &mut Sheet, below: f64) {
    let handle = |cell: &str| CellAddr::in_row("Control", None, RowKey::name("Row_1"), cell);
    let number = |n: f64| plain(n);
    set(sheet, &handle("X"), formula("Width*0.5").with_unit("IN"));
    set(sheet, &handle("Y"), formula(&format!("Height*-{}", number_text(below))).with_unit("IN"));
    set(sheet, &handle("XDyn"), formula("Controls.Row_1").with_unit("IN"));
    set(sheet, &handle("YDyn"), formula("Controls.Row_1.Y").with_unit("IN"));
    set(sheet, &handle("XCon"), number(7.0));
    set(sheet, &handle("YCon"), number(2.0));
    set(sheet, &handle("CanGlue"), number(1.0).with_unit("BOOL"));
    set(sheet, &handle("Prompt"), Cell::constant(Value::from_text("Reposition Text")).with_unit("STR"));
}

/// A Wireframe master's caption: its pin on the handle, the block hanging from there with its words at its top, centred, level when the
/// shape turns, in the theme's text colour, no margins. It is the group's own block, so it reads the group's own handle and angle.
fn caption_cells(sheet: &mut Sheet, factor: &str) {
    for (name, text) in [
        ("TxtPinX", "Controls.Row_1".to_owned()),
        ("TxtPinY", "Controls.Row_1.Y".to_owned()),
        ("TxtWidth", format!("{}*{factor}", number_text(LABEL_WIDTH))),
        ("TxtHeight", format!("{}*{factor}", number_text(CAPTION_HEIGHT))),
        ("TxtLocPinX", "TxtWidth*0.5".to_owned()),
        ("TxtLocPinY", "TxtHeight*0.5".to_owned()),
    ] {
        set(sheet, &CellAddr::direct(name), formula(&text).with_unit("IN"));
    }
    set(sheet, &CellAddr::direct("TxtAngle"), formula("-Angle").with_unit("RAD"));
    set(sheet, &CellAddr::direct("VerticalAlign"), plain(0.0));
    set(sheet, &first_row("Paragraph", "HorzAlign"), plain(1.0));
    set(sheet, &first_row("Character", "Color"), formula(WIREFRAME_TEXT));
    margins(sheet, 0.0);
}
