//! What a command means to put in a cell.

use super::{Rgb, look};
use diacraft_doc::{Cell, CellAddr, FormulaSlot, SheetRef, Value};

/// What a command means to put in a cell.
#[derive(Clone, Debug)]
pub(crate) enum New {
    /// A value of its own and no formula.
    Value(String),
    /// A colour: its formula and its value.
    Colour(Rgb),
    /// The theme's answer: the formula `THEMEVAL()` with the marker `Themed` as its value, as the `Theme` style and the shapes a Quick Style was put on hold it.
    Themed,
    /// A colour picked from the page's theme (`theme/palette.rs`): its formula (`THEMEGUARD(THEMEVAL("AccentColor2"))`) and the colour it works out to now, which the
    /// cell holds until the recalculation that follows the write works it out on the shape.
    Theme { formula: String, value: String },
    /// A formula of its own and the value it holds until it is worked out: the `USE` of a line end's master.
    Formula { formula: String, value: String },
    /// A value of its own, no formula and **no unit**: for a cell whose number means something else with the unit it may hold (`BevelLightingAngle`).
    Unitless(String),
}

impl New {
    pub(crate) fn number(n: f64) -> New {
        New::Value(number_text(n))
    }

    pub(crate) fn whole(n: u32) -> New {
        New::Value(n.to_string())
    }

    /// [`New::number`] that takes the cell's unit away ([`New::Unitless`]).
    pub(crate) fn unitless(n: f64) -> New {
        New::Unitless(number_text(n))
    }

    /// `old` (the cell as the sheet holds it, or nothing) with this written into it: the unit, the other attributes and the text it had are kept.
    pub(crate) fn written_over(&self, old: Option<&Cell>) -> Cell {
        let mut cell = old.cloned().unwrap_or_default();
        match self {
            New::Value(text) => {
                cell.formula = FormulaSlot::Absent;
                cell.value = Some(Value::from_text(text));
            }
            New::Unitless(text) => {
                cell.formula = FormulaSlot::Absent;
                cell.value = Some(Value::from_text(text));
                cell.unit = None;
            }
            New::Colour(rgb) => {
                let fresh = Cell::with_formula(&rgb.formula(), Some(Value::from_text(&rgb.hex())));
                cell.formula = fresh.formula;
                cell.value = fresh.value;
            }
            New::Themed => {
                let fresh = Cell::with_formula("THEMEVAL()", Some(Value::from_text("Themed")));
                cell.formula = fresh.formula;
                cell.value = fresh.value;
            }
            New::Theme { formula, value } | New::Formula { formula, value } => {
                let fresh = Cell::with_formula(formula, Some(Value::from_text(value)));
                cell.formula = fresh.formula;
                cell.value = fresh.value;
            }
        }
        cell.error = None;
        cell
    }
}

/// The text of a number in a cell: its value's text, or `0` for one that has no number.
pub(crate) fn number_text(n: f64) -> String {
    Value::from_number(n).map_or_else(|| "0".to_owned(), |v| v.text().to_owned())
}

/// The number a cell resolves to by inheritance: its saved value, if that reads as a number, and for a cell that holds a formula and no saved value what the formula works
/// out to. `None` for a cell found nowhere, a theme marker, or text.
pub(crate) fn resolved_number(reader: &look::Reader<'_, '_>, sheet: &SheetRef, addr: &CellAddr) -> Option<f64> {
    reader.held(sheet, addr)?.number()
}

/// Our rule: whether a shape **reached through a group** draws nothing of a family, its `pattern` cell (`LinePattern`, `FillPattern`) reading 0. A command that is put on a group
/// leaves such a member as it is for the pattern: a colour, a pattern or a gradient put on a figure does not turn on a line or a fill that a member of it was made without (the box of a name, the
/// frame of a text), where the same colour put on the member itself does.
pub(crate) fn keeps_none(reader: &look::Reader<'_, '_>, sheet: &SheetRef, through_group: bool, pattern: &str) -> bool {
    through_group && resolved_number(reader, sheet, &CellAddr::direct(pattern)) == Some(0.0)
}
