//! The sheet fitted into an area of the window.

use egui::{Color32, CornerRadius, Painter, Pos2, Rect, Shape, Stroke, StrokeKind, Vec2, vec2};

use super::{LINE, P};
use crate::window::theme::folio;

/// The size of the sheet the frame is designed on.
const SHEET: Vec2 = vec2(400.0, 300.0);

/// The sheet fitted into an area of the window.
#[derive(Clone, Copy, Debug)]
pub(super) struct Frame {
    origin: Pos2,
    pub(super) scale: f32,
    /// A pixel of the screen, in points.
    pixel: f32,
}

/// A rectangle of the sheet, as the x and y of its top left corner and then of its bottom right.
type R = (f32, f32, f32, f32);

impl Frame {
    /// The largest sheet of the frame's proportion that fits in `area`, centred in it; none when the area has no room or no finite size.
    pub(super) fn fit(area: Rect, pixels_per_point: f32) -> Option<Frame> {
        let scale = (area.width() / SHEET.x).min(area.height() / SHEET.y);
        let pixel = if pixels_per_point > 0.0 { 1.0 / pixels_per_point } else { 0.0 };
        (area.is_finite() && scale > 0.0).then(|| Frame { origin: area.center() - SHEET * scale / 2.0, scale, pixel })
    }

    pub(super) fn at(self, (x, y): P) -> Pos2 {
        self.origin + vec2(x, y) * self.scale
    }

    pub(super) fn rect(self, (x0, y0, x1, y1): R) -> Rect {
        Rect::from_min_max(self.at((x0, y0)), self.at((x1, y1)))
    }

    /// A rounded corner of `radius` on the sheet.
    pub(super) fn corner(self, radius: f32) -> CornerRadius {
        CornerRadius::same((radius * self.scale).round().clamp(0.0, 255.0) as u8)
    }

    /// A stroke `width` wide on the sheet, in `colour`, and never thinner than a pixel: a thinner line fades to grey and loses the design's ink.
    pub(super) fn stroke(self, width: f32, colour: Color32) -> Stroke {
        Stroke::new((width * self.scale).max(self.pixel), colour)
    }

    /// The ink's stroke, `width` wide on the sheet.
    pub(super) fn ink(self, width: f32) -> Stroke {
        self.stroke(width, folio::INK)
    }

    /// A line through `points`, square where it turns.
    pub(super) fn path(self, painter: &Painter, points: &[P], stroke: Stroke) {
        painter.add(Shape::line(points.iter().map(|p| self.at(*p)).collect(), stroke));
    }

    /// A box with an ink outline `width` wide and nothing inside, its corners rounded by `radius`: what is under it shows.
    pub(super) fn outline(self, painter: &Painter, rect: R, radius: f32, width: f32) {
        painter.rect_stroke(self.rect(rect), self.corner(radius), self.ink(width), StrokeKind::Middle);
    }

    /// A filled box with an outline, its corners rounded by `radius`.
    pub(super) fn node(self, painter: &Painter, rect: R, radius: f32, fill: Color32) {
        painter.rect(self.rect(rect), self.corner(radius), fill, self.ink(LINE), StrokeKind::Middle);
    }

    /// A filled circle with an outline.
    pub(super) fn disc(self, painter: &Painter, centre: P, radius: f32, fill: Color32) {
        painter.circle(self.at(centre), radius * self.scale, fill, self.ink(LINE));
    }

    /// A filled polygon with no outline, its points clockwise on the screen.
    pub(super) fn polygon(self, painter: &Painter, points: &[P], fill: Color32) {
        painter.add(Shape::convex_polygon(points.iter().map(|p| self.at(*p)).collect(), fill, Stroke::NONE));
    }

    /// A connector through `points` with an arrowhead at its last point, pointing as its last stretch does.
    pub(super) fn arrow(self, painter: &Painter, points: &[P]) {
        const LENGTH: f32 = 9.0;
        const HALF_WIDTH: f32 = 4.75;
        let [.., before, tip] = points else { return };
        let (before, tip) = (vec2(before.0, before.1), vec2(tip.0, tip.1));
        let along = (tip - before).normalized();
        let base = tip - along * LENGTH;
        let side = along.rot90() * HALF_WIDTH;
        // The line stops at the head's base, so that its square end does not show past the point.
        let mut line: Vec<P> = points[..points.len() - 1].to_vec();
        line.push((base.x, base.y));
        self.path(painter, &line, self.ink(LINE));
        let pair = |v: Vec2| (v.x, v.y);
        self.polygon(painter, &[pair(tip), pair(base - side), pair(base + side)], folio::INK);
    }
}
