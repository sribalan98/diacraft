//! The rows of one `Layer` section, by row and by name.

use crate::read::document::layers::PRODUCER_LAYERS;
use crate::write::elements::layers::ROW_BYTES;
use crate::write::elements::layers::starved;
use crate::write::{WriteError, WriteWork};
use diacraft_doc::Section;
use std::collections::HashMap;

/// The rows of one `Layer` section, by row and by name.
#[derive(Clone, Debug, Default)]
pub(super) struct Rows {
    /// The `Name` of each row, by the row's `IX`.
    pub(super) by_ix: HashMap<u32, String>,
    /// The first row of each name that is no layer of LibreOffice's.
    pub(super) first: HashMap<String, u32>,
}

impl Rows {
    /// The rows of `section`, each a step, the names' bytes and the maps' entries charged to the memory a save may hold **before** they are made.
    pub(super) fn of(section: Option<&Section>, work: &mut WriteWork) -> Result<Rows, WriteError> {
        let mut rows = Rows::default();
        let Some(section) = section else { return Ok(rows) };
        let count = section.rows.len();
        let mut held = 0u64;
        for row in section.rows.iter() {
            let name = row.cells.get("Name").and_then(|c| c.value.as_ref()).map_or(0, |v| v.text().len());
            held = held.saturating_add(ROW_BYTES).saturating_add(2 * name as u64);
        }
        let cap = work.memory_cap;
        work.memory_room = work.memory_room.checked_sub(held).ok_or(WriteError::Limit { what: "memory for the layers of a page", max: cap })?;
        rows.by_ix.try_reserve(count).map_err(|_| starved(count))?;
        rows.first.try_reserve(count).map_err(|_| starved(count))?;
        for row in section.rows.iter() {
            work.order_steps = work.order_steps.saturating_add(1);
            let Some(ix) = row.ix else { continue };
            let Some(name) = row.cells.get("Name").and_then(|c| c.value.as_ref()).map(|v| v.text()) else { continue };
            rows.by_ix.entry(ix).or_insert_with(|| name.to_owned());
            if !PRODUCER_LAYERS.contains(&name) {
                rows.first.entry(name.to_owned()).or_insert(ix);
            }
        }
        Ok(rows)
    }
}
