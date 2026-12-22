//! The drawing kit of the Network family: a picture is drawn in a [`Fr`], a part of the master's box given as shares of it, with filled bodies and stroked details, all
//! as shares of `Width` and `Height`, so that a resize stretches the picture with the box and a drop beyond the range of eight changes nothing of it.
//!
//! * [`glyph`] places one of DiaCraft's network glyphs (`network::glyphs`, the figures of the first batches that the specs name: "as DiaCraft's Router glyph") in a frame, keeping its
//!   own proportions.
//! * [`block`] is **the one shared 3-D effect** of the 3-D files (**NET-3D-1**): an isometric block whose front face holds the 2-D picture.

use crate::stencil::family_general::figure::{E, Path, Pen, Seg as FigSeg, h, w};
use crate::stencil::network::glyphs::Pane;
use crate::stencil::{OwnedPath, Seg};

/// The whole box.
pub(super) const WHOLE: Fr = Fr { x0: 0.0, y0: 0.0, x1: 1.0, y1: 1.0 };

/// The most `Geometry` sections a picture keeps: a tile reads a shape's first eight that are shown (`edit/scene.rs`).
const MOST_SECTIONS: usize = 8;

/// The depth of the shared 3-D block, as a share of the box.
const DEPTH: f64 = 0.16;

/// A part of the master's box, as shares of its width and height: left, bottom, right, top.
#[derive(Clone, Copy, Debug)]
pub(super) struct Fr {
    pub x0: f64,
    pub y0: f64,
    pub x1: f64,
    pub y1: f64,
}

/// A stroke from a place of a frame to another.
pub(super) type Stroke = ((f64, f64), (f64, f64));

impl Fr {
    pub(super) const fn new(x0: f64, y0: f64, x1: f64, y1: f64) -> Fr {
        Fr { x0, y0, x1, y1 }
    }

    /// The share of the box at the place (`u`, `v`) of the frame.
    pub(super) fn sx(&self, u: f64) -> f64 {
        tidy(self.x0 + u * (self.x1 - self.x0))
    }

    pub(super) fn sy(&self, v: f64) -> f64 {
        tidy(self.y0 + v * (self.y1 - self.y0))
    }

    /// The place (`u`, `v`) of the frame as coordinates of the box.
    pub(super) fn at(&self, (u, v): (f64, f64)) -> (E, E) {
        (w(self.sx(u)), h(self.sy(v)))
    }

    /// The part (`u0`, `v0`) to (`u1`, `v1`) of the frame.
    pub(super) fn sub(&self, u0: f64, v0: f64, u1: f64, v1: f64) -> Fr {
        Fr { x0: self.sx(u0), y0: self.sy(v0), x1: self.sx(u1), y1: self.sy(v1) }
    }
}

/// Six places keep a share a share: a cell's text is what its formula gives.
fn tidy(v: f64) -> f64 {
    (v * 1.0e6).round() / 1.0e6
}

/// A share of the box rounded up to three places, so that a formula holds a short number and the length it gives is never less than the one asked for.
pub(super) fn share(v: f64) -> f64 {
    (v * 1.0e3).ceil() / 1.0e3
}

/// A closed polygon of the frame's places, filled and stroked.
pub(super) fn poly(fr: Fr, points: &[(f64, f64)]) -> Path {
    Path::polygon(points.iter().map(|p| fr.at(*p)).collect())
}

/// A filled and stroked rectangle of the frame.
pub(super) fn rect(fr: Fr, u0: f64, v0: f64, u1: f64, v1: f64) -> Path {
    poly(fr, &[(u0, v0), (u1, v0), (u1, v1), (u0, v1)])
}

/// An open run of strokes through the frame's places.
pub(super) fn run(fr: Fr, points: &[(f64, f64)]) -> Path {
    let mut rest = points.iter();
    let Some(first) = rest.next() else { return Path { segs: Vec::new(), fill: false, stroke: true, hidden: None } };
    let (x, y) = fr.at(*first);
    let mut path = Path::from(x, y).open();
    for p in rest {
        let (x, y) = fr.at(*p);
        path = path.line(x, y);
    }
    path
}

/// Several separate strokes, each from its first place to its second, in one path.
pub(super) fn strokes(fr: Fr, pairs: &[Stroke]) -> Path {
    let mut segs = Vec::with_capacity(pairs.len() * 2);
    for (a, b) in pairs {
        let (ax, ay) = fr.at(*a);
        let (bx, by) = fr.at(*b);
        segs.extend([FigSeg::Move(ax, ay), FigSeg::Line(bx, by)]);
    }
    Path { segs, fill: false, stroke: true, hidden: None }
}

/// The ratio of the axes of an arc whose half axes are the shares `rx` and `ry` of the box: read from the box, so that a resize that is not in proportion leaves the arc on its ellipse.
fn axes(rx: f64, ry: f64) -> E {
    E::F(format!("(Width*{})/MAX(Height*{},0.000001)", crate::stencil::number_text(tidy(rx)), crate::stencil::number_text(tidy(ry))))
}

/// The ellipse about (`cu`, `cv`) of the frame with the half axes `ru` and `rv` of the frame's width and height, filled and stroked: two half arcs, so that it can share a section
/// with the other paths of its kind (an `Ellipse` row is a section's whole path).
pub(super) fn oval(fr: Fr, cu: f64, cv: f64, ru: f64, rv: f64) -> Path {
    let ratio = axes(ru * (fr.x1 - fr.x0), rv * (fr.y1 - fr.y0));
    let (x0, y0) = fr.at((cu + ru, cv));
    Path::from(x0.clone(), y0.clone()).arc(fr.at((cu - ru, cv)), fr.at((cu, cv + rv)), ratio.clone()).arc((x0, y0), fr.at((cu, cv - rv)), ratio)
}

/// An open arc from `from` through `via` to `to`, places of the frame.
pub(super) fn arc(fr: Fr, from: (f64, f64), via: (f64, f64), to: (f64, f64)) -> Path {
    let (fx, fy) = fr.at(from);
    Path::from(fx, fy).arc(fr.at(to), fr.at(via), E::N(1.0)).open()
}

/// A rectangle drawn as dashes only (four sides of short strokes): the outline of a thing that is not there (a virtual machine).
pub(super) fn dashed(fr: Fr, u0: f64, v0: f64, u1: f64, v1: f64) -> Path {
    let mut pairs = Vec::new();
    let steps = 6;
    for side in 0..4 {
        let (a, b) = match side {
            0 => ((u0, v0), (u1, v0)),
            1 => ((u1, v0), (u1, v1)),
            2 => ((u1, v1), (u0, v1)),
            _ => ((u0, v1), (u0, v0)),
        };
        for k in 0..steps {
            let t0 = f64::from(k) / f64::from(steps);
            let t1 = t0 + 0.5 / f64::from(steps);
            pairs.push(((a.0 + (b.0 - a.0) * t0, a.1 + (b.1 - a.1) * t0), (a.0 + (b.0 - a.0) * t1, a.1 + (b.1 - a.1) * t1)));
        }
    }
    strokes(fr, &pairs)
}

/// The value of a coordinate of a glyph, in inches of its pane.
fn inches(c: crate::stencil::Co, pane: Pane) -> f64 {
    c.value(pane.w, pane.h)
}

/// The paths of a picture in few sections: each filled path stays a section of its own (a filled section is one run), the strokes of one kind (line, the formula that hides them) share
/// one, and filled parts past the sections a tile reads are drawn as their outlines (ours). The renderer fills a shape's sections as one path and lines them as one, so
/// the strokes look the same in one section as in many.
pub(super) fn merged(paths: Vec<Path>) -> Vec<Path> {
    let (filled, open): (Vec<Path>, Vec<Path>) = paths.into_iter().partition(|p| p.fill);
    let mut strokes: Vec<Path> = Vec::with_capacity(4);
    let add = |path: Path, strokes: &mut Vec<Path>| match strokes.iter_mut().find(|q| q.stroke == path.stroke && q.hidden == path.hidden) {
        Some(kind) => kind.segs.extend(path.segs),
        None => strokes.push(path),
    };
    for path in open {
        add(path, &mut strokes);
    }
    // The filled parts a tile has room for, and the rest as outlines; a picture with no strokes yet keeps a section for them.
    let room = MOST_SECTIONS.saturating_sub(strokes.len().max(1));
    let mut kept: Vec<Path> = Vec::with_capacity(filled.len().min(room));
    for (n, path) in filled.into_iter().enumerate() {
        if n < room {
            kept.push(path);
        } else {
            add(Path { fill: false, stroke: true, hidden: None, ..path }, &mut strokes);
        }
    }
    kept.extend(strokes);
    kept
}

/// Places a glyph of `network::glyphs`, drawn for `pane`, in the frame `fr`, centred and keeping its proportions as the frame's box is at the master's size `size` (inches).
pub(super) fn glyph(p: &mut Pen, paths: Vec<OwnedPath>, pane: Pane, fr: Fr, size: (f64, f64)) {
    // The frame in inches, and the part of it the glyph takes at its own proportions.
    let (fw, fh) = ((fr.x1 - fr.x0) * size.0, (fr.y1 - fr.y0) * size.1);
    if fw <= 0.0 || fh <= 0.0 || pane.w <= 0.0 || pane.h <= 0.0 {
        return;
    }
    let k = (fw / pane.w).min(fh / pane.h);
    let (gw, gh) = (pane.w * k / fw, pane.h * k / fh);
    let inner = fr.sub((1.0 - gw) / 2.0, (1.0 - gh) / 2.0, (1.0 + gw) / 2.0, (1.0 + gh) / 2.0);
    let place = |x: crate::stencil::Co, y: crate::stencil::Co| inner.at((inches(x, pane) / pane.w, inches(y, pane) / pane.h));
    // The ratio of an arc of the pane's ellipse with the half axes `a` and `b` inches, read from the box it is placed in.
    let ratio_of = |a: f64, b: f64| {
        if a > 0.0 && b > 0.0 { axes(a / pane.w * (inner.x1 - inner.x0), b / pane.h * (inner.y1 - inner.y0)) } else { E::N(1.0) }
    };
    let in_pane = |(x, y): (crate::stencil::Co, crate::stencil::Co)| (inches(x, pane), inches(y, pane));
    for path in paths {
        let mut segs = Vec::with_capacity(path.segs.len());
        // Where the pen is, in the pane's inches: a quarter arc's half axes are measured from it.
        let mut pen = (0.0, 0.0);
        for seg in &path.segs {
            match *seg {
                Seg::Move(x, y) => {
                    pen = in_pane((x, y));
                    let (x, y) = place(x, y);
                    segs.push(FigSeg::Move(x, y));
                }
                Seg::Line(x, y) => {
                    pen = in_pane((x, y));
                    let (x, y) = place(x, y);
                    segs.push(FigSeg::Line(x, y));
                }
                // The quarter arcs are the rounded corners: their half axes are how far they go across and up.
                Seg::Arc { to, via } => {
                    let end = in_pane(to);
                    let ratio = ratio_of((end.0 - pen.0).abs(), (end.1 - pen.1).abs());
                    pen = end;
                    segs.push(FigSeg::Arc { to: place(to.0, to.1), via: place(via.0, via.1), ratio });
                }
                Seg::Half { to, via, rx, ry } => {
                    pen = in_pane(to);
                    let ratio = ratio_of(inches(rx, pane), inches(ry, pane));
                    segs.push(FigSeg::Arc { to: place(to.0, to.1), via: place(via.0, via.1), ratio });
                }
                Seg::RelativeCubic { end, .. } => {
                    let (x, y) = inner.at(end);
                    segs.push(FigSeg::Line(x, y));
                }
                Seg::Ellipse => {
                    let (cx, cy) = inner.at((0.5, 0.5));
                    segs.push(FigSeg::Ellipse {
                        centre: (cx, cy),
                        rx: w(tidy((inner.x1 - inner.x0) / 2.0)),
                        ry: h(tidy((inner.y1 - inner.y0) / 2.0)),
                    });
                }
            }
        }
        let lined = !matches!(path.no_line, crate::stencil::Flag::On);
        p.path(Path { segs, fill: path.fill, stroke: lined, hidden: None });
    }
}

/// **The shared 3-D effect** (NET-3D-1): an isometric block, its top and its right side drawn behind its front face, which is the frame it gives back for the 2-D picture.
pub(super) fn block(p: &mut Pen) -> Fr {
    let d = DEPTH;
    let front = Fr::new(0.0, 0.0, 1.0 - d, 1.0 - d);
    p.path(poly(WHOLE, &[(0.0, 1.0 - d), (d, 1.0), (1.0, 1.0), (1.0 - d, 1.0 - d)]));
    p.path(poly(WHOLE, &[(1.0 - d, 0.0), (1.0, d), (1.0, 1.0), (1.0 - d, 1.0 - d)]));
    // The front face is an outline: the picture's bodies fill on it, and a shape's fills are one path (even-odd), so a filled face would show them as holes.
    p.path(rect(front, 0.0, 0.0, 1.0, 1.0).open());
    front.sub(0.08, 0.08, 0.92, 0.92)
}
