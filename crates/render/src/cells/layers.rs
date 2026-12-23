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

use std::collections::HashSet;

use diacraft_color::Rgba;
use diacraft_doc::{CellAddr, SheetRef};

use crate::cells::read::Cx;

/// The colour a layer lays over a shape on that one layer: the line and text colour, with the alpha of `trans`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct LayerColour {
    pub color: Rgba,
    pub trans: f64,
}

/// The row numbers a `LayerMember` string lists: split on semicolons, trimmed, empty pieces dropped, a piece that is
/// not digits dropped. A list is a set, so a number named twice is one.
pub(crate) fn parse_members(text: &str) -> Vec<u32> {
    let mut seen = HashSet::new();
    text.split(';').filter_map(|piece| piece.trim().parse::<u32>().ok()).take(1_024).filter(|row| seen.insert(*row)).collect()
}

/// The layers of the shape at `at`, as row numbers of the table of its page: those its own `LayerMember` lists. A master shape's list counts for nothing, as the cell is not
/// taken from a master.
pub(crate) fn members_of(cx: &Cx<'_, '_>, at: &SheetRef) -> Vec<u32> {
    cx.text_at(at, &CellAddr::direct("LayerMember")).map(|text| parse_members(&text)).unwrap_or_default()
}
