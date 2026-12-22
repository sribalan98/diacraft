//! The help map.

use std::collections::HashSet;

use crate::inline::valid_id;
use crate::{Code, MAX_MAP_ROWS, Problem, report};

use super::{Place, rows, unescape};

/// Where a place's help is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MapTarget {
    /// A topic, and a place in it.
    Topic {
        /// The topic.
        id: String,
        /// The anchor.
        anchor: Option<String>,
    },
    /// No topic, with why.
    None {
        /// Why.
        note: String,
    },
}

/// A row of the help map.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MapRow {
    /// The place.
    pub place: Place,
    /// Where its help is.
    pub target: MapTarget,
    /// The line of the row.
    pub line: usize,
}

/// The help map.
#[derive(Clone, Debug, Default)]
pub struct Map {
    rows: Vec<MapRow>,
}

impl Map {
    /// Reads `map.tsv`, skipping the rows that break a rule.
    pub fn parse(text: &str) -> (Map, Vec<Problem>) {
        let mut problems = Vec::new();
        let mut map = Map::default();
        let mut seen = HashSet::new();
        for (n, columns) in rows(text, MAX_MAP_ROWS, &mut problems) {
            match map_row(n, &columns) {
                Err((code, detail)) => report(&mut problems, n, code, &detail),
                Ok(row) if !seen.insert(row.place.clone()) => {
                    report(&mut problems, n, Code::RowDuplicate, columns.first().copied().unwrap_or_default())
                }
                Ok(row) => map.rows.push(row),
            }
        }
        problems.sort_by_key(|p| p.line);
        (map, problems)
    }

    /// The target of `place`.
    pub fn get(&self, place: &Place) -> Option<&MapTarget> {
        self.rows.iter().find(|r| &r.place == place).map(|r| &r.target)
    }

    /// The rows, in order.
    pub fn rows(&self) -> &[MapRow] {
        &self.rows
    }
}

fn map_row(line: usize, columns: &[&str]) -> Result<MapRow, (Code, String)> {
    let [place, target, note] = columns else { return Err((Code::RowColumns, format!("{} columns", columns.len()))) };
    let parsed = Place::parse(place).ok_or_else(|| (Code::PlaceSyntax, (*place).to_owned()))?;
    let note = unescape(note).ok_or((Code::RowEscape, String::new()))?;
    let target = if *target == "none" {
        if note.trim().is_empty() {
            return Err((Code::MapTarget, "none needs a note".to_owned()));
        }
        MapTarget::None { note: note.trim().to_owned() }
    } else {
        let (id, anchor) = match target.split_once('#') {
            Some((id, anchor)) => (id, Some(anchor)),
            None => (*target, None),
        };
        if !valid_id(id) || !anchor.is_none_or(valid_id) {
            return Err((Code::MapTarget, (*target).to_owned()));
        }
        MapTarget::Topic { id: id.to_owned(), anchor: anchor.map(str::to_owned) }
    };
    Ok(MapRow { place: parsed, target, line })
}
