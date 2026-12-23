//! Our own figures of the Maintenance Symbols masters, written from the words of each look (M18) and the
//! points it records (`facts.rs`): small signal marks on a line between their points.

use super::super::kit::{Cv, P};
use super::super::parts;

/// The line from point 0 to point 1 and its middle.
fn ends(c: &Cv) -> (P, P, P) {
    let (a, b) = (c.pt(0), c.pt(1));
    (a, b, ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0))
}

pub(in crate::stencil) fn signal_generator(c: &mut Cv) {
    let (a, b, m) = ends(c);
    let r = c.w.min(c.h) * 0.45;
    c.circle(m.0, m.1, r);
    c.line(&[a, (m.0 - r, a.1)]);
    c.line(&[(m.0 + r, b.1), b]);
    c.wave((m.0 - r * 0.6, m.1), (m.0 + r * 0.6, m.1), 1, r * 0.3);
}

pub(in crate::stencil) fn reference_signal(c: &mut Cv) {
    let (a, b, _) = ends(c);
    let r = c.h * 0.25;
    c.line(&[a, (b.0 - 2.0 * r, b.1)]);
    c.circle(b.0 - r, b.1, r);
}

pub(in crate::stencil) fn test_signal(c: &mut Cv) {
    let (a, b, _) = ends(c);
    let (w, h) = (c.w, c.h);
    let (lo, hi) = (a.1 - h * 0.2, a.1 + h * 0.2);
    c.line(&[a, (w * 0.3, a.1), (w * 0.3, hi), (w * 0.5, hi), (w * 0.5, lo), (w * 0.7, lo), (w * 0.7, a.1), b]);
    c.line(&[(w * 0.42, h * 0.9), (w * 0.58, h * 0.9)]);
    c.line(&[(w * 0.5, h * 0.9), (w * 0.5, h * 0.72)]);
}

pub(in crate::stencil) fn transmitter_pulse(c: &mut Cv) {
    let (a, b, m) = ends(c);
    let (w, h) = (c.w, c.h);
    c.line(&[a, (m.0 - w * 0.1, a.1), (m.0 - w * 0.1, h * 0.92), (m.0 + w * 0.1, h * 0.92), (m.0 + w * 0.1, b.1), b]);
}

pub(in crate::stencil) fn energize_relay_signal(c: &mut Cv) {
    let (a, b, m) = ends(c);
    let (w, h) = (c.w, c.h);
    c.line(&[a, (m.0 - w * 0.1, a.1)]);
    c.head((m.0 + w * 0.05, a.1), a, w * 0.15, h * 0.12);
    c.rect(m.0 + w * 0.05, a.1 - h * 0.2, w * 0.9, a.1 + h * 0.2);
    c.line(&[(w * 0.9, b.1), b]);
}

pub(in crate::stencil) fn signal_code(c: &mut Cv) {
    let (a, b, _) = ends(c);
    let (w, h) = (c.w, c.h);
    c.line(&[a, b]);
    c.line(&[(a.0, a.1), (a.0, h * 0.95)]);
    c.outline(&[(a.0, h * 0.95), (w * 0.85, h * 0.85), (a.0, h * 0.72)]);
}

pub(in crate::stencil) fn feedback(c: &mut Cv) {
    let (a, b, _) = ends(c);
    let (w, h) = (c.w, c.h);
    c.line(&[a, b]);
    c.arc((b.0, b.1), (w * 0.95, h * 0.8), (w * 0.4, h * 0.8));
    c.chevron((w * 0.25, h * 0.75), (w * 0.5, h * 0.82), w * 0.15, h * 0.08);
}

/// A small square on the line between the points, its leads; gives the square.
fn small_square(c: &mut Cv) -> (f64, f64, f64, f64) {
    let (a, b, m) = ends(c);
    let s = c.h * 0.4;
    let sq = (m.0 - s, m.1 - s, m.0 + s, m.1 + s);
    c.rect(sq.0, sq.1, sq.2, sq.3);
    c.line(&[a, (sq.0, a.1)]);
    c.line(&[(sq.2, b.1), b]);
    sq
}

pub(in crate::stencil) fn linear_element(c: &mut Cv) {
    let (x0, y0, x1, y1) = small_square(c);
    c.line(&[(x0 + (x1 - x0) * 0.2, y0 + (y1 - y0) * 0.2), (x1 - (x1 - x0) * 0.2, y1 - (y1 - y0) * 0.2)]);
}

pub(in crate::stencil) fn composite_circuit(c: &mut Cv) {
    let (x0, y0, x1, y1) = small_square(c);
    let (cx, cy, k) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0, (x1 - x0) * 0.2);
    c.line(&[(cx - k * 1.5, cy + k), (cx - k * 0.3, cy + k)]);
    c.wave((cx + k * 0.2, cy - k), (cx + k * 1.6, cy - k), 1, k * 0.4);
}

pub(in crate::stencil) fn amplifier(c: &mut Cv) {
    let (a, b, _) = ends(c);
    let (w, h) = (c.w, c.h);
    c.line(&[a, (w * 0.25, a.1)]);
    c.outline(&[(w * 0.25, h * 0.2), (w * 0.75, h * 0.5), (w * 0.25, h * 0.8)]);
    c.line(&[(w * 0.75, b.1), b]);
}

pub(in crate::stencil) fn switch(c: &mut Cv) {
    let f = c.between(0, 1);
    parts::make(c, &f);
}

pub(in crate::stencil) fn relay_contacts(c: &mut Cv) {
    let (a, b, d) = (c.pt(0), c.pt(1), c.pt(2));
    let (w, h) = (c.w, c.h);
    c.line(&[a, (w * 0.4, a.1)]);
    c.line(&[(w * 0.4, h * 0.25), (w * 0.4, h * 0.75)]);
    c.line(&[(w * 0.55, h * 0.25), (w * 0.55, h * 0.75)]);
    c.line(&[(w * 0.55, b.1), b]);
    c.line(&[(w * 0.55, d.1), d]);
}

pub(in crate::stencil) fn relay_coil(c: &mut Cv) {
    let (a, b, d) = (c.pt(0), c.pt(1), c.pt(2));
    let (w, h) = (c.w, c.h);
    c.rect(w * 0.3, h * 0.2, w * 0.7, h * 0.8);
    c.line(&[a, (w * 0.3, a.1)]);
    c.line(&[d, (w * 0.3, d.1)]);
    c.line(&[(w * 0.7, b.1), b]);
}
