//! Plain geometry for the pointer: points in paper inches (y up), polygons and polylines, the eight handles of a box, and snapping.
//!
//! Nothing here knows about the document or about egui. Every function takes finite numbers and returns finite numbers; a
//! hostile (NaN or infinite) point is never inside anything and never near anything.

mod basis;
mod handle;

pub use basis::Basis;
pub use handle::Handle;

/// Every handle, in drawing order.
pub const HANDLES: [Handle; 8] =
    [Handle::NorthWest, Handle::North, Handle::NorthEast, Handle::East, Handle::SouthEast, Handle::South, Handle::SouthWest, Handle::West];

/// How many straight pieces an arc is cut into.
const ARC_PIECES: usize = 16;

/// A point of the page in paper inches, y up.
pub type P = (f64, f64);

/// The distance between two points.
pub fn distance(a: P, b: P) -> f64 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

/// Adds `p` to `line` when the line holds fewer than `room` points and `p` is at least `gap` from its last (the pointer is not at the last place twice).
pub(crate) fn push_point(line: &mut Vec<P>, p: P, gap: f64, room: usize) {
    if line.len() < room && line.last().is_none_or(|last| distance(*last, p) >= gap) {
        line.push(p);
    }
}

/// The distance from `p` to the segment `a` to `b`.
pub(crate) fn distance_to_segment(p: P, a: P, b: P) -> f64 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let len2 = dx * dx + dy * dy;
    if len2 <= f64::MIN_POSITIVE || !len2.is_finite() {
        return distance(p, a);
    }
    let t = (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / len2).clamp(0.0, 1.0);
    distance(p, (a.0 + t * dx, a.1 + t * dy))
}

/// Whether `p` is inside the polygon `poly` (even-odd rule; the polygon closes itself).
pub(crate) fn inside_polygon(poly: &[P], p: P) -> bool {
    if poly.len() < 3 || !(p.0.is_finite() && p.1.is_finite()) {
        return false;
    }
    let mut inside = false;
    let mut j = poly.len() - 1;
    for i in 0..poly.len() {
        let (a, b) = (poly.get(i).copied().unwrap_or(p), poly.get(j).copied().unwrap_or(p));
        if (a.1 > p.1) != (b.1 > p.1) {
            let x = (b.0 - a.0) * (p.1 - a.1) / (b.1 - a.1) + a.0;
            if p.0 < x {
                inside = !inside;
            }
        }
        j = i;
    }
    inside
}

/// Whether `p` is within `tol` of the polyline `line`. `closed` adds the segment from the last point back to the first.
pub(crate) fn near_polyline(line: &[P], closed: bool, p: P, tol: f64) -> bool {
    if !(p.0.is_finite() && p.1.is_finite()) {
        return false;
    }
    if let [only] = line {
        return distance(p, *only) <= tol;
    }
    let near = line.windows(2).any(|w| match (w.first(), w.get(1)) {
        (Some(a), Some(b)) => distance_to_segment(p, *a, *b) <= tol,
        _ => false,
    });
    near || (closed && line.len() > 2 && matches!((line.first(), line.last()), (Some(a), Some(b)) if distance_to_segment(p, *b, *a) <= tol))
}

/// The smallest box that holds every point: lower left and upper right. `None` for no point.
pub fn bounds_of<'a>(points: impl IntoIterator<Item = &'a P>) -> Option<(P, P)> {
    let mut found: Option<(P, P)> = None;
    for p in points {
        if !(p.0.is_finite() && p.1.is_finite()) {
            continue;
        }
        found = Some(match found {
            None => (*p, *p),
            Some((lo, hi)) => ((lo.0.min(p.0), lo.1.min(p.1)), (hi.0.max(p.0), hi.1.max(p.1))),
        });
    }
    found
}

/// The points of `points` that are left when every one that stands within `tolerance` of the line between its neighbours is dropped (Douglas and Peucker): the ends are kept, and a curve
/// that is a straight run stays a run. Iterative, with no more than one pass of the points for each point kept.
pub fn simplified(points: &[P], tolerance: f64) -> Vec<P> {
    if points.len() < 3 {
        return points.to_vec();
    }
    let mut keep = vec![false; points.len()];
    if let Some(first) = keep.first_mut() {
        *first = true;
    }
    if let Some(last) = keep.last_mut() {
        *last = true;
    }
    let mut stack = vec![(0usize, points.len() - 1)];
    while let Some((a, b)) = stack.pop() {
        let (Some(pa), Some(pb)) = (points.get(a), points.get(b)) else { continue };
        let farthest = points
            .iter()
            .enumerate()
            .take(b)
            .skip(a + 1)
            .map(|(i, p)| (i, distance_to_segment(*p, *pa, *pb)))
            .filter(|(_, d)| d.is_finite())
            .fold(None, |best: Option<(usize, f64)>, now| if best.is_none_or(|(_, d)| now.1 > d) { Some(now) } else { best });
        if let Some((i, _)) = farthest.filter(|(_, d)| *d > tolerance) {
            if let Some(slot) = keep.get_mut(i) {
                *slot = true;
            }
            stack.push((a, i));
            stack.push((i, b));
        }
    }
    points.iter().zip(keep).filter(|(_, kept)| *kept).map(|(p, _)| *p).collect()
}

/// The two corners of a rectangle given by any two opposite points, lower left first.
pub fn ordered(a: P, b: P) -> (P, P) {
    ((a.0.min(b.0), a.1.min(b.1)), (a.0.max(b.0), a.1.max(b.1)))
}

/// Whether the two boxes share any point.
pub fn overlaps(a: (P, P), b: (P, P)) -> bool {
    a.0.0 <= b.1.0 && b.0.0 <= a.1.0 && a.0.1 <= b.1.1 && b.0.1 <= a.1.1
}

/// The handles worth showing on the box `lo` to `hi` at `scale` points to an inch, for handles `size` points across: the four corners
/// always, and a side's middle handle only when that side is long enough to hold three handles, so that a shape drawn small does not
/// wear a ring of squares over each other.
pub(crate) fn visible_handles(lo: P, hi: P, scale: f64, size: f64) -> Vec<Handle> {
    let (wide, tall) = ((hi.0 - lo.0) * scale, (hi.1 - lo.1) * scale);
    HANDLES
        .into_iter()
        .filter(|h| match h {
            Handle::North | Handle::South => wide >= 3.0 * size,
            Handle::East | Handle::West => tall >= 3.0 * size,
            _ => true,
        })
        .collect()
}

/// The box `lo` to `hi` after the handle is dragged to `to`: the edges it moves follow `to`, the others stay. With `keep_aspect` a corner
/// keeps the box's proportions (it follows the pointer's larger relative move). A box never gets smaller than `least` on a side, and
/// never turns inside out: past the opposite edge it stops there.
pub fn resized(lo: P, hi: P, handle: Handle, to: P, keep_aspect: bool, least: f64) -> (P, P) {
    let (ex, ey) = handle.edges();
    let (mut l, mut b, mut r, mut t) = (lo.0, lo.1, hi.0, hi.1);
    let (w0, h0) = ((hi.0 - lo.0).max(least), (hi.1 - lo.1).max(least));
    let mut to = to;
    if keep_aspect && handle.is_corner() {
        // The scale the pointer asks for on each axis; the larger one rules, and the other side follows it.
        let sx = if ex > 0 { (to.0 - lo.0) / w0 } else { (hi.0 - to.0) / w0 };
        let sy = if ey > 0 { (to.1 - lo.1) / h0 } else { (hi.1 - to.1) / h0 };
        let s = if sx.abs() >= sy.abs() { sx } else { sy };
        let s = s.max(least / w0.min(h0));
        to = (if ex > 0 { lo.0 + w0 * s } else { hi.0 - w0 * s }, if ey > 0 { lo.1 + h0 * s } else { hi.1 - h0 * s });
    }
    match ex {
        1 => r = to.0.max(l + least),
        -1 => l = to.0.min(r - least),
        _ => {}
    }
    match ey {
        1 => t = to.1.max(b + least),
        -1 => b = to.1.min(t - least),
        _ => {}
    }
    ((l, b), (r, t))
}

/// The box `lo` to `hi` after the handle is dragged to `to`, **in proportion to the box now** (a corner keeps the proportions with no key, a side with
/// Shift): a corner follows the pointer's larger relative move with the opposite corner staying (as [`resized`] with `keep_aspect`), and a side moves as the pointer says with
/// the opposite side staying and the other axis growing about its middle by the same share. A box never gets smaller than `least` on a side. For the window's own box, where
/// the engine's snap is not asked to keep the proportions (Alt held, the Snap switch off, a page the engine is still reading).
pub(crate) fn resized_in_proportion(lo: P, hi: P, handle: Handle, to: P, least: f64) -> (P, P) {
    if handle.is_corner() {
        return resized(lo, hi, handle, to, true, least);
    }
    let ((l, b), (r, t)) = resized(lo, hi, handle, to, false, least);
    let (ex, ey) = handle.edges();
    let (w0, h0) = ((hi.0 - lo.0).max(least), (hi.1 - lo.1).max(least));
    if ex != 0 {
        // The width as the pointer made it over the width now: the height is that share of the height now, about the middle of it.
        let share = (r - l) / w0;
        let h = (h0 * share).max(least);
        let middle = (lo.1 + hi.1) / 2.0;
        return ((l, middle - h / 2.0), (r, middle + h / 2.0));
    }
    if ey != 0 {
        let share = (t - b) / h0;
        let w = (w0 * share).max(least);
        let middle = (lo.0 + hi.0) / 2.0;
        return ((middle - w / 2.0, b), (middle + w / 2.0, t));
    }
    ((l, b), (r, t))
}

/// A value moved to the nearest line of a grid: lines at `origin + k * pitch`. A pitch that is not above 0 leaves it alone.
pub fn snap(value: f64, pitch: f64, origin: f64) -> f64 {
    if !(pitch > 0.0 && pitch.is_finite() && value.is_finite() && origin.is_finite()) {
        return value;
    }
    origin + ((value - origin) / pitch).round() * pitch
}

/// `p` turned about `centre` by `degrees` counterclockwise (y up).
pub fn turned_about(p: P, centre: P, degrees: f64) -> P {
    let (s, c) = degrees.to_radians().sin_cos();
    let d = (p.0 - centre.0, p.1 - centre.1);
    (centre.0 + d.0 * c - d.1 * s, centre.1 + d.0 * s + d.1 * c)
}

/// An angle in degrees kept from just over -180 up to 180, the way the engine keeps `Angle`.
pub(crate) fn normal_degrees(degrees: f64) -> f64 {
    if !degrees.is_finite() {
        return 0.0;
    }
    let a = degrees.rem_euclid(360.0);
    if a > 180.0 { a - 360.0 } else { a }
}

/// The points of an elliptical arc from `p0` to `p1` through `via`, after `p0` and ending at `p1`, for a shape's outline.
///
/// The ellipse has its axes along x and y, and `ratio` is the length of its x axis over its y axis (`EllipticalArcTo`'s `D` with its angle
/// `C` 0), so y is scaled by `ratio` to make it a circle, the circle through the three points is walked, and
/// y is scaled back. Three points on a line (or numbers that are not finite) give the straight piece to `p1`: a hit test and a small icon
/// need no more.
pub fn elliptical_arc(p0: P, via: P, p1: P, ratio: f64) -> Vec<P> {
    let ratio = if ratio.is_finite() && ratio > 1.0e-6 && ratio < 1.0e6 { ratio } else { 1.0 };
    let squash = |p: P| (p.0, p.1 * ratio);
    let (a, b, c) = (squash(p0), squash(via), squash(p1));
    let d = 2.0 * (a.0 * (b.1 - c.1) + b.0 * (c.1 - a.1) + c.0 * (a.1 - b.1));
    let (a2, b2, c2) = (a.0 * a.0 + a.1 * a.1, b.0 * b.0 + b.1 * b.1, c.0 * c.0 + c.1 * c.1);
    let centre = ((a2 * (b.1 - c.1) + b2 * (c.1 - a.1) + c2 * (a.1 - b.1)) / d, (a2 * (c.0 - b.0) + b2 * (a.0 - c.0) + c2 * (b.0 - a.0)) / d);
    let radius = distance(a, centre);
    if !(d.abs() > 1.0e-12 && centre.0.is_finite() && centre.1.is_finite() && radius.is_finite() && radius < 1.0e9) {
        return vec![p1];
    }
    let angle = |p: P| (p.1 - centre.1).atan2(p.0 - centre.0);
    let (start, through, end) = (angle(a), angle(b), angle(c));
    let tau = std::f64::consts::TAU;
    // Counterclockwise from the start to the end, and the way round that passes the middle point.
    let ccw = (end - start).rem_euclid(tau);
    let sweep = if (through - start).rem_euclid(tau) <= ccw { ccw } else { ccw - tau };
    let mut points: Vec<P> = (1..ARC_PIECES)
        .map(|i| {
            let at = start + sweep * (i as f64 / ARC_PIECES as f64);
            (centre.0 + radius * at.cos(), (centre.1 + radius * at.sin()) / ratio)
        })
        .collect();
    points.push(p1);
    points
}

/// The triangles that fill a simple polygon (its vertices in order, the closing vertex not repeated or repeated), as indexes into `poly`, by
/// cutting off ears. **A place the ring passes twice is no obstacle** (a hole joined to its outline by a bridge walked out and back, a ring that touches itself): a vertex at a corner of an
/// ear is on it and not in it. A polygon that crosses itself, or has no area, is filled as well as it can be: what is left when no ear is found is cut as a fan. Fewer than three vertices
/// give none.
pub(crate) fn triangulate(poly: &[P]) -> Vec<[usize; 3]> {
    let mut unlimited = usize::MAX;
    triangulate_within(poly, &mut unlimited)
}

/// `triangulate`, looking at no more than about `work` corners and vertices, which are taken from it: cutting ears costs the square of the corners, and at worst their cube, and the rings of
/// a file's polyline are thousands of corners. When the work runs out, what is left of the polygon is cut as a fan, as for a polygon with no ear.
pub(crate) fn triangulate_within(poly: &[P], work: &mut usize) -> Vec<[usize; 3]> {
    let mut n = poly.len();
    if n > 1 && poly.first() == poly.last() {
        n -= 1;
    }
    if n < 3 || poly.iter().take(n).any(|p| !(p.0.is_finite() && p.1.is_finite())) {
        return Vec::new();
    }
    let at = |i: usize| poly.get(i).copied().unwrap_or((0.0, 0.0));
    let area2: f64 = (0..n).map(|i| at(i).0 * at((i + 1) % n).1 - at((i + 1) % n).0 * at(i).1).sum();
    let mut ring: Vec<usize> = if area2 >= 0.0 { (0..n).collect() } else { (0..n).rev().collect() };
    let cross = |a: P, b: P, c: P| (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0);
    let mut out = Vec::with_capacity(n.saturating_sub(2));
    while ring.len() > 3 {
        let m = ring.len();
        let ear = (0..m).find(|&k| {
            if *work == 0 {
                return false;
            }
            let (i, j, l) =
                (ring.get((k + m - 1) % m).copied().unwrap_or(0), ring.get(k).copied().unwrap_or(0), ring.get((k + 1) % m).copied().unwrap_or(0));
            let (a, b, c) = (at(i), at(j), at(l));
            if cross(a, b, c) <= 1.0e-12 {
                *work = work.saturating_sub(1);
                return false;
            }
            // No other vertex of the ring lies inside the triangle.
            let mut looked = 1_usize;
            let free = !ring.iter().filter(|&&v| v != i && v != j && v != l).any(|&v| {
                looked = looked.saturating_add(1);
                let p = at(v);
                cross(a, b, p) >= 0.0 && cross(b, c, p) >= 0.0 && cross(c, a, p) >= 0.0 && p != a && p != b && p != c
            });
            *work = work.saturating_sub(looked);
            free
        });
        let Some(k) = ear else {
            // No ear (a polygon that crosses itself, or one with no area), or no work left: a fan from the first vertex fills the rest.
            let first = ring.first().copied().unwrap_or(0);
            for w in ring.windows(2).skip(1) {
                if let [b, c] = w {
                    out.push([first, *b, *c]);
                }
            }
            return out;
        };
        let (i, j, l) =
            (ring.get((k + m - 1) % m).copied().unwrap_or(0), ring.get(k).copied().unwrap_or(0), ring.get((k + 1) % m).copied().unwrap_or(0));
        out.push([i, j, l]);
        ring.remove(k);
    }
    if let [a, b, c] = ring[..] {
        out.push([a, b, c]);
    }
    out
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/edit/geom/tests.rs"]
mod tests;
