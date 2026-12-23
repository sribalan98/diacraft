//! The `Geometry` sections of a shape: a path in shares of its frame (so that it stretches with the frame), or the one row of an ellipse.

use std::sync::Arc;

use diacraft_doc::{Cell, Row, Section, Sheet};
use kurbo::{Affine, PathEl, Point, Shape as _, Vec2};

use super::{Builder, Pose, half, settled, turn};
use crate::read::scene::{Paint, ShapeItem};
use crate::read::values::PX_PER_IN;

/// The most `Geometry` sections the window's selection reads of one shape: a shape of more subpaths puts them in fewer sections.
const SECTIONS: usize = 8;

/// A subpath: its elements, the first a move, and whether it ends where it began.
struct Sub {
    elements: Vec<PathEl>,
    closed: bool,
}

/// One section being filled with rows.
struct Rows {
    section: Section,
    next: u32,
    width: f64,
    height: f64,
}

impl Rows {
    fn new(ix: usize, pose: Pose, fill: bool, line: bool) -> Rows {
        let mut section = Section::new("Geometry", Some(u32::try_from(ix).unwrap_or(u32::MAX)));
        for (name, off) in [("NoFill", !fill), ("NoLine", !line), ("NoShow", false), ("NoSnap", false)] {
            section.cells.put(name, Cell::number(if off { 1.0 } else { 0.0 }));
        }
        Rows { section, next: 1, width: pose.width, height: pose.height }
    }

    /// A point as shares of the frame; a frame of no extent that way has the share 0.
    fn share(&self, p: Point) -> (f64, f64) {
        let of = |v: f64, size: f64| if size > 0.0 { v / size } else { 0.0 };
        (of(p.x, self.width), of(p.y, self.height))
    }

    fn push(&mut self, kind: &str, points: &[(&str, &str, Point)]) {
        let mut cells = Vec::with_capacity(points.len() * 2);
        for (x, y, p) in points {
            let (sx, sy) = self.share(*p);
            cells.push((*x, Cell::number(sx)));
            cells.push((*y, Cell::number(sy)));
        }
        self.section.rows.push(Row::indexed(self.next, Some(kind), cells));
        self.next += 1;
    }

    fn element(&mut self, el: &PathEl) {
        match *el {
            PathEl::MoveTo(p) => self.push("RelMoveTo", &[("X", "Y", p)]),
            PathEl::LineTo(p) => self.push("RelLineTo", &[("X", "Y", p)]),
            PathEl::QuadTo(a, p) => self.push("RelQuadBezTo", &[("X", "Y", p), ("A", "B", a)]),
            PathEl::CurveTo(a, b, p) => self.push("RelCubBezTo", &[("X", "Y", p), ("A", "B", a), ("C", "D", b)]),
            PathEl::ClosePath => {}
        }
    }
}

fn end_of(el: &PathEl) -> Option<Point> {
    match el {
        PathEl::MoveTo(p) | PathEl::LineTo(p) | PathEl::QuadTo(_, p) | PathEl::CurveTo(_, _, p) => Some(*p),
        PathEl::ClosePath => None,
    }
}

/// The subpaths that draw something, a closed one ending at its start.
fn subpaths(elements: &[PathEl]) -> Vec<Sub> {
    let mut out: Vec<Sub> = Vec::new();
    for el in elements {
        match el {
            PathEl::MoveTo(_) => out.push(Sub { elements: vec![*el], closed: false }),
            PathEl::ClosePath => {
                if let Some(sub) = out.last_mut()
                    && let Some(PathEl::MoveTo(start)) = sub.elements.first().copied()
                {
                    if sub.elements.last().and_then(end_of).is_some_and(|end| (end - start).hypot() > 1.0e-12) {
                        sub.elements.push(PathEl::LineTo(start));
                    }
                    sub.closed = true;
                }
            }
            other => {
                if let Some(sub) = out.last_mut() {
                    sub.elements.push(*other);
                }
            }
        }
    }
    out.retain(|s| s.elements.len() > 1);
    for sub in &mut out {
        if let (Some(PathEl::MoveTo(start)), Some(end)) = (sub.elements.first().copied(), sub.elements.last().and_then(end_of)) {
            sub.closed |= (end - start).hypot() <= 1.0e-12;
        }
    }
    out
}

/// The sections of the subpaths. Up to [`SECTIONS`] of them, one section each. More are packed: a section that fills them all, each
/// closed and joined to the first by moves that cancel one another, and (when they are not all closed or there is only a line) a section
/// that strokes them as they are written.
fn sections(subs: &[Sub], pose: Pose, paint: &Paint) -> Vec<Section> {
    let (fill, line) = (paint.fill.is_some(), paint.line.is_some());
    if subs.len() <= SECTIONS {
        return subs
            .iter()
            .enumerate()
            .map(|(i, sub)| {
                let mut rows = Rows::new(i, pose, fill, line);
                sub.elements.iter().for_each(|el| rows.element(el));
                rows.section
            })
            .collect();
    }
    let mut out = Vec::new();
    let all_closed = subs.iter().all(|s| s.closed);
    if fill {
        let mut rows = Rows::new(0, pose, true, line && all_closed);
        let home = match subs.first().and_then(|s| s.elements.first()) {
            Some(PathEl::MoveTo(p)) => *p,
            _ => Point::ZERO,
        };
        for (i, sub) in subs.iter().enumerate() {
            // The fill joins a move with a straight edge, so each ring is gone to and come back from along the same edge.
            if i > 0 {
                rows.element(&PathEl::MoveTo(home));
            }
            sub.elements.iter().for_each(|el| rows.element(el));
            if !sub.closed
                && let Some(PathEl::MoveTo(start)) = sub.elements.first()
            {
                rows.element(&PathEl::LineTo(*start));
            }
        }
        out.push(rows.section);
    }
    if line && !(fill && all_closed) {
        let mut rows = Rows::new(out.len(), pose, false, true);
        subs.iter().flat_map(|s| s.elements.iter()).for_each(|el| rows.element(el));
        out.push(rows.section);
    }
    out
}

/// The frame and the sections of a path: the frame turned as the element's axes are, around the path's own box.
pub(super) fn path(builder: &mut Builder<'_>, sheet: &mut Sheet, item: &ShapeItem) -> Pose {
    let angle = turn(item.axes);
    let upright = Affine::rotate(-angle) * builder.to_page * item.path.clone();
    let b = upright.bounding_box();
    let (width, height) = (settled(b.width()), settled(b.height()));
    let pose = Pose { width, height, pin: Affine::rotate(angle) * b.center(), angle };
    let local = Affine::translate((-b.x0, -b.y0)) * upright;
    builder.frame(sheet, pose);
    for section in sections(&subpaths(local.elements()), pose, &item.paint) {
        sheet.sections.push(Arc::new(section));
    }
    pose
}

/// The semi-axes and the turn of the ellipse that is the image of the unit circle by the map with columns `u` and `v` (its singular
/// values and the turn of its first singular vector).
pub(super) fn axes_of(u: Vec2, v: Vec2) -> (f64, f64, f64) {
    let (p, q, r, s) = (u.x, v.x, u.y, v.y);
    let (e, f, g, h) = ((p + s) / 2.0, (p - s) / 2.0, (r + q) / 2.0, (r - q) / 2.0);
    let (big, small) = (e.hypot(h), f.hypot(g));
    let (first, second) = (big + small, (big - small).abs());
    // A circle has no direction of its own.
    if small <= 1.0e-9 * big {
        return (first, second, 0.0);
    }
    let turn = (g.atan2(f) + h.atan2(e)) / 2.0;
    let turn = half(turn);
    (first, second, if turn.abs() < 1.0e-9 { 0.0 } else { turn })
}

/// The frame and the one `Ellipse` row of a circle or an ellipse, whatever the transforms made of it. One whose own axes lie across and down the page is upright, however tall it is.
pub(super) fn ellipse(builder: &mut Builder<'_>, sheet: &mut Sheet, (centre, u, v): (Point, Vec2, Vec2), paint: &Paint) -> Pose {
    let flip = |w: Vec2| Vec2::new(w.x, -w.y) / PX_PER_IN;
    let upright = u.y == 0.0 && v.x == 0.0;
    let (r1, r2, angle) = if upright { (u.x.abs() / PX_PER_IN, v.y.abs() / PX_PER_IN, 0.0) } else { axes_of(flip(u), flip(v)) };
    let (width, height) = (2.0 * r1, 2.0 * r2);
    let pose = Pose { width, height, pin: builder.to_page * centre, angle };
    builder.frame(sheet, pose);
    let mut section = Rows::new(0, pose, paint.fill.is_some(), paint.line.is_some()).section;
    let m = &mut builder.cells;
    let cells = vec![
        ("X", m.formula("Width*0.5", width * 0.5)),
        ("Y", m.formula("Height*0.5", height * 0.5)),
        ("A", m.formula("Width", width)),
        ("B", m.formula("Height*0.5", height * 0.5)),
        ("C", m.formula("Width*0.5", width * 0.5)),
        ("D", m.formula("Height", height)),
    ];
    section.rows.push(Row::indexed(1, Some("Ellipse"), cells));
    sheet.sections.push(Arc::new(section));
    pose
}
