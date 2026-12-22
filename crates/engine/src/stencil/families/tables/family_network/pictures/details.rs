use super::super::kit::{Fr, rect, strokes};
use crate::stencil::family_general::figure::Pen;

/// A row of small square ports at the height `v` of the frame.
#[expect(clippy::cast_precision_loss, reason = "a picture's port row holds at most six ports, exact in f64")]
pub(super) fn port_row(p: &mut Pen, f: Fr, v: f64, ports: usize) {
    let n = ports.max(1);
    let pitch = 0.8 / n as f64;
    let mut segs = Vec::with_capacity(n);
    for k in 0..n {
        let u = 0.1 + pitch * k as f64;
        segs.push(rect(f, u, v, u + pitch * 0.6, v + 0.1).open());
    }
    for s in segs {
        p.path(s);
    }
}

/// A grid of small cells (ATM's) in the frame.
#[expect(clippy::cast_precision_loss, reason = "a picture's grid has at most five columns and three rows, exact in f64")]
pub(super) fn cells(p: &mut Pen, f: Fr, cols: usize, rows: usize) {
    let mut pairs = Vec::new();
    for c in 0..=cols {
        let u = c as f64 / cols as f64;
        pairs.push(((u, 0.0), (u, 1.0)));
    }
    for r in 0..=rows {
        let v = r as f64 / rows as f64;
        pairs.push(((0.0, v), (1.0, v)));
    }
    p.path(strokes(f, &pairs));
}

/// A building: a block with rows of windows and a door.
#[expect(clippy::cast_precision_loss, reason = "a building has at most four rows and three columns, exact in f64")]
pub(super) fn building(p: &mut Pen, f: Fr, rows: usize, cols: usize) {
    p.path(rect(f, 0.0, 0.0, 1.0, 1.0));
    let mut windows = Vec::new();
    for r in 0..rows {
        for c in 0..cols {
            let u = 0.12 + (0.76 / cols as f64) * c as f64;
            let v = 0.3 + (0.62 / rows as f64) * r as f64;
            windows.push(rect(f, u, v, u + 0.5 * 0.76 / cols as f64, v + 0.5 * 0.62 / rows as f64).open());
        }
    }
    for w in windows {
        p.path(w);
    }
    p.path(rect(f, 0.4, 0.0, 0.6, 0.2).open());
}
