//! Where a split puts the shape that was dropped on a connector: onto the line, and clear of the shape the line begins at.
//!
//! * **Across the leg.** The shape's middle goes onto the leg it landed on: a level leg gives the shape's `PinY` the leg's y, an upright leg gives its `PinX` the leg's x.
//! * **Along the leg.** The shape stays where it was let go, unless the gap along the leg between the box of the shape the connector begins at and the shape's box is less than the
//!   shape's own extent along the leg. Then the gap becomes the page's `AvenueSizeX` (a level leg) or `AvenueSizeY` (an upright one). The shape at the other end is not looked at.
//! * **What moves.** The shape alone, by `PinX` and `PinY` (its size, its angle and the shapes glued to it are not changed, and a shape glued to it follows its glue), in the edit of
//!   the drop or the move. A move lock holds an axis; a move that would carry the shape up to the far shape's box is not made.
//!
//! Only a leg that is one straight level or upright line is placed. A path with bends or a slanted line leaves the shape where it was let go.

use diacraft_doc::{Document, ShapeRef, SheetRef};

use super::{Landing, ON_SIDE};
use crate::draw::connectors::connector_info;
use crate::draw::move_lock::MoveLock;
use crate::draw::read::Reader;
use crate::draw::route::P;

/// How near two places along a leg may be and still count as one place: a billionth of a drawing unit, so that a shape whose gap is the wanted one to within the last bits of a
/// float is left where it is.
const SAME: f64 = 1.0e-9;

/// Puts shape `id` of page `page`, which just landed on the connector of `landing`, where a split leaves it. The shape is moved on a copy of the document that
/// replaces `doc` only when the move works: a shape whose cells a `GUARD` protects, or any other refusal, leaves it where it was let go.
pub(super) fn put_on_line(doc: &mut Document, page: u32, id: u32, landing: &Landing) {
    let Some(at) = crate::draw::page_index::find_shape(doc, page, id) else { return };
    let Some((dx, dy)) = shift(doc, page, &at, landing) else { return };
    let mut moved = doc.clone();
    if crate::draw::move_shapes(&mut moved, page, &[id], dx, dy).is_ok_and(|count| count > 0) {
        *doc = moved;
    }
}

/// The distance, on the page, that the shape at `at` is moved: across the straight leg of `landing` onto it, and along it clear of the shape the connector begins at; `None` where
/// the shape stays (no straight level or upright leg, nothing to move, or its move locks hold both axes).
fn shift(doc: &Document, page: u32, at: &ShapeRef, landing: &Landing) -> Option<P> {
    let (from, to) = landing.leg?;
    let reader = Reader::new(doc);
    let corners = reader.corners(at);
    let middle = ((corners[0].0 + corners[2].0) / 2.0, (corners[0].1 + corners[2].1) / 2.0);
    // The leg's way, from the connector's begin to its end: along x for a level leg, along y for an upright one.
    let (run_x, run_y) = (to.0 - from.0, to.1 - from.1);
    let (way, across) = if run_y.abs() <= ON_SIDE && run_x.abs() > ON_SIDE {
        ((run_x.signum(), 0.0), (0.0, from.1 - middle.1))
    } else if run_x.abs() <= ON_SIDE && run_y.abs() > ON_SIDE {
        ((0.0, run_y.signum()), (from.0 - middle.0, 0.0))
    } else {
        return None;
    };
    let along = along_the_leg(doc, &reader, page, landing, &corners, way, to).unwrap_or(0.0);
    let wanted = (across.0 + way.0 * along, across.1 + way.1 * along);
    let (kept, _) = MoveLock::of(&reader, &SheetRef::Shape(at.clone())).hold(wanted);
    (kept.0.is_finite() && kept.1.is_finite() && kept != (0.0, 0.0)).then_some(kept)
}

/// How far along the leg (in its way `way`, a unit step along one axis; the leg ends at `end`) the shape with box `corners` goes to stand clear of the shape the connector begins at,
/// or `None` where it stays: the connector begins glued to nothing, or the shape is as far from the first shape as it should be, or it stands far enough.
fn along_the_leg(doc: &Document, reader: &Reader<'_>, page: u32, landing: &Landing, corners: &[P; 4], way: P, end: P) -> Option<f64> {
    let info = connector_info(doc, page, landing.connector);
    let first = span_of_shape(doc, reader, page, info.begin?.shape(), way)?;
    let own = span(corners, way)?;
    // The far shape's box stops the move; so does the end of the leg, where the connector is glued to no shape or to a point that is not on the side the leg arrives at.
    let end_at = end.0 * way.0 + end.1 * way.1;
    let limit = info.end.and_then(|glue| span_of_shape(doc, reader, page, glue.shape(), way)).map_or(end_at, |far| far.0.min(end_at));
    let avenue = spacing(doc, page)?;
    along_shift(own, first, if way.0 != 0.0 { avenue.0 } else { avenue.1 }, limit)
}

/// The page's `AvenueSizeX` and `AvenueSizeY` in drawing units, or `None` where they cannot be read.
fn spacing(doc: &Document, page: u32) -> Option<P> {
    crate::draw::relayout::spacing_of(doc, page).ok()
}

/// How far along the leg a shape that spans `own` (its least and greatest place along the leg) goes, given the span `first` of the shape the connector begins at, the gap `wanted`
/// and the place `limit` along the leg that the shape may not reach: a shape whose gap to `first` is less than its own extent is set `wanted` from it. `None` where it stays, or where
/// the move would carry it up to `limit`.
fn along_shift(own: (f64, f64), first: (f64, f64), wanted: f64, limit: f64) -> Option<f64> {
    let (gap, extent) = (own.0 - first.1, own.1 - own.0);
    let along = wanted - gap;
    let near = gap < extent - SAME;
    (near && wanted > 0.0 && along.abs() > SAME && own.1 + along < limit - ON_SIDE).then_some(along)
}

/// The span of the box of shape `id` of page `page` along the unit step `way`: its least and greatest place along it.
fn span_of_shape(doc: &Document, reader: &Reader<'_>, page: u32, id: u32, way: P) -> Option<(f64, f64)> {
    let at = crate::draw::page_index::find_shape(doc, page, id)?;
    span(&reader.corners(&at), way)
}

/// The span of `points` along the unit step `way`: the least and the greatest of their places along it, or `None` where one is not finite.
fn span(points: &[P], way: P) -> Option<(f64, f64)> {
    let mut places = points.iter().map(|p| p.0 * way.0 + p.1 * way.1);
    let first = places.next().filter(|place| place.is_finite())?;
    places.try_fold((first, first), |(low, high), place| place.is_finite().then_some((low.min(place), high.max(place))))
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/connect/connector_split/place/tests.rs"]
mod tests;
