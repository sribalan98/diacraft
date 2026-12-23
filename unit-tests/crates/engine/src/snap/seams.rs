//! Snap seams that the tests call: the places a master's drop would bring.

use diacraft_doc::Document;

use super::P;
use super::dropped::{DropMaster, drop_preview};
use crate::stencil::{MasterSpec, OpenedStencil};

/// The places a master of a built-in stencil brings when it is dropped centred at `centre` (paper inches) on `page` of `doc`: its connection points, which `shape.drop` pulls with the new
/// shape's box, at most [`super::MAX_OWN_POINTS`]. They are what [`super::own_points`] reads off the shape the drop makes, in the order of its `Connection` section, for
/// every master and every scale of the page (the drop is made on a copy of the document: [`drop_preview`]). A connector has none; empty for a place that is not a number, a page that is not
/// there and a drop the command would refuse.
pub fn dropped_points(doc: &Document, page: u32, spec: &MasterSpec, centre: P) -> Vec<P> {
    drop_preview(doc, page, DropMaster::Stock(spec), centre).map(|preview| preview.points_at(centre)).unwrap_or_default()
}

/// [`dropped_points`] for a master of a stencil file (`stencil` is the opened file, `key` the master as `shape.drop` takes it: its `ID` or its name). A file's master has no `MasterSpec`:
/// its connection rows are in its own model, as formulas of its shape's size, and the dropped shape's places are what those come to on the instance, whatever the master's rows are (a point
/// off every corner and middle of its box, a formula of the size, a master of several shapes). Empty for a master that is not in the stencil, a drop the command would refuse (a page that is
/// full, a master with no shape), a page that is not there and a place that is not a number.
pub fn dropped_points_of_file(doc: &Document, page: u32, stencil: &OpenedStencil, key: &str, centre: P) -> Vec<P> {
    drop_preview(doc, page, DropMaster::File { stencil, key }, centre).map(|preview| preview.points_at(centre)).unwrap_or_default()
}
