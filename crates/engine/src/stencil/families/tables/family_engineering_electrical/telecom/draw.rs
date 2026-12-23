//! Our own figures of the Telecom Switch and Peripheral Equipment masters, written from the words of each look
//! (M18) and the points it records (`facts.rs`).

use super::super::kit::{Cv, P};
use super::super::parts;

pub(in crate::stencil) fn frequency_band(c: &mut Cv) {
    let (w, h) = (c.w, c.h);
    c.line(&[(0.0, h * 0.1), (w, h * 0.1)]);
    let erect = c.not_is("SubType", "Frequency Band");
    c.hidden_when(&erect, |c| c.outline(&[(w * 0.1, h * 0.1), (w * 0.9, h * 0.1), (w * 0.9, h * 0.9), (w * 0.1, h * 0.4)]));
    let inverted = c.is("SubType", "Frequency Band");
    c.hidden_when(&inverted, |c| c.outline(&[(w * 0.1, h * 0.1), (w * 0.9, h * 0.1), (w * 0.9, h * 0.4), (w * 0.1, h * 0.9)]));
}

pub(in crate::stencil) fn frequency_spectrum_element(c: &mut Cv) {
    let (w, h) = (c.w, c.h);
    c.line(&[(0.0, h * 0.05), (w, h * 0.05)]);
    let carrier = c.not_is("SubType", "Carrier Frequency");
    c.hidden_when(&carrier, |c| c.line(&[(w / 2.0, h * 0.05), (w / 2.0, h * 0.9)]));
    let suppressed = c.is("SubType", "Carrier Frequency");
    c.hidden_when(&suppressed, |c| parts::dashed(c, (w / 2.0, h * 0.05), (w / 2.0, h * 0.9), 5));
}

pub(in crate::stencil) fn connecting_stage(c: &mut Cv) {
    let (w, h) = (c.w, c.h);
    let (x0, x1) = (w * 0.2, w * 0.8);
    c.rect(x0, 0.0, x1, h);
    let (a, b) = (c.pt(0), c.pt(1));
    c.line(&[a, (x0, a.1)]);
    c.line(&[(x1, b.1), b]);
    for k in [0.3, 0.5, 0.7] {
        c.line(&[(x0, h * k), (w * 0.45, h * k)]);
        c.line(&[(w * 0.55, h * k), (x1, h * k)]);
    }
    c.line(&[(w * 0.45, h * 0.15), (w * 0.45, h * 0.85)]);
    c.line(&[(w * 0.55, h * 0.15), (w * 0.55, h * 0.85)]);
}

/// A small mark at the begin of a line of no length, `r` millimetres across.
fn at_begin(c: &Cv) -> (P, f64) {
    ((0.0, c.h / 2.0), 0.8)
}

pub(in crate::stencil) fn marking_stage(c: &mut Cv) {
    let (o, r) = at_begin(c);
    c.line(&[(o.0 - r * 1.5, o.1), (o.0 + r * 1.5, o.1)]);
    c.circle(o.0, o.1, r * 0.6);
}

pub(in crate::stencil) fn switching_stage(c: &mut Cv) {
    let (o, r) = at_begin(c);
    c.line(&[(o.0 - r * 1.5, o.1), (o.0 + r * 1.5, o.1)]);
    c.line(&[(o.0 - r * 0.5, o.1 - r * 0.5), (o.0 + r * 0.5, o.1 + r * 0.5)]);
    c.line(&[(o.0 - r * 0.5, o.1 + r * 0.5), (o.0 + r * 0.5, o.1 - r * 0.5)]);
}

pub(in crate::stencil) fn switching_equipment_1(c: &mut Cv) {
    let (w, h) = (c.w, c.h);
    c.rect(0.0, 0.0, w, h);
    c.line(&[(0.0, 0.0), (w, h)]);
    c.line(&[(0.0, h), (w, 0.0)]);
}

pub(in crate::stencil) fn switching_equipment_2(c: &mut Cv) {
    let (w, h) = (c.w, c.h);
    c.rect(0.0, 0.0, w, h);
    for k in [0.25, 0.5, 0.75] {
        c.line(&[(0.0, h * k), (w, h * k)]);
    }
    c.line(&[(w / 2.0, 0.0), (w / 2.0, h)]);
}

pub(in crate::stencil) fn transducer_head(c: &mut Cv) {
    let (a, b) = (c.pt(0), c.pt(1));
    let (w, h) = (c.w, c.h);
    let o = (w / 2.0, h / 2.0);
    let r = h * 0.4;
    let at = |deg: f64| super::super::kit::polar(o, r, deg);
    c.arc(at(-60.0), at(90.0), at(240.0));
    c.line(&[a, (o.0 - r, a.1)]);
    c.line(&[(o.0 + r, b.1), b]);
}

pub(in crate::stencil) fn reproducing(c: &mut Cv) {
    let (w, h) = (c.w, c.h);
    c.arrow((w * 0.1, h / 2.0), (w * 0.9, h / 2.0));
}

pub(in crate::stencil) fn recording_reproducing(c: &mut Cv) {
    let (w, h) = (c.w, c.h);
    c.line(&[(w * 0.2, h / 2.0), (w * 0.8, h / 2.0)]);
    c.chevron((w * 0.9, h / 2.0), (w * 0.1, h / 2.0), w * 0.2, h * 0.4);
    c.chevron((w * 0.1, h / 2.0), (w * 0.9, h / 2.0), w * 0.2, h * 0.4);
}

pub(in crate::stencil) fn erasing(c: &mut Cv) {
    let (w, h) = (c.w, c.h);
    c.line(&[(w * 0.15, h * 0.15), (w * 0.85, h * 0.85)]);
    c.line(&[(w * 0.15, h * 0.85), (w * 0.85, h * 0.15)]);
}

pub(in crate::stencil) fn magnetic_type(c: &mut Cv) {
    let (w, h) = (c.w, c.h);
    c.line(&[(w * 0.2, h * 0.1), (w * 0.2, h * 0.6)]);
    c.arc((w * 0.2, h * 0.6), (w * 0.5, h * 0.95), (w * 0.8, h * 0.6));
    c.line(&[(w * 0.8, h * 0.6), (w * 0.8, h * 0.1)]);
}

pub(in crate::stencil) fn moving_coil_type(c: &mut Cv) {
    let (w, h) = (c.w, c.h);
    c.bumps((0.0, h * 0.2), (w * 0.6, h * 0.2), 3, 1.0);
    c.arrow((w * 0.65, h * 0.5), (w, h * 0.5));
}

pub(in crate::stencil) fn moving_iron_type(c: &mut Cv) {
    let (w, h) = (c.w, c.h);
    c.rect(0.0, h * 0.2, w * 0.5, h * 0.8);
    c.arrow((w * 0.55, h * 0.5), (w, h * 0.5));
}

pub(in crate::stencil) fn stereo_type(c: &mut Cv) {
    let (w, h) = (c.w, c.h);
    c.line(&[(w * 0.3, h * 0.1), (w * 0.3, h * 0.9)]);
    c.line(&[(w * 0.7, h * 0.1), (w * 0.7, h * 0.9)]);
}

pub(in crate::stencil) fn disc_type(c: &mut Cv) {
    let (o, r) = (c.mid(), c.w.min(c.h) * 0.45);
    c.circle(o.0, o.1, r);
    c.dot(o.0, o.1, r * 0.15);
}

pub(in crate::stencil) fn tape_film_type(c: &mut Cv) {
    let (w, h) = (c.w, c.h);
    let r = h * 0.4;
    c.circle(r, h / 2.0, r);
    c.circle(w - r, h / 2.0, r);
    c.line(&[(r, h / 2.0 - r), (w - r, h / 2.0 - r)]);
}

pub(in crate::stencil) fn drum_type(c: &mut Cv) {
    let (w, h) = (c.w, c.h);
    let rx = w * 0.18;
    c.ellipse(rx, h / 2.0, rx, h * 0.45);
    c.line(&[(rx, h * 0.95), (w - rx, h * 0.95)]);
    c.line(&[(rx, h * 0.05), (w - rx, h * 0.05)]);
    c.arc((w - rx, h * 0.95), (w, h / 2.0), (w - rx, h * 0.05));
}

pub(in crate::stencil) fn recorder_reproducer(c: &mut Cv) {
    let (w, h) = (c.w, c.h);
    c.rect(0.0, 0.0, w, h);
    c.circle(w * 0.35, h * 0.55, w * 0.2);
    c.dot(w * 0.35, h * 0.55, w * 0.04);
    c.arrow((w * 0.6, h * 0.25), (w * 0.9, h * 0.25));
}

pub(in crate::stencil) fn amplified_circuit(c: &mut Cv) {
    let (a, b) = (c.pt(0), c.pt(1));
    let (w, h) = (c.w, c.h);
    c.line(&[a, (w * 0.25, a.1)]);
    c.outline(&[(w * 0.25, h * 0.2), (w * 0.75, h * 0.5), (w * 0.25, h * 0.8)]);
    c.line(&[(w * 0.75, b.1), b]);
}

pub(in crate::stencil) fn pulse_modulation(c: &mut Cv) {
    let (w, h) = (c.w, c.h);
    let y = h * 0.2;
    let mut points = vec![(0.0, y)];
    for k in 0..3 {
        let x = w * (0.1 + 0.28 * f64::from(k));
        points.extend([(x, y), (x, h * 0.75), (x + w * 0.12, h * 0.75), (x + w * 0.12, y)]);
    }
    points.push((w, y));
    c.line(&points);
}

pub(in crate::stencil) fn changer(c: &mut Cv) {
    let (w, h) = (c.w, c.h);
    c.rect(0.0, 0.0, w, h);
    c.line(&[(0.0, 0.0), (w, h)]);
    let pt = c.ee.look.text_pt.clamp(4.0, 8.0);
    c.word("f", (w * 0.3, h * 0.7), (w * 0.4, h * 0.3), pt);
    c.word("nf", (w * 0.7, h * 0.3), (w * 0.4, h * 0.3), pt);
}

pub(in crate::stencil) fn filter(c: &mut Cv) {
    let (a, b) = (c.pt(0), c.pt(1));
    let (w, h) = (c.w, c.h);
    let (x0, x1) = (w * 0.15, w * 0.85);
    c.rect(x0, h * 0.15, x1, h * 0.85);
    c.line(&[a, (x0, a.1)]);
    c.line(&[(x1, b.1), b]);
    for k in [0.3, 0.5, 0.7] {
        c.wave((w * 0.3, h * k), (w * 0.7, h * k), 1, h * 0.05);
    }
    c.line(&[(w * 0.45, h * 0.6), (w * 0.55, h * 0.8)]);
}

pub(in crate::stencil) fn networks(c: &mut Cv) {
    let (a, b) = (c.pt(0), c.pt(1));
    let (w, h) = (c.w, c.h);
    let (x0, x1) = (w * 0.15, w * 0.85);
    c.rect(x0, h * 0.15, x1, h * 0.85);
    c.line(&[a, (x0, a.1)]);
    c.line(&[(x1, b.1), b]);
    c.line(&[(w * 0.25, h * 0.3), (w * 0.75, h * 0.7)]);
}

pub(in crate::stencil) fn terminating_sets(c: &mut Cv) {
    let (w, h) = (c.w, c.h);
    c.rect(0.0, 0.0, w, h);
    for k in 0..4 {
        let p = c.pt(k);
        c.line(&[p, (p.0.clamp(0.0, w), p.1.clamp(0.0, h))]);
    }
    c.line(&[(w * 0.2, h * 0.5), (w * 0.8, h * 0.5)]);
    c.line(&[(w * 0.5, h * 0.2), (w * 0.5, h * 0.8)]);
    c.circle(w * 0.5, h * 0.5, w * 0.12);
}

pub(in crate::stencil) fn modulator(c: &mut Cv) {
    let (w, h) = (c.w, c.h);
    c.rect(0.0, 0.0, w, h);
    c.wave((w * 0.1, h * 0.6), (w * 0.5, h * 0.6), 1, h * 0.15);
    c.line(&[(w * 0.6, h * 0.2), (w * 0.6, h * 0.8)]);
    c.line(&[(w * 0.6, h * 0.5), (w * 0.9, h * 0.5)]);
}

pub(in crate::stencil) fn concentrating(c: &mut Cv) {
    let (a, b) = (c.pt(1), c.pt(0));
    let (w, h) = (c.w, c.h);
    c.outline(&[(w * 0.15, 0.0), (w * 0.85, h * 0.3), (w * 0.85, h * 0.7), (w * 0.15, h)]);
    c.line(&[a, (w * 0.15, a.1)]);
    c.line(&[(w * 0.85, b.1), b]);
}

pub(in crate::stencil) fn guided_light_transmitter(c: &mut Cv) {
    let (w, h) = (c.w, c.h);
    let (a, b, d) = (c.pt(0), c.pt(1), c.pt(2));
    c.rect(0.0, 0.0, w, h);
    c.line(&[a, (0.0, a.1)]);
    c.line(&[(w, b.1), b]);
    c.line(&[(w, d.1), d]);
    parts::light(c, (w * 0.2, h * 0.35), (w * 0.55, h * 0.65), h * 0.2);
    c.line(&[(w * 0.6, h * 0.5), (w, h * 0.5)]);
}
