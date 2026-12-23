//! Whether the nonzero rule and the even-odd rule fill a path alike.

use kurbo::{BezPath, ParamCurve as _, ParamCurveExtrema as _, PathEl, PathSeg, Point, Shape as _};

/// The rows and the columns of the grid of points a path is looked at by.
const GRID: usize = 24;
/// The side of the grid, as a number for the step of the grid.
const GRID_SIDE: f64 = 24.0;
/// The most elements of a path that is looked at.
const MOST_ELEMENTS: usize = 6_944;
/// The most halvings that find the columns a crossing stands between.
const MOST_HALVINGS: u32 = 48;

/// Whether the nonzero rule and the even-odd rule fill `path` differently, found by looking at a grid of points inside its box. `None` for a path of too many elements to look at.
///
/// For each row of the grid the places where the outline crosses it are found once, each with the way it goes; the winding number of a point is the sum of those to its left.
pub fn rules_differ(path: &BezPath) -> Option<bool> {
    if path.elements().len() > MOST_ELEMENTS {
        return None;
    }
    let closed = closed(path);
    let b = closed.bounding_box();
    if !(b.width() > 0.0 && b.height() > 0.0 && b.is_finite()) {
        return Some(false);
    }
    let step = (b.width() / GRID_SIDE, b.height() / GRID_SIDE);
    let columns: Vec<f64> = (0u32..).take(GRID).map(|i| b.x0 + (f64::from(i) + 0.4999) * step.0).collect();
    let rows: Vec<f64> = (0u32..).take(GRID).map(|j| b.y0 + (f64::from(j) + 0.5003) * step.1).collect();
    // For each row, what the winding number changes by from one column to the next.
    let mut turns = [[0i32; GRID]; GRID];
    for segment in closed.segments() {
        for part in segment.extrema_ranges() {
            let ends = (segment.eval(part.start), segment.eval(part.end));
            for (y, row) in rows.iter().zip(turns.iter_mut()) {
                if (ends.0.y <= *y) == (ends.1.y <= *y) {
                    continue;
                }
                let column = column_after(&segment, (part.start, part.end), ends, *y, &columns);
                if let Some(turn) = row.get_mut(column) {
                    *turn = turn.saturating_add(if ends.1.y > ends.0.y { 1 } else { -1 });
                }
            }
        }
    }
    Some(turns.iter().any(|row| {
        let mut winding = 0i32;
        row.iter().any(|turn| {
            winding = winding.saturating_add(*turn);
            (winding != 0) != (winding % 2 != 0)
        })
    }))
}

/// The first of `columns` right of the place where `segment` crosses the height `y` between two of its extremes, `from` and `to`, where it goes one way in x and in y.
fn column_after(segment: &PathSeg, (from, to): (f64, f64), ends: (Point, Point), y: f64, columns: &[f64]) -> usize {
    let after = |x: f64| columns.partition_point(|column| *column <= x);
    let (mut low, mut high) = (from, to);
    let (mut first, mut last) = (after(ends.0.x), after(ends.1.x));
    for _ in 0..MOST_HALVINGS {
        if first == last {
            break;
        }
        let middle = f64::midpoint(low, high);
        let at = segment.eval(middle);
        if (at.y <= y) == (ends.0.y <= y) {
            (low, first) = (middle, after(at.x));
        } else {
            (high, last) = (middle, after(at.x));
        }
    }
    first
}

/// Every subpath of `path` closed, as a fill paints it.
fn closed(path: &BezPath) -> BezPath {
    // A subpath is filled as if closed.
    let mut closed = BezPath::new();
    let mut open = false;
    for el in path.elements() {
        if matches!(el, PathEl::MoveTo(_)) && open {
            closed.close_path();
        }
        open = !matches!(el, PathEl::ClosePath);
        closed.push(*el);
    }
    if open {
        closed.close_path();
    }
    closed
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/svg/src/read/geometry/fill_rule/tests.rs"]
mod tests;
