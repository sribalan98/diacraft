//! A route worked out for connector `id` and not written yet ([`plan_route`](crate::draw::connect::connectors::plan_route)): where the connector is, its new rows and the rows its master gives it, the route on the page with the connector's pose (for its label), and the sheet whose `ConFixedCode` 3 is taken back to 0.

use std::sync::Arc;

use diacraft_doc::{CellAddr, Row, ShapeRef, SheetRef};

use super::{FRAME_CELLS, Routed};
use crate::draw::read::Reader;
use crate::draw::route::P;
use crate::draw::rows;
use crate::draw::style::{self, PathStyle};

/// A route worked out for connector `id` and not written yet ([`plan_route`](crate::draw::connect::connectors::plan_route)): where the connector is, its new rows and the rows its master gives it, the route
/// on the page with the connector's pose (for its label), and the sheet whose `ConFixedCode` 3 is taken back to 0.
pub(crate) struct Planned {
    pub(crate) id: u32,
    pub(crate) at: ShapeRef,
    pub(super) rows: Vec<Arc<Row>>,
    pub(super) inherited: Option<Vec<u32>>,
    pub(crate) routed: Routed,
    pub(super) reset_code: Option<SheetRef>,
    /// Where the label stands, when the route past other shapes keeps it clear of them.
    pub(crate) label_at: Option<P>,
    /// The way past other shapes was given up before it was found: the route is the first one, and the answer says so.
    pub(crate) given_up: bool,
    /// A straight connector that bends at its lane: it is set to reroute as needed, so that it keeps the bends when a shape moves.
    pub(super) hold: Option<SheetRef>,
    /// The new ends of a connector whose way past other shapes leaves an end glued to the whole of a shape by another side of it (item 5): its end cells and its frame are
    /// written for them.
    pub(super) frame: Option<(SheetRef, [P; 2])>,
}

impl Planned {
    /// The cells of the connector's frame that [`write_planned`](crate::draw::connect::connectors::write_planned) writes for new ends: what reads them is worked out after.
    pub(crate) fn frame_written(&self) -> Vec<(SheetRef, CellAddr)> {
        self.frame.iter().flat_map(|(sheet, _)| FRAME_CELLS.map(|name| (sheet.clone(), CellAddr::direct(name)))).collect()
    }

    /// The same plan along `corners` on the page, in place of the route made for it, drawn as the connector's style draws one. Its last row follows the connector's end, as that of a route
    /// edited by hand does. `None` for corners that do not go through the connector's frame.
    pub(in crate::draw) fn along(self, reader: &Reader<'_>, page: u32, corners: Vec<P>) -> Option<Planned> {
        let local: Vec<P> = corners.iter().map(|p| self.routed.pose.down(*p)).collect();
        if !local.iter().all(|p| p.0.is_finite() && p.1.is_finite()) {
            return None;
        }
        let curved = style::path_style(reader, page, &SheetRef::Shape(self.at.clone())) == PathStyle::Curved;
        let rows = rows::rows(&if curved { rows::curve(&local) } else { rows::polyline(&local) }, true);
        Some(Planned { rows, routed: Routed { points: corners, ..self.routed }, label_at: None, ..self })
    }
}
