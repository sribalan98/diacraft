//! The Ruler & Grid dialog's cells (`docs/commands/page.md`
//!): the page's ten `Ruler & Grid` cells, read and written per axis in the dialog's words.
//!
//! The values are those the cells take; the dialog's Subdivisions have
//! no Fixed. A cell no sheet on the page's way holds reads the root's, and a density no list names is read as the
//! grid and the ruler draw it ([`crate::snap::GridCells`]). Only a value that differs from the one the page reads is written, as a constant
//! of the page's own sheet: a density as a plain number, a length in the page's drawing unit (the `U` of `DrawingScale`).
//!
//! Every length here is in **drawing inches**; the commands turn paper inches into them at their edge.

mod axis_change;
mod subdivisions;

pub use axis_change::AxisChange;
pub use subdivisions::Subdivisions;

use diacraft_doc::{Cell, CellAddr, CellEdit, Document, SheetRef, Value};
use diacraft_units::{Measure, Unit};

use crate::draw::page::written::write_and_settle;
use crate::draw::{MAX_COORD, Problem, Reader, require_page};
use crate::snap::GridCells;

/// Two values the same, as a dialog's draft and a cell's value are compared: within a billionth of the larger, or of 1.
const SAME: f64 = 1.0e-9;

/// The cells of one axis: grid density, grid spacing, grid origin, ruler density, ruler origin.
const X_CELLS: [&str; 5] = ["XGridDensity", "XGridSpacing", "XGridOrigin", "XRulerDensity", "XRulerOrigin"];
const Y_CELLS: [&str; 5] = ["YGridDensity", "YGridSpacing", "YGridOrigin", "YRulerDensity", "YRulerOrigin"];

/// The dialog's Grid spacing: what kind of grid an axis has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GridKind {
    Fine,
    Normal,
    Coarse,
    Fixed,
}

/// One axis of the dialog as the page reads it. Lengths are drawing inches.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AxisSettings {
    pub grid: GridKind,
    /// `XGridDensity` or `YGridDensity` as the page reads it.
    pub grid_density: f64,
    pub min_spacing: f64,
    pub grid_origin: f64,
    pub subdivisions: Subdivisions,
    /// `XRulerDensity` or `YRulerDensity` as the page reads it.
    pub ruler_density: f64,
    pub ruler_zero: f64,
}

/// The dialog's fields for both axes, and the unit the page's lengths are shown in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RulerGrid {
    pub x: AxisSettings,
    pub y: AxisSettings,
    /// The page's drawing unit: `DrawingScale`'s `U` when it names a length, else the inch.
    pub unit: Unit,
}

/// A field of the dialog that holds a length.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LengthField {
    MinSpacing,
    GridOrigin,
    RulerZero,
}

/// A refusal of the call, naming the axis: `(true, ...)` for the vertical one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Refusal {
    pub vertical: bool,
    pub field: LengthField,
    pub why: &'static str,
}

impl GridKind {
    /// The four, in the order of the dialog's list.
    pub const ALL: [GridKind; 4] = [GridKind::Fine, GridKind::Normal, GridKind::Coarse, GridKind::Fixed];

    /// The word a command takes and answers.
    pub fn word(self) -> &'static str {
        match self {
            GridKind::Fine => "fine",
            GridKind::Normal => "normal",
            GridKind::Coarse => "coarse",
            GridKind::Fixed => "fixed",
        }
    }

    /// The caption the dialog's list shows.
    pub fn caption(self) -> &'static str {
        match self {
            GridKind::Fine => "Fine",
            GridKind::Normal => "Normal",
            GridKind::Coarse => "Coarse",
            GridKind::Fixed => "Fixed",
        }
    }

    /// The cell's value.
    pub fn density(self) -> f64 {
        match self {
            GridKind::Fine => 8.0,
            GridKind::Normal => 4.0,
            GridKind::Coarse => 2.0,
            GridKind::Fixed => 0.0,
        }
    }

    /// The kind a cell's value is drawn as: rounded, 0 Fixed, 2 Coarse, 8 Fine, and any other number Normal (as `snap/grid.rs` reads it).
    pub(crate) fn of_density(density: f64) -> GridKind {
        if !density.is_finite() {
            return GridKind::Normal;
        }
        let rounded = density.round();
        if rounded == 0.0 {
            GridKind::Fixed
        } else if rounded == 2.0 {
            GridKind::Coarse
        } else if rounded == 8.0 {
            GridKind::Fine
        } else {
            GridKind::Normal
        }
    }

    /// The kind a word names, in any case.
    pub fn from_word(word: &str) -> Option<GridKind> {
        GridKind::ALL.into_iter().find(|k| k.word().eq_ignore_ascii_case(word.trim()))
    }
}

/// Why a length is refused, in words that follow the field's name ("Minimum spacing (Horizontal) must be 0 or more"). `fixed` is whether the axis's grid is
/// Fixed once the call is made. `None`: the length is taken. The window and the command ask the same rule.
fn length_refusal(field: LengthField, drawing_inches: f64, fixed: bool) -> Option<&'static str> {
    if !drawing_inches.is_finite() {
        return Some("must be a number");
    }
    if drawing_inches.abs() > MAX_COORD {
        return Some("is too large");
    }
    match field {
        LengthField::MinSpacing if drawing_inches < 0.0 => Some("must be 0 or more"),
        LengthField::MinSpacing if fixed && drawing_inches <= 0.0 => Some("must be more than 0 for a fixed grid"),
        _ => None,
    }
}

/// The page's dialog fields, as the page reads its cells (a page that holds none reads the root's).
pub fn ruler_grid(doc: &Document, page: u32) -> Result<RulerGrid, Problem> {
    require_page(doc, page)?;
    let reader = Reader::new(doc);
    let cells = GridCells::read(&reader, page);
    let axis = |pick: fn((f64, f64)) -> f64| AxisSettings {
        grid: GridKind::of_density(pick(cells.density)),
        grid_density: pick(cells.density),
        min_spacing: pick(cells.spacing),
        grid_origin: pick(cells.origin),
        subdivisions: Subdivisions::of_density(pick(cells.ruler_density)),
        ruler_density: pick(cells.ruler_density),
        ruler_zero: pick(cells.ruler_origin),
    };
    Ok(RulerGrid { x: axis(|p| p.0), y: axis(|p| p.1), unit: cells.ruler_unit })
}

/// Checks a call against the page's fields: every length given, and the spacing of an axis whose kind or spacing the call names (a fixed grid needs a spacing more
/// than 0; a fixed grid with none that a file holds is let be while the call does not touch it). `Err` names the first field refused.
pub fn check(now: &RulerGrid, x: &AxisChange, y: &AxisChange) -> Result<(), Refusal> {
    for (vertical, held, change) in [(false, &now.x, x), (true, &now.y, y)] {
        let fixed = change.grid.unwrap_or(held.grid) == GridKind::Fixed;
        let touches_spacing = change.grid.is_some() || change.min_spacing.is_some();
        let spacing = change.min_spacing.unwrap_or(held.min_spacing);
        let mut lengths = vec![(LengthField::GridOrigin, change.grid_origin), (LengthField::RulerZero, change.ruler_zero)];
        if touches_spacing {
            lengths.insert(0, (LengthField::MinSpacing, Some(spacing)));
        }
        for (field, value) in lengths {
            if let Some(v) = value
                && let Some(why) = length_refusal(field, v, fixed)
            {
                return Err(Refusal { vertical, field, why });
            }
        }
    }
    Ok(())
}

fn same(a: f64, b: f64) -> bool {
    (a - b).abs() <= SAME * a.abs().max(b.abs()).max(1.0)
}

/// Writes what the call changes into page `page`, as constants of its own sheet: only the fields whose value differs from what the page reads (a call that asks
/// for what is there writes nothing). → how many cells were written. A refusal is [`Problem::bad`] with the words of [`check`], `key` naming the field for the
/// caller (`key(vertical, field)`).
pub(crate) fn set_ruler_grid(
    doc: &mut Document,
    page: u32,
    x: &AxisChange,
    y: &AxisChange,
    key: impl Fn(bool, LengthField) -> String,
) -> Result<usize, Problem> {
    let now = ruler_grid(doc, page)?;
    check(&now, x, y).map_err(|r| Problem::bad(format!("{} {}", key(r.vertical, r.field), r.why)))?;
    let sheet = SheetRef::Page(page);
    // A length is written in the page's drawing unit where `DrawingScale` names one, so the ShapeSheet shows it as the rulers do.
    let unit = (now.unit.measure() == Measure::Length).then(|| now.unit.code());
    let mut writes: Vec<(SheetRef, CellAddr, CellEdit)> = Vec::new();
    for (cells, held, change) in [(X_CELLS, &now.x, x), (Y_CELLS, &now.y, y)] {
        let [grid_density, grid_spacing, grid_origin, ruler_density, ruler_origin] = cells;
        let wanted = [
            (grid_density, change.grid.map(GridKind::density), held.grid_density, false),
            (grid_spacing, change.min_spacing, held.min_spacing, true),
            (grid_origin, change.grid_origin, held.grid_origin, true),
            (ruler_density, change.subdivisions.map(Subdivisions::density), held.ruler_density, false),
            (ruler_origin, change.ruler_zero, held.ruler_zero, true),
        ];
        for (name, value, held, length) in wanted {
            let Some(value) = value else { continue };
            if same(value, held) {
                continue;
            }
            let number = Value::from_number(value).ok_or_else(|| Problem::bad(format!("`{name}` must be a number")))?;
            let edit = match (length, unit) {
                (true, Some(code)) => CellEdit::Cell(Cell::constant(number).with_unit(code)),
                _ => CellEdit::Value(number),
            };
            writes.push((sheet.clone(), CellAddr::direct(name), edit));
        }
    }
    let written = writes.len();
    write_and_settle(doc, page, writes)?;
    Ok(written)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/page/ruler_grid/tests.rs"]
mod tests;
