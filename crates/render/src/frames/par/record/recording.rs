//! The steps of a frame, in drawing order, and the surface they were made for.

use kurbo::{Affine, Rect};

use super::{Node, Op};

/// The steps of a frame, in drawing order, and the surface they were made for.
pub struct Recording {
    pub width: u16,
    pub height: u16,
    pub to_px: Affine,
    pub nodes: Vec<Node>,
}

impl Recording {
    /// The farthest any blur in the recording reaches past what it blurs, in pixels (0 when it has none): the margin a part of the picture
    /// needs around it to see the same blur as the whole does.
    pub(crate) fn blur_reach(&self) -> f64 {
        fn reach(nodes: &[Node], most: &mut f64) {
            for node in nodes {
                match &node.op {
                    Op::Clip { inner, .. } | Op::Transform { inner, .. } => reach(inner, most),
                    Op::Blur { inner, .. } => {
                        if let Some(r) = reach_past(node.bbox, inner)
                            && r > *most
                        {
                            *most = r;
                        }
                        reach(inner, most);
                    }
                    _ => {}
                }
            }
        }
        let mut most = 0.0;
        reach(&self.nodes, &mut most);
        most
    }

    /// The boxes of the blurs in the recording, in pixels: each is the layer a blur makes (the box of what it blurs and its reach), before the
    /// layer is cut to a context.
    pub(crate) fn blur_boxes(&self) -> Vec<Rect> {
        fn collect(nodes: &[Node], out: &mut Vec<Rect>) {
            for node in nodes {
                match &node.op {
                    Op::Clip { inner, .. } | Op::Transform { inner, .. } => collect(inner, out),
                    Op::Blur { .. } => out.push(node.bbox),
                    _ => {}
                }
            }
        }
        let mut out = Vec::new();
        collect(&self.nodes, &mut out);
        out
    }

    /// The masked layers in the recording: the box each reaches, in pixels; the pixels it holds until the frame is drawn, which a band that
    /// meets it holds whole; and the most it holds beside those while it is made (`making_pixels`). A layer inside a blur or inside another
    /// layer is counted too, with the box of what holds it.
    pub(crate) fn masked_layers(&self) -> Vec<(Rect, u64, u64)> {
        fn collect(nodes: &[Node], to_px: Affine, size: (f64, f64), held: Option<Rect>, out: &mut Vec<(Rect, u64, u64)>) {
            for node in nodes {
                // What is drawn whole with a blur or a layer is drawn by every band that meets that one.
                let met = held.unwrap_or(node.bbox);
                match &node.op {
                    Op::Clip { inner, .. } => collect(inner, to_px, size, held, out),
                    Op::Transform { transform, inner } => collect(inner, to_px * *transform, size, held, out),
                    Op::Blur { inner, .. } => collect(inner, to_px, size, Some(met), out),
                    Op::Masked { layer, mask, content } => {
                        let at = layer.pixels(to_px, size);
                        let pixels = at.map_or(0, |p| p.count());
                        // The surface the canvas draws the layer on, in the frame's pixels: one pixel where nothing of the layer is seen.
                        let surface = at.map_or(Rect::new(0.0, 0.0, 1.0, 1.0), |p| {
                            let (x, y) = (f64::from(p.x), f64::from(p.y));
                            Rect::new(x, y, x + f64::from(p.width), y + f64::from(p.height))
                        });
                        let mut own = Vec::new();
                        blurs_on(mask, surface, &mut own);
                        blurs_on(content, surface, &mut own);
                        out.push((met, pixels, making_pixels(pixels, &own)));
                        collect(mask, to_px, size, Some(met), out);
                        collect(content, to_px, size, Some(met), out);
                    }
                    _ => {}
                }
            }
        }
        // The pixels of the blur layers of the blurs drawn on a surface (`surface`, in the frame's pixels), each by `blur_layer_on`. A blur inside
        // another is drawn on the outer one's layer, which reaches past the surface by the outer blur's reach; the blurs of a layer inside are
        // that layer's own.
        fn blurs_on(nodes: &[Node], surface: Rect, out: &mut Vec<u64>) {
            for node in nodes {
                match &node.op {
                    Op::Clip { inner, .. } | Op::Transform { inner, .. } => blurs_on(inner, surface, out),
                    Op::Blur { inner, .. } => {
                        let reach = reach_past(node.bbox, inner).unwrap_or(0.0).max(0.0);
                        out.push(blur_layer_on(surface, node.bbox, reach));
                        blurs_on(inner, surface.inflate(reach, reach), out);
                    }
                    _ => {}
                }
            }
        }
        let mut out = Vec::new();
        collect(&self.nodes, self.to_px, (f64::from(self.width), f64::from(self.height)), None, &mut out);
        out
    }
}

/// The pixels of the layer `vello_cpu` makes for a blur drawn on `surface`: `bbox`, what it blurs and the blur's `reach` past it, cut to the
/// surface and the reach past it on every side, where the blur's padding takes it. Everything is in the surface's pixels. The walk
/// (`effects.rs`) and the bands of a frame (`Recording::masked_layers`) count by it.
pub(crate) fn blur_layer_on(surface: Rect, bbox: Rect, reach: f64) -> u64 {
    let r = bbox.intersect(surface.inflate(reach, reach));
    // A box with a side that is not a number, or no area, holds no pixel (a float cast saturates, and a NaN is 0).
    (r.width().max(0.0) * r.height().max(0.0)) as u64
}

/// The pixels a masked layer of `mask` pixels holds while it is made, beside what is kept of it, as `vello_cpu` makes it: its mask, the layers of
/// its own blurs (`blur_layer_on`) and one scratch buffer as large as the largest of them. A layer with no blur of its own is counted as holding
/// two buffers of its size. The walk (`effects.rs`) and the bands of a frame (`Recording::masked_layers`) count by it.
pub(crate) fn making_pixels(mask: u64, blurs: &[u64]) -> u64 {
    let scratch = blurs.iter().copied().max().unwrap_or(0);
    let blurred = blurs.iter().fold(scratch, |sum, p| sum.saturating_add(*p));
    mask.saturating_add(blurred.max(mask))
}

fn union_of(nodes: &[Node]) -> Option<Rect> {
    nodes.iter().map(|n| n.bbox).reduce(|a, b| a.union(b))
}

/// How far a blur whose box is `bbox` reaches past what it blurs (`inner`), in pixels: the box is the inner union plus the reach on every side,
/// so the reach is what the box has over the union. `None` when it blurs nothing or the reach is not a number.
fn reach_past(bbox: Rect, inner: &[Node]) -> Option<f64> {
    let u = union_of(inner)?;
    let r = (u.x0 - bbox.x0).max(u.y0 - bbox.y0).max(bbox.x1 - u.x1).max(bbox.y1 - u.y1);
    r.is_finite().then_some(r)
}
