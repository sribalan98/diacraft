//! The paths of a metafile picture as the maker of shapes takes them: their outline, the ellipse one is, their fill and their line.

use std::f64::consts::TAU;
use std::rc::Rc;

use diacraft_color::Rgba;
use diacraft_metafile as mf;
use diacraft_svg::read::NoteKind;
use diacraft_svg::shapes::{Colour, Ink, Line};
use kurbo::{BezPath, ParamCurve as _, PathSeg, Point, Rect, Shape as _, Vec2};

use super::Map;
use super::notes::{Notes, Said};

/// How near an ellipse a closed figure of four curves lies to be one, as a share of its larger side.
const ELLIPSE: f64 = 1.0e-3;
/// Where the curves of a figure are looked at: this many places along each.
const LOOKS: u32 = 8;

pub(super) fn bez_of(path: &mf::Path) -> BezPath {
    let at = |p: mf::Pt| Point::new(f64::from(p[0]), f64::from(p[1]));
    let mut out = BezPath::with_capacity(path.segs.len());
    for seg in &path.segs {
        match *seg {
            mf::Seg::Move(a) => out.move_to(at(a)),
            mf::Seg::Line(a) => out.line_to(at(a)),
            mf::Seg::Cubic(a, b, c) => out.curve_to(at(a), at(b), at(c)),
            mf::Seg::Close => out.close_path(),
        }
    }
    out
}

/// The centre and the two radii of the ellipse a path is: one closed figure of four curves, going once round an ellipse whose axes run across and down.
pub(super) fn ellipse_of(path: &mf::Path) -> Option<(Point, f64, f64)> {
    let curves = path.segs.iter().filter(|s| matches!(s, mf::Seg::Cubic(..))).count();
    let figures = path.segs.iter().filter(|s| matches!(s, mf::Seg::Move(_))).count();
    if curves != 4 || figures != 1 || path.segs.iter().any(|s| matches!(s, mf::Seg::Line(_))) {
        return None;
    }
    let bez = bez_of(path);
    let b = bez.bounding_box();
    let (rx, ry) = (b.width() / 2.0, b.height() / 2.0);
    if !(rx > 0.0 && ry > 0.0) {
        return None;
    }
    let centre = b.center();
    // A point is never farther from the ellipse than the longer radius times how far the share of its way out is from 1, and the larger side is twice that radius.
    let near = 2.0 * ELLIPSE;
    let round = |p: Point| Vec2::new((p.x - centre.x) / rx, (p.y - centre.y) / ry);
    let mut turned = 0.0;
    let mut last: Option<Vec2> = None;
    for seg in bez.segments().filter(|s| matches!(s, PathSeg::Cubic(_))) {
        for i in 0..=LOOKS {
            let v = round(seg.eval(f64::from(i) / f64::from(LOOKS)));
            if (v.hypot() - 1.0).abs() > near {
                return None;
            }
            if let Some(from) = last {
                turned += from.cross(v).atan2(from.dot(v));
            }
            last = Some(v);
        }
    }
    ((turned.abs() - TAU).abs() < 1.0e-3 * TAU).then_some((centre, rx, ry))
}

/// Whether a path is one point.
pub(super) fn is_a_point(path: &BezPath) -> bool {
    let b = path.control_box();
    !(b.width() > 0.0 || b.height() > 0.0)
}

/// The box `line` cannot paint outside of along `path`.
pub(super) fn line_room(path: &BezPath, line: &mf::Stroke) -> Rect {
    let corner = if line.join == mf::Join::Miter { line.miter_limit.clamp(1.0, 100.0) } else { 1.0 };
    let reach = line.width / 2.0 * corner.max(std::f64::consts::SQRT_2);
    path.bounding_box().inflate(reach, reach)
}

/// A colour of the picture, with the share of it that is see-through.
pub(super) fn colour([r, g, b, a]: [u8; 4]) -> Colour {
    Colour { rgb: Rgba { r, g, b, a: 255 }, trans: 1.0 - f64::from(a) / 255.0 }
}

/// Whether a paint shows at all.
pub(super) fn shows(paint: &mf::Paint) -> bool {
    match paint {
        mf::Paint::Solid(c) => c[3] > 0,
        mf::Paint::Linear(l) => l.stops.iter().any(|s| s.1[3] > 0),
        mf::Paint::Radial(r) => r.stops.iter().any(|s| s.1[3] > 0),
    }
}

/// What a fill is painted with, in the viewport `map` leads to.
pub(super) fn ink(paint: &mf::Paint, map: &Map, notes: &mut Notes) -> Option<Ink> {
    let stops = |stops: &[(f64, [u8; 4])]| -> Rc<[(f64, Colour)]> { stops.iter().map(|(at, c)| (at.clamp(0.0, 1.0), colour(*c))).collect() };
    match paint {
        mf::Paint::Solid(c) => Some(Ink::Solid(colour(*c))),
        mf::Paint::Linear(l) => {
            let last = colour(l.stops.last()?.1);
            let along = Vec2::new(l.end[0] - l.start[0], l.end[1] - l.start[1]);
            // The share at a point of the frame is `slope · p + offset`; a gradient of no length is its last colour.
            let slope = along / along.hypot2();
            let offset = -slope.dot(Vec2::new(l.start[0], l.start[1]));
            let normal = Vec2::new(slope.x / map.x, slope.y / map.y);
            if l.stops.len() < 2 || !(normal.x.is_finite() && normal.y.is_finite() && offset.is_finite()) {
                return Some(Ink::Solid(last));
            }
            Some(Ink::Linear { normal, offset, stops: stops(&l.stops) })
        }
        mf::Paint::Radial(r) => {
            let last = colour(r.stops.last()?.1);
            if r.stops.len() < 2 {
                return Some(Ink::Solid(last));
            }
            notes.add(Said::Reader(NoteKind::RadialGradient));
            Some(Ink::Radial { stops: stops(&r.stops) })
        }
    }
}

/// The line of a path of `segments` segments.
pub(super) fn line(stroke: &mf::Stroke, segments: usize, map: &Map, notes: &mut Notes) -> Option<Line> {
    let first = match &stroke.paint {
        mf::Paint::Solid(c) => *c,
        mf::Paint::Linear(l) => {
            notes.add(Said::LineGradient);
            l.stops.first()?.1
        }
        mf::Paint::Radial(r) => {
            notes.add(Said::LineGradient);
            r.stops.first()?.1
        }
    };
    let cap = match stroke.cap {
        mf::Cap::Round => 0,
        mf::Cap::Butt => 1,
        mf::Cap::Square => 2,
    };
    // The cap decides the corners: a round cap rounds them, the others mitre them.
    let drawn = if stroke.cap == mf::Cap::Round { mf::Join::Round } else { mf::Join::Miter };
    if segments > 2 && stroke.join != drawn {
        notes.add(Said::Reader(NoteKind::LineJoin));
    }
    if !stroke.dashes.is_empty() {
        notes.add(Said::Reader(NoteKind::Dashes));
    }
    let width = stroke.width * map.lengths;
    let pattern = Line::nearest_pattern(&stroke.dashes, stroke.width);
    Some(Line { ink: Ink::Solid(colour(first)), width, widest: width, cap, pattern, corners: None })
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/engine/src/draw/group/convert_group/metafile/outline/tests.rs"]
mod tests;
