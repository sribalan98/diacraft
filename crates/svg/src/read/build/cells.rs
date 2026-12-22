//! The colour of a shape's paint and the few length formulas, each parsed once and shared.

use std::collections::HashMap;

use diacraft_color::Rgba;
use diacraft_doc::{Cell, FormulaSlot, Value};

/// The formulas, parsed once.
#[derive(Default)]
pub(in crate::read) struct Maker {
    parsed: HashMap<&'static str, FormulaSlot>,
}

impl Maker {
    /// A length formula with the value it gives, in inches.
    pub(super) fn formula(&mut self, source: &'static str, inches: f64) -> Cell {
        let formula = self.parsed.entry(source).or_insert_with(|| Cell::with_formula(source, None).formula).clone();
        Cell { formula, value: Some(Value::number9(inches)), ..Cell::default() }.with_unit("IN")
    }
}

/// A colour as `#RRGGBB`.
pub(super) fn colour(c: Rgba) -> Cell {
    Cell::text_constant(&format!("#{:02X}{:02X}{:02X}", c.r, c.g, c.b))
}
