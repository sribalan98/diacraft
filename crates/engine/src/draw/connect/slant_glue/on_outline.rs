//! Where the straight leg between two boxes side by side ends on the outlines of its two shapes (on;
//!`docs/commands/connectors.md`, "On a slant or side by side").
//!
//! Each end goes along the leg's line from its box side to the first place where the line meets its shape's outline: what the `Geometry` sections of
//! the shape and its members draw, as `snap::geometry` reads them, less the members that paint nothing. An outline that fills its box gives the box's
//! place to the last digit; a shape whose `ShapeFixedCode` holds 128, one that draws no path and one whose outline is too large to read keep their
//! box. An end is near its box side within [`NEAR_SHARE`] of the box's extent along the leg: the line through the middle of the stretch is kept when
//! both ends are near, else the one through a corner of the outlines whose deeper end is least deep, when both its ends are near, and with none the
//! boxes take the rules of boxes that overlap. The same outline places an end on a shape with no point ([`Edge::nearest`]).

mod edge;
mod outlines;
mod work;

pub(crate) use edge::Edge;
pub(crate) use outlines::Outlines;
pub(crate) use work::Work;

use kurbo::{BezPath, Line, ParamCurve, Point};

use super::{Box2, P, apart, shared};

/// How deep into its box an end of the leg may lie and still be near the box side that faces the other shape: this share of the box's extent along the leg. It bounds how far
/// a leg may run into a shape's box before it ends on a sloping or curved outline; no reading of the reference settles it for a diamond or a circle side by side with a box.
pub(crate) const NEAR_SHARE: f64 = 0.25;

/// The most pieces of path (counted as the path elements of the outline) a shape may have for its outline to be read: a shape of more keeps its box.
pub(crate) const MAX_PIECES: usize = 512;

/// The most lines through corners of the outlines that a leg tries beside the middle of the stretch.
pub(crate) const MAX_LINES: usize = 32;

/// The most pieces of outline one leg looks at: each line tried against both outlines, and both outlines read once more for their corners.
const MAX_TRIED: usize = (MAX_LINES + 2) * 2 * MAX_PIECES;

/// Two boxes side by side, seen along the leg from the first to the second: the axis of the leg, the stretch they share across it, and their sides along it.
#[derive(Clone, Copy, Debug)]
struct Share {
    /// The leg runs along x: the boxes share a stretch of y.
    level: bool,
    /// 1 where the leg runs toward greater x (or y), -1 where it runs back.
    way: f64,
    /// The stretch the boxes share across the leg.
    lo: f64,
    hi: f64,
    /// Along the leg, as `way` times the page's coordinate, so that they grow from the first box to the second: each box's far side and its side that faces the other.
    a_far: f64,
    a_side: f64,
    b_side: f64,
    b_far: f64,
}

/// Where one line of the stretch meets the outlines of the first box and the second ([`meet`]): for each end, its place along the leg
/// (as [`Share`] holds it) and how deep into its box that is (0 on the box side).
type Met = [(f64, f64); 2];

impl Share {
    /// The boxes `a` and `b` side by side, as [`super::shared_pair`] takes them: `None` for boxes that share no stretch of an axis or are not apart on the other.
    fn of(a: Box2, b: Box2) -> Option<Share> {
        let ((alo, ahi), (blo, bhi)) = (a, b);
        let (xa, xb, ya, yb) = ((alo.0, ahi.0), (blo.0, bhi.0), (alo.1, ahi.1), (blo.1, bhi.1));
        let (level, (lo, hi), along_a, along_b) = match (shared(xa, xb), shared(ya, yb)) {
            (Some(stretch), None) if apart(ya, yb) => (false, stretch, ya, yb),
            (None, Some(stretch)) if apart(xa, xb) => (true, stretch, xa, xb),
            _ => return None,
        };
        let way = if along_b.0 > along_a.1 { 1.0 } else { -1.0 };
        let ((a_far, a_side), (b_side, b_far)) =
            if way > 0.0 { ((along_a.0, along_a.1), along_b) } else { ((along_a.1, along_a.0), (along_b.1, along_b.0)) };
        Some(Share { level, way, lo, hi, a_far: way * a_far, a_side: way * a_side, b_side: way * b_side, b_far: way * b_far })
    }

    /// The place on the page `along` the leg (as `way` times the page's coordinate) and `across` it.
    fn at(&self, along: f64, across: f64) -> P {
        let v = self.way * along;
        if self.level { (v, across) } else { (across, v) }
    }

    /// How far across the leg the point `p` is.
    fn across(&self, p: Point) -> f64 {
        if self.level { p.y } else { p.x }
    }

    /// Whether the end `met` of the first box and of the second ([`meet`]) both lie near their box sides: an end on the limit is near, give or take the rounding of the sums.
    fn near(&self, met: &Met) -> bool {
        let within = |depth: f64, extent: f64| depth <= NEAR_SHARE * extent + 1.0e-9 * (1.0 + extent);
        within(met[0].1, self.a_side - self.a_far) && within(met[1].1, self.b_far - self.b_side)
    }
}

fn point((x, y): P) -> Point {
    Point::new(x, y)
}

/// Where the line `across` meets `edge` first, coming from the middle of the gap between the boxes toward the box's far side `far`, and how far inward from its side `side`
/// that is (both along the leg, as [`Share`] holds them). The box gives its side, at no depth, and an outline that meets the line on the side gives the side itself. `None`
/// for an outline the line does not meet in the box, and when the work is spent.
fn meet(share: &Share, edge: Edge<'_>, (side, far): (f64, f64), across: f64, work: &mut Work) -> Option<(f64, f64)> {
    let Edge::Paths(paths) = edge else { return Some((side, 0.0)) };
    let from = (share.a_side + share.b_side) / 2.0;
    let line = Line::new(point(share.at(from, across)), point(share.at(far, across)));
    let mut first: Option<f64> = None;
    for piece in paths.iter().flat_map(BezPath::segments) {
        if !work.charge() {
            return None;
        }
        for hit in piece.intersect_line(line) {
            if first.is_none_or(|t| hit.line_t < t) {
                first = Some(hit.line_t);
            }
        }
    }
    let along = from + first? * (far - from);
    let inward = if far > side { along - side } else { side - along };
    // A place this near the side is on it: the path and the box are carried to the page by different sums.
    let tight = 1.0e-9 * (1.0 + side.abs().max((far - side).abs()));
    Some(if inward.abs() <= tight { (side, 0.0) } else { (along, inward) })
}

/// The ends of the leg `across` on the outlines `edges` of the first box and the second, each along the leg with its depth ([`meet`]): `None` when either outline misses it.
fn leg(share: &Share, edges: [Edge<'_>; 2], across: f64, work: &mut Work) -> Option<Met> {
    let a = meet(share, edges[0], (share.a_side, share.a_far), across, work)?;
    let b = meet(share, edges[1], (share.b_side, share.b_far), across, work)?;
    Some([a, b])
}

/// The lines across the stretch through the corners of the outlines (where their pieces begin and end) that lie inside it and off its middle, the nearest the middle first,
/// at most [`MAX_LINES`].
fn corner_lines(share: &Share, edges: [Edge<'_>; 2], middle: f64, work: &mut Work) -> Vec<f64> {
    let margin = 1.0e-6 * (share.hi - share.lo);
    let mut lines: Vec<f64> = Vec::new();
    for paths in edges.iter().filter_map(|edge| if let Edge::Paths(paths) = edge { Some(*paths) } else { None }) {
        for piece in paths.iter().flat_map(BezPath::segments) {
            if !work.charge() {
                return Vec::new();
            }
            for corner in [piece.start(), piece.end()] {
                let across = share.across(corner);
                if across > share.lo + margin && across < share.hi - margin && (across - middle).abs() > margin {
                    lines.push(across);
                }
            }
        }
    }
    lines.sort_by(|x, y| (x - middle).abs().total_cmp(&(y - middle).abs()).then(x.total_cmp(y)));
    lines.dedup_by(|x, y| (*x - *y).abs() <= margin);
    lines.truncate(MAX_LINES);
    lines
}

/// The ends of the leg between boxes `a` and `b` ([`super::shared_pair`]), each on the outline `edges` of its shape (see the module's words).
/// Two boxes give [`super::shared_pair`]'s ends. `None` where no line of the shared stretch meets both outlines near their box sides, and for boxes that are not side by side:
/// the ends then take the rules of boxes that overlap.
pub(crate) fn on_outlines(a: Box2, b: Box2, edges: [Edge<'_>; 2], work: &mut Work) -> Option<(P, P)> {
    let share = Share::of(a, b)?;
    let middle = (share.lo + share.hi) / 2.0;
    let ends = |across: f64, met: Met| (share.at(met[0].0, across), share.at(met[1].0, across));
    if let Some(met) = leg(&share, edges, middle, work).filter(|met| share.near(met)) {
        return Some(ends(middle, met));
    }
    // Depths closer than this are equal, and the line nearer the middle is kept.
    let tight = 1.0e-9 * (1.0 + (share.b_far - share.a_far).abs());
    let mut best: Option<(f64, f64, Met)> = None;
    for across in corner_lines(&share, edges, middle, work) {
        let Some(met) = leg(&share, edges, across, work).filter(|met| share.near(met)) else { continue };
        let deeper = met[0].1.abs().max(met[1].1.abs());
        if best.is_none_or(|(least, _, _)| deeper < least - tight) {
            best = Some((deeper, across, met));
        }
    }
    best.map(|(_, across, met)| ends(across, met))
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/connect/slant_glue/on_outline/tests.rs"]
mod tests;
