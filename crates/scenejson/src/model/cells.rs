//! Original cell constructors, charged before allocation.
use super::price::{CELL, NODE};
use crate::{ImportError, work::Budget};
use diacraft_doc::{Cell, CellName, Cells, FormulaSlot, Value};
pub(crate) fn put(cells: &mut Cells, name: &str, n: f64, unit: Option<&str>, budget: &mut Budget<'_>) -> Result<(), ImportError> {
    budget.model(CELL)?;
    // A value that is no number is refused, never kept as the text "NaN".
    if !n.is_finite() {
        return Err(crate::scene::bad_number());
    }
    // Nine places, the precision the engine writes shares in, written as the model writes any number it makes.
    let value = Value::from_number(diacraft_doc::round9(n)).ok_or_else(crate::scene::bad_number)?;
    let mut cell = Cell::constant(value);
    if let Some(unit) = unit {
        cell = cell.with_unit(unit);
    }
    cells.insert(CellName::new(name), cell);
    Ok(())
}
pub(crate) fn formula(cells: &mut Cells, name: &str, source: &str, n: f64, budget: &mut Budget<'_>) -> Result<(), ImportError> {
    // The text of the formula and the strings its tree copies from it.
    budget.model(CELL + u64::try_from(source.len()).map_err(|_| ImportError::limit())? * 2)?;
    let cell = Cell::with_formula(source, Some(Value::from_text(&format!("{:.9}", n))));
    if let FormulaSlot::Local(tree) = &cell.formula {
        budget.model(NODE * u64::try_from(tree.node_count()).map_err(|_| ImportError::limit())?)?;
    }
    cells.insert(CellName::new(name), cell);
    Ok(())
}

pub(crate) fn text(cells: &mut Cells, name: &str, value: &str, budget: &mut Budget<'_>) -> Result<(), ImportError> {
    budget.model(CELL + u64::try_from(value.len()).map_err(|_| ImportError::limit())? * 2)?;
    cells.insert(CellName::new(name), Cell::constant(Value::from_text(value)));
    Ok(())
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/scenejson/src/model/cells/tests.rs"]
mod tests;
