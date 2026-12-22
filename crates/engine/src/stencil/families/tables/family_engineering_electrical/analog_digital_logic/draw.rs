//! Our own figures of the Analog and Digital Logic masters, written from the words of each look
//! (M18) and the points it records (`facts.rs`).
//!
//! * Our rule: a gate's, an amplifier's, a function generator's and a converter's pins follow their No. of Inputs and No. of Outputs rows: the pins in use
//!   are spaced evenly along their side, each with its lead, and the connection points of the pins not in use stand on the first one, as the reference parks them. A logic
//!   gate's outline and its qualifier follow its Gate Type row.

use super::super::kit::{Cv, P};
use super::super::parts;
use crate::stencil::family_general::figure::{E, f};
use crate::stencil::number_text as n;

/// How far the curved rear edge of the OR forms bulges, as a share of the gate's length.
const REAR_SAG: f64 = 0.18;
/// How far behind the rear edge the second curve of XOR and XNOR stands, as a share of the gate's length.
const SECOND_CURVE: f64 = 0.1;

/// One side's configurable pins: `points` connection points from `first` on the side at `x` (a share of the width), each led to where `to` says for its height
/// (the formula of its share of the height); the count is the row `row`'s item index in `items` plus `least`; in use, they spread from `y0` to `y1` (shares of the height),
/// one alone at `single`, and the rest stand on the first one in use: `single` while there is one, `y0` while there are more.
#[expect(clippy::too_many_arguments, reason = "one side of pins is these numbers together")]
fn pins(
    c: &mut Cv,
    row: &str,
    items: &str,
    least: u32,
    first: usize,
    points: usize,
    x: f64,
    to: &dyn Fn(&str) -> E,
    (y0, y1, single): (f64, f64, f64),
) {
    for k in 0..points {
        let share = |prop: &str| {
            let count = format!("(LOOKUP({prop},\"{items}\")+{least})");
            let first = format!("IF({count}=1,{},{})", n(single), n(y0));
            format!("IF({k}<{count},IF({count}=1,{},{}+({})*{k}/MAX(1,{count}-1)),{first})", n(single), n(y0), n(y1 - y0))
        };
        let top = share(&format!("Prop.{row}"));
        c.point_formula(first + k, E::W(x), f(format!("Height*{top}")));
        let mine = share(&c.prop(row));
        let y = f(format!("Height*{mine}"));
        let count = format!("(LOOKUP({},\"{items}\")+{least})", c.prop(row));
        let hidden = (k >= least as usize).then(|| format!("{k}>={count}"));
        c.line_e(hidden.as_deref(), vec![(E::W(x), y.clone()), (to(&mine), y)]);
    }
}

/// The x a gate's input lead at the height share `y` ends at, for a gate from `x0` to `x1` (shares of the width) that is `half` (a share of the height) up and down about the
/// middle: the flat back of AND and NAND, the arc behind OR and NOR, the second arc of XOR and XNOR. The arc is the circle through its two ends and its middle that
/// [`gate_outline`] draws.
fn rear_edge(t: &str, y: &str, x0: f64, x1: f64, half: f64) -> E {
    let long = x1 - x0;
    let (sag, high) = (format!("Width*{}", n(long * REAR_SAG)), format!("Height*{}", n(half)));
    let radius = format!("(({high})^2+({sag})^2)/(2*{sag})");
    let off = format!("(Height*(({y})-0.5))");
    let back = |names: [&str; 2]| format!("OR(STRSAME({t},\"{}\"),STRSAME({t},\"{}\"))", names[0], names[1]);
    f(format!(
        "IF({},Width*{},IF({},Width*{},Width*{})+SQRT(MAX(0,({radius})^2-{off}^2))-({radius})+{sag})",
        back(["AND", "NAND"]),
        n(x0),
        back(["XOR", "XNOR"]),
        n(x0 - long * SECOND_CURVE),
        n(x0),
    ))
}

/// The gate's outline from `x0` to `x1` at the height share `mid`, `half` up and down: the D of AND and NAND, the shield of the OR forms, the second curve of XOR and XNOR
/// and the circle of the inverted forms, each shown as the Type row reads; gives where the output lead starts while not inverted and inverted.
fn gate_outline(c: &mut Cv, x0: f64, x1: f64, mid: f64, half: f64) {
    let t = c.prop("Type");
    let is = |names: &[&str]| format!("NOT(OR({}))", names.iter().map(|v| format!("STRSAME({t},\"{v}\")")).collect::<Vec<_>>().join(","));
    let and = is(&["AND", "NAND"]);
    let (top, bottom) = (mid + half, mid - half);
    let xm = (x0 + x1) / 2.0;
    c.hidden_when(&and, |c| {
        c.line(&[(xm, bottom), (x0, bottom), (x0, top), (xm, top)]);
        c.arc((xm, top), (x1, mid), (xm, bottom));
    });
    let or = is(&["OR", "NOR", "XOR", "XNOR"]);
    c.hidden_when(&or, |c| {
        c.arc((x0, top), (x0 + (x1 - x0) * REAR_SAG, mid), (x0, bottom));
        c.arc((x0, top), (x0 + (x1 - x0) * 0.7, top - half * 0.25), (x1, mid));
        c.arc((x0, bottom), (x0 + (x1 - x0) * 0.7, bottom + half * 0.25), (x1, mid));
    });
    let xor = is(&["XOR", "XNOR"]);
    c.hidden_when(&xor, |c| {
        let back = x0 - (x1 - x0) * SECOND_CURVE;
        c.arc((back, top), (back + (x1 - x0) * REAR_SAG, mid), (back, bottom));
    });
    let r = (x1 - x0) * 0.08;
    let inverted = is(&["NAND", "NOR", "XNOR"]);
    c.hidden_when(&inverted, |c| c.circle(x1 + r, mid, r));
    let plain = format!("NOT({inverted})");
    let w = c.w;
    // The output lead starts at the point, or past the circle of an inverted form.
    c.hidden_when(&plain, |c| c.line(&[(x1, mid), (w, mid)]));
    c.hidden_when(&inverted, |c| c.line(&[(x1 + 2.0 * r, mid), (w, mid)]));
}

pub(in crate::stencil) fn logic_gate_1(c: &mut Cv) {
    let (w, h) = (c.w, c.h);
    let (x0, x1, half) = (0.25, 0.75, 0.38);
    let t = c.prop("Type");
    // Each lead reaches the edge of the gate the Type row draws.
    pins(c, "Input", "2;3;4;5;6", 2, 3, 6, 0.0, &|y| rear_edge(&t, y, x0, x1, half), (0.7, 0.3, 0.7));
    gate_outline(c, w * x0, w * x1, h * 0.5, h * half);
    for k in 0..3 {
        c.point_formula(k, E::W(1.0), E::H(0.5));
    }
}

pub(in crate::stencil) fn logic_gate_2(c: &mut Cv) {
    let (w, h) = (c.w, c.h);
    pins(c, "Input", "2;3;4;5", 2, 0, 5, 0.0, &|_| E::W(0.2), (0.25, 0.75, 0.25));
    c.rect(w * 0.2, 0.0, w * 0.8, h);
    let t = c.prop("Type");
    let not_in = |names: &[&str]| format!("NOT(OR({}))", names.iter().map(|v| format!("STRSAME({t},\"{v}\")")).collect::<Vec<_>>().join(","));
    let pt = c.ee.look.text_pt.clamp(4.0, 8.0);
    let box_ = (w * 0.4, h * 0.6);
    c.word_when(&not_in(&["AND", "NAND"]), "&", (w * 0.5, h * 0.5), box_, pt);
    c.word_when(&not_in(&["OR", "NOR"]), "\u{2265}1", (w * 0.5, h * 0.5), box_, pt);
    c.word_when(&not_in(&["XOR", "XNOR"]), "=1", (w * 0.5, h * 0.5), box_, pt);
    let inverted = not_in(&["NAND", "NOR", "XNOR"]);
    let r = h * 0.12;
    c.hidden_when(&inverted, |c| c.circle(w * 0.8 + r, h * 0.5, r));
    c.hidden_when(&format!("NOT({inverted})"), |c| c.line(&[(w * 0.8, h * 0.5), (w, h * 0.5)]));
    c.hidden_when(&inverted, |c| c.line(&[(w * 0.8 + 2.0 * r, h * 0.5), (w, h * 0.5)]));
}

/// A triangle pointing right from `x0` to `x1`, `half` up and down about the middle.
fn triangle(c: &mut Cv, x0: f64, x1: f64, half: f64) {
    let y = c.h / 2.0;
    c.outline(&[(x0, y - half), (x1, y), (x0, y + half)]);
}

pub(in crate::stencil) fn inverter(c: &mut Cv) {
    let (w, h) = (c.w, c.h);
    let (a, b) = (c.pt(0), c.pt(1));
    let r = w * 0.08;
    triangle(c, w * 0.15, w * 0.75, h * 0.35);
    c.circle(w * 0.75 + r, h / 2.0, r);
    c.line(&[a, (w * 0.15, a.1)]);
    c.line(&[(w * 0.75 + 2.0 * r, b.1), b]);
}

pub(in crate::stencil) fn buffer(c: &mut Cv) {
    let (w, h) = (c.w, c.h);
    let (a, b) = (c.pt(0), c.pt(1));
    triangle(c, w * 0.15, w * 0.85, h * 0.35);
    c.line(&[a, (w * 0.15, a.1)]);
    c.line(&[(w * 0.85, b.1), b]);
}

pub(in crate::stencil) fn three_state_buffer(c: &mut Cv) {
    let (w, h) = (c.w, c.h);
    let (a, b, e) = (c.pt(0), c.pt(1), c.pt(2));
    let (x0, x1, half) = (w * 0.3, w * 0.7, h * 0.4);
    triangle(c, x0, x1, half);
    c.line(&[a, (x0, a.1)]);
    c.line(&[(x1, b.1), b]);
    let xm = w * 0.5;
    let side = h / 2.0 + half * (1.0 - (xm - x0) / (x1 - x0));
    c.line(&[e, (xm, e.1), (xm, side)]);
}

pub(in crate::stencil) fn negative_logic_dot(c: &mut Cv) {
    let (x, y) = c.mid();
    c.circle(x, y, c.w.min(c.h) * 0.45);
}

pub(in crate::stencil) fn flip_flop(c: &mut Cv) {
    let (w, h) = (c.w, c.h);
    let (x0, x1, y0, y1) = (w * 0.2, w * 0.8, h * 0.08, h * 0.92);
    c.rect(x0, y0, x1, y1);
    for k in 0..c.ee.facts.points.len() {
        let p = c.pt(k);
        let to = (p.0.clamp(x0, x1), p.1.clamp(y0, y1));
        c.line(&[p, to]);
    }
    let pt = c.ee.look.text_pt.clamp(4.0, 6.0);
    let cell = (w * 0.22, h * 0.18);
    let kind = c.prop("SubType");
    let not = |v: &str| format!("NOT(STRSAME({kind},\"{v}\"))");
    let (top, low, mid) = (c.pt(0).1, c.pt(2).1, c.pt(1).1);
    c.word_when(&not("RS Flop-flop"), "S", (x0 + w * 0.12, top), cell, pt);
    c.word_when(&not("RS Flop-flop"), "R", (x0 + w * 0.12, low), cell, pt);
    c.word_when(&not("JK Flip-flop"), "J", (x0 + w * 0.12, top), cell, pt);
    c.word_when(&not("JK Flip-flop"), "K", (x0 + w * 0.12, low), cell, pt);
    c.word_when(&format!("AND({},{})", not("D Flip-flop"), not("Latch Flip-flop")), "D", (x0 + w * 0.12, top), cell, pt);
    c.word_when(&not("Latch Flip-flop"), "L", (x0 + w * 0.12, mid), cell, pt);
    c.word("Q", (x1 - w * 0.12, top), cell, pt);
    c.word("Q", (x1 - w * 0.12, low), cell, pt);
    let bar = (x1 - w * 0.12, low + h * 0.07);
    c.line(&[(bar.0 - w * 0.05, bar.1), (bar.0 + w * 0.05, bar.1)]);
}

pub(in crate::stencil) fn clock(c: &mut Cv) {
    let (w, h) = (c.w, c.h);
    let (x0, x1) = (w * 0.15, w * 0.85);
    c.rect(x0, h * 0.15, x1, h * 0.85);
    let (a, b) = (c.pt(0), c.pt(1));
    c.line(&[a, (x0, a.1)]);
    c.line(&[(x1, b.1), b]);
    let (lo, hi) = (h * 0.35, h * 0.65);
    let s = (x1 - x0) / 5.0;
    let x = x0 + s * 0.5;
    c.line(&[(x, lo), (x + s, lo), (x + s, hi), (x + 2.0 * s, hi), (x + 2.0 * s, lo), (x + 3.0 * s, lo), (x + 3.0 * s, hi), (x + 4.0 * s, hi)]);
}

pub(in crate::stencil) fn i_o_port(c: &mut Cv) {
    let (w, h) = (c.w, c.h);
    c.outline(&[(0.0, 0.0), (w * 0.8, 0.0), (w, h / 2.0), (w * 0.8, h), (0.0, h)]);
}

pub(in crate::stencil) fn signal_waveforms(c: &mut Cv) {
    let (w, h) = (c.w, c.h);
    let (a, b) = (c.pt(0), c.pt(1));
    let y = a.1;
    let (lo, hi) = (h * 0.25, h * 0.75);
    let kind = c.prop("SubType");
    let not = |v: &str| format!("NOT(STRSAME({kind},\"{v}\"))");
    c.hidden_when(&not("Square"), |c| {
        c.line(&[a, (w * 0.2, y), (w * 0.2, hi), (w * 0.5, hi), (w * 0.5, lo), (w * 0.8, lo), (w * 0.8, y), b]);
    });
    c.hidden_when(&not("Sine Wave"), |c| c.wave(a, b, 1, h * 0.25));
    c.hidden_when(&not("Sawtooth"), |c| c.line(&[a, (w * 0.45, hi), (w * 0.45, lo), b]));
    c.hidden_when(&not("Ramp"), |c| c.line(&[a, (w * 0.7, hi), (w * 0.7, y), b]));
    c.hidden_when(&not("3 State Data"), |c| {
        c.line(&[a, (w * 0.15, y), (w * 0.25, hi), (w * 0.55, hi), (w * 0.65, y), b]);
        c.line(&[(w * 0.15, y), (w * 0.25, lo), (w * 0.55, lo), (w * 0.65, y)]);
    });
}

pub(in crate::stencil) fn analog_symbol(c: &mut Cv) {
    let (w, h) = (c.w, c.h);
    c.wave((0.0, h / 2.0), (w, h / 2.0), 1, h * 0.35);
}

pub(in crate::stencil) fn digital_symbol(c: &mut Cv) {
    let (w, h) = (c.w, c.h);
    c.line(&[(0.0, h * 0.2), (w * 0.3, h * 0.2), (w * 0.3, h * 0.8), (w * 0.7, h * 0.8), (w * 0.7, h * 0.2), (w, h * 0.2)]);
}

/// The amplifier's triangle from `x0` to `x1` with the configurable pins of its rows: outputs from point 0, inputs from point 6.
fn configurable(c: &mut Cv, x0: f64, x1: f64, single_out: f64) {
    let (w, h) = (c.w, c.h);
    pins(c, "Output", "1;2;3;4;5;6", 1, 0, 6, 1.0, &|_| E::W(x1 / w), (0.7, 0.2, single_out));
    pins(c, "Input", "1;2;3;4;5;6", 1, 6, 6, 0.0, &|_| E::W(x0 / w), (0.7, 0.2, 0.7));
    let _ = h;
}

pub(in crate::stencil) fn amplifier(c: &mut Cv) {
    let (w, h) = (c.w, c.h);
    configurable(c, w * 0.2, w * 0.8, 0.7);
    c.outline(&[(w * 0.2, h * 0.08), (w * 0.8, h * 0.5), (w * 0.2, h * 0.92)]);
    c.line(&[(w * 0.65, h * 0.7), (w * 0.8, h * 0.7)]);
    c.line(&[(w * 0.65, h * 0.2), (w * 0.8, h * 0.2)]);
    c.line(&[(w * 0.8, h * 0.2), (w * 0.8, h * 0.7)]);
}

pub(in crate::stencil) fn operational_amplifier(c: &mut Cv) {
    let (w, h) = (c.w, c.h);
    let (a, b) = (c.pt(0), c.pt(1));
    triangle(c, w * 0.2, w * 0.8, h * 0.45);
    c.line(&[a, (w * 0.2, a.1)]);
    c.line(&[(w * 0.8, b.1), b]);
    parts::plus(c, (w * 0.3, h * 0.68), h * 0.08);
    parts::minus(c, (w * 0.3, h * 0.32), h * 0.08);
}

pub(in crate::stencil) fn operational_amplifier_2(c: &mut Cv) {
    let (w, h) = (c.w, c.h);
    let (x0, x1) = (w * 0.1, w * 0.9);
    c.outline(&[(x0, h * 0.05), (x1, h * 0.5), (x0, h * 0.95)]);
    for k in [0, 1] {
        let p = c.pt(k);
        c.line(&[p, (x0, p.1)]);
    }
    let out = c.pt(4);
    c.line(&[(x1, out.1), out]);
    for k in [2, 3] {
        let p = c.pt(k);
        let y = if p.1 > h / 2.0 { h * 0.72 } else { h * 0.28 };
        c.line(&[p, (p.0, y)]);
    }
    parts::plus(c, (w * 0.22, c.pt(0).1), h * 0.06);
    parts::minus(c, (w * 0.22, c.pt(1).1), h * 0.06);
}

pub(in crate::stencil) fn summing_amplifier(c: &mut Cv) {
    let (w, h) = (c.w, c.h);
    let (x0, x1) = (w * 0.2, w * 0.85);
    c.outline(&[(x0, h * 0.05), (x1, h * 0.5), (x0, h * 0.95)]);
    for k in [0, 2, 3, 4] {
        let p = c.pt(k);
        c.line(&[p, (x0, p.1)]);
    }
    let out = c.pt(1);
    c.line(&[(x1, out.1), out]);
    let (cx, cy, s) = (w * 0.38, h * 0.5, h * 0.15);
    c.line(&[(cx + s, cy + s), (cx - s, cy + s), (cx, cy), (cx - s, cy - s), (cx + s, cy - s)]);
}

/// An integral sign about `at`, `size` high.
fn integral(c: &mut Cv, at: P, size: f64) {
    let (x, y) = at;
    let k = size / 2.0;
    c.arc((x + k * 0.5, y + k), (x + k * 0.2, y + k * 1.05), (x, y + k * 0.8));
    c.line(&[(x, y + k * 0.8), (x, y - k * 0.8)]);
    c.arc((x, y - k * 0.8), (x - k * 0.2, y - k * 1.05), (x - k * 0.5, y - k));
}

pub(in crate::stencil) fn integrator(c: &mut Cv) {
    let (w, h) = (c.w, c.h);
    let (x0, x1) = (w * 0.2, w * 0.8);
    c.outline(&[(x0, h * 0.05), (x1, h * 0.5), (x0, h * 0.95)]);
    for k in 0..4 {
        let p = c.pt(k);
        c.line(&[p, (x0, p.1)]);
    }
    let out = c.pt(4);
    c.line(&[(x1, out.1), out]);
    integral(c, (w * 0.38, h * 0.5), h * 0.45);
}

/// A rectangle from `x0` to `x1`, its leads to the points at its sides and to the lead from above; gives its middle.
fn boxed(c: &mut Cv) -> P {
    let (w, h) = (c.w, c.h);
    let (x0, x1, y0, y1) = (w * 0.15, w * 0.85, h * 0.1, h * 0.9);
    c.rect(x0, y0, x1, y1);
    for k in 0..c.ee.facts.points.len() {
        let p = c.pt(k);
        if p.1 > h {
            c.line(&[p, (x0 + (x1 - x0) * 0.15, p.1), (x0 + (x1 - x0) * 0.15, y1)]);
        } else {
            c.line(&[p, (p.0.clamp(x0, x1), p.1)]);
        }
    }
    ((x0 + x1) / 2.0, (y0 + y1) / 2.0)
}

pub(in crate::stencil) fn generalized_integrator(c: &mut Cv) {
    let o = boxed(c);
    integral(c, o, c.h * 0.6);
}

pub(in crate::stencil) fn function_generator(c: &mut Cv) {
    let (w, h) = (c.w, c.h);
    configurable(c, w * 0.2, w * 0.8, 0.5);
    c.rect(w * 0.2, h * 0.05, w * 0.8, h * 0.95);
    let pt = c.ee.look.text_pt.clamp(4.0, 6.0);
    c.word("f(x)", (w * 0.5, h * 0.5), (w * 0.5, h * 0.2), pt);
}

pub(in crate::stencil) fn function_generator_2(c: &mut Cv) {
    let o = boxed(c);
    let pt = c.ee.look.text_pt.clamp(4.0, 6.0);
    c.word("f(x)", o, (c.w * 0.5, c.h * 0.6), pt);
}

pub(in crate::stencil) fn multiplier(c: &mut Cv) {
    let o = boxed(c);
    let k = c.h * 0.2;
    c.line(&[(o.0 - k, o.1 - k), (o.0 + k, o.1 + k)]);
    c.line(&[(o.0 - k, o.1 + k), (o.0 + k, o.1 - k)]);
}

pub(in crate::stencil) fn divider(c: &mut Cv) {
    let o = boxed(c);
    let k = c.h * 0.22;
    c.line(&[(o.0 - k, o.1), (o.0 + k, o.1)]);
    c.dot(o.0, o.1 + k * 0.6, k * 0.18);
    c.dot(o.0, o.1 - k * 0.6, k * 0.18);
}

pub(in crate::stencil) fn converter(c: &mut Cv) {
    let (w, h) = (c.w, c.h);
    configurable(c, w * 0.2, w * 0.8, 0.5);
    c.rect(w * 0.2, h * 0.2, w * 0.8, h * 0.8);
    c.line(&[(w * 0.2, h * 0.2), (w * 0.8, h * 0.8)]);
    c.wave((w * 0.26, h * 0.65), (w * 0.44, h * 0.65), 1, h * 0.04);
    c.line(&[(w * 0.56, h * 0.32), (w * 0.62, h * 0.32), (w * 0.62, h * 0.4), (w * 0.68, h * 0.4), (w * 0.68, h * 0.32), (w * 0.74, h * 0.32)]);
}

pub(in crate::stencil) fn function_potentiometer(c: &mut Cv) {
    let (w, h) = (c.w, c.h);
    let (a, b, wiper) = (c.pt(0), c.pt(1), c.pt(2));
    let (x0, x1, y0, y1) = (w * 0.2, w * 0.8, h * 0.3, h * 0.7);
    c.rect(x0, y0, x1, y1);
    c.line(&[a, (x0, a.1)]);
    c.line(&[(x1, b.1), b]);
    c.line(&[wiper, (wiper.0, y1 + h * 0.25)]);
    c.head((wiper.0, y1), (wiper.0, y1 + h * 0.3), h * 0.25, h * 0.12);
    c.line(&[(w * 0.3, y0 + h * 0.1), (w * 0.4, y0 + h * 0.1), (w * 0.55, y1 - h * 0.1), (w * 0.7, y1 - h * 0.1)]);
}

pub(in crate::stencil) fn positional_servo(c: &mut Cv) {
    let o = boxed(c);
    let r = c.h * 0.25;
    c.arc_deg(o, r, 200.0, 520.0 - 180.0);
    c.chevron(super::super::kit::polar(o, r, 340.0), super::super::kit::polar(o, r, 300.0), r * 0.5, r * 0.3);
}

pub(in crate::stencil) fn delay_element(c: &mut Cv) {
    let (w, h) = (c.w, c.h);
    let (x0, x1) = (w * 0.0, w);
    c.rect(x0, h * 0.15, x1, h * 0.85);
    for k in 0..c.ee.facts.points.len() {
        let p = c.pt(k);
        c.line(&[p, (p.0.clamp(x0, x1), p.1)]);
    }
    c.line(&[(w * 0.45, h * 0.3), (w * 0.45, h * 0.7)]);
    c.line(&[(w * 0.55, h * 0.3), (w * 0.55, h * 0.7)]);
}
