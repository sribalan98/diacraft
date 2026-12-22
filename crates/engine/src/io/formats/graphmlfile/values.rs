//! The values of a node or an edge as Shape Data.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Row, Section, Shape};
use diacraft_graphml::{Named, Value};

use crate::draw::shapedata::{Kind, MAX_NAME_CHARS, name_of};
use crate::graphpage::{Meter, NoMemory};
use crate::stencil::plain;

/// What the model holds for a row beside its texts.
const ROW_BYTES: usize = 3_072;

/// The names of the rows of one shape: each is made of its label, and one that is taken has the next number after it.
#[derive(Default)]
struct Names {
    taken: HashSet<String>,
    /// The number the next row of a name that is taken tries first. It only goes up, so that many rows of one label do not each try the numbers before theirs.
    next: HashMap<String, u32>,
}

impl Names {
    fn give(&mut self, label: &str) -> String {
        /// Room for the number after a name.
        const NUMBER_CHARS: usize = 12;
        let base = name_of(label);
        if !base.is_empty() && self.taken.insert(base.to_lowercase()) {
            return base;
        }
        let cut = |base: &str| base.chars().take(MAX_NAME_CHARS.saturating_sub(NUMBER_CHARS)).collect::<String>();
        // A label with no letter and no digit gives no name, and its row is numbered from 1.
        let (stem, first) = if base.is_empty() { ("Property".to_owned(), 1) } else { (format!("{}_", cut(&base)), 2) };
        let next = self.next.entry(stem.to_lowercase()).or_insert(first);
        loop {
            let name = format!("{stem}{next}");
            *next = next.saturating_add(1);
            if self.taken.insert(name.to_lowercase()) {
                return name;
            }
        }
    }
}

/// Gives `shape` a row of Shape Data for each of `values`, in their order.
pub(super) fn write(shape: &mut Shape, values: &[Named], meter: &mut Meter) -> Result<(), NoMemory> {
    if values.is_empty() {
        return Ok(());
    }
    let mut names = Names::default();
    let mut section = Section::new("Property", None);
    for Named { label, value } in values {
        let text = if let Value::Text(text) = value { text.len() } else { 0 };
        meter.charge(ROW_BYTES.saturating_add(label.len().saturating_mul(2)).saturating_add(text))?;
        let (kind, value) = match value {
            Value::Text(text) => (Kind::String, text_cell(text)),
            Value::Boolean(is_true) => (Kind::Boolean, plain(f64::from(u8::from(*is_true))).with_unit("BOOL")),
            Value::Number(number) => (Kind::Number, Cell::constant(number_value(*number))),
        };
        let mut row = Row { name: Some(Arc::from(names.give(label))), ..Row::default() };
        for (name, cell) in [("Label", text_cell(label)), ("Type", plain(f64::from(kind.code()))), ("Value", value)] {
            row.cells.insert(CellName::new(name), cell);
        }
        section.append_row(Arc::new(row));
    }
    Arc::make_mut(&mut shape.sheet).push_section(Arc::new(section));
    Ok(())
}

fn text_cell(text: &str) -> Cell {
    Cell::constant(diacraft_doc::Value::from_text(text)).with_unit("STR")
}

/// `number` with every digit it has.
fn number_value(number: f64) -> diacraft_doc::Value {
    diacraft_doc::Value::from_number(number).unwrap_or_else(|| diacraft_doc::Value::from_text("0"))
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/formats/graphmlfile/values/tests.rs"]
mod tests;
