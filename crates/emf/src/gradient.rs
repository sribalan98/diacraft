//! Gradients as bands of solid colour under the path's clip: GDI has no gradient brush, and the reader skips `EMR_GRADIENTFILL`.
//!
//! Between two stops there are ceil(Δ / 2) bands, 1 to 64, where Δ is the largest change of a channel; past 256 in all, each count shrinks in
//! proportion. A band takes the colour at its middle, mixed as straight bytes and alpha, and the end colours hold past the first and
//! last stops. A linear band is a strip across the path's box; a radial one a ring. Opaque gradients overlap their bands so each
//! covers the seam of the one before it; one with a see-through stop has bands that meet edge to edge, each a see-through fill (as
//! amended: cut over what lies under it). An opaque gradient is kept whole in the scene, its bands not one by one.

use std::sync::Arc;

use diacraft_color::Rgba;
use diacraft_render::{Gradient, GradientKind, GradientStop};
use kurbo::{Affine, BezPath, Point, Vec2};

use crate::limits::{MAX_BANDS, MAX_BANDS_BETWEEN};
use crate::path::{Plan, in_twips};
use crate::scene::{ClipArea, Under};
use crate::target::EmfTarget;

/// The share of a radius at which a cubic's controls stand to draw a quarter circle.
const KAPPA: f64 = 0.552_284_749_8;

/// How near a stop the path's box must reach before an end band is added past it.
const EPS: f64 = 1.0e-9;

/// The most stops a gradient is read with: 256 intervals, the bands one gradient may have.
const MAX_STOPS: usize = 257;

/// A band: from `t0` to `t1` along the gradient, in one colour.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Band {
    t0: f64,
    t1: f64,
    color: Rgba,
}

/// Where a gradient's bands go: the path's box in twips, its corners in the gradient's own space, the gradient's space to twips, and whether
/// every stop is opaque.
struct Space {
    bbox: [i32; 4],
    box_in: [Point; 4],
    paint_m: Affine,
    opaque: bool,
}

/// The stops with offsets in 0 to 1 that never fall back.
fn stops(g: &Gradient) -> Vec<(f64, Rgba)> {
    let mut out: Vec<(f64, Rgba)> = Vec::with_capacity(g.stops.len().min(MAX_STOPS));
    let mut last = 0.0f64;
    for s in g.stops.iter().take(MAX_STOPS) {
        let o = if s.offset.is_finite() { s.offset.clamp(0.0, 1.0) } else { last };
        last = last.max(o);
        out.push((last, s.color));
    }
    out
}

/// How many bands between two colours: ceil(Δ / 2), 1 to 64.
fn bands_between(a: Rgba, b: Rgba) -> u32 {
    let delta = [a.r.abs_diff(b.r), a.g.abs_diff(b.g), a.b.abs_diff(b.b), a.a.abs_diff(b.a)].into_iter().max().unwrap_or(0);
    u32::from(delta).div_ceil(2).clamp(1, MAX_BANDS_BETWEEN)
}

#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "the channel is rounded and clamped to 0 to 255")]
fn mix(a: u8, b: u8, f: f64) -> u8 {
    (f64::from(a) + (f64::from(b) - f64::from(a)) * f).round().clamp(0.0, 255.0) as u8
}

/// The bands between the stops (not those past the ends). When the intervals ask for more than [`MAX_BANDS`] in all, each interval's count is scaled to
/// its share of that many and keeps at least one, so a gradient of many stops may have more than [`MAX_BANDS`]: up to one more for each interval.
#[expect(clippy::cast_possible_truncation, reason = "the scaled band count is at most MAX_BANDS (256), which fits u32")]
fn bands(stops: &[(f64, Rgba)]) -> Vec<Band> {
    let pairs: Vec<((f64, Rgba), (f64, Rgba))> =
        stops.windows(2).filter_map(|w| Some((*w.first()?, *w.get(1)?))).filter(|(a, b)| b.0 > a.0).collect();
    let counts: Vec<u32> = pairs.iter().map(|(a, b)| bands_between(a.1, b.1)).collect();
    let total: u32 = counts.iter().sum();
    let mut out = Vec::new();
    for ((a, b), n) in pairs.iter().zip(counts) {
        let n = if total > MAX_BANDS { ((u64::from(n) * u64::from(MAX_BANDS)) / u64::from(total)).max(1) as u32 } else { n };
        for j in 0..n {
            let (fj, fk, fm) = (f64::from(j) / f64::from(n), f64::from(j + 1) / f64::from(n), (f64::from(j) + 0.5) / f64::from(n));
            let color = Rgba { r: mix(a.1.r, b.1.r, fm), g: mix(a.1.g, b.1.g, fm), b: mix(a.1.b, b.1.b, fm), a: mix(a.1.a, b.1.a, fm) };
            out.push(Band { t0: a.0 + (b.0 - a.0) * fj, t1: a.0 + (b.0 - a.0) * fk, color });
        }
    }
    out
}

/// The corners of a box in twips.
fn corners(bbox: [i32; 4]) -> [Point; 4] {
    let [l, t, r, b] = bbox.map(f64::from);
    [Point::new(l, t), Point::new(r, t), Point::new(r, b), Point::new(l, b)]
}

fn polygon(points: &[Point]) -> BezPath {
    let mut p = BezPath::new();
    for (i, q) in points.iter().enumerate() {
        if i == 0 {
            p.move_to(*q);
        } else {
            p.line_to(*q);
        }
    }
    p.close_path();
    p
}

/// A circle of radius `r` about `c`, as four cubic curves, through `m`.
fn circle(path: &mut BezPath, c: Point, r: f64, m: Affine) {
    let k = KAPPA * r;
    let at = |x: f64, y: f64| m * Point::new(c.x + x, c.y + y);
    path.move_to(at(r, 0.0));
    path.curve_to(at(r, k), at(k, r), at(0.0, r));
    path.curve_to(at(-k, r), at(-r, k), at(-r, 0.0));
    path.curve_to(at(-r, -k), at(-k, -r), at(0.0, -r));
    path.curve_to(at(k, -r), at(r, -k), at(r, 0.0));
    path.close_path();
}

/// Fills `path` (taken to twips by `m`, planned as `plan`) with the gradient `g`, whose own space goes to twips by `paint_m`.
pub(crate) fn fill(t: &mut EmfTarget, path: &BezPath, m: Affine, plan: &Plan, g: &Gradient, even_odd: bool, paint_m: Affine) {
    let Some(bbox) = plan.bbox else {
        return;
    };
    let stops = stops(g);
    let Some(&(_, last)) = stops.last() else {
        return;
    };
    let invertible = paint_m.determinant().is_finite() && paint_m.determinant().abs() > 1.0e-12;
    let degenerate = match g.kind {
        GradientKind::Linear { start, end } => !(start.distance(end) > 1.0e-12 && start.is_finite() && end.is_finite()),
        GradientKind::Radial { center, radius } => !(radius.is_finite() && radius > 0.0 && center.is_finite()),
    };
    if degenerate || !invertible {
        t.fill_color(path, m, last, even_odd);
        return;
    }
    let opaque = stops.iter().all(|(_, c)| c.a == 255);
    if opaque {
        // Kept whole, for a see-through fill over it to be mixed over each of its stops (as amended), and its bands
        // not one by one.
        let kept = Gradient { kind: g.kind, stops: stops.iter().map(|&(offset, color)| GradientStop { offset, color }).collect() };
        t.scene.fill(in_twips(path, m), even_odd, Under::Gradient(Arc::new(kept), paint_m));
        t.scene.pause();
    } else {
        // A see-through gradient's bands are the pieces of a see-through fill: none of them, an opaque one too, hides a run of text.
        t.scene.begin_pieces();
    }
    if t.save() {
        let clipped = t.clip_to(path, m, plan, even_odd);
        // A see-through band is cut over what lies under it, and kept under this clip.
        t.scene.push_clip(clipped.then(|| ClipArea::new(in_twips(path, m), even_odd)));
        if clipped {
            let inverse = paint_m.inverse();
            let space = Space { bbox, box_in: corners(bbox).map(|p| inverse * p), paint_m, opaque };
            match g.kind {
                GradientKind::Linear { start, end } => linear(t, &stops, start, end, &space),
                GradientKind::Radial { center, radius } => radial(t, &stops, center, radius, &space),
            }
        }
        t.scene.pop_clip();
        t.restore();
    }
    if opaque {
        t.scene.resume();
    } else {
        t.scene.end_pieces();
    }
}

/// The bands with those past the ends of the stops, where the box reaches from `tmin` to `tmax`.
fn with_ends(stops: &[(f64, Rgba)], tmin: f64, tmax: f64) -> Vec<Band> {
    let mut out = Vec::new();
    if let Some(&(o, c)) = stops.first()
        && tmin < o - EPS
    {
        out.push(Band { t0: tmin, t1: o, color: c });
    }
    out.extend(bands(stops));
    if let Some(&(o, c)) = stops.last()
        && tmax > o + EPS
    {
        out.push(Band { t0: o, t1: tmax, color: c });
    }
    out
}

/// A linear gradient's bands: strips across the box between the lines of constant t.
fn linear(t: &mut EmfTarget, stops: &[(f64, Rgba)], start: Point, end: Point, space: &Space) {
    let (box_in, paint_m, opaque) = (&space.box_in, space.paint_m, space.opaque);
    let d = end - start;
    let n = Vec2::new(-d.y, d.x);
    let len2 = d.hypot2();
    let (mut tmin, mut tmax, mut smin, mut smax) = (f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY);
    for p in box_in {
        let v = *p - start;
        let (tp, sp) = (v.dot(d) / len2, v.dot(n) / len2);
        (tmin, tmax, smin, smax) = (tmin.min(tp), tmax.max(tp), smin.min(sp), smax.max(sp));
    }
    if ![tmin, tmax, smin, smax].iter().all(|v| v.is_finite()) {
        return;
    }
    let at = |tt: f64, ss: f64| paint_m * (start + d * tt + n * ss);
    for band in with_ends(stops, tmin, tmax) {
        // Opaque bands reach to the far end of the box, over the seam of the one before; see-through ones meet edge to edge.
        let (t0, t1) = if opaque { (band.t0, tmax) } else { (band.t0, band.t1) };
        let (t0, t1) = (t0.max(tmin), t1.min(tmax));
        if t1 <= t0 {
            continue;
        }
        let strip = polygon(&[at(t0, smin), at(t1, smin), at(t1, smax), at(t0, smax)]);
        t.fill_color(&strip, Affine::IDENTITY, band.color, false);
    }
}

/// A radial gradient's bands: discs, largest first, over the box filled with the last colour (opaque), or rings meeting edge to edge
/// (see-through).
fn radial(t: &mut EmfTarget, stops: &[(f64, Rgba)], center: Point, radius: f64, space: &Space) {
    let (bbox, box_in, paint_m, opaque) = (space.bbox, &space.box_in, space.paint_m, space.opaque);
    let tmax = box_in.iter().map(|p| p.distance(center) / radius).fold(0.0f64, f64::max);
    if !tmax.is_finite() {
        return;
    }
    let rect = polygon(&corners(bbox));
    let bands = with_ends(stops, 0.0, tmax);
    if opaque {
        if let Some(&(_, last)) = stops.last() {
            t.fill_color(&rect, Affine::IDENTITY, last, false);
        }
        for band in bands.iter().rev() {
            let r = band.t1.min(tmax) * radius;
            if r <= 0.0 || band.t0 >= tmax {
                continue;
            }
            let mut disc = BezPath::new();
            circle(&mut disc, center, r, paint_m);
            t.fill_color(&disc, Affine::IDENTITY, band.color, false);
        }
        return;
    }
    let last_offset = stops.last().map_or(1.0, |s| s.0);
    for band in bands {
        let mut ring = BezPath::new();
        if band.t0 >= last_offset - EPS && band.t1 >= tmax - EPS && tmax > last_offset + EPS {
            // Past the last stop: the box less the outer circle.
            ring.extend(rect.iter());
            circle(&mut ring, center, last_offset * radius, paint_m);
        } else {
            if band.t1 <= band.t0 || band.t1 <= 0.0 {
                continue;
            }
            circle(&mut ring, center, band.t1 * radius, paint_m);
            if band.t0 > 0.0 {
                circle(&mut ring, center, band.t0 * radius, paint_m);
            }
        }
        t.fill_color(&ring, Affine::IDENTITY, band.color, true);
    }
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/emf/src/gradient/tests.rs"]
mod tests;
