//! A pen over a unit square: coordinates run 0 to 1 from the top left.

use egui::{Align2, Color32, CornerRadius, Painter, Pos2, Rect, Shape, Stroke, StrokeKind, pos2};

use super::P;
use crate::window::theme;

/// A pen over a unit square: coordinates run 0 to 1 from the top left.
pub(super) struct Pen<'a> {
    pub(super) p: &'a Painter,
    pub(super) r: Rect,
    pub(super) ink: Color32,
    pub(super) acc: Color32,
    pub(super) fill: Color32,
    pub(super) on_acc: Color32,
    pub(super) w: f32,
}

impl Pen<'_> {
    pub(super) fn pt(&self, q: P) -> Pos2 {
        pos2(self.r.min.x + q.0 * self.r.width(), self.r.min.y + q.1 * self.r.height())
    }

    fn pts(&self, q: &[P]) -> Vec<Pos2> {
        q.iter().map(|q| self.pt(*q)).collect()
    }

    fn stroke(&self) -> Stroke {
        Stroke::new(self.w, self.ink)
    }

    fn acc_stroke(&self) -> Stroke {
        Stroke::new(self.w, self.acc)
    }

    pub(super) fn line(&self, a: P, b: P) {
        self.p.line_segment([self.pt(a), self.pt(b)], self.stroke());
    }

    pub(super) fn acc_line(&self, a: P, b: P) {
        self.p.line_segment([self.pt(a), self.pt(b)], self.acc_stroke());
    }

    pub(super) fn path(&self, q: &[P]) {
        self.p.add(Shape::line(self.pts(q), self.stroke()));
    }

    pub(super) fn acc_path(&self, q: &[P]) {
        self.p.add(Shape::line(self.pts(q), self.acc_stroke()));
    }

    pub(super) fn poly(&self, q: &[P], fill: Color32) {
        self.p.add(Shape::convex_polygon(self.pts(q), fill, self.stroke()));
    }

    pub(super) fn rect(&self, a: P, b: P, fill: Color32) {
        let rr = Rect::from_two_pos(self.pt(a), self.pt(b));
        self.p.rect(rr, CornerRadius::same(1), fill, self.stroke(), StrokeKind::Inside);
    }

    pub(super) fn acc_rect(&self, a: P, b: P) {
        let rr = Rect::from_two_pos(self.pt(a), self.pt(b));
        self.p.rect(rr, CornerRadius::same(1), self.acc, Stroke::NONE, StrokeKind::Inside);
    }

    pub(super) fn circle(&self, c: P, radius: f32, fill: Color32) {
        self.p.circle(self.pt(c), radius * self.r.width(), fill, self.stroke());
    }

    pub(super) fn acc_circle(&self, c: P, radius: f32) {
        self.p.circle_filled(self.pt(c), radius * self.r.width(), self.acc);
    }

    pub(super) fn text(&self, c: P, s: &str, size: f32, colour: Color32) {
        self.p.text(self.pt(c), Align2::CENTER_CENTER, s, theme::font(size * self.r.height()), colour);
    }

    /// Dashes along the outline of a rectangle.
    pub(super) fn dashed(&self, a: P, b: P) {
        let rr = Rect::from_two_pos(self.pt(a), self.pt(b));
        let corners = [rr.left_top(), rr.right_top(), rr.right_bottom(), rr.left_bottom(), rr.left_top()];
        self.p.extend(crate::edit::overlay::paint::clipped_dashes(self.p.clip_rect(), &corners, self.stroke(), 2.4, 1.8));
    }

    /// A dashed straight line.
    pub(super) fn dashed_line(&self, a: P, b: P) {
        self.p.extend(crate::edit::overlay::paint::clipped_dashes(self.p.clip_rect(), &[self.pt(a), self.pt(b)], self.stroke(), 2.4, 1.8));
    }

    pub(super) fn ellipse_pts(&self, c: P, rx: f32, ry: f32, from: f32, to: f32) -> Vec<P> {
        let steps = 20;
        (0..=steps)
            .map(|i| {
                let a = from + (to - from) * i as f32 / steps as f32;
                (c.0 + rx * a.cos(), c.1 + ry * a.sin())
            })
            .collect()
    }
}
