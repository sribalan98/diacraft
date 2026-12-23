//! The changes of the instances, handed over to be written, with what the members are made from.

use std::collections::HashMap;

use diacraft_doc::{ShapeList, ShapeType};

use super::Change;

/// The changes of the instances, handed over to be written, with what the members are made from.
pub(in crate::master_window) struct Changes {
    pub(super) list: Vec<Change>,
    pub(super) source: ShapeList,
    pub(super) kinds: HashMap<u32, ShapeType>,
}

impl Changes {
    /// The changes, in the order of the instances.
    pub(in crate::master_window) fn list(&self) -> &[Change] {
        &self.list
    }
}
