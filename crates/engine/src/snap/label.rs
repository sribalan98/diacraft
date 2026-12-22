//! How a length or an angle drawn beside a mark is written (spec): the number with at most three places, trailing zeros and a bare point
//! dropped, a space, and the unit's short name with no point: "1 in", "25.4 mm", "33 deg". A length is shown in the page's **drawing units** (`paper × DrawingScale ÷
//! PageScale`) and in the unit the page's ruler counts in; an angle in degrees, signed, from just over -180 up to 180.
//!
//! Ours: no published image shows a number beside a guide, a gap or a size. The form follows what the status bar shows for a selected shape.

use diacraft_units::Unit;

/// A line to label, in the window's screen units: where it begins, where it ends and the size (width, height) of its label's text.
pub type Labelled = ((f64, f64), (f64, f64), (f64, f64));

/// A box in screen units: left, top, right, bottom.
type LabelBox = [f64; 4];

/// The unit a length is shown in, and its short name. A compound unit (`F_I`, `P_PT`) shows in its larger unit with decimals; a unit of the Measurement units list shows
/// in itself, with the short name of `crate::lengths`; its units include the typographic units and the units of time, a day being a drawing inch;
/// any other (the nautical mile, the implicit units) shows in inches (ours: the specification names no other).
fn shown_in(unit: Unit) -> (Unit, String) {
    match unit {
        Unit::FeetInches => (Unit::Foot, "ft".to_owned()),
        Unit::PicaPoints => (Unit::Pica, crate::lengths::short_name(Unit::Pica)),
        Unit::CiceroDidot => (Unit::Cicero, crate::lengths::short_name(Unit::Cicero)),
        listed if crate::lengths::measure_unit(listed).is_some() => (listed, crate::lengths::short_name(listed)),
        _ => (Unit::Inch, "in".to_owned()),
    }
}

/// A number with at most three places, rounded half away from zero, with no trailing zeros and no minus sign on a zero. A value of 1E12 or more is written with a
/// power of ten, as the window's fields write it. A number that is not finite is written "0".
fn number(v: f64) -> String {
    if !v.is_finite() {
        return "0".to_owned();
    }
    let rounded = (v * 1000.0).round() / 1000.0;
    // `+ 0.0` turns a minus zero into a zero.
    let rounded = if rounded.is_finite() { rounded + 0.0 } else { v };
    if rounded.abs() >= 1.0e12 { format!("{rounded:e}") } else { format!("{rounded}") }
}

/// A length of `paper_inches` on a page whose drawing is `k` times its paper, shown in the page's unit `unit`.
pub fn length(paper_inches: f64, k: f64, unit: Unit) -> String {
    let (unit, name) = shown_in(unit);
    let k = if k.is_finite() && k > 0.0 { k } else { 1.0 };
    format!("{} {name}", number(unit.from_internal(paper_inches * k)))
}

/// An angle in degrees, signed, from just over -180 up to 180: 330 is "-30 deg", a half turn "180 deg".
pub fn angle(degrees: f64) -> String {
    if !degrees.is_finite() {
        return "0 deg".to_owned();
    }
    let mut a = degrees.rem_euclid(360.0);
    if a > 180.0 {
        a -= 360.0;
    }
    format!("{} deg", number(a))
}

/// Where the labels of lines go so that none overlaps another or one of the boxes to `avoid` (`craft_snap::labels::place`): centred on its line when the line is long enough, else
/// slid along it, else beside it, farther out each time, in screen units, **for any direction the line runs in** (a gap of a turned row). The text is the window's to measure
/// and to draw; this says only where its box goes. One box a line (at most 32 lines are labelled and 64 boxes avoided: a line past them has none, and the boxes are in the
/// order of the lines that have one).
pub fn place(lines: &[Labelled], avoid: &[LabelBox]) -> Vec<LabelBox> {
    let to_point = |p: (f64, f64)| kurbo::Point::new(p.0, p.1);
    let lines: Vec<craft_snap::labels::Labelled> =
        lines.iter().map(|(a, b, size)| (to_point(*a), to_point(*b), kurbo::Size::new(size.0, size.1))).collect();
    let avoid: Vec<kurbo::Rect> = avoid.iter().map(|b| kurbo::Rect::new(b[0], b[1], b[2], b[3])).collect();
    craft_snap::labels::place(&lines, &avoid).into_iter().map(|r| [r.x0, r.y0, r.x1, r.y1]).collect()
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/engine/src/snap/label/tests.rs"]
mod tests;
