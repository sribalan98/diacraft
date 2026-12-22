//! The path a one-dimensional shape draws, on the page, in drawing units: straight pieces, in order, each at least two points, and the pieces apart where the path lifts its pen.

use diacraft_doc::{ShapeRef, SheetRef};
use kurbo::PathEl;

use crate::draw::read::Reader;
use crate::draw::reroute::MAX_CROSSING_ROWS;
use crate::draw::route::{P, distance, dot, sub};
use crate::snap::geometry::{self, Budget, Purpose};

/// The most straight pieces of a path that are read: a path of more is not glued to (no connector or line a person draws has so many).
const MAX_POINTS: usize = 65_536;

/// How far a curve may leave the straight pieces it is flattened into, in paper inches.
const FLATNESS: f64 = 1.0e-3;

/// The path a one-dimensional shape draws, on the page, in drawing units: straight pieces, in order, each at least two points, and the pieces apart where the path lifts its pen.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct DrawnPath {
    pub(super) pieces: Vec<Vec<P>>,
}

impl DrawnPath {
    fn from_pieces(pieces: Vec<Vec<P>>) -> Option<DrawnPath> {
        let pieces: Vec<Vec<P>> = pieces.into_iter().filter(|piece| piece.len() >= 2).collect();
        let points: usize = pieces.iter().map(Vec::len).sum();
        let finite = pieces.iter().flatten().all(|p| p.0.is_finite() && p.1.is_finite());
        (!pieces.is_empty() && points <= MAX_POINTS && finite).then_some(DrawnPath { pieces })
    }

    /// The path of the shape `at`: the route a connector of ours holds (the rows the router wrote, with a hop left out), else every `Geometry` section the shape draws, a curve flattened.
    /// `None` for a shape that draws no path, a path that cannot be read, or one of more than [`MAX_POINTS`] points. `k` is the drawing units to a paper inch.
    pub(crate) fn of(reader: &Reader<'_>, at: &ShapeRef, k: f64) -> Option<DrawnPath> {
        let sheet = SheetRef::Shape(at.clone());
        if reader.is_routed(&sheet)
            && let Ok(Some(points)) = crate::draw::hand::base_route_within(reader, &sheet, &reader.pose(&sheet), MAX_CROSSING_ROWS)
        {
            let on_page: Vec<P> = points.iter().map(|p| reader.parent_to_page(at, *p)).collect();
            return DrawnPath::from_pieces(vec![on_page]);
        }
        let mut budget = Budget::new();
        let outline = geometry::outline_for(reader, at, k, &mut budget, Purpose::Box);
        let mut pieces: Vec<Vec<P>> = Vec::new();
        for path in &outline.paths {
            let mut piece: Vec<P> = Vec::new();
            // The flattening is as fine as the path is large (a part in ten million of its extent, never finer than [`FLATNESS`]): a curve of enormous size is not cut into more pieces than a
            // small one, and the work of a path is bounded by the points it may hold, not by its size.
            let extent = kurbo::Shape::bounding_box(path);
            let size = extent.width().max(extent.height());
            if !size.is_finite() {
                return None;
            }
            kurbo::flatten(path.iter(), FLATNESS.max(size * 1.0e-7), |el| match el {
                PathEl::MoveTo(p) => {
                    if piece.len() >= 2 && pieces.len() <= MAX_POINTS {
                        pieces.push(std::mem::take(&mut piece));
                    } else {
                        piece.clear();
                    }
                    piece.push((p.x * k, p.y * k));
                }
                PathEl::LineTo(p) => {
                    if piece.len() <= MAX_POINTS {
                        piece.push((p.x * k, p.y * k));
                    }
                }
                PathEl::ClosePath => {
                    if let (Some(first), true) = (piece.first().copied(), piece.len() <= MAX_POINTS) {
                        piece.push(first);
                    }
                }
                _ => {}
            });
            pieces.push(piece);
        }
        DrawnPath::from_pieces(pieces)
    }

    /// How long the path is.
    pub(crate) fn length(&self) -> f64 {
        self.pieces.iter().flat_map(|piece| piece.windows(2)).map(|w| distance(w[0], w[1])).sum()
    }

    /// The place on the path nearest `p`, and how far along the path it is: the first of equals.
    pub(crate) fn nearest(&self, p: P) -> Option<(P, f64)> {
        let mut best: Option<(f64, P, f64)> = None;
        let mut walked = 0.0_f64;
        for w in self.pieces.iter().flat_map(|piece| piece.windows(2)) {
            let (a, b) = (w[0], w[1]);
            let ab = sub(b, a);
            let squared = dot(ab, ab);
            let t = if squared > 0.0 && squared.is_finite() { (dot(sub(p, a), ab) / squared).clamp(0.0, 1.0) } else { 0.0 };
            let q = (a.0 + ab.0 * t, a.1 + ab.1 * t);
            let d = distance(q, p);
            let along = walked + squared.sqrt() * t;
            if best.is_none_or(|(least, _, _)| d < least - 1.0e-12) {
                best = Some((d, q, along));
            }
            walked += squared.sqrt();
        }
        best.map(|(_, q, along)| (q, along))
    }

    /// The place `along` the path from its begin (held between 0 and its length).
    pub(crate) fn at(&self, along: f64) -> Option<P> {
        let total = self.length();
        let mut left = if along.is_finite() { along.clamp(0.0, total) } else { 0.0 };
        let mut last: Option<P> = None;
        for w in self.pieces.iter().flat_map(|piece| piece.windows(2)) {
            let length = distance(w[0], w[1]);
            if left <= length {
                let t = if length > 0.0 { left / length } else { 0.0 };
                return Some((w[0].0 + (w[1].0 - w[0].0) * t, w[0].1 + (w[1].1 - w[0].1) * t));
            }
            left -= length;
            last = Some(w[1]);
        }
        last
    }

    /// The share of the path's length that `p`'s nearest place on it is from its begin: 0 for a path of no length.
    pub(crate) fn share(&self, p: P) -> Option<f64> {
        let (_, along) = self.nearest(p)?;
        let total = self.length();
        Some(if total > 0.0 { (along / total).clamp(0.0, 1.0) } else { 0.0 })
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/connect/connector_glue/drawn_path/tests.rs"]
mod tests;
