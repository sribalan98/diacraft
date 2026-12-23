//! What a writer needs that has soft masks and pictures and no blur of its own (a PDF): the box recorded steps can ink, and their
//! blur as pixels.
//!
//! The writer records what is drawn inside a blur ([`crate::Recorder`]), asks where it can ink ([`ink_bounds`]), makes the part of that it
//! wants as pixels ([`blurred_pixels`], at its own density) and places them. The pixels are the ones the canvas would make: the same
//! rasteriser and the same Gaussian.

use std::f64::consts::SQRT_2;

use kurbo::{Affine, Cap, Join, Rect, Stroke};
use vello_cpu::Pixmap;

use crate::frames::par::record::{Node, Op, replay};
use crate::painting::canvas::Canvas;
use crate::painting::target::Target as _;

/// How far a stroke reaches from its path, in the units of its width: half of it, and more at a mitre (up to its limit) or a square cap.
fn reach_of(stroke: &Stroke) -> f64 {
    let mitre = if stroke.join == Join::Miter { stroke.miter_limit.max(1.0) } else { 1.0 };
    let cap = if stroke.start_cap == Cap::Square || stroke.end_cap == Cap::Square { SQRT_2 } else { 1.0 };
    stroke.width.abs() / 2.0 * mitre.max(cap)
}

/// The box of what `nodes` can ink, seen through `to_px` (paper inches to whatever units are wanted): the paths, strokes and pictures
/// themselves, a clip's no farther than the clip, a blur's with its three deviations, a layer's content within the layer. It has none of the
/// slop of anti-aliasing the boxes of the steps have. `None` when nothing is inked, or no part of it is a number.
pub fn ink_bounds(nodes: &[Node], to_px: Affine) -> Option<Rect> {
    let boxes = nodes.iter().filter_map(|node| match &node.op {
        Op::Fill { path, .. } | Op::FillWithPaintTransform { path, .. } => Some(to_px.transform_rect_bbox(path.control_box())),
        Op::Stroke { path, stroke, .. } => {
            let reach = reach_of(stroke);
            Some(to_px.transform_rect_bbox(path.control_box().inflate(reach, reach)))
        }
        Op::Image { image, place, .. } => {
            let pixels = Rect::new(0.0, 0.0, f64::from(image.width()), f64::from(image.height()));
            Some((to_px * *place).transform_rect_bbox(pixels))
        }
        Op::Transform { transform, inner } => ink_bounds(inner, to_px * *transform),
        Op::Clip { path, inner } => ink_bounds(inner, to_px).map(|r| r.intersect(to_px.transform_rect_bbox(path.control_box()))),
        Op::Blur { sigma, inner } => {
            let [a, b, c, d, ..] = to_px.as_coeffs();
            let reach = 3.0 * sigma.abs() * a.hypot(b).max(c.hypot(d));
            ink_bounds(inner, to_px).map(|r| r.inflate(reach, reach))
        }
        Op::Masked { layer, content, .. } => ink_bounds(content, to_px).map(|r| r.intersect(to_px.transform_rect_bbox(layer.area))),
    });
    boxes.filter(|r| r.x0.is_finite() && r.y0.is_finite() && r.x1.is_finite() && r.y1.is_finite()).reduce(|a, b| a.union(b))
}

/// `nodes` blurred by `sigma` paper inches and drawn as `width` by `height` pixels, seen through `to_px` (paper inches to those pixels):
/// premultiplied RGBA, y down. What lies past the pixels still blurs into them.
pub fn blurred_pixels(nodes: &[Node], sigma: f64, to_px: Affine, width: u16, height: u16) -> Pixmap {
    let mut canvas = Canvas::new(width, height, to_px);
    canvas.blurred(sigma, |c| replay(nodes, c));
    canvas.finish_rows(height)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/render/src/painting/effects/soft/tests.rs"]
mod tests;
