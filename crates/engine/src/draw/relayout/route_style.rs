//! Where a layout writes the routing style, and in which cells.

use std::collections::{HashMap, HashSet};

use super::super::read::Reader;
use super::scope::Wire;
use diacraft_doc::SheetRef;

/// Where a layout writes the routing style. The two numbers of a variant are what the cells hold: `RouteStyle` or `ShapeRouteStyle`, then `LineRouteExt` or `ConLineRouteExt`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Routing {
    /// Nothing of it is written, and the connectors are routed again in the style they have (**Apply routing style to connectors** cleared).
    #[default]
    Keep,
    /// **Apply routing style to connectors**. On a whole page the page takes the style and no connector's own cell is written, so that a connector with a style of its own keeps it
    /// and the others follow the page. On a selection the connectors of the selection take it in their own cells, and the page's cells are not written.
    Apply(f64, f64),
    /// The page's cells and every connector's of the scope: what an import that lays its drawing out writes.
    Everywhere(f64, f64),
}

/// The page cells a layout writes for `routing`; `selection` is whether it works on the shapes named and not on the whole page.
pub(super) fn page_cells(reader: &Reader<'_>, page: u32, routing: Routing, selection: bool) -> Vec<(&'static str, f64)> {
    match routing {
        Routing::Keep => Vec::new(),
        Routing::Apply(..) if selection => Vec::new(),
        Routing::Apply(style, appearance) => {
            let mut cells = vec![("RouteStyle", style)];
            // Straight is what a page with no value draws, so the cell is written only over another value.
            if appearance != 1.0 || reader.number(&SheetRef::Page(page), "LineRouteExt") != 0.0 {
                cells.push(("LineRouteExt", appearance));
            }
            cells
        }
        Routing::Everywhere(style, appearance) => vec![("RouteStyle", style), ("LineRouteExt", appearance)],
    }
}

/// What the connectors `wires` of a layout take in their own `ShapeRouteStyle` and `ConLineRouteExt`, by `ID`. A connector with no entry keeps what it holds. On a whole page the
/// page's cells take the routing style and no connector's own cell is written; on a selection the named connectors and those with both ends glued to shapes of the selection take it;
/// an import writes every connector's cells. `ids` are the shapes and connectors named (`None`: the whole page).
pub(super) fn connector_cells(routing: Routing, ids: Option<&[u32]>, wires: &[Wire]) -> HashMap<u32, (f64, f64)> {
    match (routing, ids) {
        (Routing::Keep, _) | (Routing::Apply(..), None) => HashMap::new(),
        (Routing::Apply(style, appearance), Some(ids)) => {
            let named: HashSet<u32> = ids.iter().copied().collect();
            wires.iter().filter(|wire| of_selection(wire, &named)).map(|wire| (wire.id, (style, appearance))).collect()
        }
        (Routing::Everywhere(style, appearance), _) => wires.iter().map(|wire| (wire.id, (style, appearance))).collect(),
    }
}

/// Whether a connector is one of the selection: it is named, or both of its ends are glued to shapes of the selection.
fn of_selection(wire: &Wire, named: &HashSet<u32>) -> bool {
    named.contains(&wire.id) || (0..2).all(|end| wire.ends[end].is_some() || wire.raw[end].is_some_and(|target| named.contains(&target)))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/relayout/route_style/tests.rs"]
mod tests;
