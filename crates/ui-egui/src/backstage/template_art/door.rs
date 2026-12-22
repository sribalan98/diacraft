//! A door: its hinge, how long its leaf is, the angle (in degrees, clockwise from the right) its quarter circle starts at, and the angle the open leaf lies at.

use egui::epaint::CubicBezierShape;
use egui::{Painter, vec2};

use super::{Frame, LINE, P};
use crate::window::theme::folio;

/// A door: its hinge, how long its leaf is, the angle (in degrees, clockwise from the right) its quarter circle starts at, and the angle the open leaf lies at.
#[derive(Clone, Copy)]
pub(super) struct Door {
    pub(super) hinge: P,
    pub(super) radius: f32,
    pub(super) start: f32,
    pub(super) leaf: f32,
}

impl Door {
    /// The point of the swing at `degrees`.
    fn at(&self, degrees: f32) -> P {
        let (sin, cos) = degrees.to_radians().sin_cos();
        (self.hinge.0 + cos * self.radius, self.hinge.1 + sin * self.radius)
    }

    /// The soft quarter disc the leaf sweeps.
    pub(super) fn sweep(&self, painter: &Painter, f: Frame) {
        const STEPS: u8 = 12;
        let mut points = vec![self.hinge];
        points.extend((0..=STEPS).map(|n| self.at(self.start + 90.0 * f32::from(n) / f32::from(STEPS))));
        f.polygon(painter, &points, folio::MIST);
    }

    /// The open leaf, and the quarter circle it swings through.
    pub(super) fn swing(&self, painter: &Painter, f: Frame) {
        /// How far the control points of a cubic stand along the tangents, as a share of the radius, for a quarter of a circle.
        const KAPPA: f32 = 0.552_284_8;
        f.path(painter, &[self.hinge, self.at(self.leaf)], f.ink(LINE));
        let (from, to) = (self.at(self.start), self.at(self.start + 90.0));
        let along = |degrees: f32, forward: f32| {
            let (sin, cos) = degrees.to_radians().sin_cos();
            vec2(-sin, cos) * (KAPPA * self.radius * forward)
        };
        let (a, d) = (f.at(from), f.at(to));
        let b = a + along(self.start, 1.0) * f.scale;
        let c = d + along(self.start + 90.0, -1.0) * f.scale;
        painter.add(CubicBezierShape { points: [a, b, c, d], closed: false, fill: Default::default(), stroke: f.ink(LINE).into() });
    }
}
