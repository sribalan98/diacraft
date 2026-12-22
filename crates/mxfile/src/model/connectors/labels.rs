//! Where a label of a connector is: a share of the way along the connector's route and a
//! distance to the left of its direction, then an offset in px.
//!
//! `x` runs from -1 at the connector's start to 1 at its end, with 0 at the middle of the way, so the label is at the fraction (`x` + 1) / 2 of the route's length, **rounded to a whole px**
//! (draw.io's own rounding); `y` is the distance from the route in px, along the normal (dy, -dx) over the segment's length where (dx, dy) is the segment's direction on the page, so a
//! positive `y` is to the **left of the way** (above a line drawn left to right, since the page's y is down). The offset is added on the page after.
//!
//! **The route is walked once** for all the labels of a connector: [`Way::new`] sums its lengths, and each label finds its segment by a binary search of those sums, so that a connector of
//! ten thousand points and two thousand labels is twelve thousand steps and a few thousand more, and not twenty million.

use crate::read::geom::Pt;

/// A route measured: its points and how far along the way each is.
pub(in crate::model) struct Way<'a> {
    points: &'a [Pt],
    /// `along[i]` is the length of the way from the first point to point `i`.
    along: Vec<f64>,
    /// The direction (a unit vector) of the first segment that has a length: where a label at the very start looks.
    start: Option<(f64, f64)>,
}

impl<'a> Way<'a> {
    /// Measures a route of `points`: one pass.
    pub(in crate::model) fn new(points: &'a [Pt]) -> Way<'a> {
        let mut along = Vec::with_capacity(points.len());
        let mut sum = 0.0f64;
        let mut start = None;
        for (i, p) in points.iter().enumerate() {
            if let Some(prev) = i.checked_sub(1).and_then(|k| points.get(k)) {
                let len = (p.x - prev.x).hypot(p.y - prev.y);
                if start.is_none() && len > 0.0 {
                    start = Some(((p.x - prev.x) / len, (p.y - prev.y) / len));
                }
                sum += len;
            }
            along.push(sum);
        }
        Way { points, along, start }
    }

    /// The length of the whole way.
    pub(in crate::model) fn length(&self) -> f64 {
        self.along.last().copied().unwrap_or(0.0)
    }

    /// The place of a label with the anchor `x` (-1 to 1; 0.5 for a number that is none), `y` px to the left of the way and `offset` px added on the page. `whole_px` rounds the distance
    /// along to a whole px as draw.io does; a label that is tied to the path by formula is not rounded, since the formula is not (and its cached value is then the evaluator's).
    pub(in crate::model) fn place(&self, x: f64, y: f64, offset: Pt, whole_px: bool) -> Pt {
        let t = crate::read::geom::anchor_t(x);
        let total = self.length();
        let along = t * total;
        let s = if whole_px { along.round() } else { along }.clamp(0.0, total.max(0.0));
        let (at, dir) = self.at(s);
        let y = if y.is_finite() { y } else { 0.0 };
        // The normal (dy, -dx), a unit vector, scaled by y: to the left of the way on a page whose y is down.
        let (nx, ny) = dir.map_or((0.0, 0.0), |(dx, dy)| (dy, -dx));
        Pt { x: at.x + nx * y + offset.x, y: at.y + ny * y + offset.y }
    }

    /// The point `s` along the way and the direction it is going there.
    fn at(&self, s: f64) -> (Pt, Option<(f64, f64)>) {
        let Some(first) = self.points.first() else { return (Pt::default(), None) };
        if self.points.len() < 2 || s <= 0.0 {
            return (*first, self.start);
        }
        // The first point whose sum reaches `s`: the segment before it holds the place, and has a length, since the sum grew to reach `s`.
        let i = self.along.partition_point(|a| *a < s).max(1);
        let (Some(a), Some(b), Some(end), Some(begin)) = (self.points.get(i - 1), self.points.get(i), self.along.get(i), self.along.get(i - 1))
        else {
            return (self.points.last().copied().unwrap_or(*first), None);
        };
        let len = end - begin;
        if len <= 0.0 {
            return (*a, self.start);
        }
        let f = ((s - begin) / len).clamp(0.0, 1.0);
        (Pt { x: a.x + (b.x - a.x) * f, y: a.y + (b.y - a.y) * f }, Some(((b.x - a.x) / len, (b.y - a.y) / len)))
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/mxfile/src/model/connectors/labels/tests.rs"]
mod tests;
