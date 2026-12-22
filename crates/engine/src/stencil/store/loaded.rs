//! A stencil file that was opened: its bytes and document part, and a master's part read when it is asked for.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Master, Shape};
use diacraft_native::LazyPackage;

use crate::memory::Hold;
use crate::stencil::index;
use crate::stencil::{MasterSpec, Units};

use super::{Why, why};

/// A stencil file that was opened: its bytes and document part, and a master's part read when it is asked for.
#[derive(Debug)]
pub(super) struct Loaded {
    pub(super) file: LazyPackage,
    /// Where each master of the file is in its list, by its `ID`: the first of an `ID`.
    pub(super) positions: HashMap<u32, usize>,
    /// What the file's bytes and document part take of the memory budget.
    pub(super) base: u64,
    /// `base` and the masters kept parsed, for as long as the stencil is kept.
    pub(super) hold: Hold,
}

impl Loaded {
    /// The master `spec` is on a page of `units`, as the file holds it. The index says which part a master and units read, so no part is chosen by name and none
    /// the index does not name is read; the part must be the master it should be, and name only masters the index lists.
    pub(super) fn part(&self, record: &index::Stencil, spec: &MasterSpec, units: Units) -> Result<Arc<Master>, Why> {
        let part = record.parts.iter().find(|part| part.master == spec.id).ok_or(Why::WrongFile)?;
        let number = if units == Units::Metric { part.metric } else { part.us };
        let position = *self.positions.get(&number).ok_or(Why::WrongFile)?;
        let read = self.file.master(position);
        self.hold.set(self.base.saturating_add(self.file.cached().bytes));
        let master = read.map_err(|error| why(&error))?;
        if master.raw.get("BaseID") != Some(spec.guid_for(units).as_str()) || !names_only_listed(&master, record) {
            return Err(Why::WrongFile);
        }
        Ok(master)
    }
}

/// Whether every master a shape of `master` names is one the index lists a part for in this stencil.
fn names_only_listed(master: &Master, record: &index::Stencil) -> bool {
    let mut listed: Option<HashSet<u32>> = None;
    let mut stack: Vec<&Shape> = master.shapes.iter().map(AsRef::as_ref).collect();
    while let Some(shape) = stack.pop() {
        let written = shape.raw.get("Master").map(|text| text.parse::<u32>().ok());
        for named in shape.master.map(Some).into_iter().chain(written) {
            let listed = listed.get_or_insert_with(|| record.parts.iter().flat_map(|part| [part.us, part.metric]).collect());
            if !named.is_some_and(|number| listed.contains(&number)) {
                return false;
            }
        }
        stack.extend(shape.children.iter().map(AsRef::as_ref));
    }
    true
}
