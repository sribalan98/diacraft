//! What an update does to the instances of the master, worked out before anything is written.

use std::collections::{BTreeMap, HashMap};

use diacraft_doc::{ShapeList, ShapeType};

use super::{Change, Changes, Located};

/// What an update does to the instances of the master, worked out before anything is written.
#[derive(Default)]
pub(in crate::master_window) struct Plan {
    /// Every instance.
    pub instances: Vec<Located>,
    /// The instances that change.
    pub(super) changes: Vec<Change>,
    pub added: usize,
    pub removed: usize,
    /// For each page that got new members, the highest `ID` given on it.
    pub highest: BTreeMap<u32, u32>,
    /// The shape every instance stands for itself, when the master holds one shape.
    pub top: Option<u32>,
    /// For each page, the `ID`s of the instances on it.
    pub touched: BTreeMap<u32, Vec<u32>>,
    /// The shapes the members of an instance stand for after the update.
    pub(super) source: ShapeList,
    /// The kinds the shapes of the old master had.
    pub(super) kinds: HashMap<u32, ShapeType>,
}

impl Plan {
    /// Hands over the changes, to be written.
    pub(in crate::master_window) fn take_changes(&mut self) -> Changes {
        Changes { list: std::mem::take(&mut self.changes), source: self.source.clone(), kinds: std::mem::take(&mut self.kinds) }
    }
}
