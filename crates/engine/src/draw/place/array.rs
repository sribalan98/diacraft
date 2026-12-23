//! Array Shapes: the grid of places that the shapes named are copied to.
//!
//! * A row runs across the page and a column up and down it. The shapes named are the first place of the first row and do not move. A positive spacing goes right and up, a
//!   negative one left and down, with the size of the number as the distance (ours).
//! * Between centres the step is the spacing. Between edges it is the size of the box along the axis and then the spacing. The box is the upright box of everything named,
//!   turned shapes included, without line thickness or data graphics.
//! * Matching the rotation, rows run along the primary shape's own x axis and columns along its y axis, and the box is measured in those axes. The primary shape is the first
//!   named. The copies keep their `Angle`.
//! * Each place holds a copy of all the shapes named, as Duplicate makes it: copied once, then pasted at every place as one paste. The copies stand in front, row by row.

use diacraft_doc::{Document, SheetRef};

use crate::draw::arrange::{Rect, SAME_PLACE, Target, page_points, targets};
use crate::draw::clipboard::{MAX_COPY_SHAPES, paste_at_each};
use crate::draw::read::Reader;
use crate::draw::route::P;
use crate::draw::{MAX_COORD, PasteRoute, Pasted, Placement, Problem, copy_shapes};

/// What a spacing measures.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Between {
    /// From one centre to the next.
    Centers,
    /// From an edge of one place to the nearest edge of the next.
    Edges,
}

/// What an array asks for: the places, how far apart and which way. Lengths are drawing units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ArrayGrid {
    /// How many rows, the shapes named being in the first.
    pub rows: u32,
    pub columns: u32,
    /// From row to row, up when above 0.
    pub row_spacing: f64,
    /// From column to column, right when above 0.
    pub column_spacing: f64,
    pub between: Between,
    /// Rows and columns run along the primary shape's own axes, and not the page's.
    pub match_rotation: bool,
}

impl ArrayGrid {
    /// The distances from the shapes named to every other place, row by row. Refused, in words: more shapes than one paste may make (`each` is what one copy holds), places that would lie on
    /// each other, and a place past what a page may hold.
    fn places(&self, doc: &Document, page: u32, ids: &[u32], each: usize) -> Result<Vec<P>, Problem> {
        let copies = self.copies(each)?;
        let reader = Reader::new(doc);
        let targets = targets(doc, &reader, page, ids)?;
        let points: Vec<P> = targets.iter().flat_map(|t| page_points(&reader, t)).collect();
        let (u, v) = self.axes(&reader, targets.first());
        let along = |p: P, axis: P| p.0 * axis.0 + p.1 * axis.1;
        let size = Rect::of(points.iter().map(|p| (along(*p, u), along(*p, v))))?;
        let across = self.step(self.column_spacing, size.x1 - size.x0, self.columns, "column")?;
        let up = self.step(self.row_spacing, size.y1 - size.y0, self.rows, "row")?;
        // The noise of the sines and cosines is taken off, so a quarter turn moves along one page axis.
        let tidy = |x: f64| if x.abs() < SAME_PLACE { 0.0 } else { x };
        let offset = |row: u32, column: u32| {
            let (c, r) = (f64::from(column) * across, f64::from(row) * up);
            (tidy(u.0 * c + v.0 * r), tidy(u.1 * c + v.1 * r))
        };
        let (last_row, last_column) = (self.rows.saturating_sub(1), self.columns.saturating_sub(1));
        within_page(&Rect::of(points.iter().copied())?, &[offset(0, last_column), offset(last_row, 0), offset(last_row, last_column)])?;
        let mut places = Vec::with_capacity(copies);
        for row in 0..self.rows {
            for column in 0..self.columns {
                if (row, column) != (0, 0) {
                    places.push(offset(row, column));
                }
            }
        }
        Ok(places)
    }

    /// How many copies the grid makes, which is every place but the first: at most what one paste may make, counting the `each` shapes of a copy.
    fn copies(&self, each: usize) -> Result<usize, Problem> {
        let copies = (u64::from(self.rows) * u64::from(self.columns)).saturating_sub(1);
        usize::try_from(copies).ok().filter(|n| n.saturating_mul(each.max(1)) <= MAX_COPY_SHAPES).ok_or_else(|| {
            Problem::failed(format!("the array would make more shapes than one paste may make, {MAX_COPY_SHAPES}: give fewer rows or columns"))
        })
    }

    /// The directions of a row and of a column, each one unit long: the page's, or the primary shape's own x and y axes.
    fn axes(&self, reader: &Reader<'_>, primary: Option<&Target>) -> (P, P) {
        let Some(t) = primary.filter(|_| self.match_rotation) else { return ((1.0, 0.0), (0.0, 1.0)) };
        let (from, to) = (reader.to_page(&t.at, (0.0, 0.0)), reader.to_page(&t.at, (1.0, 0.0)));
        // A shape flipped left to right has its x axis pointing back: its rotation is the other way round.
        let sign = if reader.pose(&SheetRef::Shape(t.at.clone())).flip_x { -1.0 } else { 1.0 };
        let (x, y) = (sign * (to.0 - from.0), sign * (to.1 - from.1));
        let length = x.hypot(y);
        if !(length.is_finite() && length > SAME_PLACE) {
            return ((1.0, 0.0), (0.0, 1.0));
        }
        let u = (x / length, y / length);
        (u, (-u.1, u.0))
    }

    /// The step along an axis of `places` places for a spacing and the size of the box along it. With one place there is no step to take.
    fn step(&self, spacing: f64, size: f64, places: u32, axis: &str) -> Result<f64, Problem> {
        if places < 2 {
            return Ok(0.0);
        }
        let step = match self.between {
            Between::Centers => spacing,
            Between::Edges => (size + spacing.abs()).copysign(if spacing < 0.0 { -1.0 } else { 1.0 }),
        };
        if step.abs() < SAME_PLACE {
            return Err(Problem::bad(format!(
                "the copies would lie on top of each other: give a {axis} spacing that is not 0 or measure between edges"
            )));
        }
        Ok(step)
    }
}

/// Copies the shapes `ids` of page `page` to every place of the grid but the first, which is theirs, in one paste. The copies take `ID`s above `above`.
pub(crate) fn array_shapes(doc: &mut Document, page: u32, ids: &[u32], grid: &ArrayGrid, above: u32) -> Result<Pasted, Problem> {
    let clip = copy_shapes(doc, page, ids)?;
    let offsets = grid.places(doc, page, ids, clip.shape_count())?;
    let places: Vec<Placement> = offsets.into_iter().map(|(dx, dy)| Placement::Offset(dx, dy)).collect();
    paste_at_each(doc, page, &clip, &places, above, PasteRoute::Duplicate)
}

/// Refuses a grid one of whose far places lies past the coordinate limit: the box of the shapes moved by each of `offsets`.
fn within_page(bounds: &Rect, offsets: &[P]) -> Result<(), Problem> {
    let far = |v: f64| !(v.is_finite() && v.abs() <= MAX_COORD);
    if offsets.iter().any(|(dx, dy)| far(bounds.x0 + dx) || far(bounds.x1 + dx) || far(bounds.y0 + dy) || far(bounds.y1 + dy)) {
        return Err(Problem::bad("the array would reach past what a page may hold: give smaller spacings or fewer places"));
    }
    Ok(())
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/place/array/tests.rs"]
mod tests;
