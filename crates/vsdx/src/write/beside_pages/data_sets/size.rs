//! The size of the list a save would write, counted before its tree is built: a key value is an element for each key column and linked row, millions of them for a wide key.

use std::collections::{HashMap, HashSet};

use diacraft_doc::data_sets::{DataSets, Key, ReadOnly};

pub(super) use crate::parts::data_parts::MAX_DATA_PART_BYTES;
use crate::write::{R, WriteError};

/// What one `RowKeyValue`, and one `RowMap` or `RefreshConflict`, take in the part at the least, beside the key value's text.
const LEAST_KEY_VALUE: u64 = 32;
const LEAST_ROW_MAP: u64 = 32;

pub(super) const TOO_LARGE: &str = "the data sets would make a list larger than DiaCraft reads";

/// Refuses data sets whose links, conflicts and key values alone would make a list no read takes, before any element of it is made. `present`: the shapes a link may name.
pub(super) fn check_list_size(sets: &DataSets, present: &HashSet<(u32, u32)>) -> R<()> {
    let mut bytes = 0_u64;
    for set in sets.iter() {
        let mut rows: Vec<u32> = set.links().filter(|l| present.contains(&(l.page, l.shape))).map(|l| l.row).collect();
        let conflicts = set.conflicts().iter().filter(|c| present.contains(&(c.page, c.shape))).count();
        bytes = bytes.saturating_add((rows.len().saturating_add(conflicts) as u64).saturating_mul(LEAST_ROW_MAP));
        rows.sort_unstable();
        rows.dedup();
        if let Key::Columns(named) = set.key()
            && set.read_only().is_none_or(ReadOnly::rows_read)
        {
            let by_id: HashMap<u32, &diacraft_doc::data_sets::Row> = set.rows().iter().map(|r| (r.id, &**r)).collect();
            for identity in named {
                let at = set.columns().iter().position(|c| c.identity == *identity);
                for row in &rows {
                    let value = at.and_then(|at| by_id.get(row)?.values.get(at)?.as_deref()).map_or(0, str::len);
                    bytes = bytes.saturating_add(LEAST_KEY_VALUE).saturating_add(value as u64);
                }
                if bytes > MAX_DATA_PART_BYTES {
                    break;
                }
            }
        }
        if bytes > MAX_DATA_PART_BYTES {
            return Err(WriteError::Limit(TOO_LARGE));
        }
    }
    Ok(())
}
