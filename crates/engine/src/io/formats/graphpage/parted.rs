//! The two ends of a path that ends where it begins, kept a hair apart so that the connector is drawn with its arrowhead.
//!
//! The renderer takes a path whose ends are within 1.0e-7 inch as closed, and a closed path has no line ends. A loop that leaves its node and comes back at one point is such a path:
//! the importers move its end along the side it meets, by more than the tolerance of a closed outline (`diacraft_geom::rules::CLOSED_TOLERANCE`), which no one sees.

use std::borrow::Cow;

/// How far apart the two ends of a path are kept, in inches.
pub(crate) const APART: f64 = 2.0e-5;

type P = (f64, f64);

/// `path`, its end moved a hair along the side it meets when it is where the path begins, as a file has it for a loop whose two ends meet its node at one point. The last leg stays square
/// where the path has a leg between the first and the last to take the move up.
pub(crate) fn parted(path: &[P]) -> Cow<'_, [P]> {
    let [first, .., before, last] = path else { return Cow::Borrowed(path) };
    if (last.0 - first.0).hypot(last.1 - first.1) >= APART {
        return Cow::Borrowed(path);
    }
    let is_level = (last.0 - before.0).abs() >= (last.1 - before.1).abs();
    let by = if is_level { (0.0, APART) } else { (APART, 0.0) };
    let moved = if path.len() > 3 { 2 } else { 1 };
    let mut path = path.to_vec();
    path.iter_mut().rev().take(moved).for_each(|point| *point = (point.0 + by.0, point.1 + by.1));
    // The end may have been a hair on the other side of the beginning, and the move may have brought it there.
    if let (Some(first), Some(last)) = (path.first().copied(), path.last_mut())
        && (last.0 - first.0).hypot(last.1 - first.1) < APART / 2.0
    {
        *last = (last.0 + by.0, last.1 + by.1);
    }
    Cow::Owned(path)
}

/// The path from `from` by `between` to `to` with its ends apart ([`parted`]): the points between, and where it ends now. `None` when the ends are apart already, and for a path with no point
/// between them.
pub(crate) fn parted_end(from: P, between: &[P], to: P) -> Option<(Vec<P>, P)> {
    let line: Vec<P> = std::iter::once(from).chain(between.iter().copied()).chain([to]).collect();
    let Cow::Owned(line) = parted(&line) else { return None };
    let [_, between @ .., end] = line.as_slice() else { return None };
    Some((between.to_vec(), *end))
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/formats/graphpage/parted/tests.rs"]
mod tests;
