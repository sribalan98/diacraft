//! The boxes of the workflow stencils and the glyphs in them (the written looks
//!). Our own drawings; the reference notation's icons and colours are left out.
//!
//! The boxes are drawn on a canvas of the master's own size in millimetres. Where a spec's connection points stand a little in from the box's left edge (a point at 0.595 of the width), the box is
//! drawn from a left edge of its own and a badge holds the glyph in the room beside it, its left side on the left connection point.

use super::pen::{Ink, Pen};

/// What an action's group shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Glyph {
    TickBox,
    Envelope,
    Bubble,
    Rows,
    Page,
    Tag,
    Play,
    Hourglass,
    Clock,
    PlusMinus,
    Letters,
    Braces,
    Globe,
    Bars,
    Translate,
    Gear,
    Form,
    Figure,
    Key,
    Square,
}

/// Draws the glyph in the square of side `s` round (`cx`, `cy`), in strokes and shapes of `ink`.
#[expect(clippy::too_many_lines, reason = "drawing table: one arm per figure")]
pub(super) fn glyph(p: &mut Pen, kind: Glyph, (cx, cy): (f64, f64), s: f64, ink: Ink, back: Ink) {
    // A place of the glyph's own square, which runs from -1 to 1 in both directions.
    let at = |x: f64, y: f64| (cx + x * s / 2.0, cy + y * s / 2.0);
    let poly = |p: &mut Pen, ink: Ink, points: &[(f64, f64)]| {
        let placed: Vec<(f64, f64)> = points.iter().map(|(x, y)| at(*x, *y)).collect();
        p.flat(ink, &placed);
    };
    let line = |p: &mut Pen, points: &[(f64, f64)]| {
        let placed: Vec<(f64, f64)> = points.iter().map(|(x, y)| at(*x, *y)).collect();
        p.stroke(ink, Some(1.0), &placed);
    };
    match kind {
        Glyph::TickBox => {
            line(p, &[(-0.75, -0.75), (0.75, -0.75), (0.75, 0.75), (-0.75, 0.75), (-0.75, -0.75)]);
            line(p, &[(-0.4, 0.0), (-0.1, -0.35), (0.45, 0.35)]);
        }
        Glyph::Envelope => {
            line(p, &[(-0.9, -0.6), (0.9, -0.6), (0.9, 0.6), (-0.9, 0.6), (-0.9, -0.6)]);
            line(p, &[(-0.9, 0.6), (0.0, -0.1), (0.9, 0.6)]);
        }
        Glyph::Bubble => {
            line(p, &[(-0.85, -0.3), (-0.85, 0.75), (0.85, 0.75), (0.85, -0.3), (0.0, -0.3), (-0.5, -0.8), (-0.4, -0.3), (-0.85, -0.3)]);
            line(p, &[(-0.5, 0.4), (0.5, 0.4)]);
            line(p, &[(-0.5, 0.05), (0.25, 0.05)]);
        }
        Glyph::Rows => {
            for y in [0.55, 0.05, -0.45] {
                line(p, &[(-0.85, y), (0.85, y)]);
            }
            line(p, &[(-0.35, 0.75), (-0.35, -0.75)]);
        }
        Glyph::Page => {
            line(p, &[(-0.65, -0.85), (0.65, -0.85), (0.65, 0.4), (0.2, 0.85), (-0.65, 0.85), (-0.65, -0.85)]);
            line(p, &[(0.2, 0.85), (0.2, 0.4), (0.65, 0.4)]);
        }
        Glyph::Tag => {
            line(p, &[(-0.8, 0.1), (0.05, 0.85), (0.8, 0.85), (0.8, 0.1), (0.0, -0.75), (-0.8, 0.1)]);
            p.dot(ink, at(0.45, 0.5), s * 0.07);
        }
        Glyph::Play => poly(p, ink, &[(-0.5, -0.75), (-0.5, 0.75), (0.7, 0.0)]),
        Glyph::Hourglass => {
            line(p, &[(-0.6, 0.8), (0.6, 0.8), (-0.6, -0.8), (0.6, -0.8), (-0.6, 0.8)]);
            poly(p, ink, &[(-0.3, -0.7), (0.3, -0.7), (0.0, -0.3)]);
        }
        Glyph::Clock => {
            p.ring(ink, Some(1.0), at(0.0, 0.0), s * 0.43, s * 0.43);
            line(p, &[(0.0, 0.55), (0.0, 0.0), (0.4, -0.2)]);
        }
        Glyph::PlusMinus => {
            line(p, &[(-0.8, 0.4), (-0.1, 0.4)]);
            line(p, &[(-0.45, 0.75), (-0.45, 0.05)]);
            line(p, &[(0.1, -0.5), (0.8, -0.5)]);
            line(p, &[(-0.6, -0.8), (0.6, 0.8)]);
        }
        Glyph::Letters => {
            // The letters a, b and c as strokes.
            line(p, &[(-0.9, 0.05), (-0.55, 0.2), (-0.5, -0.45)]);
            line(p, &[(-0.5, -0.15), (-0.85, -0.2), (-0.9, -0.4), (-0.65, -0.48), (-0.5, -0.35)]);
            line(p, &[(-0.2, 0.6), (-0.2, -0.45), (0.15, -0.4), (0.22, -0.1), (0.08, 0.12), (-0.2, 0.05)]);
            line(p, &[(0.85, 0.1), (0.6, 0.18), (0.45, -0.1), (0.52, -0.4), (0.88, -0.38)]);
        }
        Glyph::Braces => {
            line(p, &[(-0.2, 0.85), (-0.55, 0.65), (-0.5, 0.2), (-0.8, 0.0), (-0.5, -0.2), (-0.55, -0.65), (-0.2, -0.85)]);
            line(p, &[(0.2, 0.85), (0.55, 0.65), (0.5, 0.2), (0.8, 0.0), (0.5, -0.2), (0.55, -0.65), (0.2, -0.85)]);
        }
        Glyph::Globe => {
            p.ring(ink, Some(1.0), at(0.0, 0.0), s * 0.43, s * 0.43);
            p.ring(ink, Some(0.75), at(0.0, 0.0), s * 0.18, s * 0.43);
            line(p, &[(-0.86, 0.0), (0.86, 0.0)]);
        }
        Glyph::Bars => {
            poly(p, ink, &[(-0.85, 0.45), (-0.15, 0.45), (-0.15, 0.75), (-0.85, 0.75)]);
            poly(p, ink, &[(-0.45, -0.15), (0.45, -0.15), (0.45, 0.15), (-0.45, 0.15)]);
            poly(p, ink, &[(0.15, -0.75), (0.85, -0.75), (0.85, -0.45), (0.15, -0.45)]);
        }
        Glyph::Translate => {
            line(p, &[(-0.9, -0.1), (-0.6, 0.75), (-0.3, -0.1)]);
            line(p, &[(-0.78, 0.2), (-0.42, 0.2)]);
            line(p, &[(0.3, -0.75), (0.3, 0.05), (0.8, 0.05), (0.8, -0.35), (0.3, -0.35), (0.8, -0.75)]);
            line(p, &[(-0.5, -0.4), (-0.5, -0.65), (0.0, -0.65)]);
            line(p, &[(-0.18, -0.45), (0.05, -0.65), (-0.18, -0.85)]);
        }
        Glyph::Gear => super::pictures::gear_glyph(p, at(0.0, 0.0), s * 0.46, ink, back),
        Glyph::Form => {
            line(p, &[(-0.65, -0.85), (0.65, -0.85), (0.65, 0.85), (-0.65, 0.85), (-0.65, -0.85)]);
            line(p, &[(-0.35, 0.3), (0.35, 0.3)]);
            line(p, &[(-0.35, -0.25), (0.35, -0.25)]);
        }
        Glyph::Figure => {
            p.dot(ink, at(0.0, 0.4), s * 0.2);
            poly(p, ink, &[(-0.65, -0.8), (0.65, -0.8), (0.5, -0.2), (0.2, 0.0), (-0.2, 0.0), (-0.5, -0.2)]);
        }
        Glyph::Key => {
            p.ring(ink, Some(1.5), at(-0.45, 0.35), s * 0.18, s * 0.18);
            line(p, &[(-0.2, 0.1), (0.7, -0.75)]);
            line(p, &[(0.35, -0.42), (0.58, -0.2)]);
            line(p, &[(0.55, -0.62), (0.78, -0.4)]);
        }
        Glyph::Square => poly(p, ink, &[(-0.6, -0.6), (0.6, -0.6), (0.6, 0.6), (-0.6, 0.6)]),
    }
}

/// A box of a workflow action of the later notation: the box from `left` (a share of the width) with a round badge in the room before it, which holds the glyph.
pub(super) fn action_box(p: &mut Pen, (w, h): (f64, f64), left: f64, g: Glyph) {
    p.canvas(w, h);
    let x = w * left;
    p.round(Ink::Paper, x, 0.0, w - x, h, 2.0);
    p.circle(Ink::Teal, (x / 2.0, h / 2.0), x / 2.0);
    glyph(p, g, (x / 2.0, h / 2.0), x * 0.62, Ink::Paper, Ink::Teal);
}

/// A box of an action of the earlier notation: the box over the whole size, with the glyph in a small badge inside its left side.
pub(super) fn classic_action_box(p: &mut Pen, (w, h): (f64, f64), g: Glyph) {
    p.canvas(w, h);
    p.round(Ink::Sky, 0.0, 0.0, w, h, 2.0);
    let side = (w * 0.24).min(h * 0.5);
    let centre = (w * 0.15, h / 2.0);
    p.round(Ink::Plum, centre.0 - side / 2.0, centre.1 - side / 2.0, side, side, side * 0.2);
    glyph(p, g, centre, side * 0.72, Ink::Paper, Ink::Plum);
}

/// A diamond round (`cx`, `cy`) of the half widths `rx` and `ry`.
fn diamond(p: &mut Pen, ink: Ink, (cx, cy): (f64, f64), rx: f64, ry: f64) {
    p.poly(ink, &[(cx - rx, cy), (cx, cy + ry), (cx + rx, cy), (cx, cy - ry)]);
}

/// A box of a workflow condition of the later notation: a diamond in the room before the box, its left corner on the left connection point.
pub(super) fn condition_box(p: &mut Pen, (w, h): (f64, f64), left: f64) {
    p.canvas(w, h);
    let x = w * left;
    p.round(Ink::Paper, x, 0.0, w - x, h, 2.0);
    diamond(p, Ink::Gold, (x / 2.0, h / 2.0), x / 2.0, h * 0.2);
}

/// A box of a condition of the earlier notation: the box over the whole size with a small diamond inside its left side.
pub(super) fn classic_condition_box(p: &mut Pen, (w, h): (f64, f64)) {
    p.canvas(w, h);
    p.round(Ink::Paper, 0.0, 0.0, w, h, 2.0);
    diamond(p, Ink::Gold, (w * 0.047, h / 2.0), w * 0.036, h * 0.13);
}

/// A condition made of others: the condition box with a pair of small diamonds.
pub(super) fn compound_box(p: &mut Pen, (w, h): (f64, f64), left: f64) {
    p.canvas(w, h);
    let x = w * left;
    p.round(Ink::Paper, x, 0.0, w - x, h, 2.0);
    diamond(p, Ink::Gold, (x / 2.0, h / 2.0), x / 2.0, h * 0.2);
    diamond(p, Ink::Rust, (x / 2.0, h / 2.0), x * 0.26, h * 0.1);
}

/// A start or an end of the earlier notation: a small circle with a play triangle or a filled square.
pub(super) fn terminator(p: &mut Pen, (w, h): (f64, f64), g: Glyph) {
    p.canvas(w, h);
    let ink = if g == Glyph::Play { Ink::Leaf } else { Ink::Rust };
    let r = w.min(h) / 2.0;
    p.ellipse(ink, (w / 2.0, h / 2.0), w / 2.0, h / 2.0);
    glyph(p, g, (w / 2.0, h / 2.0), r * 1.05, Ink::Paper, ink);
}

/// A stage drawn as one small box: a box with slightly rounded corners and a short band at its top. The line that moves is the builder's.
pub(super) fn simple_stage(p: &mut Pen, (w, h): (f64, f64)) {
    p.canvas(w, h);
    p.round(Ink::Paper, 0.0, 0.0, w, h, 1.5);
    p.bar(Ink::Teal, w * 0.04, h - h * 0.17, w * 0.92, h * 0.1);
}

/// The start (`true`) or the end of a parallel block: a small square holding two parallel bars with an arrow splitting into them, or joining from them. The bar at the connection points is the
/// outer one: the points at 0.739 (or 0.261) of the width are its ends.
pub(super) fn parallel(p: &mut Pen, (w, h): (f64, f64), start: bool) {
    p.canvas(w, h);
    p.round(Ink::Paper, w * 0.06, 0.0, w * 0.88, h, 1.5);
    // The share of the width the outer bar stands at, and the inner one's.
    let (outer, inner) = if start { (0.739, 0.6) } else { (0.261, 0.4) };
    p.stroke(Ink::Line, Some(2.0), &[(w * outer, h * 0.061), (w * outer, h * 0.939)]);
    p.stroke(Ink::Line, Some(2.0), &[(w * inner, h * 0.18), (w * inner, h * 0.82)]);
    let (left_end, right_start) = if start { (inner, outer) } else { (outer, inner) };
    p.stroke(Ink::Teal, Some(1.5), &[(0.0, h * 0.5), (w * left_end, h * 0.5)]);
    p.stroke(Ink::Teal, Some(1.5), &[(w * right_start, h * 0.5), (w, h * 0.5)]);
    // The head of the arrow: into the first bar (a split), or out of the last one (a join).
    let tip = if start { w * inner } else { w };
    p.poly(Ink::Teal, &[(tip - w * 0.12, h * 0.5 + h * 0.08), (tip, h * 0.5), (tip - w * 0.12, h * 0.5 - h * 0.08)]);
}

/// The start of a workflow of the later notation: a circle holding a small play triangle.
pub(super) fn start(p: &mut Pen, (w, h): (f64, f64)) {
    p.canvas(w, h);
    p.ellipse(Ink::Leaf, (w / 2.0, h / 2.0), w / 2.0, h / 2.0);
    glyph(p, Glyph::Play, (w / 2.0, h / 2.0), w * 0.5, Ink::Paper, Ink::Leaf);
}

/// The Enter (`true`) or the Exit point: a small circle with an arrow pointing in, or out. Its shaft runs from the left connection point through the middle one to the right one.
pub(super) fn endpoint(p: &mut Pen, (w, h): (f64, f64), enter: bool) {
    p.canvas(w, h);
    p.ellipse(if enter { Ink::Go } else { Ink::Stop }, (w / 2.0, h / 2.0), w / 2.0, h / 2.0);
    p.stroke(Ink::Paper, Some(1.5), &[(0.0, h / 2.0), (w, h / 2.0)]);
    let tip = if enter { w * 0.52 } else { w * 0.9 };
    p.flat(Ink::Paper, &[(tip - w * 0.28, h * 0.72), (tip, h * 0.5), (tip - w * 0.28, h * 0.28)]);
}
