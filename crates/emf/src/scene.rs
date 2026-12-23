//! What lies under a see-through fill: the scene the writer has drawn, in drawing order, so that a see-through fill is written as opaque pieces, each its colour mixed over what lies under it, and not as a clipped `EMR_ALPHABLEND`, which some programs drop.
//!
//! **Layers.** Each opaque fill, line and picture is kept with its area in twips, what it shows and the clips it was drawn under. A line's area, its outline,
//! is made only when a see-through fill first comes over it, so a picture with no see-through fill pays only for the copies. Text has no area to cut: it is
//! drawn again over a see-through fill, unless the opaque layers the walk drew after it cover it (*Text a cover hides*; [`Written::bands`]).
//!
//! **Cutting.** A see-through fill is cut from the top layer down: its part over a layer is one piece, and what is left goes on down, to be mixed over white at
//! the bottom (over a page, its paper). The pieces do not overlap, and together they are the fill. The booleans are the path library's (`craft-pathops`),
//! within the caps of [`crate::limits`]; past a cap, or when the library refuses, the fill is one piece, its colour over white.

mod budget;
mod clip_area;
mod layer;
mod text_layer;

use budget::Budget;
pub(crate) use budget::{PRECISION, path_limits};
pub(crate) use clip_area::ClipArea;
use layer::Layer;
use text_layer::TextLayer;

use std::sync::Arc;

use craft_geom::FillRule;
use craft_pathops::BoolOp;
use diacraft_color::Rgba;
use diacraft_render::{Gradient, GradientStop};
use kurbo::{BezPath, PathEl, Point, Rect, Shape as _, Stroke};

use crate::limits::{MAX_PIECES, MAX_REDRAWN_RUNS, MAX_SCENE_ELEMENTS};
use crate::num::over;
use crate::text::Written;

/// A piece of less area than this, in square twips (a 225th of a pixel), is left out: no program would show it.
const MIN_AREA: f64 = 1.0;

/// How finely a line's outline follows its curves, in twips.
const OUTLINE_TOLERANCE: f64 = 0.25;

/// What a layer shows.
#[derive(Clone, Debug)]
pub(crate) enum Under {
    /// An opaque colour.
    Solid(Rgba),
    /// An opaque gradient, and its own space to twips.
    Gradient(Arc<Gradient>, kurbo::Affine),
    /// A picture: there is no one colour to mix over.
    Picture,
}

/// A layer's shape as drawn, in twips.
enum Shape {
    /// A fill: its path and whether by odd crossings.
    Fill(BezPath, bool),
    /// A line: its path and its stroke (width and dashes in twips). Its area is the stroke's outline.
    Line(BezPath, Stroke),
}

/// The area a layer covers, once made.
enum Area {
    NotYet(Shape),
    Made(BezPath, FillRule),
    /// Nothing: its clips leave nothing of it, or its outline is empty.
    Nothing,
    /// Its making was refused (a cap or the path library): it is not empty, and asking again is refused too.
    Failed,
}

/// Why a fill is not cut: a cap, or a refusal of the path library. The fill is then its stopgap.
#[derive(Debug)]
pub(crate) struct NotCut;

/// A piece of a see-through fill: its path in twips (`None` is the whole fill, as it came), and what lies under it (`None` is nothing).
pub(crate) struct Piece {
    pub(crate) path: Option<BezPath>,
    pub(crate) under: Option<Under>,
}

/// The scene. See the module documentation.
#[derive(Default)]
pub(crate) struct Scene {
    layers: Vec<Layer>,
    /// The layers that are covers, by their index in `layers`, in drawing order.
    covers: Vec<usize>,
    texts: Vec<TextLayer>,
    /// The clips in force, in step with the file's: `None` for one that leaves nothing or was refused.
    clips: Vec<Option<Arc<ClipArea>>>,
    elements: usize,
    /// More was drawn than the scene keeps: later see-through fills are their stopgaps.
    lost: bool,
    /// While above 0 nothing drawn is kept: the bands of an opaque gradient, which is kept whole.
    paused: u32,
    /// While above 0 what is kept is a see-through fill's pieces, which are no covers.
    pieces: u32,
    budget: Budget,
    redrawn: u32,
}

impl Scene {
    pub(crate) fn push_clip(&mut self, clip: Option<ClipArea>) {
        self.clips.push(clip.map(Arc::new));
    }

    pub(crate) fn pop_clip(&mut self) {
        self.clips.pop();
    }

    pub(crate) fn pause(&mut self) {
        self.paused = self.paused.saturating_add(1);
    }

    pub(crate) fn resume(&mut self) {
        self.paused = self.paused.saturating_sub(1);
    }

    /// What is kept from now is a see-through fill's pieces: the text under it was drawn again over it and still shows, so they cover none.
    pub(crate) fn begin_pieces(&mut self) {
        self.pieces = self.pieces.saturating_add(1);
    }

    pub(crate) fn end_pieces(&mut self) {
        self.pieces = self.pieces.saturating_sub(1);
    }

    /// The clips in force, and their boxes' common part (`None` when it is empty: nothing drawn now can show).
    fn in_force(&self) -> (Vec<Arc<ClipArea>>, Option<Rect>) {
        let clips: Vec<Arc<ClipArea>> = self.clips.iter().flatten().cloned().collect();
        let mut window = Rect::new(f64::NEG_INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::INFINITY);
        for c in &clips {
            window = window.intersect(c.bbox);
            if !(window.width() > 0.0 && window.height() > 0.0) {
                return (clips, None);
            }
        }
        (clips, Some(window))
    }

    /// Whether what is drawn now is kept, and the room for `n` more elements: past [`MAX_SCENE_ELEMENTS`] the scene is lost.
    fn room(&mut self, n: usize) -> bool {
        if self.lost || self.paused > 0 {
            return false;
        }
        self.elements = self.elements.saturating_add(n);
        if self.elements > MAX_SCENE_ELEMENTS {
            self.lost = true;
            self.layers = Vec::new();
            self.covers = Vec::new();
            self.texts = Vec::new();
            return false;
        }
        true
    }

    fn keep(&mut self, area: Area, bbox: Rect, under: Under, n: usize) {
        if !finite(bbox) || !self.room(n) {
            return;
        }
        let (clips, window) = self.in_force();
        let Some(window) = window else {
            return;
        };
        let bbox = bbox.intersect(window);
        if bbox.width() > 0.0 && bbox.height() > 0.0 {
            // A picture may have see-through pixels, so it covers nothing.
            if self.pieces == 0 && !matches!(under, Under::Picture) {
                self.covers.push(self.layers.len());
            }
            self.layers.push(Layer { area, under, clips, bbox });
        }
    }

    /// An opaque fill drawn: `path` in twips.
    pub(crate) fn fill(&mut self, path: BezPath, even_odd: bool, under: Under) {
        let (bbox, n) = (path.bounding_box(), path.elements().len());
        self.keep(Area::NotYet(Shape::Fill(path, even_odd)), bbox, under, n);
    }

    /// An opaque line drawn: `path` and `stroke` in twips.
    pub(crate) fn line(&mut self, path: BezPath, stroke: Stroke, color: Rgba) {
        // The outline lies within half the width of the path, or a mitre's length past a corner.
        let reach = stroke.width * 0.5 * stroke.miter_limit.max(1.0) + 1.0;
        let bbox = path.bounding_box().inflate(reach, reach);
        let n = path.elements().len();
        self.keep(Area::NotYet(Shape::Line(path, stroke)), bbox, Under::Solid(color), n);
    }

    /// A run of text drawn, with its box in twips.
    pub(crate) fn text(&mut self, written: Written, bbox: Rect) {
        if !finite(bbox) || !self.room(written.units()) {
            return;
        }
        let (clips, window) = self.in_force();
        if window.is_some_and(|w| overlap(w, bbox)) {
            let bands = written.bands();
            let kept = self.covers.len();
            self.texts.push(TextLayer { written: Arc::new(written), bbox, clips, bands, first_cover: kept, tested: kept, hidden: false });
        }
    }

    /// The pieces of the see-through fill `f` (twips, by odd crossings when `even_odd`), top layer first and what lies over nothing last; or
    /// [`NotCut`], when a cap or the path library refuses, and the fill is its stopgap.
    pub(crate) fn cut(&mut self, f: &BezPath, even_odd: bool) -> Result<Vec<Piece>, NotCut> {
        if self.lost || self.budget.spent() {
            return Err(NotCut);
        }
        let mut rem_box = f.bounding_box();
        if !finite(rem_box) {
            return Err(NotCut);
        }
        let Scene { layers, budget, .. } = self;
        // What is left of the fill: `None` is the whole fill.
        let mut rem: Option<BezPath> = None;
        let mut out: Vec<Piece> = Vec::new();
        for layer in layers.iter_mut().rev() {
            if !budget.visit() {
                return Err(NotCut);
            }
            if !overlap(layer.bbox, rem_box) {
                continue;
            }
            let under = layer.under.clone();
            let Some((area, area_rule)) = layer.area(budget)? else {
                continue;
            };
            // A rectangle that holds all that is left takes it whole, with no boolean.
            if rectangle(area).is_some_and(|r| contains(r, rem_box)) {
                out.push(Piece { path: rem.take(), under: Some(under) });
                return Ok(out);
            }
            let (cur, cur_rule) = match &rem {
                None => (f, rule(even_odd)),
                Some(p) => (p, FillRule::NonZero),
            };
            let piece = budget.op(cur, cur_rule, area, area_rule, BoolOp::Intersect)?;
            if area_of(&piece) < MIN_AREA {
                continue;
            }
            let left = budget.op(cur, cur_rule, area, area_rule, BoolOp::Difference)?;
            out.push(Piece { path: Some(piece), under: Some(under) });
            if out.len() >= MAX_PIECES {
                return Err(NotCut);
            }
            if area_of(&left) < MIN_AREA {
                return Ok(out);
            }
            rem_box = left.bounding_box();
            rem = Some(left);
        }
        out.push(Piece { path: rem, under: None });
        Ok(out)
    }

    /// The runs of text drawn before now that may lie under `f` (twips), each drawn under clips all still in force and hidden by no cover; at
    /// most what the picture has left of [`MAX_REDRAWN_RUNS`], and none once the picture's looks ([`MAX_SCENE_VISITS`](crate::limits::MAX_SCENE_VISITS)) are spent. A cap
    /// spent while a run is tested for covers leaves it to be drawn again. A hidden run does not count as drawn again.
    pub(crate) fn texts_under(&mut self, f: &BezPath) -> Vec<Arc<Written>> {
        if self.lost || self.texts.is_empty() {
            return Vec::new();
        }
        let fbox = f.bounding_box();
        let Scene { layers, covers, texts, budget, clips, redrawn, .. } = self;
        let now: Vec<&Arc<ClipArea>> = clips.iter().flatten().collect();
        // First every run the fill meets, so that what the tests for covers spend takes none of them away.
        let mut met: Vec<&mut TextLayer> = Vec::new();
        for t in texts.iter_mut() {
            if *redrawn >= MAX_REDRAWN_RUNS || !budget.visit() {
                return Vec::new();
            }
            let kept = t.clips.len() <= now.len() && t.clips.iter().zip(&now).all(|(a, b)| Arc::ptr_eq(a, b));
            if !t.hidden && kept && overlap(t.bbox, fbox) {
                met.push(t);
            }
        }
        let mut out = Vec::new();
        for t in met {
            if t.covered(layers, covers, budget) {
                continue;
            }
            if *redrawn >= MAX_REDRAWN_RUNS {
                break;
            }
            out.push(Arc::clone(&t.written));
            *redrawn += 1;
        }
        out
    }
}

/// The tolerance a line's outline is made within, in twips: a quarter of a twip, or a ten-millionth of the line's extent on a line
/// far larger than any picture, so that the work stays bounded (a round join or cap is made of more pieces the larger it is against the
/// tolerance). The outline that is drawn and the one that is cut against it take the same. `None` for an extent that is not finite.
pub(crate) fn outline_tolerance(extent: f64) -> Option<f64> {
    extent.is_finite().then(|| OUTLINE_TOLERANCE.max(extent * 1.0e-7))
}

fn rule(even_odd: bool) -> FillRule {
    if even_odd { FillRule::EvenOdd } else { FillRule::NonZero }
}

/// The area a path the library made fills: its contours are simple and wind one way for an outside and the other for a hole.
fn area_of(p: &BezPath) -> f64 {
    let a = p.area().abs();
    if a.is_finite() { a } else { 0.0 }
}

fn overlap(a: Rect, b: Rect) -> bool {
    a.x0 < b.x1 && b.x0 < a.x1 && a.y0 < b.y1 && b.y0 < a.y1
}

fn finite(r: Rect) -> bool {
    r.x0.is_finite() && r.y0.is_finite() && r.x1.is_finite() && r.y1.is_finite()
}

/// The rectangle a path is, when it is one figure of four straight sides upright on the axes (a page's paper, a rectangle shape).
fn rectangle(p: &BezPath) -> Option<Rect> {
    let mut points: Vec<Point> = Vec::with_capacity(5);
    for (i, el) in p.elements().iter().enumerate() {
        match *el {
            PathEl::MoveTo(q) if i == 0 => points.push(q),
            PathEl::LineTo(q) if i > 0 => points.push(q),
            PathEl::ClosePath if i + 1 == p.elements().len() => {}
            _ => return None,
        }
        if points.len() > 5 {
            return None;
        }
    }
    if points.len() == 5 && points.first() == points.last() {
        points.pop();
    }
    let [a, b, c, d] = <[Point; 4]>::try_from(points).ok()?;
    let upright = |p: Point, q: Point| (p.x == q.x) != (p.y == q.y);
    if !(upright(a, b) && upright(b, c) && upright(c, d) && upright(d, a)) {
        return None;
    }
    let r = Rect::from_points(a, c);
    (r.width() > 0.0 && r.height() > 0.0 && Rect::from_points(b, d) == r).then_some(r)
}

fn contains(outer: Rect, inner: Rect) -> bool {
    outer.x0 <= inner.x0 && inner.x1 <= outer.x1 && outer.y0 <= inner.y0 && inner.y1 <= outer.y1
}

/// `g` (opaque) with `c` laid over each of its stops: what a see-through colour over an opaque gradient shows, exactly, since mixing is a
/// straight line in each channel.
pub(crate) fn over_gradient(c: Rgba, g: &Gradient) -> Gradient {
    Gradient { kind: g.kind, stops: g.stops.iter().map(|s| GradientStop { offset: s.offset, color: over(c, s.color) }).collect() }
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/emf/src/scene/tests.rs"]
mod tests;
