//! What reading one page's shapes keeps as it goes: the numbering, the ids connectors name, the index, and the `Connect` rows.

use super::super::connectors::{self};
use crate::index::PageShapes;
use crate::read::elements::shapes::Numbered;
use std::collections::{HashMap, HashSet};

/// What reading one page's shapes keeps as it goes: the numbering, the ids connectors name, the index, and the `Connect` rows.
pub(crate) struct Scope<'a, 't> {
    pub(super) numbers: &'a HashMap<usize, Numbered>,
    /// The hyperlinks (by address) a shape stands in.
    pub(super) links: &'a HashSet<usize>,
    pub(super) ids: connectors::Ids<'t>,
    pub(super) index: PageShapes,
    pub(super) connects: Vec<diacraft_doc::Connect>,
    /// The glue DiaCraft's data carries for ends glued to a connector: put among `connects` once the page's shapes are numbered and read, those whose
    /// target the page holds.
    pub(super) glued: Vec<diacraft_doc::Connect>,
    /// The `ID`s of the page's modelled shapes, made at the first carried glue ([`Scope::modelled_ids`]).
    pub(super) modelled: Option<HashSet<u32>>,
    /// How deep in groups the shapes being read are.
    pub(super) depth: usize,
    pub(super) group_ordinal: Option<u32>,
    /// The ends of connectors that name another connector, glued to a row of it.
    pub(super) onto: super::super::onto::Onto,
}

impl Scope<'_, '_> {
    /// The `ID`s the page's modelled shapes have.
    pub(super) fn modelled_ids(&mut self) -> &HashSet<u32> {
        let numbers = self.numbers;
        self.modelled.get_or_insert_with(|| numbers.values().filter(|n| n.modelled).map(|n| n.id).collect())
    }
}
