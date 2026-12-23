//! A row of the table.

use std::collections::HashMap;

use super::Test;
use super::{TURNS, Table, clauses, default_of, is_kept_value, keys_kept_of, table, value_in};

/// The condition of a row that has none: the shape is not turned inside its box (item 3).
const UNTURNED: &str = "direction=east";

/// What a save writes for a key that a condition asks to be above zero and that draw.io gives 0: the notch of the notched arrow and of the chevron.
const WRITTEN_ABOVE_ZERO: &str = "15";

/// What a row of the table draws.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// An instance of one of DiaCraft's built-in masters.
    Master,
    /// One of the outlines M-GEO builds, as the shape's own `Geometry`.
    Figure,
}

/// A row of the table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Row {
    /// The draw.io name: a `shape` value, or `shape|icon`.
    pub key: &'static str,
    /// The id of the master, or the name of the figure.
    pub target: &'static str,
    /// What the row draws.
    pub kind: Kind,
    /// The condition the style's values must meet, as the table writes it; `None` for a row of a name that needs none.
    pub when: Option<&'static str>,
}

impl Row {
    /// Whether the open turns the master of this row by the cell's `direction`: its condition is `turns`.
    pub fn turns(&self) -> bool {
        self.when == Some(TURNS)
    }

    /// The condition the row is chosen by: its own, or that the shape is not turned.
    pub(super) fn condition(&self) -> &'static str {
        self.when.unwrap_or(UNTURNED)
    }

    /// The style keys a save writes beside the name, so that draw.io draws the shape as the row's master shows it and the file reads back as this row: each key of the condition that
    /// draw.io's own value does not meet, with a value that does. The one list of what a saved shape of a library carries back of its parameters.
    pub fn written(&self) -> Vec<(&'static str, &'static str)> {
        let all = clauses(self.condition()).unwrap_or_default();
        all.into_iter()
            .filter(|(name, test)| !test.meets(default_of(name)))
            .filter_map(|(name, test)| {
                let value = match test {
                    Test::AboveZero => WRITTEN_ABOVE_ZERO,
                    Test::Zero => "0",
                    Test::OneOf(words) => words.split('|').next()?,
                    Test::EndsWith(end) => written_ending(end),
                    // Draw.io's own value is none: there is nothing to write.
                    Test::Absent => return None,
                };
                Some((name, value))
            })
            .collect()
    }

    /// What a shape drawn by this row keeps of its style for the save, in [`VALUES_ROW`](crate::model::figures::library::VALUES_ROW): `key=value` for each key of the condition that several words meet, with the word `value`
    /// gives it. `None` for a row that can say all it writes, and for a library that keeps no values ([`box_values`](crate::model::figures::library::box_values)' two).
    pub(crate) fn kept_values<'s>(&self, value: impl Fn(&str) -> Option<&'s str>) -> Option<String> {
        let keys = keys_kept_of(self.key);
        let kept: Vec<String> = clauses(self.condition())
            .unwrap_or_default()
            .into_iter()
            .filter(|(name, test)| keys.contains(name) && test.has_several())
            .filter_map(|(name, test)| value(name).filter(|v| test.meets(v) && is_kept_value(name, v)).map(|v| format!("{name}={v}")))
            .collect();
        (!kept.is_empty()).then(|| kept.join(";"))
    }

    /// [`Row::written`], with the file's own word, which `kept` holds (`Row::kept_values`), for each key it still meets the row with. A drawing's file holds the text, so it is checked.
    pub fn written_from(&self, kept: Option<&str>) -> Vec<(&'static str, String)> {
        let asked = clauses(self.condition()).unwrap_or_default();
        self.written()
            .into_iter()
            .map(|(name, said)| {
                let own = kept
                    .and_then(|kept| values_of(self.key, kept).find(|(key, _)| *key == name))
                    .map(|(_, own)| own)
                    .filter(|own| asked.iter().any(|(key, test)| *key == name && test.meets(own)));
                (name, own.unwrap_or(said).to_owned())
            })
            .collect()
    }
}

/// The keys and values of `kept`, the text of a [`VALUES_ROW`](crate::model::figures::library::VALUES_ROW), that may be written into the style of a shape named `shape`. A drawing's file holds the text, so each is checked
/// again, and nothing but the library's keys with such values comes out of it.
pub fn values_of<'k>(shape: &str, kept: &'k str) -> impl Iterator<Item = (&'static str, &'k str)> + use<'k> {
    keys_kept_of(shape).iter().filter_map(move |key| {
        let value = value_in(kept, key)?;
        is_kept_value(key, value).then_some((*key, value))
    })
}

/// What a save writes for a key a condition asks to end so, when the shape kept no value of its own: for the symbol of the older gateway form, the exclusive gateway, BPMN's plain one.
fn written_ending(end: &'static str) -> &'static str {
    if end == "Gw" { "exclusiveGw" } else { end }
}

pub(super) fn parse(text: &'static str) -> Table {
    let mut rows: Vec<Row> = Vec::new();
    let mut by_key: HashMap<&'static str, Vec<usize>> = HashMap::new();
    // The first line is the header.
    for line in text.lines().skip(1) {
        let mut columns = line.split('\t');
        let (Some(key), Some(target), Some(kind)) = (columns.next(), columns.next(), columns.next()) else { continue };
        let kind = match kind.trim() {
            "master" => Kind::Master,
            "figure" => Kind::Figure,
            _ => continue,
        };
        let when = columns.next().map(str::trim).filter(|c| !c.is_empty());
        if key.is_empty() || target.is_empty() || when.is_some_and(|c| clauses(c).is_none()) {
            continue;
        }
        let of_key = by_key.entry(key).or_default();
        if of_key.iter().any(|at| rows.get(*at).is_some_and(|row| row.when.is_none() || row.turns())) {
            continue;
        }
        of_key.push(rows.len());
        rows.push(Row { key, target, kind, when });
    }
    Table { rows, by_key }
}

/// Every row of the table, in the file's order.
pub fn rows() -> &'static [Row] {
    &table().rows
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/mxfile/src/model/figures/library/row/tests.rs"]
mod tests;
