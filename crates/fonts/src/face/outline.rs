//! What a glyph's outline is.

use kurbo::{BezPath, CubicBez, Line, ParamCurve, ParamCurveArea, ParamCurveDeriv, PathEl, PathSeg, Point, QuadBez, Shape as _, Vec2};

/// The least area, in square font units, one contour must enclose for its glyph to put ink on the page ([`Outline::has_ink`]). A contour of
/// one point, of two, or of points on one line encloses none, and a renderer fills it with nothing. A sixty-fourth of a square font unit,
/// the finest step of a glyph's grid, is past the rounding of points that are not whole numbers on one line, and below the area of any
/// contour a drawn glyph has.
const MIN_INK_AREA: f64 = 1.0 / 64.0;

/// How far to either side of an edge [`winds_round_a_place`] looks, in font units: the side of the square of [`MIN_INK_AREA`], so that
/// the rounding of points on one line does not count.
const INK_PROBE: f64 = 1.0 / 8.0;
/// The most edges looked beside before [`winds_round_a_place`] answers no, and the most segments of one contour it looks at: a longer contour is not looked at.
const MAX_INK_EDGES: usize = 64;
const MAX_INK_SEGMENTS: usize = 4_096;

/// What a glyph's outline is.
#[derive(Clone, Debug, PartialEq)]
pub enum Outline {
    /// The contours to fill. They may enclose no area: see [`Outline::has_ink`].
    Drawn(BezPath),
    /// The glyph exists and has nothing to draw: a space, or the missing-glyph box of a face that has none.
    Blank,
    /// The glyph could not be read: the face has no outline for this number, or its tables are damaged. A drawing is wrong here.
    Broken,
}

impl Outline {
    /// Does the outline put ink on the page: is it drawn, with at least one contour that encloses an area (`MIN_INK_AREA`) or that a
    /// nonzero fill paints though its signed area is none (`winds_round_a_place`: a bow-tie's two lobes turn opposite ways)? A colour emoji
    /// face on a Mac keeps, beside each picture, an outline of two contours of one point each at the corners of the glyph's box, to give the
    /// glyph its box: that path is not empty, and it draws nothing. Blank and broken outlines have no ink.
    pub fn has_ink(&self) -> bool {
        let Outline::Drawn(path) = self else { return false };
        let mut ink = false;
        contour_areas_of(path, |area| {
            ink = area.abs() >= MIN_INK_AREA;
            !ink
        });
        ink || winds_round_a_place(path)
    }

    /// The area each contour encloses, in square font units, positive for a contour drawn counter-clockwise (y up), the first `most` of them:
    /// for a diagnostic of what a glyph draws. Empty for a blank or broken outline.
    pub fn contour_areas(&self, most: usize) -> Vec<f64> {
        let Outline::Drawn(path) = self else { return Vec::new() };
        let mut out = Vec::new();
        contour_areas_of(path, |area| {
            if out.len() < most {
                out.push(area);
            }
            out.len() < most
        });
        out
    }
}

/// Does some contour of `path` wind round a place, so that a nonzero fill paints it: looked for just to either side of the contour's own
/// edges, where every region a contour paints has a boundary. What a signed area misses: a contour whose lobes turn opposite ways and cancel.
/// The curves are looked at as they are, not as straight pieces, so that a curve drawn back over itself winds round no place.
/// Bounded by [`MAX_INK_EDGES`] and [`MAX_INK_SEGMENTS`].
fn winds_round_a_place(path: &BezPath) -> bool {
    let mut contour: Vec<PathEl> = Vec::new();
    let mut edges_left = MAX_INK_EDGES;
    for el in path.elements() {
        match *el {
            PathEl::MoveTo(_) => {
                if painted_beside(&mut contour, &mut edges_left) {
                    return true;
                }
                contour.clear();
                contour.push(*el);
            }
            // The contour is closed when it is looked at.
            PathEl::ClosePath => {}
            // After its MoveTo, one segment past the most marks a contour as too long, and no more is kept.
            _ if (1..=MAX_INK_SEGMENTS + 1).contains(&contour.len()) => contour.push(*el),
            _ => {}
        }
    }
    painted_beside(&mut contour, &mut edges_left)
}

/// Whether the contour (a MoveTo and its segments, which this closes) winds round a place just to either side of one of its edges, up to `edges_left` edges (which it takes).
fn painted_beside(contour: &mut Vec<PathEl>, edges_left: &mut usize) -> bool {
    // A part of a contour, closed, is not the glyph's contour: one that was cut short is not judged.
    if !(2..=MAX_INK_SEGMENTS + 1).contains(&contour.len()) {
        return false;
    }
    contour.push(PathEl::ClosePath);
    let closed: &[PathEl] = contour;
    for edge in kurbo::segments(closed.iter().copied()) {
        // The way along the edge and its length, taken round its control points, a third of the way along it, where a contour that
        // crosses itself has no crossing in the common shapes.
        let (along, length) = match edge {
            PathSeg::Line(l) => (l.p1 - l.p0, (l.p1 - l.p0).hypot()),
            PathSeg::Quad(q) => (q.deriv().eval(0.3).to_vec2(), (q.p1 - q.p0).hypot() + (q.p2 - q.p1).hypot()),
            PathSeg::Cubic(c) => (c.deriv().eval(0.3).to_vec2(), (c.p1 - c.p0).hypot() + (c.p2 - c.p1).hypot() + (c.p3 - c.p2).hypot()),
        };
        let speed = along.hypot();
        if length <= 4.0 * INK_PROBE || speed <= f64::EPSILON {
            continue;
        }
        let Some(left) = edges_left.checked_sub(1) else { return false };
        *edges_left = left;
        let beside = edge.eval(0.3);
        let across = Vec2::new(-along.y, along.x) * (INK_PROBE / speed);
        if closed.winding(beside + across) != 0 || closed.winding(beside - across) != 0 {
            return true;
        }
    }
    false
}

/// Calls `each` with the signed area of each contour of `path` in turn, a contour left open being closed by a line to its start, until it
/// answers `false`. The path's own bounds hold its length (`MAX_PATH_ELEMENTS` of `path_pen`) and its points (`MAX_COORD`), so the sums are finite.
fn contour_areas_of(path: &BezPath, mut each: impl FnMut(f64) -> bool) {
    let (mut start, mut at, mut area, mut open) = (Point::ZERO, Point::ZERO, 0.0f64, false);
    for el in path.elements() {
        match *el {
            PathEl::MoveTo(p) => {
                if open && !each(area + Line::new(at, start).signed_area()) {
                    return;
                }
                (start, at, area, open) = (p, p, 0.0, true);
            }
            PathEl::LineTo(p) => {
                area += Line::new(at, p).signed_area();
                (at, open) = (p, true);
            }
            PathEl::QuadTo(c, p) => {
                area += QuadBez::new(at, c, p).signed_area();
                (at, open) = (p, true);
            }
            PathEl::CurveTo(c1, c2, p) => {
                area += CubicBez::new(at, c1, c2, p).signed_area();
                (at, open) = (p, true);
            }
            PathEl::ClosePath => {
                if open && !each(area + Line::new(at, start).signed_area()) {
                    return;
                }
                (at, area, open) = (start, 0.0, false);
            }
        }
    }
    if open {
        each(area + Line::new(at, start).signed_area());
    }
}
