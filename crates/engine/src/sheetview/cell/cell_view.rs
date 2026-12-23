//! A cell, as `sheet.read` gives it.

use serde_json::{Value, json};

use super::super::text::CellValue;
use super::{FromView, Origin};

/// A cell, as `sheet.read` gives it.
#[derive(Clone, Debug, PartialEq)]
pub struct CellView {
    /// The cell's name: `PinX`, `X`.
    pub name: String,
    /// The place of the cell's column in its section's `columns`, for a cell of a row.
    pub col: Option<usize>,
    /// The reference a formula names the cell by (`Geometry1.X2`), or `None` where no reference can be spelled.
    pub reference: Option<String>,
    /// The formula as the file has it, `No Formula`, or the value as a literal when the cell has no formula.
    pub formula: String,
    pub value: CellValue,
    /// The unit the value is in (`U`).
    pub unit: Option<&'static str>,
    /// The text the Values view shows.
    pub shown: String,
    /// `E`: the error of the last evaluation, `#DIV/0!`.
    pub error: Option<String>,
    pub origin: Origin,
    pub from: Option<FromView>,
    /// The formula is `GUARD(...)`.
    pub guarded: bool,
    /// The formula parsed (true for a cell with no formula).
    pub parsed: bool,
    /// The evaluator can work the formula out: it parsed and calls only functions it has.
    pub worked_out: bool,
    /// A text of the cell was cut at the most characters a read gives.
    pub truncated: bool,
}

impl CellView {
    /// The bytes of text the cell holds, as accounted by the cap on an answer.
    pub fn bytes(&self) -> usize {
        let text = match &self.value {
            CellValue::Text(t) => t.len(),
            _ => 0,
        };
        self.name.len() + self.formula.len() + self.shown.len() + text + self.reference.as_ref().map_or(0, String::len) + 64
    }

    /// The cell as a JSON object, the form of `sheet.read`'s `cells`.
    pub fn json(&self) -> Value {
        let mut out = json!({
            "ref": self.reference,
            "name": self.name,
            "formula": self.formula,
            "value": self.value.json(),
            "unit": self.unit,
            "shown": self.shown,
            "error": self.error,
            "origin": self.origin.word(),
            "from": self.from.as_ref().map(FromView::json),
            "guarded": self.guarded,
            "parsed": self.parsed,
            "worked_out": self.worked_out,
            "truncated": self.truncated,
        });
        if let (Some(map), Some(col)) = (out.as_object_mut(), self.col) {
            map.insert("col".into(), json!(col));
        }
        out
    }
}
