//! What the reader's budget is charged for each part of the model it makes: what `diacraft_sheetxml::model::held_bytes_of` counts of the part, and a margin. A test holds the price of each
//! kind of element above what is held. A writer keeps the same price of what it adds ([`element`]).
use super::{connectors, freehand, identity, shapes};
use crate::{
    Form, ImportError, Limits,
    geom::{Bounds, PageTransform},
    scene::Element,
    work::Budget,
};

/// The blank drawing that a scene is read into.
pub(crate) const DOCUMENT: u64 = 65536;
/// The record of an element as it is parsed.
pub(crate) const RECORD: u64 = 1536;
/// A point of a path as it is parsed.
pub(crate) const POINT: u64 = 64;
/// A shape: 448 bytes, the 32 of its sheet, the first node of its map of cells and the node over that one.
pub(super) const SHAPE: u64 = 4096;
/// A section: 288 bytes and the first node of its map of cells.
pub(super) const SECTION: u64 = 1792;
/// A row: 224 bytes and the first node of its map of cells.
pub(super) const ROW: u64 = 1664;
/// A cell: 80 bytes, its share of a node, its name and its number.
pub(super) const CELL: u64 = 320;
/// A node of the tree of a formula.
pub(super) const NODE: u64 = 128;
/// A connect: 192 bytes and the names of its two cells.
pub(super) const CONNECT: u64 = 384;
/// A text of a shape, besides its characters: 256 bytes.
pub(super) const TEXT: u64 = 512;

/// The price of one element: its record, its points and the shape it becomes, which the reader's own builders make here and throw away. What it shares with other elements (the glue of a
/// connector, the place of a label, the shape of a group) is not in it, so that it is never more than the reader is charged.
pub(crate) fn element(e: &Element, limits: &Limits) -> Result<u64, ImportError> {
    let mut budget = Budget::new(limits, Form::Scene);
    let place = PageTransform::for_bounds(Bounds::of(e, &mut budget)?, limits)?;
    let mut shape = if freehand::closed(e) {
        freehand::build(e, 1, &place, &mut budget)?
    } else if connectors::is_linear(e) {
        connectors::build(e, 1, &place, &mut budget)?
    } else {
        shapes::build(e, 1, &place, &mut budget)?
    };
    identity::keep(&mut shape, e, &mut budget)?;
    let points = u64::try_from(e.points.len()).map_err(|_| ImportError::limit())?;
    Ok(budget.report.work.model_bytes.saturating_add(RECORD).saturating_add(points.saturating_mul(POINT)))
}
