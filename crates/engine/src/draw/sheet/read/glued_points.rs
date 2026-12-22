//! The connection points of the shapes the ends of one call's connectors are glued to, **each shape read once for the call**, and all of them within a number of rows for the call: the placing of the ends calc cannot work out, the test of a fixed route and the routing of every connector an edit moved read a shape's points here, not once for each end (ten thousand ends on a shape of ten thousand points were a hundred million rows).

use diacraft_doc::ShapeRef;

use super::{ConnectionPoint, Reader};

/// The connection points of the shapes the ends of one call's connectors are glued to, **each shape read once for the call**, and all of them within a number of rows
/// for the call: the placing of the ends calc cannot work out, the test of a fixed route and the routing
/// of every connector an edit moved read a shape's points here, not once for each end (ten thousand ends on a shape of ten thousand points were a hundred million rows).
/// A shape whose `Connection` section holds more rows than are left, counted over the shape, its master and the styles before any is merged, has none, and is never
/// read: an end glued to it is placed, tested and routed as an end glued to a shape with no points is.
#[derive(Debug)]
pub(crate) struct GluedPoints {
    /// By shape `ID`, the rows the section holds and the points, once read; `None` for a shape that was past what was left.
    held: std::collections::HashMap<u32, Option<(usize, Vec<ConnectionPoint>)>>,
    rows_left: usize,
}

impl GluedPoints {
    /// Room for `rows` rows of `Connection` sections in all.
    pub(crate) fn new(rows: usize) -> GluedPoints {
        GluedPoints { held: std::collections::HashMap::new(), rows_left: rows }
    }

    /// The rows the section of shape `id` (at `at`) holds and its points, read the first time it is asked for: `None` for a shape whose section holds more rows than
    /// were left then.
    pub(crate) fn of(&mut self, reader: &Reader<'_>, id: u32, at: &ShapeRef) -> Option<(usize, &[ConnectionPoint])> {
        let rows_left = &mut self.rows_left;
        let held = self.held.entry(id).or_insert_with(|| {
            let rows = reader.connection_rows(at);
            if rows > *rows_left {
                return None;
            }
            *rows_left = rows_left.saturating_sub(rows);
            reader.connection_points_within(at, rows).map(|points| (rows, points))
        });
        held.as_ref().map(|(rows, points)| (*rows, points.as_slice()))
    }

    /// The points of shape `id` (at `at`): none for a shape past what was left.
    pub(crate) fn points(&mut self, reader: &Reader<'_>, id: u32, at: &ShapeRef) -> &[ConnectionPoint] {
        self.of(reader, id, at).map_or(&[], |(_, points)| points)
    }

    /// The points of shape `id` as read already: none for a shape not read yet, or past what was left. For a caller that looks at two shapes' points together.
    pub(crate) fn held(&self, id: u32) -> &[ConnectionPoint] {
        self.held.get(&id).and_then(Option::as_ref).map_or(&[], |(_, points)| points.as_slice())
    }
}
