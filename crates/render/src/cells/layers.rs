//! Layers: which shapes a page's layer table hides, and which colour a layer lays over its one shape.
//!
//! * A shape is **not drawn** only when it lists layers and every one of them is hidden. On no layer, or on a shown one
//!   among hidden ones, it is drawn.
//! * A group's members go by their own lists: a hidden group's own drawing goes, and a member on no layer stays.
//! * A list is read against the table of the page the shape sits on, and a background page has its own. A list that
//!   names a row the page lacks drops that part, and a shape left with nothing is on no layer.
//! * A layer's colour is laid over a shape on **exactly one** layer, and over no other.

mod layer_table;
mod verdict;

pub(crate) use layer_table::LayerTable;
pub(crate) use verdict::Verdict;

use std::collections::HashMap;
use std::collections::hash_map::Entry;

use diacraft_color::Rgba;
use diacraft_doc::{CellAddr, ShapeRef, SheetRef, Source};

use crate::cells::read::Cx;
use crate::frames::limits::WORK_PER_LAYER_ROW;

/// The colour a layer lays over a shape on that one layer: the line and text colour, with the alpha of `trans`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct LayerColour {
    pub color: Rgba,
    pub trans: f64,
}

/// The row numbers a `LayerMember` string lists: split on semicolons, trimmed, empty pieces dropped, a piece that is
/// not digits dropped.
pub(crate) fn parse_members(text: &str) -> Vec<u32> {
    text.split(';').filter_map(|piece| piece.trim().parse::<u32>().ok()).take(1_024).collect()
}

/// The layers of the shape at `at`, as row numbers of the table of its page. A list found on the master is carried through the master's
/// table to the names, and the names to the page's table; a list of the shape's own is taken as it is.
pub(crate) fn members_of(cx: &Cx<'_, '_>, at: &SheetRef, page: &LayerTable, masters: &mut HashMap<u32, LayerTable>) -> Vec<u32> {
    members_of_with(cx, at, page, masters, &mut HashMap::new(), &mut |_, _| true)
}

/// As [`members_of`], keeping the page rows each master shape's list maps to in `mapped` for the rest of the walk, and charging `charge` with
/// the master and the rows of its table before it is read. When the charge is refused no table is read and the shape is on no layer.
pub(crate) fn members_of_with(
    cx: &Cx<'_, '_>,
    at: &SheetRef,
    page: &LayerTable,
    masters: &mut HashMap<u32, LayerTable>,
    mapped: &mut HashMap<ShapeRef, Vec<u32>>,
    charge: &mut dyn FnMut(u32, u64) -> bool,
) -> Vec<u32> {
    let addr = CellAddr::direct("LayerMember");
    let Some(found) = cx.res.resolve(at, &addr) else {
        return Vec::new();
    };
    let Some(text) = cx.text_at(at, &addr) else {
        return Vec::new();
    };
    let listed = parse_members(&text);
    if listed.is_empty() {
        return listed;
    }
    match &found.value.source {
        Source::Master(master_shape) => {
            let diacraft_doc::Owner::Master(id) = master_shape.owner else {
                return listed;
            };
            if let Some(rows) = mapped.get(master_shape) {
                return rows.clone();
            }
            let table = match masters.entry(id) {
                Entry::Occupied(slot) => slot.into_mut(),
                Entry::Vacant(slot) => {
                    let rows = LayerTable::rows_at(cx, &SheetRef::Master(id));
                    let table = if charge(id, rows.saturating_mul(WORK_PER_LAYER_ROW)) {
                        LayerTable::read(cx, &SheetRef::Master(id))
                    } else {
                        LayerTable::default()
                    };
                    slot.insert(table)
                }
            };
            let rows: Vec<u32> = listed
                .iter()
                .filter_map(|ix| table.rows.get(ix))
                .filter_map(|row| row.name_univ.as_deref())
                .filter_map(|name| page.by_name(name))
                .collect();
            mapped.insert(master_shape.clone(), rows.clone());
            rows
        }
        _ => listed,
    }
}
