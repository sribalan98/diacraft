//! Our own figures of the Transmission Paths (Classic) masters the current file lacks
//! (M18): the junction dot and the crossing.

use super::super::kit::Cv;

pub(in crate::stencil) fn junction(c: &mut Cv) {
    let p = c.pt(0);
    c.dot(p.0, p.1, 0.6);
}

pub(in crate::stencil) fn junction_crossing(c: &mut Cv) {
    let (a, b, d, e, m) = (c.pt(0), c.pt(1), c.pt(2), c.pt(3), c.pt(4));
    c.line(&[a, b]);
    c.line(&[e, d]);
    c.circle(m.0, m.1, c.w * 0.05);
}
