//! The cells of a cell map: the number and text a cell holds, and its unit.

use diacraft_doc::{Cell, FormulaSlot};

/// The cells of a cell map: the number and text a cell holds, and its unit.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct CellVal {
    pub text: String,
    pub number: Option<f64>,
    pub unit: Option<String>,
}

/// What a page's edit changes: the page cells that differ, with their values in the model, and the height the page had and has.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct PageEdit {
    pub changes: Vec<(&'static str, Option<CellVal>)>,
    pub height_was: f64,
    pub height_now: f64,
}

impl CellVal {
    /// The number a custom end (254) is written as: 4, whose marker is what the writer draws for it.
    pub(crate) fn stand_in() -> CellVal {
        CellVal { text: "4".to_owned(), number: Some(4.0), unit: None }
    }

    /// **The value a cell with a formula of its own was last worked out to**: what a new shape's style says of a cell whose formula DiaCraft's data carries beside it, so
    /// that another program draws the shape with the value and DiaCraft reads the formula back (a VSDX shape's `RGB(255,0,0)` fill, a `GUARD` of its weight). `None` for a cell with no formula of its
    /// own, no value, or data of its own beside them (the cell is carried whole). **An inherited cell (`F="Inh"`) is written with its value too**: DiaCraft's data
    /// says what the shape holds of it ([`crate::ext::native::restore_inherited`]).
    pub(crate) fn cached(cell: &Cell) -> Option<CellVal> {
        if !matches!(cell.formula, FormulaSlot::Local(_) | FormulaSlot::Inherit) || cell.extra.is_some() || !cell.raw.is_empty() {
            return None;
        }
        let value = cell.value.as_ref()?;
        Some(CellVal { text: value.text().to_owned(), number: value.number(), unit: cell.unit.as_deref().map(str::to_owned) })
    }

    /// The value of a page's cell as a page layout holds it: its own, or what its formula came to. The page's entry in DiaCraft's data carries the formula and whatever else the cell holds (an element
    /// inside it, an attribute of another program).
    pub(crate) fn of_page(cell: &Cell) -> Result<CellVal, &'static str> {
        let value = cell.value.as_ref().ok_or("a page cell with no value")?;
        Ok(CellVal { text: value.text().to_owned(), number: value.number(), unit: cell.unit.as_deref().map(str::to_owned) })
    }

    /// The value of a cell that holds no formula: `Err` for one that does (its formula is tier 2).
    pub(crate) fn of(cell: &Cell) -> Result<CellVal, &'static str> {
        if matches!(cell.formula, FormulaSlot::Local(_) | FormulaSlot::Inherit) {
            return Err(crate::write::save::refusal_place::STYLE_FORMULA);
        }
        let value = cell.value.as_ref().ok_or("a style cell with no value")?;
        Ok(CellVal { text: value.text().to_owned(), number: value.number(), unit: cell.unit.as_deref().map(str::to_owned) })
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/styling/stylemap/cell_val/tests.rs"]
mod tests;
