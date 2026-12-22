//! The plane of the shape, as a map of the page: a point of the page is carried to where the face is seen.

use kurbo::{BezPath, PathEl, Point};

use super::{FAR, flat_points};

/// The most points a path is flattened to when the projection carries it.
const MAX_WARPED_POINTS: usize = 150_000;

/// The plane of the shape, as a map of the page: a point of the page is carried to where the face is seen. It works in inches from the pin.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Homography {
    pub(super) pin: Point,
    /// Takes `(u, v, 1)` to `(x, y, w)`: the point is seen at `(x / w, y / w)` from the pin.
    pub(super) m: [[f64; 3]; 3],
    /// The smallest `w` that is divided by: a point nearer the eye than this is held at it.
    pub(super) smallest: f64,
}

impl Homography {
    /// Where the point `p` of the page is seen.
    pub(crate) fn apply(&self, p: Point) -> Point {
        let (u, v) = (p.x - self.pin.x, p.y - self.pin.y);
        let [a, b, c] = self.m;
        let w = (c[0] * u + c[1] * v + c[2]).max(self.smallest);
        Point::new(self.pin.x + (a[0] * u + a[1] * v + a[2]) / w, self.pin.y + (b[0] * u + b[1] * v + b[2]) / w)
    }

    /// The path `path` of the page, carried to where it is seen: flattened, and each point moved. `None` when the flattening would pass
    /// `MAX_WARPED_POINTS` points.
    pub(crate) fn warp(&self, path: &BezPath) -> Option<BezPath> {
        let bounds = path.control_box();
        if ![bounds.x0, bounds.y0, bounds.x1, bounds.y1].iter().all(|c| c.abs() <= FAR) {
            return None;
        }
        // The tolerance goes with the path's own size, and what it comes to is counted before anything is flattened.
        let tolerance = (bounds.width().hypot(bounds.height()) * 5.0e-4).max(1.0e-9);
        flat_points(path, tolerance, MAX_WARPED_POINTS)?;
        let mut out = BezPath::new();
        let mut points = 0usize;
        let mut over = false;
        kurbo::flatten(path.iter(), tolerance, |el| {
            if over {
                return;
            }
            points += 1;
            if points > MAX_WARPED_POINTS {
                over = true;
                return;
            }
            match el {
                PathEl::MoveTo(p) => out.move_to(self.apply(p)),
                PathEl::LineTo(p) => out.line_to(self.apply(p)),
                PathEl::ClosePath => out.close_path(),
                _ => {}
            }
        });
        (!over).then_some(out)
    }
}
