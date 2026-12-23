//! The expected stretched size and factors of a resized ornament.

use diacraft_engine::draw::Frame;

/// The size a resize leaves on a shape, and the factors of its width and height: with `LockAspect`, the factor the resize gives.
pub(super) fn stretched_size(size: (f64, f64), frame: &Frame, own: (f64, f64), aspect: bool, (sx, sy): (f64, f64)) -> ((f64, f64), f64, f64) {
    if aspect {
        let (ax, ay) = (size.0 / frame.width, size.1 / frame.height);
        let f = if (ay - 1.0).abs() < 1e-12 {
            ax
        } else if (ax - 1.0).abs() < 1e-12 {
            ay
        } else {
            (ax * ay).sqrt()
        };
        let size = (frame.width * f, frame.height * f);
        (size, size.0 / own.0, size.1 / own.1)
    } else {
        (size, sx, sy)
    }
}
