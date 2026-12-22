//! Our own figures of the Integrated Circuit Components masters, written from the words of each look in
//! (M18) and the points it records (`facts.rs`): a chip is a body with its pins as short leads to its points,
//! the words of its pins inside, and the building blocks stack as top, middle and base cells.

use super::super::kit::{Cv, P};
use super::super::parts;

/// The size of the words a chip's pins show, in points.
fn pin_pt(c: &Cv) -> f64 {
    c.ee.look.text_pt.clamp(3.0, 5.0)
}

/// The body of a chip: the box drawn in from each side that holds points by a lead's length, each point led to the body's side. Gives the body.
fn chip(c: &mut Cv, outline: bool) -> (f64, f64, f64, f64) {
    let (w, h) = (c.w, c.h);
    let lead = w.min(h) * 0.12;
    let n = c.ee.facts.points.len();
    let pts: Vec<P> = (0..n).map(|k| c.pt(k)).collect();
    let near = |v: f64, edge: f64| (v - edge).abs() < 1e-6;
    let (mut x0, mut y0, mut x1, mut y1) = (0.0_f64, 0.0_f64, w, h);
    if pts.iter().any(|p| near(p.0, 0.0)) {
        x0 = lead;
    }
    if pts.iter().any(|p| near(p.0, w)) {
        x1 = w - lead;
    }
    if pts.iter().any(|p| near(p.1, 0.0)) {
        y0 = lead;
    }
    if pts.iter().any(|p| near(p.1, h)) {
        y1 = h - lead;
    }
    if outline {
        c.rect(x0, y0, x1, y1);
    }
    let mut seen: Vec<P> = Vec::new();
    for p in pts {
        if seen.iter().any(|q| (q.0 - p.0).abs() + (q.1 - p.1).abs() < 1e-6) {
            continue;
        }
        seen.push(p);
        let to = if p.0 <= x0 + 1e-9 {
            (x0, p.1)
        } else if p.0 >= x1 - 1e-9 {
            (x1, p.1)
        } else if p.1 <= y0 + 1e-9 {
            (p.0, y0)
        } else if p.1 >= y1 - 1e-9 {
            (p.0, y1)
        } else {
            continue;
        };
        if (to.0 - p.0).abs() + (to.1 - p.1).abs() > 1e-6 {
            c.line(&[p, to]);
        }
    }
    (x0, y0, x1, y1)
}

/// The words of the pins inside the body: the first by the left side, the second by the right, the rest along the bottom.
#[expect(clippy::cast_precision_loss, reason = "a chip's word list holds at most 24 words, exact in f64")]
fn pin_words(c: &mut Cv, (x0, y0, x1, y1): (f64, f64, f64, f64)) {
    let words: Vec<&'static str> = c.ee.look.member_words.iter().flatten().copied().collect();
    let pt = pin_pt(c);
    let (bw, bh) = (x1 - x0, y1 - y0);
    let side = (bw * 0.44, bh * 0.8);
    if let Some(first) = words.first() {
        c.word(first, (x0 + side.0 / 2.0 + bw * 0.03, (y0 + y1) / 2.0), side, pt);
    }
    if let Some(second) = words.get(1) {
        c.word(second, (x1 - side.0 / 2.0 - bw * 0.03, (y0 + y1) / 2.0), side, pt);
    }
    let rest = &words[words.len().min(2)..];
    for (k, word) in rest.iter().enumerate() {
        let x = x0 + bw * (k as f64 + 0.5) / rest.len() as f64;
        c.word(word, (x, y0 + bh * 0.08), (bw / rest.len() as f64, bh * 0.14), pt);
    }
}

/// A building block cell: its sides, closed at the top and the bottom as `top` and `bottom` say, a notch on a closed top, the cells' lines and its leads.
#[expect(clippy::cast_precision_loss, reason = "a block has at most four cells and 24 words, exact in f64")]
fn block(c: &mut Cv, top: bool, bottom: bool, cells: usize) {
    let (w, h) = (c.w, c.h);
    let pts: Vec<P> = (0..c.ee.facts.points.len()).map(|k| c.pt(k)).collect();
    let mut seen: Vec<P> = Vec::new();
    for p in pts {
        if seen.iter().any(|q| (q.0 - p.0).abs() + (q.1 - p.1).abs() < 1e-6) {
            continue;
        }
        seen.push(p);
        let to = if p.0 < 0.0 {
            (0.0, p.1)
        } else if p.0 > w {
            (w, p.1)
        } else if p.1 > h {
            (p.0, h)
        } else if p.1 < 0.0 {
            (p.0, 0.0)
        } else {
            continue;
        };
        c.line(&[p, to]);
    }
    c.line(&[(0.0, 0.0), (0.0, h)]);
    c.line(&[(w, 0.0), (w, h)]);
    if top {
        let r = w.min(h) * 0.08;
        c.line(&[(0.0, h), (w / 2.0 - r, h)]);
        c.arc((w / 2.0 - r, h), (w / 2.0, h - r), (w / 2.0 + r, h));
        c.line(&[(w / 2.0 + r, h), (w, h)]);
    }
    if bottom {
        c.line(&[(0.0, 0.0), (w, 0.0)]);
    }
    for k in 1..cells {
        let y = h * k as f64 / cells as f64;
        parts::dashed(c, (0.0, y), (w, y), 6);
    }
    let words: Vec<&'static str> = c.ee.look.member_words.iter().flatten().copied().filter(|word| word.chars().any(char::is_alphabetic)).collect();
    let ins: Vec<&str> = words.iter().copied().filter(|word| word.starts_with('a')).collect();
    let outs: Vec<&str> = words.iter().copied().filter(|word| word.starts_with('b')).collect();
    let pt = pin_pt(c);
    let n = ins.len().max(outs.len()).max(1);
    for (k, word) in ins.iter().enumerate() {
        let y = h * (n as f64 - k as f64 - 0.5) / n as f64;
        c.word(word, (w * 0.15, y), (w * 0.25, h / n as f64 * 0.8), pt);
    }
    for (k, word) in outs.iter().enumerate() {
        let y = h * (n as f64 - k as f64 - 0.5) / n as f64;
        c.word(word, (w * 0.85, y), (w * 0.25, h / n as f64 * 0.8), pt);
    }
}

pub(in crate::stencil) fn m_4x_building_block_complete(c: &mut Cv) {
    block(c, true, true, 4);
}

pub(in crate::stencil) fn m_4x_building_block_top(c: &mut Cv) {
    block(c, true, false, 4);
}

pub(in crate::stencil) fn m_4x_building_block_middle(c: &mut Cv) {
    block(c, false, false, 4);
}

pub(in crate::stencil) fn m_4x_building_block_base(c: &mut Cv) {
    block(c, false, true, 4);
}

pub(in crate::stencil) fn m_1x_building_block_complete(c: &mut Cv) {
    block(c, true, true, 1);
}

pub(in crate::stencil) fn m_1x_building_block_top(c: &mut Cv) {
    block(c, true, false, 1);
}

pub(in crate::stencil) fn m_1x_building_block_middle(c: &mut Cv) {
    block(c, false, false, 1);
}

pub(in crate::stencil) fn m_1x_building_block_base(c: &mut Cv) {
    block(c, false, true, 1);
}

pub(in crate::stencil) fn horizontal_extension(c: &mut Cv) {
    let (a, b) = (c.pt(1), c.pt(0));
    c.line(&[a, b]);
}

pub(in crate::stencil) fn vertical_extension(c: &mut Cv) {
    horizontal_extension(c);
}

pub(in crate::stencil) fn board(c: &mut Cv) {
    let (w, h) = (c.w, c.h);
    let k = w.min(h) * 0.12;
    c.outline(&[(0.0, 0.0), (w, 0.0), (w, h - k), (w - k, h), (0.0, h)]);
}

pub(in crate::stencil) fn negative_logic_dot(c: &mut Cv) {
    let (x, y) = c.mid();
    c.circle(x, y, c.w.min(c.h) * 0.45);
}

pub(in crate::stencil) fn switch_point(c: &mut Cv) {
    let y = c.h / 2.0;
    c.line(&[(0.0, y), (c.w, y)]);
    c.circle(c.w / 2.0, y, c.w * 0.12);
}

pub(in crate::stencil) fn ground(c: &mut Cv) {
    let (l, y) = (c.w, c.h / 2.0);
    c.circle(l * 0.08, y, l * 0.06);
    c.line(&[(l * 0.14, y), (l * 0.6, y)]);
    for (k, half) in [(0.6, 0.3), (0.75, 0.2), (0.9, 0.1)] {
        c.line(&[(l * k, y - l * half), (l * k, y + l * half)]);
    }
}

/// A chip with its pin words.
fn labelled(c: &mut Cv) -> (f64, f64, f64, f64) {
    let body = chip(c, true);
    pin_words(c, body);
    body
}

pub(in crate::stencil) fn mux_2(c: &mut Cv) {
    labelled(c);
}

pub(in crate::stencil) fn mux_4(c: &mut Cv) {
    labelled(c);
}

pub(in crate::stencil) fn mux_8(c: &mut Cv) {
    labelled(c);
}

pub(in crate::stencil) fn m_2_4_decoder(c: &mut Cv) {
    labelled(c);
}

pub(in crate::stencil) fn m_3_8_decoder(c: &mut Cv) {
    labelled(c);
}

pub(in crate::stencil) fn m_4_bit_register(c: &mut Cv) {
    labelled(c);
}

pub(in crate::stencil) fn m_8_bit_register(c: &mut Cv) {
    labelled(c);
}

pub(in crate::stencil) fn m_4_bit_counter(c: &mut Cv) {
    labelled(c);
}

pub(in crate::stencil) fn m_8_bit_counter(c: &mut Cv) {
    labelled(c);
}

pub(in crate::stencil) fn preload_counter_4(c: &mut Cv) {
    labelled(c);
}

pub(in crate::stencil) fn preload_counter_8(c: &mut Cv) {
    labelled(c);
}

pub(in crate::stencil) fn m_4_bit_a_d_converter(c: &mut Cv) {
    labelled(c);
}

pub(in crate::stencil) fn m_8_bit_a_d_converter(c: &mut Cv) {
    labelled(c);
}

pub(in crate::stencil) fn m_4_bit_d_a_converter(c: &mut Cv) {
    labelled(c);
}

pub(in crate::stencil) fn m_8_bit_d_a_converter(c: &mut Cv) {
    labelled(c);
}

/// Switch marks inside a chip: `n` small open contacts in a column.
#[expect(clippy::cast_precision_loss, reason = "a switch has at most four marks, exact in f64")]
fn switch_marks(c: &mut Cv, (x0, y0, x1, y1): (f64, f64, f64, f64), n: usize) {
    let (cx, bh) = ((x0 + x1) / 2.0, y1 - y0);
    let s = (x1 - x0) * 0.12;
    for k in 0..n {
        let y = y0 + bh * (0.3 + 0.55 * (k as f64 + 0.5) / n as f64);
        c.line(&[(cx - s * 1.5, y), (cx - s * 0.5, y), (cx + s * 0.4, y + s * 0.5)]);
        c.line(&[(cx + s * 0.6, y), (cx + s * 1.5, y)]);
    }
}

pub(in crate::stencil) fn analog_switch_2(c: &mut Cv) {
    let body = labelled(c);
    switch_marks(c, body, 2);
}

pub(in crate::stencil) fn analog_switch_4(c: &mut Cv) {
    let body = labelled(c);
    switch_marks(c, body, 4);
}

pub(in crate::stencil) fn one_shot(c: &mut Cv) {
    let (x0, y0, x1, y1) = labelled(c);
    let (cx, cy, s) = ((x0 + x1) / 2.0, (y0 + y1) * 0.62, (x1 - x0) * 0.12);
    c.line(&[(cx - s * 1.6, cy), (cx - s * 0.5, cy), (cx - s * 0.5, cy + s), (cx + s * 0.5, cy + s), (cx + s * 0.5, cy), (cx + s * 1.6, cy)]);
}

pub(in crate::stencil) fn driver(c: &mut Cv) {
    let (x0, y0, x1, y1) = labelled(c);
    let (cx, bh) = ((x0 + x1) / 2.0, y1 - y0);
    let s = (x1 - x0) * 0.12;
    for k in [0.3, 0.7] {
        let y = y0 + bh * k;
        c.outline(&[(cx - s, y - s), (cx + s, y), (cx - s, y + s)]);
    }
}

pub(in crate::stencil) fn voltage_converter(c: &mut Cv) {
    let (x0, y0, x1, y1) = chip(c, true);
    let pt = pin_pt(c);
    let (bw, bh) = (x1 - x0, y1 - y0);
    c.word("In", (x0 + bw * 0.18, (y0 + y1) / 2.0), (bw * 0.3, bh * 0.2), pt);
    c.word("Out", (x1 - bw * 0.18, (y0 + y1) / 2.0), (bw * 0.3, bh * 0.2), pt);
    c.word("Gnd", ((x0 + x1) / 2.0, y0 + bh * 0.12), (bw * 0.3, bh * 0.2), pt);
}

pub(in crate::stencil) fn pwm(c: &mut Cv) {
    let (x0, y0, x1, y1) = labelled(c);
    let (cx, cy, s) = ((x0 + x1) / 2.0, y0 + (y1 - y0) * 0.6, (x1 - x0) * 0.08);
    let mut points = vec![(cx - s * 3.0, cy)];
    for k in 0..3 {
        let x = cx - s * 3.0 + s * 2.0 * f64::from(k);
        points.extend([(x + s * 0.5, cy), (x + s * 0.5, cy + s * 1.2), (x + s * 1.2, cy + s * 1.2), (x + s * 1.2, cy), (x + s * 2.0, cy)]);
    }
    c.line(&points);
}
