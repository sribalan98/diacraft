//! A page as a list of drawing steps, to be drawn later and on other threads.
//!
//! The walk of a page ([`crate::frames::frame`]) says what to draw to a [`Target`]. A [`Recorder`] is a target that only writes the steps down: a
//! [`Recording`] is the list, nested as the walk nested it (a clip, a blur or a transform holds the steps drawn inside it), each step with the box it can
//! reach in the target's pixels. Drawing a recording onto a target ([`replay`]) makes the very calls the walk would have made, in the same
//! order, so the pixels are the same ones; what it adds is that the steps can be read many times, and the ones that cannot reach a part of
//! the picture left out of that part's drawing (`replay_within`, which `par.rs` uses to draw the bands of a frame on separate threads).
//!
//! A writer that cannot say a blur or a layer as it is told one (the PDF writer) records what is drawn inside it, and then writes the steps,
//! making pictures of the blurs (`soft.rs`).

mod recording;

pub use recording::Recording;
pub(crate) use recording::{blur_layer_on, making_pixels};

use std::sync::Arc;

use kurbo::{Affine, BezPath, Rect, Stroke};
use vello_cpu::Pixmap;

use crate::frames::par::PIECES_PER_STEP;
use crate::painting::target::{Layer, Paint, Target};

/// Pixels past a shape's geometry that anti-aliasing can still colour. A step's box is widened by this much so that a step is never left
/// out of a part of the picture it touches.
const AA_SLOP_PX: f64 = 2.0;

/// The tile the rasteriser's filter layers are rounded out to, twice (the layer's box and its padding): see `Target::blur_layer_pixels`.
const BLUR_TILE_SLOP_PX: f64 = 8.0;

/// A step of the drawing: what a [`Target`] is told, with the same arguments.
pub enum Op {
    Fill {
        path: BezPath,
        paint: Paint,
        even_odd: bool,
    },
    FillWithPaintTransform {
        path: BezPath,
        paint: Paint,
        even_odd: bool,
        paint_transform: Affine,
    },
    Stroke {
        path: BezPath,
        stroke: Stroke,
        paint: Paint,
    },
    Image {
        image: Arc<Pixmap>,
        place: Affine,
        /// In greys ([`Target::gray_image`]).
        gray: bool,
    },
    /// What is drawn inside it is moved by `transform` ([`Target::push_transform`]).
    Transform {
        transform: Affine,
        inner: Vec<Node>,
    },
    /// What is drawn inside it is cut by `path`.
    Clip {
        path: BezPath,
        inner: Vec<Node>,
    },
    /// What is drawn inside it is blurred by `sigma` paper inches.
    Blur {
        sigma: f64,
        inner: Vec<Node>,
    },
    /// A masked layer ([`Target::push_mask`]): the steps of its mask and of its content, drawn on surfaces of their own.
    Masked {
        layer: Layer,
        mask: Vec<Node>,
        content: Vec<Node>,
    },
}

/// A step and the box it can reach, in the target's pixels (with the slop of anti-aliasing and, for a blur, its reach).
pub struct Node {
    pub bbox: Rect,
    pub op: Op,
}

/// A scope the walk has opened and not yet closed.
struct Open {
    kind: Kind,
    nodes: Vec<Node>,
    union: Option<Rect>,
}

enum Kind {
    /// A transform, with the view and the scale as they were before it.
    Transform {
        transform: Affine,
        before: (Affine, f64),
    },
    Clip(BezPath),
    Blur(f64),
    /// The mask of a masked layer.
    Mask(Layer),
    /// Its content, with the steps of the mask.
    Content(Layer, Vec<Node>),
}

/// A [`Target`] that writes the steps down. It answers the questions the walk asks (size, transform, the narrowest stroke, whether it
/// blurs) as a raster canvas of the same size does, so the walk makes the same choices.
pub struct Recorder {
    width: u16,
    height: u16,
    to_px: Affine,
    nodes: Vec<Node>,
    open: Vec<Open>,
    /// The largest scale from paper inches to pixels the view has, for the reach of strokes and blurs.
    scale: f64,
    /// How many steps have been recorded, nested ones counted: the shares of a parallel walk say it to the tally, which holds the recordings of all
    /// of them to a count (`Parallel::max_steps`), since a recording is memory the frame did not have to hold.
    count: usize,
    /// The pieces of the paths the steps hold: a step that draws a page of letters is one step and most of the memory, so `recorded` counts a step for every [`PIECES_PER_STEP`] of them.
    pieces: usize,
}

impl Recorder {
    pub fn new(width: u16, height: u16, to_px: Affine) -> Recorder {
        Recorder { width, height, to_px, nodes: Vec::new(), open: Vec::new(), scale: reach_scale(to_px), count: 0, pieces: 0 }
    }

    pub(crate) fn width(&self) -> u16 {
        self.width
    }

    pub(crate) fn height(&self) -> u16 {
        self.height
    }

    /// Puts steps written down elsewhere (by the share of a parallel walk) after what is recorded, inside the scope that is open.
    pub(crate) fn append(&mut self, nodes: Vec<Node>) {
        for node in nodes {
            self.put(node);
        }
    }

    /// The steps recorded so far (the open scopes are not in it): for a share, which opens none.
    pub(crate) fn into_nodes(mut self) -> Vec<Node> {
        self.rewind(0);
        self.nodes
    }

    /// Closes what is still open, and gives the recording.
    pub fn finish(mut self) -> Recording {
        // Closing the transforms puts the view back first.
        self.rewind(0);
        Recording { width: self.width, height: self.height, to_px: self.to_px, nodes: self.nodes }
    }

    fn put(&mut self, node: Node) {
        self.count = self.count.saturating_add(1);
        match self.open.last_mut() {
            Some(open) => {
                open.union = Some(open.union.map_or(node.bbox, |u| u.union(node.bbox)));
                open.nodes.push(node);
            }
            None => self.nodes.push(node),
        }
    }

    /// A copy of `path` for a step to hold, counted.
    fn hold(&mut self, path: &BezPath) -> BezPath {
        self.pieces = self.pieces.saturating_add(path.elements().len());
        path.clone()
    }

    /// The box of a path in paper inches, in pixels, with the slop of anti-aliasing and `extra` paper inches' worth of reach.
    fn bbox_of(&self, path: &BezPath, reach_paper: f64) -> Rect {
        let paper = path.control_box().inflate(reach_paper, reach_paper);
        self.to_px.transform_rect_bbox(paper).inflate(AA_SLOP_PX, AA_SLOP_PX)
    }

    fn put_image(&mut self, image: &Arc<Pixmap>, place: Affine, gray: bool) {
        let rect = Rect::new(0.0, 0.0, f64::from(image.width()), f64::from(image.height()));
        let paper = place.transform_rect_bbox(rect);
        let bbox = self.to_px.transform_rect_bbox(paper).inflate(AA_SLOP_PX, AA_SLOP_PX);
        self.put(Node { bbox, op: Op::Image { image: Arc::clone(image), place, gray } });
    }

    /// Closes the innermost scope into its parent.
    fn close(&mut self) {
        let Some(open) = self.open.pop() else { return };
        let (bbox, op) = match open.kind {
            Kind::Transform { transform, before } => {
                (self.to_px, self.scale) = before;
                // The boxes inside are in pixels already.
                (open.union.unwrap_or(Rect::ZERO), Op::Transform { transform, inner: open.nodes })
            }
            Kind::Clip(path) => {
                let clip_box = self.bbox_of(&path, 0.0);
                // Only what lies inside the clip shows, so the scope reaches no farther than the clip does.
                let bbox = open.union.map_or(Rect::ZERO, |u| u.intersect(clip_box));
                (bbox, Op::Clip { path, inner: open.nodes })
            }
            Kind::Blur(sigma) => {
                let reach = 3.0 * sigma.abs() * self.scale + BLUR_TILE_SLOP_PX;
                let bbox = open.union.map_or(Rect::ZERO, |u| u.inflate(reach, reach));
                (bbox, Op::Blur { sigma, inner: open.nodes })
            }
            // A masked layer cut short is dropped whole, as the canvas drops it: `pop_mask` closes one that is whole.
            Kind::Mask(_) | Kind::Content(..) => return,
        };
        // An empty scope draws nothing: it has no box to meet.
        let bbox = if bbox.x0.is_nan() { Rect::ZERO } else { bbox };
        self.put(Node { bbox, op });
    }
}

impl Target for Recorder {
    fn to_px(&self) -> Affine {
        self.to_px
    }

    fn size(&self) -> (f64, f64) {
        (f64::from(self.width), f64::from(self.height))
    }

    fn min_stroke(&self) -> f64 {
        crate::painting::canvas::MIN_STROKE_PX
    }

    fn mark(&self) -> usize {
        self.open.len()
    }

    fn recorded(&self) -> usize {
        self.count.max(self.pieces / PIECES_PER_STEP)
    }

    fn rewind(&mut self, mark: usize) {
        while self.open.len() > mark {
            self.close();
        }
    }

    fn fill(&mut self, path: &BezPath, paint: &Paint, even_odd: bool) {
        let bbox = self.bbox_of(path, 0.0);
        let path = self.hold(path);
        self.put(Node { bbox, op: Op::Fill { path, paint: paint.clone(), even_odd } });
    }

    fn fill_with_paint_transform(&mut self, path: &BezPath, paint: &Paint, even_odd: bool, paint_transform: Affine) {
        let bbox = self.bbox_of(path, 0.0);
        let path = self.hold(path);
        self.put(Node { bbox, op: Op::FillWithPaintTransform { path, paint: paint.clone(), even_odd, paint_transform } });
    }

    fn stroke(&mut self, path: &BezPath, stroke: &Stroke, paint: &Paint) {
        // A join can reach `miter_limit` half-widths from the path, a square cap a little over one.
        let reach = stroke.width.abs() * 0.5 * stroke.miter_limit.max(1.5);
        let bbox = self.bbox_of(path, if reach.is_finite() { reach } else { 0.0 });
        let path = self.hold(path);
        self.put(Node { bbox, op: Op::Stroke { path, stroke: stroke.clone(), paint: paint.clone() } });
    }

    fn blurred<F: FnOnce(&mut Self)>(&mut self, sigma: f64, draw: F) {
        let depth = self.open.len();
        self.push_blur(sigma);
        draw(self);
        // The scope this call opened, if what was drawn inside it left the others as it found them.
        if self.open.len() > depth {
            self.rewind(depth + 1);
            self.close();
        }
    }

    fn push_blur(&mut self, sigma: f64) {
        self.open.push(Open { kind: Kind::Blur(sigma), nodes: Vec::new(), union: None });
    }

    fn pop_blur(&mut self) {
        if matches!(self.open.last(), Some(Open { kind: Kind::Blur(_), .. })) {
            self.close();
        }
    }

    fn can_mask(&self) -> bool {
        true
    }

    fn push_mask(&mut self, layer: &Layer) {
        self.open.push(Open { kind: Kind::Mask(*layer), nodes: Vec::new(), union: None });
    }

    fn mask_content(&mut self) {
        match self.open.pop() {
            Some(Open { kind: Kind::Mask(layer), nodes, .. }) => {
                self.open.push(Open { kind: Kind::Content(layer, nodes), nodes: Vec::new(), union: None });
            }
            Some(other) => self.open.push(other),
            None => {}
        }
    }

    fn pop_mask(&mut self) {
        match self.open.pop() {
            Some(Open { kind: Kind::Content(layer, mask), nodes, .. }) => {
                // The layer is drawn within its area and nowhere else.
                let bbox = self.to_px.transform_rect_bbox(layer.area).inflate(AA_SLOP_PX, AA_SLOP_PX);
                self.put(Node { bbox, op: Op::Masked { layer, mask, content: nodes } });
            }
            Some(other) => self.open.push(other),
            None => {}
        }
    }

    fn push_transform(&mut self, transform: Affine) {
        let before = (self.to_px, self.scale);
        self.to_px *= transform;
        self.scale = reach_scale(self.to_px);
        self.open.push(Open { kind: Kind::Transform { transform, before }, nodes: Vec::new(), union: None });
    }

    fn pop_transform(&mut self) {
        if matches!(self.open.last(), Some(Open { kind: Kind::Transform { .. }, .. })) {
            self.close();
        }
    }

    fn push_clip(&mut self, path: &BezPath) {
        let path = self.hold(path);
        self.open.push(Open { kind: Kind::Clip(path), nodes: Vec::new(), union: None });
    }

    fn pop_clip(&mut self) {
        self.close();
    }

    fn image(&mut self, image: &Arc<Pixmap>, place: Affine) {
        self.put_image(image, place, false);
    }

    fn gray_image(&mut self, image: &Arc<Pixmap>, place: Affine) {
        self.put_image(image, place, true);
    }
}

/// The Frobenius norm of a view's scale: never less than the largest stretch the transform makes, so a reach counted with it is never short.
fn reach_scale(to_px: Affine) -> f64 {
    let [a, b, c, d, ..] = to_px.as_coeffs();
    let scale = (a * a + b * b + c * c + d * d).sqrt();
    if scale.is_finite() { scale } else { 0.0 }
}

/// Draws every step of `nodes` onto `target`, in order: the calls the walk made.
pub(crate) fn replay<T: Target>(nodes: &[Node], target: &mut T) {
    replay_within(nodes, None, target);
}

/// Draws the steps of `nodes` that can reach `within` (a box in the target's pixels; `None` is everywhere), in order. A step that cannot
/// reach it is left out with everything inside it; a clip is kept only if something inside reaches `within`; **a blur that reaches it is
/// drawn whole**, so that the layer is the one the whole frame makes.
pub(crate) fn replay_within<T: Target>(nodes: &[Node], within: Option<Rect>, target: &mut T) {
    for node in nodes {
        if let Some(w) = within
            && !touches(&node.bbox, &w)
        {
            continue;
        }
        match &node.op {
            Op::Fill { path, paint, even_odd } => target.fill(path, paint, *even_odd),
            Op::FillWithPaintTransform { path, paint, even_odd, paint_transform } => {
                target.fill_with_paint_transform(path, paint, *even_odd, *paint_transform);
            }
            Op::Stroke { path, stroke, paint } => target.stroke(path, stroke, paint),
            Op::Image { image, place, gray: false } => target.image(image, *place),
            Op::Image { image, place, gray: true } => target.gray_image(image, *place),
            Op::Transform { transform, inner } => {
                target.push_transform(*transform);
                replay_within(inner, within, target);
                target.pop_transform();
            }
            Op::Clip { path, inner } => {
                if within.is_some_and(|w| !inner.iter().any(|n| touches(&n.bbox, &w))) {
                    continue;
                }
                target.push_clip(path);
                replay_within(inner, within, target);
                target.pop_clip();
            }
            Op::Blur { sigma, inner } => {
                target.blurred(*sigma, |t| replay_within(inner, None, t));
            }
            // Whole, as a blur is: the layer is the one the whole frame makes.
            Op::Masked { layer, mask, content } => {
                target.push_mask(layer);
                replay_within(mask, None, target);
                target.mask_content();
                replay_within(content, None, target);
                target.pop_mask();
            }
        }
    }
}

/// Whether two boxes share a pixel row and column (a box with a side that is not a number touches nothing).
pub(crate) fn touches(a: &Rect, b: &Rect) -> bool {
    a.x1 >= b.x0 && a.x0 <= b.x1 && a.y1 >= b.y0 && a.y0 <= b.y1
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/render/src/frames/par/record/tests.rs"]
mod tests;
