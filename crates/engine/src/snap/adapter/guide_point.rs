//! A shape's own connection points pulled to a line guide.
//!
//! The library pulls the box's edges and middles to a guide and the moving shapes' own places to the places of other shapes, and a place of one's own is never matched to a line.
//! So that a connection point of the shape lands on a line guide as an edge or a middle does, under the same option and strength, it is asked after the library's query: on each axis
//! the guide nearest to any of the points, within the pull of the guides, is put together with what the query found there. Of two hits on one axis the stronger kind wins (the
//! guides' kind outranks the alignment lines, the grid and the ruler and yields to the places), of one kind the nearer, and **an edge or a middle wins over a point at one distance**.

use craft_snap as cs;
use kurbo::Point;

use super::{Axis, Call, Hit, Opts, Query, Snapped, Subject, Target, Use, holds_of, rank_of, with_marks_of};
use crate::snap::{Anchor, SnapMark};

/// How near two distances are to be one, in paper inches.
const SAME: f64 = 1.0e-9;

/// The guide nearest to one of the points on an axis.
struct Pulled {
    guide: u32,
    at: f64,
    /// How far the point moves to be on it, and the point's place along the other axis.
    by: f64,
    across: f64,
}

impl Call<'_> {
    /// The nearest line guide on `axis` to one of `own`, within `reach` paper inches: one look at each pair of a guide and a point, at most `MAX_GUIDES` times `MAX_OWN_POINTS`.
    fn nearest_guide(&mut self, axis: Axis, own: &[Point], reach: f64) -> Option<Pulled> {
        let mut best: Option<Pulled> = None;
        for g in self.page.guides.iter().filter(|g| g.axis == axis) {
            for p in own {
                self.spent.guide_pairs = self.spent.guide_pairs.saturating_add(1);
                let (along, across) = coordinate(p, axis);
                let by = g.at - along;
                if by.abs() <= reach && best.as_ref().is_none_or(|b| by.abs() < b.by.abs()) {
                    best = Some(Pulled { guide: g.id, at: g.at, by, across });
                }
            }
        }
        best
    }

    /// `out`, what the library found for `query`, with the pulls of the moving shapes' own connection points `own` to the line guides put in. The points are where
    /// the subject is asked, before the snap. A place that was pulled to outranks every line and is left as it is.
    pub(super) fn with_guide_points(&mut self, query: &Query<'_>, opts: Opts, own: &[Point], mut out: Snapped) -> Snapped {
        let Subject::Box(region) = query.subject else { return out };
        let s = self.settings;
        let asked = s.snap && s.guides && !self.page.inhibit && query.using == Use::Place && !own.is_empty();
        if !asked || opts.nudge.is_some() || self.subject_frame().is_some() || out.hits.iter().any(Hit::is_place) {
            return out;
        }
        let reach = f64::from(s.strength.guides) / query.zoom;
        let mut marks: Vec<(Axis, Pulled)> = Vec::new();
        for axis in free_axes(opts.constraint) {
            let Some(found) = self.nearest_guide(*axis, own, reach) else { continue };
            let held = out.hits.iter().find(|h| h.axis == Some(*axis)).copied();
            let wins = held.is_none_or(|h| {
                let (stronger, same) = (rank_of(Target::Guide), rank_of(h.target));
                let moved = if *axis == Axis::X { out.dx } else { out.dy };
                stronger < same || (stronger == same && found.by.abs() < moved.abs() - SAME)
            });
            if !wins {
                continue;
            }
            out.hits.retain(|h| h.axis != Some(*axis));
            out.hits.push(Hit {
                target: Target::Guide,
                axis: Some(*axis),
                normal: None,
                line: found.at,
                at: None,
                anchor: Anchor::Point,
                shape: Some(found.guide),
                point: None,
                span: None,
                gap: None,
                extension: None,
            });
            match axis {
                Axis::X => out.dx = found.by,
                Axis::Y => out.dy = found.by,
            }
            marks.push((*axis, found));
        }
        if marks.is_empty() {
            return out;
        }
        for (axis, found) in marks {
            // The line is drawn across the box where it lands and the point on the guide.
            let (low, high) = if axis == Axis::X { (region.y0, region.y1) } else { (region.x0, region.x1) };
            let shift = if axis == Axis::X { out.dy } else { out.dx };
            let (from, to) = ((low + shift).min(found.across + shift), (high + shift).max(found.across + shift));
            let line = if axis == Axis::X {
                SnapMark::Line {
                    axis,
                    normal: None,
                    at: found.at,
                    from: (found.at, from),
                    to: (found.at, to),
                    targets: vec![Target::Guide],
                    shape: Some(found.guide),
                    count: 1,
                    hit: true,
                }
            } else {
                SnapMark::Line {
                    axis,
                    normal: None,
                    at: found.at,
                    from: (from, found.at),
                    to: (to, found.at),
                    targets: vec![Target::Guide],
                    shape: Some(found.guide),
                    count: 1,
                    hit: true,
                }
            };
            out.marks = with_marks_of(std::mem::take(&mut out.marks), &[line], axis);
        }
        out.hits.sort_by_key(|h| h.axis == Some(Axis::Y));
        out.holds = holds_of(&out.hits, (out.dx, out.dy), s, self.page, query);
        out
    }
}

/// The axes a constraint leaves free; none for a constraint that is no pair of free axes (a ray, the keeping of proportions, a turn).
fn free_axes(constraint: cs::Constraint) -> &'static [Axis] {
    match constraint {
        cs::Constraint::None => &[Axis::X, Axis::Y],
        cs::Constraint::Axis(cs::Axis::X) => &[Axis::X],
        cs::Constraint::Axis(cs::Axis::Y) => &[Axis::Y],
        _ => &[],
    }
}

fn coordinate(p: &Point, axis: Axis) -> (f64, f64) {
    match axis {
        Axis::X => (p.x, p.y),
        Axis::Y => (p.y, p.x),
    }
}
