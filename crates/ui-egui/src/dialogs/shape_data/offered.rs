//! What `shapedata.types` offered a dialog when it opened.

use std::collections::BTreeMap;

use super::{Live, TypeInfo};

#[derive(Clone, Debug, Default)]
pub(super) struct Offered {
    /// The eight types, whose number examples are in the unit of the shape's page.
    pub(super) types: Vec<TypeInfo>,
    /// The Calendar list of a date field by the calendar the field holds ([`calendar_key`](super::calendar_key)), `(number, name)`.
    pub(super) calendars: BTreeMap<u32, Vec<(u32, String)>>,
}

impl Offered {
    /// The type `kind` names, or a string's for a type the engine does not list.
    pub(super) fn type_of(&self, kind: &str) -> Option<&TypeInfo> {
        self.types.iter().find(|t| t.id == kind).or_else(|| self.types.iter().find(|t| t.id == "string"))
    }

    /// The controls that apply to a field of the type `kind`.
    pub(super) fn live(&self, kind: &str) -> Live {
        self.type_of(kind).map_or_else(Live::default, |t| t.live)
    }
}
