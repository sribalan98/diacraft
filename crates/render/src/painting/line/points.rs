//! Takes what kurbo's stroker would draw as a dot out of a path before it is stroked: a subpath whose every segment has no length.
//!
//! The stroker paints the round or square caps of such a subpath, as SVG says. A drawing shows nothing there, so every place where kurbo strokes a
//! path of a drawing hands it this path: a subpath of no length paints no ink, grows no box and covers no area.

use std::borrow::Cow;

use kurbo::{BezPath, PathEl, Point, Stroke};

/// `path` without the subpaths whose every segment has no length. A subpath runs from its `MoveTo`, or from the `ClosePath` before it, to the next
/// `MoveTo` or `ClosePath`; one with no segment at all stays. The path is borrowed when nothing is taken out.
pub fn without_points(path: &BezPath) -> Cow<'_, BezPath> {
    let elements = path.elements();
    // What is taken out, in order: the elements of each subpath and the point its subpath starts at.
    let mut gone = Vec::new();
    let (mut start, mut last) = (Point::ZERO, Point::ZERO);
    let (mut from, mut drawn, mut long) = (0, false, false);
    for (i, element) in elements.iter().enumerate() {
        match *element {
            PathEl::MoveTo(p) => {
                if drawn && !long {
                    gone.push((from..i, start));
                }
                (from, drawn, long) = (i, false, false);
                (start, last) = (p, p);
            }
            PathEl::LineTo(p) => {
                long |= p != last;
                (drawn, last) = (true, p);
            }
            PathEl::QuadTo(a, p) => {
                long |= a != last || p != last;
                (drawn, last) = (true, p);
            }
            PathEl::CurveTo(a, b, p) => {
                long |= a != last || b != last || p != last;
                (drawn, last) = (true, p);
            }
            PathEl::ClosePath => {
                if !long && last == start {
                    gone.push((from..i.saturating_add(1), start));
                }
                last = start;
                (from, drawn, long) = (i.saturating_add(1), false, false);
            }
        }
    }
    if drawn && !long {
        gone.push((from..elements.len(), start));
    }
    if gone.is_empty() {
        return Cow::Borrowed(path);
    }
    let mut kept = BezPath::new();
    let (mut at, mut resume) = (0, None);
    for (range, start) in gone.into_iter().chain([(elements.len()..elements.len(), Point::ZERO)]) {
        let between = elements.get(at..range.start).unwrap_or_default();
        // What goes on after a `ClosePath` without a `MoveTo` starts where its subpath started, though the elements before it are gone.
        if let (Some(start), Some(first)) = (resume, between.first())
            && !matches!(first, PathEl::MoveTo(_))
        {
            kept.move_to(start);
        }
        kept.extend(between.iter().copied());
        (at, resume) = (range.end, Some(start));
    }
    Cow::Owned(kept)
}

/// The path and the pen to hand kurbo's stroker for `path` drawn with `pen`: [`without_points`], after the dashes where the pen has any, so that
/// a dash of no length is taken out too. A dashed path is laid out here and stroked solid, as the stroker would lay it out itself.
pub fn for_stroker<'a>(path: &'a BezPath, pen: &'a Stroke) -> (Cow<'a, BezPath>, Cow<'a, Stroke>) {
    if pen.dash_pattern.is_empty() {
        return (without_points(path), Cow::Borrowed(pen));
    }
    let dashed: BezPath = kurbo::dash(path.iter(), pen.dash_offset, &pen.dash_pattern).collect();
    let mut solid = pen.clone();
    solid.dash_pattern.clear();
    solid.dash_offset = 0.0;
    (Cow::Owned(without_points(&dashed).into_owned()), Cow::Owned(solid))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/render/src/painting/line/points/tests.rs"]
mod tests;
