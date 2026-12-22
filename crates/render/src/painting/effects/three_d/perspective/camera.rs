//! The eye and the turn: what projects a point of the solid.

use kurbo::{Affine, Point};

use super::{Homography, NEAR, Placement, Site, SolidLook};

/// The eye and the turn: what projects a point of the solid.
///
/// The eye is on the view axis through the shape's pin, in front of it, where the sphere about the pin that holds the shape's frame and
/// its depth fills the field of view: the sphere's radius over the sine of half the field. A point `(u, v, z)` inches from the pin, `z`
/// toward the viewer, is turned about the pin and seen at its turned `x` and `y` times `eye / (eye - z)`.
pub(super) struct Camera {
    /// The eye's distance in front of the pin, in inches.
    pub(super) eye: f64,
    pub(super) turn: [[f64; 3]; 3],
}

impl Camera {
    /// The camera of a turn whose frame goes `reach` inches from the pin, in a field of view of twice `half` radians; `Err` when the solid cannot be
    /// seen from it.
    pub(super) fn new(look: &SolidLook, half: f64, reach: f64) -> Result<Camera, String> {
        if !look.turn.iter().flatten().all(|v| v.is_finite()) {
            return Err("its turn is not one DiaCraft can build".to_owned());
        }
        // The deepest the solid goes from the plane it lies in, which the lift does not change: the field of view is the shape's own.
        let deepest = (look.front - look.lift).max(look.lift - look.back).max(0.0);
        let eye = reach.hypot(deepest) / half.sin();
        if !(eye.is_finite() && eye > 1.0e-9 && eye < 1.0e9) {
            return Err("its field of view is not one DiaCraft can build".to_owned());
        }
        let camera = Camera { eye, turn: look.turn };
        // Its front and back planes, out to the farthest the frame goes from the pin, are all in view.
        for z in [look.front, look.back] {
            if camera.highest(reach, z) >= (1.0 - NEAR) * eye {
                return Err("it comes too close to the eye".to_owned());
            }
        }
        Ok(camera)
    }

    /// The highest, toward the viewer, a point of the plane at height `z` within `reach` of the pin is after the turn.
    fn highest(&self, reach: f64, z: f64) -> f64 {
        reach * self.turn[2][0].hypot(self.turn[2][1]) + self.turn[2][2] * z
    }

    /// The point `(u, v, z)` turned about the pin: in view space, x right, y up, z toward the viewer.
    pub(super) fn view(&self, u: f64, v: f64, z: f64) -> [f64; 3] {
        let t = &self.turn;
        [t[0][0] * u + t[0][1] * v + t[0][2] * z, t[1][0] * u + t[1][1] * v + t[1][2] * z, t[2][0] * u + t[2][1] * v + t[2][2] * z]
    }

    /// Where a point of view space is seen from the pin; `None` when it is too near the eye.
    pub(super) fn seen(&self, p: [f64; 3]) -> Option<Point> {
        let gap = self.eye - p[2];
        if !(gap >= NEAR * self.eye && gap.is_finite()) {
            return None;
        }
        let scale = self.eye / gap;
        let seen = Point::new(p[0] * scale, p[1] * scale);
        (seen.x.is_finite() && seen.y.is_finite()).then_some(seen)
    }

    /// The map of the plane at height `z` about `pin`.
    pub(super) fn homography(&self, pin: Point, z: f64) -> Homography {
        let (e, t) = (self.eye, &self.turn);
        Homography {
            pin,
            m: [[e * t[0][0], e * t[0][1], e * t[0][2] * z], [e * t[1][0], e * t[1][1], e * t[1][2] * z], [-t[2][0], -t[2][1], e - t[2][2] * z]],
            smallest: 0.5 * NEAR * e,
        }
    }

    /// Where the front face goes: the homography, and the straight map that fits it best at the middle of the frame.
    pub(super) fn placement(&self, look: &SolidLook, site: &Site) -> Result<Placement, String> {
        let warp = self.homography(site.pin, look.front);
        let at = site.centre;
        let step = (site.reach * 1.0e-3).max(1.0e-6);
        // The slopes of the map at the middle, by a step either side.
        let slope = |dx: f64, dy: f64| {
            let (a, b) = (warp.apply(Point::new(at.x + dx, at.y + dy)), warp.apply(Point::new(at.x - dx, at.y - dy)));
            ((a.x - b.x) / (2.0 * step), (a.y - b.y) / (2.0 * step))
        };
        let (ax, ay) = slope(step, 0.0);
        let (cx, cy) = slope(0.0, step);
        let middle = warp.apply(at);
        let affine = Affine::new([ax, ay, cx, cy, middle.x - ax * at.x - cx * at.y, middle.y - ay * at.x - cy * at.y]);
        if !affine.as_coeffs().iter().all(|c| c.is_finite()) {
            return Err("its field of view is not one DiaCraft can build".to_owned());
        }
        let thick = look.front - look.back > 0.0;
        // The front face is seen when the eye is on its outer side.
        let faces_us = self.eye * self.turn[2][2] - look.front > 1.0e-9 * self.eye;
        let shown = affine.determinant().abs() > 1.0e-6 && (!thick || faces_us);
        Ok(Placement { affine, warp: Some(warp), shown })
    }
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/render/src/painting/effects/three_d/perspective/camera/tests.rs"]
mod tests;
