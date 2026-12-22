//! Our own figures of the Qualifying Symbols masters, written from the words of each look in (M18):
//! small marks drawn about the middle of the box, the same builders drawing the classic file's marks, two of which are lines.

use super::super::kit::{Cv, P, polar};
use super::super::parts;

/// The middle of the mark and its radius.
fn centre(c: &Cv) -> (P, f64) {
    let r = if c.ee.one_d() || c.h == 0.0 { c.w * 0.4 } else { c.w.min(c.h) * 0.4 };
    (c.mid(), r)
}

pub(in crate::stencil) fn positive_polarity(c: &mut Cv) {
    let (o, r) = centre(c);
    parts::plus(c, o, r * 0.8);
}

pub(in crate::stencil) fn negative_polarity(c: &mut Cv) {
    let (o, r) = centre(c);
    parts::minus(c, o, r * 0.8);
}

pub(in crate::stencil) fn neutral_symbol(c: &mut Cv) {
    let (o, r) = centre(c);
    let k = r * 0.45;
    c.circle(o.0, o.1 + k * 0.5, k);
    c.line(&[(o.0, o.1 - k * 0.5), (o.0, o.1 - r)]);
}

/// Short strokes across the middle line, `n` of them, and the line itself.
#[expect(clippy::cast_precision_loss, reason = "the qualifying symbol has three strokes, exact in f64")]
fn strokes(c: &mut Cv, n: usize, across_line: bool) {
    let (o, r) = centre(c);
    if across_line {
        c.line(&[(o.0 - r, o.1), (o.0 + r, o.1)]);
    }
    for k in 0..n {
        let x = o.0 - r * 0.6 + r * 1.2 * k as f64 / (n.max(2) - 1) as f64;
        c.line(&[(x - r * 0.15, o.1 - r * 0.5), (x + r * 0.15, o.1 + r * 0.5)]);
    }
}

pub(in crate::stencil) fn multiple_phase(c: &mut Cv) {
    strokes(c, 3, true);
}

pub(in crate::stencil) fn m_3_separate_windings(c: &mut Cv) {
    strokes(c, 3, false);
}

pub(in crate::stencil) fn m_2_phase_3_wire(c: &mut Cv) {
    let (o, r) = centre(c);
    c.line(&[(o.0 - r, o.1 + r * 0.6), (o.0 - r, o.1 - r * 0.6), (o.0 + r * 0.8, o.1 - r * 0.6)]);
}

pub(in crate::stencil) fn m_2_phase_4_wire(c: &mut Cv) {
    let (o, r) = centre(c);
    let gap = r * 0.2;
    for deg in [0.0, 90.0, 180.0, 270.0] {
        c.line(&[polar(o, gap, deg), polar(o, r, deg)]);
    }
}

pub(in crate::stencil) fn m_3_phase_v(c: &mut Cv) {
    let (o, r) = centre(c);
    c.line(&[(o.0 - r * 0.7, o.1 + r * 0.8), (o.0, o.1 - r * 0.8), (o.0 + r * 0.7, o.1 + r * 0.8)]);
}

pub(in crate::stencil) fn m_3_phase_t(c: &mut Cv) {
    let (o, r) = centre(c);
    c.line(&[(o.0 - r * 0.8, o.1 + r * 0.8), (o.0 + r * 0.8, o.1 + r * 0.8)]);
    c.line(&[(o.0, o.1 + r * 0.8), (o.0, o.1 - r * 0.8)]);
}

/// The corners of the equilateral triangle about the middle, its point up.
fn triangle(c: &Cv) -> [P; 3] {
    let (o, r) = centre(c);
    [polar(o, r, 90.0), polar(o, r, 210.0), polar(o, r, 330.0)]
}

pub(in crate::stencil) fn m_3_phase_delta_1(c: &mut Cv) {
    let t = triangle(c);
    c.outline(&t);
}

pub(in crate::stencil) fn m_3_phase_delta_2(c: &mut Cv) {
    let t = triangle(c);
    c.outline(&t);
    let (_, r) = centre(c);
    let corner = c.not_is("SubType", "Common point");
    c.hidden_when(&corner, |c| c.line(&[t[1], (t[1].0, t[1].1 - r * 0.5)]));
    let side = c.not_is("SubType", "Midpoint");
    let mid = ((t[1].0 + t[2].0) / 2.0, t[1].1);
    c.hidden_when(&side, |c| c.line(&[mid, (mid.0, mid.1 - r * 0.5)]));
}

pub(in crate::stencil) fn m_3_phase_delta_3(c: &mut Cv) {
    let t = triangle(c);
    c.line(&[t[1], t[0], t[2]]);
}

pub(in crate::stencil) fn m_3_phase_delta_4(c: &mut Cv) {
    let t = triangle(c);
    c.outline(&t);
    let (_, r) = centre(c);
    let mid = ((t[0].0 + t[2].0) / 2.0, (t[0].1 + t[2].1) / 2.0);
    c.line(&[mid, polar(mid, r * 0.45, 30.0)]);
}

/// A Y of three strokes from the middle, 120° apart, the first `start` degrees from the x axis; gives the middle and the radius.
fn y_shape(c: &mut Cv, start: f64) -> (P, f64) {
    let (o, r) = centre(c);
    for k in 0..3 {
        c.line(&[o, polar(o, r, start + 120.0 * f64::from(k))]);
    }
    (o, r)
}

pub(in crate::stencil) fn m_3_phase_star(c: &mut Cv) {
    let (o, r) = y_shape(c, 90.0);
    let grounded = c.not_is("SubType", "Grounded");
    c.hidden_when(&grounded, |c| {
        let low = (o.0, o.1 - r * 0.9);
        c.line(&[o, low]);
        c.line(&[(low.0 - r * 0.3, low.1), (low.0 + r * 0.3, low.1)]);
    });
    let neutral = c.not_is("SubType", "Neutral brought out");
    c.hidden_when(&neutral, |c| c.line(&[o, (o.0, o.1 - r)]));
}

pub(in crate::stencil) fn m_3_phase_4_wire(c: &mut Cv) {
    let (o, r) = y_shape(c, 90.0);
    c.line(&[o, (o.0, o.1 - r)]);
}

pub(in crate::stencil) fn m_3_phase_zigzag(c: &mut Cv) {
    let (o, r) = centre(c);
    for k in 0..3 {
        let a = 90.0 + 120.0 * f64::from(k);
        let bend = polar(o, r * 0.55, a);
        c.line(&[o, bend, polar(bend, r * 0.45, a - 60.0)]);
    }
}

pub(in crate::stencil) fn m_4_phase(c: &mut Cv) {
    let (o, r) = centre(c);
    for deg in [0.0, 90.0, 180.0, 270.0] {
        c.line(&[o, polar(o, r, deg)]);
    }
    let grounded = c.not_is("SubType", "Grounded");
    c.hidden_when(&grounded, |c| {
        let low = polar(o, r * 0.5, -45.0);
        c.line(&[o, low]);
        c.line(&[polar(low, r * 0.25, 45.0), polar(low, r * 0.25, 225.0)]);
    });
}

pub(in crate::stencil) fn m_6_phase_double_star(c: &mut Cv) {
    y_shape(c, 90.0);
    y_shape(c, 30.0);
}

pub(in crate::stencil) fn m_6_phase_double_delta(c: &mut Cv) {
    let (o, r) = centre(c);
    c.outline(&[polar(o, r, 90.0), polar(o, r, 210.0), polar(o, r, 330.0)]);
    c.outline(&[polar(o, r, 270.0), polar(o, r, 30.0), polar(o, r, 150.0)]);
}

pub(in crate::stencil) fn m_6_phase_hexagonal(c: &mut Cv) {
    let (o, r) = centre(c);
    c.polygon(o, r, 6, 0.0);
}

pub(in crate::stencil) fn m_6_phase_fork(c: &mut Cv) {
    let (o, r) = centre(c);
    for k in 0..3 {
        let a = 90.0 + 120.0 * f64::from(k);
        let end = polar(o, r * 0.6, a);
        c.line(&[o, end]);
        c.line(&[end, polar(end, r * 0.4, a + 30.0)]);
        c.line(&[end, polar(end, r * 0.4, a - 30.0)]);
    }
}

pub(in crate::stencil) fn radiation(c: &mut Cv) {
    let (o, r) = centre(c);
    let (a, b) = ((o.0 - r, o.1 - r * 0.6), (o.0 + r * 0.7, o.1 + r * 0.6));
    c.wave(a, b, 2, r * 0.15);
    c.chevron((b.0 + r * 0.2, b.1 + r * 0.14), a, r * 0.35, r * 0.18);
}

pub(in crate::stencil) fn special_connector(c: &mut Cv) {
    let (o, r) = centre(c);
    let k = r * 0.7;
    c.rect(o.0 - k, o.1 - k, o.0 + k, o.1 + k);
    c.line(&[(o.0 - k, o.1 - k), (o.0 + k, o.1 + k)]);
}

pub(in crate::stencil) fn coaxial_symbol(c: &mut Cv) {
    let (o, r) = centre(c);
    let k = r * 0.6;
    c.circle(o.0, o.1, k);
    c.line(&[(o.0 - r, o.1 - k), (o.0 + r, o.1 - k)]);
}

pub(in crate::stencil) fn electret(c: &mut Cv) {
    let (o, r) = centre(c);
    let g = r * 0.25;
    c.line(&[(o.0 - g, o.1 - r * 0.7), (o.0 - g, o.1 + r * 0.7)]);
    let k = r * 0.08;
    c.solid(&[(o.0 + g - k, o.1 - r * 0.7), (o.0 + g + k, o.1 - r * 0.7), (o.0 + g + k, o.1 + r * 0.7), (o.0 + g - k, o.1 + r * 0.7)]);
    parts::plus(c, (o.0 + r * 0.75, o.1 + r * 0.55), r * 0.18);
    parts::plus(c, (o.0 + r * 0.75, o.1 - r * 0.55), r * 0.18);
}
