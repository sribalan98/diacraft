//! Our own figures of the Semiconductors and Electron Tubes (Classic) masters whose look its spec words otherwise than the current file's
//! (M18): the field-effect transistors drawn in their own boxes and the four electron tubes.

use super::super::kit::Cv;
use super::super::semiconductors::draw::{Arrow, fet};

pub(in crate::stencil) fn mosfet(c: &mut Cv) {
    let (sub, drain, gate, source) = (c.pt(0), c.pt(1), c.pt(3), c.pt(4));
    fet(c, gate, drain, source, sub, Arrow::Row("Channel", "N-Type", "P-Type"), "Type");
}

pub(in crate::stencil) fn igfet_n_type(c: &mut Cv) {
    let (gate, drain, source) = (c.pt(0), c.pt(2), c.pt(4));
    fet(c, gate, drain, source, source, Arrow::In, "SubType");
}

pub(in crate::stencil) fn igfet_p_type(c: &mut Cv) {
    let (gate, drain, source) = (c.pt(0), c.pt(2), c.pt(4));
    fet(c, gate, drain, source, source, Arrow::Out, "Type");
}

/// The tube's envelope, anode plate and heater: an upright oval filling the box, the plate near its top led to point 0, the heater loop at its bottom led to points 1 and 3.
fn tube(c: &mut Cv) {
    let (w, h) = (c.w, c.h);
    c.ellipse(w / 2.0, h / 2.0, w / 2.0, h / 2.0);
    let anode = c.pt(0);
    let y = h * 0.78;
    c.line(&[(w * 0.3, y), (w * 0.7, y)]);
    c.line(&[(anode.0, y), anode]);
    let (a, b) = (c.pt(1), c.pt(3));
    let top = h * 0.22;
    c.line(&[a, (a.0, top)]);
    c.arc((a.0, top), ((a.0 + b.0) / 2.0, top + (b.0 - a.0) / 2.0), (b.0, top));
    c.line(&[(b.0, top), b]);
}

/// A dashed grid across the tube at the height of point `at`, led in from the point.
fn grid(c: &mut Cv, at: usize) {
    let p = c.pt(at);
    let (w, h) = (c.w, c.h);
    let dy = (p.1 - h / 2.0) / (h / 2.0);
    let edge = w / 2.0 - (w / 2.0) * (1.0 - dy * dy).max(0.0).sqrt();
    c.line(&[p, (edge, p.1)]);
    let (x0, x1) = (w * 0.18, w * 0.82);
    let n = 4;
    for k in 0..n {
        let a = x0 + (x1 - x0) * (2.0 * f64::from(k)) / (2.0 * f64::from(n) - 1.0);
        let b = x0 + (x1 - x0) * (2.0 * f64::from(k) + 1.0) / (2.0 * f64::from(n) - 1.0);
        c.line(&[(a, p.1), (b, p.1)]);
    }
}

pub(in crate::stencil) fn tube_diode(c: &mut Cv) {
    tube(c);
}

pub(in crate::stencil) fn tube_triode(c: &mut Cv) {
    tube(c);
    grid(c, 4);
}

pub(in crate::stencil) fn tube_tetrode(c: &mut Cv) {
    tube(c);
    grid(c, 4);
    grid(c, 5);
}

pub(in crate::stencil) fn tube_pentode(c: &mut Cv) {
    tube(c);
    grid(c, 4);
    grid(c, 5);
    grid(c, 6);
}
