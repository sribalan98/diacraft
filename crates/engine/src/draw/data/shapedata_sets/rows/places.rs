//! Where the fields that are applied to a shape go.

use std::collections::HashMap;

use crate::draw::shapedata::Field;

/// Where the fields that are applied to a shape go.
pub(in crate::draw::data::shapedata_sets) struct Places {
    /// The shape's row each field goes to, in the order of the fields: `None` until it is given a new one.
    pub(in crate::draw::data::shapedata_sets) of: Vec<Option<String>>,
    /// For each row of the shape that is written over, the place in the list of the field whose cells it takes.
    pub(in crate::draw::data::shapedata_sets) over: HashMap<String, usize>,
}

impl Places {
    pub(super) fn put(&mut self, n: usize, field: &Field) {
        if let Some(place) = self.of.get_mut(n) {
            *place = Some(field.row.clone());
        }
    }
}
