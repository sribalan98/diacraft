//! **The pin and the turn of a line or a connector in a group, where its ends do not say them** (`diacraft:line-place`).
//!
//! The markup of a line is its two ends, and the reader gives the shape the middle of them as its pin and the way from one to the other as its turn. A drawing may hold others: a pin beside the line, or
//! a line of no length with a turn of its own. The group round a member measures the member's place from the markup, so the pin that DiaCraft's data carries would give way to the middle of the ends.
//!
//! The record holds the pin and the turn, and the ends they were written beside, all in the group's own frame: the reader takes them back only while the group has the ends there. A line that another
//! program moved or stretched keeps none of it, and is read as its ends say.

use diacraft_doc::{Sheet, Value};

/// The local name of the attribute.
pub(crate) const ATTR: &str = "line-place";

/// The cells the record holds the values of, in its order: the ends, and then the pin and the turn.
const CELLS: [&str; 7] = ["BeginX", "BeginY", "EndX", "EndY", "PinX", "PinY", "Angle"];

/// How many of [`CELLS`] are the ends.
const ENDS: usize = 4;

/// The most bytes of a record: the version, seven numbers with their exponents, and what is between them.
const MOST_BYTES: usize = 256;

/// The places of a line or a connector in the frame of the group it is in: the value of each of [`CELLS`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct LinePlace([f64; 7]);

impl LinePlace {
    /// The record of the line whose own sheet is `sheet`: `None` where the ends say the pin and the turn, for a sheet with no ends, and for a cell that is no number. A line with no `Angle` cell has
    /// the turn its ends say.
    pub(crate) fn of(sheet: &Sheet) -> Option<LinePlace> {
        let [bx, by, ex, ey] = [number(sheet, "BeginX")?, number(sheet, "BeginY")?, number(sheet, "EndX")?, number(sheet, "EndY")?];
        let said = [f64::midpoint(bx, ex), f64::midpoint(by, ey), (ey - by).atan2(ex - bx)];
        let angle = if sheet.cell("Angle").is_some() { number(sheet, "Angle")? } else { said[2] };
        let held = [number(sheet, "PinX")?, number(sheet, "PinY")?, angle];
        let differs = said.iter().zip(&held).any(|(said, held)| !same(*said, *held));
        differs.then_some(LinePlace([bx, by, ex, ey, held[0], held[1], held[2]]))
    }

    /// Whether two shapes have the same record, or none.
    pub(crate) fn unchanged(was: Option<LinePlace>, now: Option<LinePlace>) -> bool {
        match (was, now) {
            (None, None) => true,
            (Some(was), Some(now)) => was.0.iter().zip(&now.0).all(|(a, b)| same(*a, *b)),
            _ => false,
        }
    }

    /// The record as the attribute holds it: the version and the seven numbers.
    pub(crate) fn text(&self) -> String {
        let mut out = String::from("1");
        for v in self.0 {
            out.push(' ');
            out.push_str(&format!("{v:e}"));
        }
        out
    }

    /// The record an attribute says; `None` for another version and for what is no record.
    pub(crate) fn parse(text: &str) -> Option<LinePlace> {
        if text.len() > MOST_BYTES {
            return None;
        }
        let mut fields = text.split_ascii_whitespace();
        if fields.next()? != "1" {
            return None;
        }
        let mut out = [0.0; 7];
        for v in &mut out {
            *v = fields.next()?.parse::<f64>().ok().filter(|n| n.is_finite())?;
        }
        fields.next().is_none().then_some(LinePlace(out))
    }

    /// Puts the pin and the turn on `sheet`, the sheet of the line as its group has measured it, where its ends are the ones of the record: the values of the cells it has, whose formulas stay.
    /// Whether the ends are the record's.
    pub(crate) fn restore(&self, sheet: &mut Sheet) -> bool {
        let stands = CELLS
            .iter()
            .zip(&self.0)
            .take(ENDS)
            .all(|(name, was)| number(sheet, name).is_some_and(|now| (now - was).abs() <= super::tier3::FRAME_TOLERANCE));
        if stands {
            for (name, value) in CELLS.iter().zip(&self.0).skip(ENDS) {
                if let (Some(cell), Some(value)) = (sheet.cells.get_mut(*name), Value::from_number(*value)) {
                    cell.value = Some(value);
                }
            }
        }
        stands
    }
}

/// Whether two numbers are one but for the rounding a save allows.
fn same(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-9 * (1.0 + a.abs().max(b.abs()))
}

fn number(sheet: &Sheet, name: &str) -> Option<f64> {
    sheet.cell(name)?.value.as_ref()?.number().filter(|v| v.is_finite())
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/odg/src/ext/line_place/tests.rs"]
mod tests;
