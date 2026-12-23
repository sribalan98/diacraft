//! The lanes of a layout: the room the labels of the connectors ask for, and the ways the layout kept past the shapes, for the routes after it (`obstacle_detour/lane.rs`).

use std::collections::{HashMap, HashSet};

use diacraft_doc::Document;
use diacraft_layout::{Direction, Lane, Style};

use super::super::obstacle_detour::Lanes;
use super::super::read::Reader;
use super::super::{Problem, label, scan};

/// The most labels a layout measures for the room they ask for: the rest ask for none.
const MAX_MEASURED: usize = 2_000;

/// The room across the flow that the label of each connector `ids` asks for: its width where the flow runs up or down the page, its height where it runs across. A style that is no flowchart
/// keeps no room.
pub(super) fn rooms(doc: &Document, page: u32, ids: &[u32], style: Style) -> Result<Vec<f64>, Problem> {
    let Style::Flowchart(direction) = style else { return Ok(Vec::new()) };
    let across_page = matches!(direction, Direction::LeftToRight | Direction::RightToLeft);
    let wanted: HashSet<u32> = ids.iter().copied().take(MAX_MEASURED).collect();
    let found = scan::find_named(doc, page, &wanted)?;
    let reader = Reader::new(doc);
    let room = |id: &u32| label::own(&reader, found.get(id)?).map(|own| if across_page { own.size.1 } else { own.size.0 });
    Ok(ids.iter().map(|id| room(id).unwrap_or(0.0)).collect())
}

/// The lanes of connectors `ids` as the routes take them. `straight_bends` bends a straight connector at its lane (`relayout::Request::straight_bends`).
pub(super) fn kept(ids: &[u32], lanes: Vec<Lane>, straight_bends: bool) -> Lanes {
    let lanes: HashMap<u32, Lane> = ids.iter().copied().zip(lanes).filter(|(_, lane)| !lane.corners.is_empty()).collect();
    Lanes { lanes, bend_straight: straight_bends }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/relayout/lanes/tests.rs"]
mod tests;
