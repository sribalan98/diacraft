//! A pattern master built: its page, how big a unit of it is on paper, and its shapes.

use kurbo::{Affine, BezPath, PathEl, Point, Rect, Vec2};

use super::{Along, Part, Polyline, Tiling, Why};
use crate::frames::limits::{MAX_PATTERN_COPIES, MAX_PATTERN_PIECES};

/// The most points a line's path is flattened to for laying copies along it: past it the line is solid.
const MAX_LINE_POINTS: usize = 100_000;

/// A pattern master built: its page, how big a unit of it is on paper, and its shapes.
#[derive(Clone, Debug)]
pub(crate) struct Tile {
    /// The master's page in its own drawing units.
    pub width: f64,
    pub height: f64,
    /// Paper inches to a drawing unit of the master (its page's `PageScale` over `DrawingScale`).
    pub own_scale: f64,
    pub parts: Vec<Part>,
    /// The box of every part, in the tile's frame.
    pub reach: Rect,
    /// The rows of geometry built.
    pub rows: usize,
}

impl Tile {
    /// The rows of geometry each copy draws: what the caps of copies count.
    pub(crate) fn rows_each(&self) -> usize {
        self.rows.max(1)
    }

    /// Paper inches to a unit of the tile: the master's own scale, or the page's for a pattern that scales with it.
    fn unit(&self, scaled: bool, page_scale: f64) -> f64 {
        if scaled { page_scale } else { self.own_scale }
    }

    /// The copies of the tile that cover `fill_box` (the fill's box in the shape's own frame, drawing units), each as the transform of the tile's frame to the shape's: repeated from the shape's
    /// origin, one centred, or one stretched. Only the copies that reach `view` (the part of the shape's frame the target shows) are made, at most [`MAX_PATTERN_COPIES`] and
    /// [`MAX_PATTERN_PIECES`] rows.
    pub(crate) fn fill_copies(
        &self,
        (tiling, scaled): (Tiling, bool),
        page_scale: f64,
        fill_box: Rect,
        view: Option<Rect>,
    ) -> Result<Vec<Affine>, Why> {
        let f = self.unit(scaled, page_scale) / page_scale;
        let (tw, th) = (self.width * f, self.height * f);
        if !(f.is_finite() && f > 0.0 && tw.is_finite() && th.is_finite() && tw > 0.0 && th > 0.0) {
            return Err(Why::Unusable);
        }
        match tiling {
            Tiling::Centre => {
                let c = fill_box.center();
                Ok(vec![Affine::translate((c.x - tw / 2.0, c.y - th / 2.0)) * Affine::scale(f)])
            }
            Tiling::Stretch => {
                if fill_box.width() <= 0.0 || fill_box.height() <= 0.0 {
                    return Ok(Vec::new());
                }
                Ok(vec![
                    Affine::translate((fill_box.x0, fill_box.y0))
                        * Affine::scale_non_uniform(fill_box.width() / self.width, fill_box.height() / self.height),
                ])
            }
            Tiling::Repeat => {
                let region = view.map_or(fill_box, |v| fill_box.intersect(v));
                if region.width() <= 0.0 || region.height() <= 0.0 {
                    return Ok(Vec::new());
                }
                let reach = Rect::new(self.reach.x0 * f, self.reach.y0 * f, self.reach.x1 * f, self.reach.y1 * f);
                // A copy at column i covers i * tw + reach: the columns whose drawing reaches the region.
                let span = |lo: f64, hi: f64, near: f64, far: f64, step: f64| ((lo - far) / step).floor()..((hi - near) / step).ceil();
                let (cols, rws) = (span(region.x0, region.x1, reach.x0, reach.x1, tw), span(region.y0, region.y1, reach.y0, reach.y1, th));
                let (nx, ny) = (cols.end - cols.start, rws.end - rws.start);
                let copies = nx * ny;
                if !(copies.is_finite() && cols.start.abs() < 1.0e9 && rws.start.abs() < 1.0e9) {
                    return Err(Why::Unusable);
                }
                if copies > MAX_PATTERN_COPIES as f64 || copies * self.rows_each() as f64 > MAX_PATTERN_PIECES as f64 {
                    return Err(Why::TooMany);
                }
                let (i0, j0) = (cols.start as i64, rws.start as i64);
                let (nx, ny) = (nx.max(0.0) as i64, ny.max(0.0) as i64);
                let mut out = Vec::with_capacity(usize::try_from(nx * ny).unwrap_or(0));
                for j in j0..j0 + ny {
                    for i in i0..i0 + nx {
                        out.push(Affine::translate((i as f64 * tw, j as f64 * th)) * Affine::scale(f));
                    }
                }
                Ok(out)
            }
        }
    }

    /// The copies of the tile along `path` (paper inches), each the transform of the tile's frame to paper and, for a copy cut at the end of its subpath, the rectangle of the tile's frame it is
    /// clipped to. `tolerance` is how true the path is followed, in paper inches.
    pub(crate) fn line_copies(
        &self,
        (along, scaled): (Along, bool),
        page_scale: f64,
        path: &BezPath,
        tolerance: f64,
    ) -> Result<Vec<(Affine, Option<Rect>)>, Why> {
        if along == Along::Annotated {
            return Err(Why::Annotated);
        }
        let k = self.unit(scaled, page_scale);
        let length = self.width * k;
        if !(k.is_finite() && k > 0.0 && length.is_finite() && length > 0.0) {
            return Err(Why::Unusable);
        }
        let lines = polylines(path, tolerance)?;
        // Counted before any copy is made: one that is cut at its outline's corners counts as its pieces.
        let mut total = 0.0;
        for line in &lines {
            let (count, _) = spacing(along, line.length(), length);
            total += if count <= 1.0 && line.closes() { (line.points.len() - 1) as f64 } else { count };
        }
        if !total.is_finite() || total > MAX_PATTERN_COPIES as f64 || total * self.rows_each() as f64 > MAX_PATTERN_PIECES as f64 {
            return Err(Why::TooMany);
        }
        let mut out = Vec::new();
        for line in &lines {
            let len = line.length();
            if len <= 0.0 {
                continue;
            }
            let (count, step) = spacing(along, len, length);
            // A copy that covers the whole of a closed outline has no chord: it is cut at the outline's corners and each piece is laid along its own edge.
            if count <= 1.0 && line.closes() {
                self.lay_along_edges(line, k, step, &mut out);
                continue;
            }
            for c in 0..count as usize {
                let s0 = c as f64 * step;
                let s1 = (s0 + step).min(len);
                out.extend(self.lay_on_chord(line, (s0, s1), k, step));
            }
        }
        if out.is_empty() {
            return Err(Why::NoLength);
        }
        Ok(out)
    }

    /// The copy from `s0` to `s1` along `line`, turned to the chord between them: a whole copy is stretched to its chord; the last of a tiled line, shorter than the master, keeps its
    /// length and is cut where the line ends. `None` for a stretch with no chord.
    fn lay_on_chord(&self, line: &Polyline, (s0, s1): (f64, f64), k: f64, step: f64) -> Option<(Affine, Option<Rect>)> {
        let p0 = line.at(s0);
        let chord = line.at(s1) - p0;
        let span = chord.hypot();
        if !(span.is_finite() && span > 1.0e-12) {
            return None;
        }
        let cut = s1 - s0 < step - 1.0e-9;
        let sx = if cut { k } else { span / self.width };
        let place = self.place(p0, chord / span, (sx, k));
        let clip = cut.then(|| {
            let margin = self.margin();
            Rect::new(self.reach.x0 - margin, self.reach.y0 - margin, span / k, self.reach.y1 + margin)
        });
        Some((place, clip))
    }

    /// The one copy that covers all of the closed `line`, a piece for each edge: each turned to its edge and clipped to the stretch of the tile that lies on it. `step` is the
    /// length of line the copy takes, which is at least the line's.
    fn lay_along_edges(&self, line: &Polyline, k: f64, step: f64, out: &mut Vec<(Affine, Option<Rect>)>) {
        let len = line.length();
        let cut = len < step - 1.0e-9;
        let sx = if cut { k } else { len / self.width };
        let margin = self.margin();
        for (ends, along) in line.points.windows(2).zip(line.at.windows(2)) {
            let (&[a, b], &[from, to]) = (ends, along) else { continue };
            let edge = to - from;
            if edge <= 1.0e-12 {
                continue;
            }
            let u = (b - a) / edge;
            // Tile inch `from / sx` lies on the edge's start. What the tile draws past its own two ends stays with the first and the last piece.
            let x0 = if from > 1.0e-12 { from / sx } else { self.reach.x0 - margin };
            let x1 = if to < len - 1.0e-9 || cut { to / sx } else { self.reach.x1 + margin };
            out.push((self.place(a - u * from, u, (sx, k)), Some(Rect::new(x0, self.reach.y0 - margin, x1, self.reach.y1 + margin))));
        }
    }

    /// The transform of the tile's frame to paper for a copy that starts at `start` and runs along the unit vector `u`, `sx` paper inches to a tile unit along it and `sy` across,
    /// the middle of the tile's height on the line.
    fn place(&self, start: Point, u: Vec2, (sx, sy): (f64, f64)) -> Affine {
        let n = Vec2::new(-u.y, u.x);
        let origin = start - n * (sy * self.height / 2.0);
        Affine::new([u.x * sx, u.y * sx, n.x * sy, n.y * sy, origin.x, origin.y])
    }

    /// Farther than a copy's drawing reaches past a side it is not cut at.
    fn margin(&self) -> f64 {
        self.height + self.width + self.reach.width() + self.reach.height()
    }
}

/// The copies a subpath of `len` takes of a tile `length` long, and how far apart they start: a stretched pattern fits a whole number of them, at least one.
fn spacing(along: Along, len: f64, length: f64) -> (f64, f64) {
    match along {
        Along::Stretched => {
            let n = (len / length).round().max(1.0);
            (n, len / n)
        }
        _ => ((len / length).ceil(), length),
    }
}

/// The subpaths of `path` as polylines true to `tolerance`, a closed one back to its start; at most [`MAX_LINE_POINTS`] points in all.
fn polylines(path: &BezPath, tolerance: f64) -> Result<Vec<Polyline>, Why> {
    let mut out: Vec<Polyline> = Vec::new();
    let mut points = 0usize;
    let mut over = false;
    kurbo::flatten(path.iter(), tolerance, |el| {
        if over {
            return;
        }
        points += 1;
        if points > MAX_LINE_POINTS {
            over = true;
            return;
        }
        match el {
            PathEl::MoveTo(p) => out.push(Polyline { points: vec![p], at: vec![0.0] }),
            PathEl::LineTo(p) => {
                if let Some(line) = out.last_mut() {
                    let last = line.points.last().copied().unwrap_or(p);
                    let d = line.at.last().copied().unwrap_or(0.0) + last.distance(p);
                    line.points.push(p);
                    line.at.push(d);
                }
            }
            PathEl::ClosePath => {
                if let Some(line) = out.last_mut()
                    && let (Some(first), Some(last)) = (line.points.first().copied(), line.points.last().copied())
                {
                    let d = line.at.last().copied().unwrap_or(0.0) + last.distance(first);
                    line.points.push(first);
                    line.at.push(d);
                }
            }
            // `flatten` gives lines only.
            PathEl::QuadTo(..) | PathEl::CurveTo(..) => {}
        }
    });
    if over {
        return Err(Why::TooMany);
    }
    if out.iter().any(|l| !l.length().is_finite()) {
        return Err(Why::Unusable);
    }
    Ok(out)
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/render/src/painting/fill/custom_pattern/tile/tests.rs"]
mod tests;
