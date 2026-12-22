//! Arrange by: the order the grid shows the rows of a data set in. The drawing holds the sort (`data.view`), which is no undo step, and
//! `window.externalDataArrange` chooses it, as the row menu's Arrange by will.
//!
//! **How values compare** (ours: what the reference does is not read): by the column's type, so that numbers, dates, durations and amounts of money compare as numbers and
//! false comes before true, and texts without regard to case. A value that is no value of its column's type comes after those that are, as a text. A blank cell comes last
//! whichever way the rows run, and rows with equal values keep the order of the data set.

use std::cmp::Ordering;

use diacraft_engine::doc::data_sets::{Column, DataSet, Sort};
use serde_json::json;

use crate::app::DiacraftApp;

/// What a row is arranged by: its value in the column of the sort.
#[derive(Debug, PartialEq)]
enum Key {
    Number(f64),
    /// The value in lower case: a text, or a value that is no value of the column's type.
    Text(String),
    Blank,
}

impl DiacraftApp {
    /// `window.externalDataArrange {column?, set?}`: arranges the rows of the data set `set` (the tab in front with none) by the column of identity `column`, or puts them
    /// back in the data set's own order with none. Choosing the column the rows are arranged by turns them the other way (provisional: the reference's way is not
    /// read).
    pub(crate) fn external_data_arrange(&mut self, set: Option<u32>, column: Option<&str>) -> diacraft_engine::Result<()> {
        const ID: &str = "window.externalDataArrange";
        let Some(set) = set.or_else(|| self.external_data_front()) else {
            return Err(diacraft_engine::EngineError::Disabled { cmd: ID.to_owned(), reason: "the drawing holds no data set".to_owned() });
        };
        let ascending = column.is_some_and(|column| {
            let now = self.session().document().and_then(|doc| doc.data_sets.sort_of(set));
            !now.is_some_and(|sort| &*sort.column == column && sort.ascending)
        });
        // `data.view` refuses a data set or a column that is not there, in its own words.
        self.execute("data.view", &json!({"sort": {"set": set, "column": column, "ascending": ascending}}))?;
        Ok(())
    }
}

fn key_of(column: &Column, value: Option<&str>) -> Key {
    let Some(text) = value.filter(|v| !v.trim().is_empty()) else { return Key::Blank };
    match diacraft_engine::data_cell_number(column, Some(text)) {
        // -0 is 0: the two are equal, and equal rows keep their order.
        Some(number) => Key::Number(number + 0.0),
        None => Key::Text(text.to_lowercase()),
    }
}

/// The order of two rows' keys: blank cells last whichever way, numbers before texts, and the other way round when `ascending` is false.
fn compare(a: &Key, b: &Key, ascending: bool) -> Ordering {
    let order = match (a, b) {
        (Key::Blank, Key::Blank) => return Ordering::Equal,
        (Key::Blank, _) => return Ordering::Greater,
        (_, Key::Blank) => return Ordering::Less,
        (Key::Number(a), Key::Number(b)) => a.total_cmp(b),
        (Key::Number(_), Key::Text(_)) => Ordering::Less,
        (Key::Text(_), Key::Number(_)) => Ordering::Greater,
        (Key::Text(a), Key::Text(b)) => a.cmp(b),
    };
    if ascending { order } else { order.reverse() }
}

/// The places in `set.rows()` of the rows as the grid shows them, top to bottom: by `sort`, and in the data set's own order when there is none or when it names a column
/// that is not there.
pub(super) fn order_of(set: &DataSet, sort: Option<&Sort>) -> Vec<usize> {
    let mut places: Vec<usize> = (0..set.rows().len()).collect();
    let Some(sort) = sort else { return places };
    let Some((at, column)) = set.columns().iter().enumerate().find(|(_, column)| column.identity == sort.column) else { return places };
    let keys: Vec<Key> = set.rows().iter().map(|row| key_of(column, row.values.get(at).and_then(|v| v.as_deref()))).collect();
    // A stable sort: rows with equal values keep the order of the data set.
    places.sort_by(|&a, &b| match (keys.get(a), keys.get(b)) {
        (Some(a), Some(b)) => compare(a, b, sort.ascending),
        _ => Ordering::Equal,
    });
    places
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/panes/external_data/sort/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/ui-egui/src/panes/external_data/sort/kani_proofs.rs"]
mod kani_proofs;
