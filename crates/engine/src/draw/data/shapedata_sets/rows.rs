//! Which row of a shape each field of a shape data set is in (the rules are said in [`super`]).
//!
//! A set names the row of each of its fields, and two sets of one file can name one row for two fields: the reference application numbers its rows (`Row_1`, `Row_2`), so it is the usual case.
//! A set's field is in the row the shape's record says the set put it in. Without a record it is in the row of its own name when that row has its label. A field that is in no row of the shape is
//! given a new one, under its own name or, when that is used, the first of `<name>_2`, `<name>_3` and so on that is free, as a new field of a shape is named.

mod given;
mod held;
mod places;

pub(super) use given::{Given, given_by, name_new};
pub(super) use held::Held;
pub(super) use places::Places;

use std::collections::{BTreeMap, HashMap, HashSet};

use crate::draw::shapedata::Field;

/// The longest record that is read or written, in bytes.
pub(super) const MAX_RECORD_BYTES: usize = 256 * 1024;

/// What a shape records of the rows its sets gave it: a set's name, the row name of a field in the set, and the shape's row that field is in. Its text is a JSON object of objects.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Record(BTreeMap<String, BTreeMap<String, String>>);

impl Record {
    /// The record a text holds; a text that is none is an empty record.
    pub(super) fn read(text: &str) -> Record {
        serde_json::from_str(text).map(Record).unwrap_or_default()
    }

    /// The record as text, `None` for an empty one and for one past [`MAX_RECORD_BYTES`] (the labels say where the fields are then).
    pub(super) fn text(&self) -> Option<String> {
        if self.0.is_empty() {
            return None;
        }
        serde_json::to_string(&self.0).ok().filter(|text| text.len() <= MAX_RECORD_BYTES)
    }

    fn row_of(&self, given: &Given) -> Option<&str> {
        self.0.get(&given.set)?.get(&given.row).map(String::as_str)
    }

    /// Records the rows of the set's fields, in place of what it said of the set; none for a set with no field.
    pub(super) fn put(&mut self, set: &str, places: BTreeMap<String, String>) {
        if places.is_empty() {
            self.0.remove(set);
        } else {
            self.0.insert(set.to_owned(), places);
        }
    }

    pub(super) fn remove(&mut self, set: &str) {
        self.0.remove(set);
    }

    pub(super) fn rename(&mut self, from: &str, to: &str) {
        if let Some(places) = self.0.remove(from) {
            self.0.insert(to.to_owned(), places);
        }
    }

    /// Leaves out the sets `names` does not list and the rows `known` (lower case) does not hold.
    pub(super) fn keep(&mut self, names: &[String], known: &HashSet<String>) {
        self.0.retain(|set, places| {
            places.retain(|_, row| known.contains(&row.to_lowercase()));
            !places.is_empty() && names.contains(set)
        });
    }
}

/// The rows of the shape that the fields `given` are in. Two with one label share a row, and the first gives the cells. A field whose row has another label by now is written over it, unless
/// another field given has that row or one of `staying`, the fields of the shape's other sets, has the row and its label: then it gets a row of its own.
pub(super) fn places(held: &Held<'_>, record: &Record, given: &[Given], staying: &[&Given]) -> Places {
    let mut out = Places { of: vec![None; given.len()], over: HashMap::new() };
    let homes: Vec<Option<(&Field, bool)>> = given.iter().map(|g| held.home(record, g).map(|f| (f, g.is_labelled(f)))).collect();
    for (n, home) in homes.iter().enumerate() {
        if let Some((field, true)) = home {
            out.over.entry(field.row.clone()).or_insert(n);
            out.put(n, field);
        }
    }
    if homes.iter().flatten().all(|(_, same)| *same) {
        return out;
    }
    let others: HashSet<&str> = staying.iter().filter_map(|g| held.home(record, g).filter(|f| g.is_labelled(f))).map(|f| f.row.as_str()).collect();
    for (n, home) in homes.iter().enumerate() {
        if let Some((field, false)) = home
            && !others.contains(field.row.as_str())
            && !out.over.contains_key(&field.row)
        {
            out.over.insert(field.row.clone(), n);
            out.put(n, field);
        }
    }
    out
}
