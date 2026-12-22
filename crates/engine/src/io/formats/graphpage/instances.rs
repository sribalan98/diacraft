//! The instances a page is made of: the master each comes from, brought into the drawing once, and the `ID` and the name each goes by.

mod unmade;

pub(crate) use unmade::Unmade;

use std::collections::HashSet;

use diacraft_doc::{Document, Shape};

use super::{Meter, NoMemory};
use crate::draw::{names, page_stats};
use crate::stencil::{MasterSpec, Units, ensure_master_in, find_master};

/// What the model holds for a master, which a drawing has once.
const MASTER_BYTES: usize = 2_097_152;

/// What the next instance on a page takes from those before it. Asked of the page once, and kept, so that a shape costs the same however many the page holds.
pub(crate) struct Instances {
    units: Units,
    highest: u32,
    /// The names that an instance has alone.
    held: HashSet<String>,
}

impl Instances {
    /// For the page `page` as it is now.
    pub(crate) fn of(doc: &Document, page: u32) -> Result<Instances, NoMemory> {
        let (highest, _) = page_stats(doc, page).ok_or(NoMemory)?;
        Ok(Instances { units: Units::of_page(doc, page), highest, held: HashSet::new() })
    }

    pub(crate) fn next_id(&mut self) -> Result<u32, NoMemory> {
        self.highest = self.highest.checked_add(1).ok_or(NoMemory)?;
        Ok(self.highest)
    }

    /// Takes the `ID`s up to `highest` as given.
    pub(crate) fn took(&mut self, highest: u32) {
        self.highest = self.highest.max(highest);
    }

    pub(crate) fn units(&self) -> Units {
        self.units
    }

    /// Makes `shape` an instance of the master called `id` in the catalogue, with the name its drop would give it.
    pub(crate) fn become_one(&mut self, doc: &mut Document, meter: &mut Meter, shape: &mut Shape, id: &str) -> Result<&'static MasterSpec, Unmade> {
        let master = find_master(id).ok_or(NoMemory)?;
        let before = doc.masters.len();
        shape.master = Some(ensure_master_in(doc, master, self.units).map_err(|error| Unmade::Master(error.into()))?);
        if doc.masters.len() > before {
            meter.charge(MASTER_BYTES)?;
        }
        let base = names::base_name(master.name);
        let name = if self.held.contains(&base) { names::numbered(&base, shape.id) } else { base.as_str().into() };
        self.held.insert(base);
        names::set_name(shape, name);
        Ok(master)
    }
}
