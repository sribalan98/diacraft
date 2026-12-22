//! The fields of a shape, found by their row names in any case.

use std::collections::HashMap;

use crate::draw::shapedata::Field;

use super::{Given, Record};

/// The fields of a shape, found by their row names in any case.
pub(in crate::draw::data::shapedata_sets) struct Held<'f> {
    by_name: HashMap<String, &'f Field>,
}

impl<'f> Held<'f> {
    pub(in crate::draw::data::shapedata_sets) fn of(fields: &'f [Field]) -> Held<'f> {
        let mut by_name = HashMap::with_capacity(fields.len());
        for field in fields {
            by_name.entry(field.row.to_lowercase()).or_insert(field);
        }
        Held { by_name }
    }

    fn named(&self, name: &str) -> Option<&'f Field> {
        self.by_name.get(&name.to_lowercase()).copied()
    }

    /// The field of the shape that `given` is: the one in the row the record says its set put it in, whatever its label is now, else the one that has its row name and its label.
    pub(in crate::draw::data::shapedata_sets) fn home(&self, record: &Record, given: &Given) -> Option<&'f Field> {
        record
            .row_of(given)
            .and_then(|row| self.named(row))
            .or_else(|| [&given.row, &given.name].into_iter().filter_map(|name| self.named(name)).find(|f| given.is_labelled(f)))
    }
}
