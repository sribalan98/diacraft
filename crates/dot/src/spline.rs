//! The path of an edge in a file that carries a layout: cubic curves, each starting where the one before it ends.

use crate::limits::MAX_POINTS_EACH;
use crate::value::{Point, point};

/// A path: `points` holds its start, then the two control points and the end of each curve.
#[derive(Clone, Debug, PartialEq)]
pub struct Path {
    /// Where the arrow at the tail starts, when the curves stop short of the tail node.
    pub start: Option<Point>,
    /// Where the arrow at the head ends, when the curves stop short of the head node.
    pub end: Option<Point>,
    pub points: Vec<Point>,
}

impl Path {
    /// Where the edge starts: the `s` point, else the first of the curves.
    pub fn begin(&self) -> Option<Point> {
        self.start.or_else(|| self.points.first().copied())
    }

    /// Where the edge ends: the `e` point, else the last of the curves.
    pub fn finish(&self) -> Option<Point> {
        self.end.or_else(|| self.points.last().copied())
    }
}

/// How many points `text` holds, counted without reading them.
pub(crate) fn count_points(text: &str) -> usize {
    words(text).count()
}

fn words(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c: char| c == ';' || c.is_ascii_whitespace()).filter(|word| !word.is_empty())
}

/// Whether `points` points are a chain of curves: the start and three for each.
pub(crate) fn is_curve_count(points: usize) -> bool {
    points >= 4 && points % 3 == 1
}

/// The first path `text` says, and whether more follow it. `None` when the first is none: a count that is no chain of curves, a point that is not one, or more points than
/// an edge may have. The points of `s` and `e` come in either order.
pub fn read(text: &str) -> Option<(Path, bool)> {
    let (first, more) = match text.split_once(';') {
        Some((first, rest)) => (first, words(rest).next().is_some()),
        None => (text, false),
    };
    if words(first).take(MAX_POINTS_EACH.saturating_add(1)).count() > MAX_POINTS_EACH {
        return None;
    }
    let mut path = Path { start: None, end: None, points: Vec::new() };
    for word in words(first) {
        let ahead = path.points.is_empty();
        match (word.strip_prefix("s,"), word.strip_prefix("e,")) {
            (Some(place), _) if ahead && path.start.is_none() => path.start = Some(point(place)?),
            (_, Some(place)) if ahead && path.end.is_none() => path.end = Some(point(place)?),
            _ => path.points.push(point(word)?),
        }
    }
    is_curve_count(path.points.len()).then_some((path, more))
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/dot/src/spline/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../kani-tests/crates/dot/src/spline/kani_proofs.rs"]
mod kani_proofs;
