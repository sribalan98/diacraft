//! The units of a part that its `def` attributes name, **by name, one name for a sheet or a section** (the format's 3.19): a `same` takes the copy ([`super::vocab::el::SAME`](crate::model::vocab::el::SAME)).

use std::collections::HashMap;

use diacraft_doc::stamp::Stamp;

use super::AnyDef;

/// The units of a part that its `def` attributes name, **by name, one name for a sheet or a section** (the format's 3.19): a `same` takes the copy
/// ([`super::vocab::el::SAME`](crate::model::vocab::el::SAME)). A name holds the copy when the decode keeps units and nothing when it only checks.
#[derive(Default)]
pub(in crate::model) struct Defs {
    map: HashMap<String, AnyDef>,
    /// The names in the order they were given, for the names of a unit that is not read to be taken back.
    order: Vec<String>,
}
impl Defs {
    pub(in crate::model) fn clear(&mut self) {
        self.map.clear();
        self.order.clear();
    }

    pub(in crate::model) fn get(&self, name: &str) -> Option<&AnyDef> {
        self.map.get(name)
    }

    /// The fingerprint of the unit a name names.
    pub(in crate::model) fn fingerprint_of(&self, name: &str) -> Option<Stamp> {
        self.map.get(name).map(AnyDef::fp)
    }

    /// Gives `name` to a unit, if no unit of the part has it: whether it was given.
    pub(in crate::model) fn insert(&mut self, name: String, def: AnyDef) -> bool {
        if self.map.contains_key(&name) {
            return false;
        }
        self.order.push(name.clone());
        self.map.insert(name, def);
        true
    }

    /// Where the names are now, for [`Defs::rollback`].
    pub(in crate::model) fn mark(&self) -> usize {
        self.order.len()
    }

    /// Takes back the names given since `mark`: a unit that is not read gives none.
    pub(in crate::model) fn rollback(&mut self, mark: usize) {
        while self.order.len() > mark {
            if let Some(name) = self.order.pop() {
                self.map.remove(&name);
            }
        }
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/sheetxml/src/model/share/defs/probes.rs"]
mod probes;
