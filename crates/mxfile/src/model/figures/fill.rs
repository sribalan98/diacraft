//! Fill, line and shadow: the cells that paint a shape, from the colours its style resolves to.
//!
//! * **Fill**: a colour gives `FillForegnd` and `FillPattern` 1, no colour `FillPattern` 0; `fillOpacity` and `opacity` give `FillForegndTrans`; a `gradientColor` gives a
//!   linear gradient from the fill colour to it, in the direction `gradientDirection` names (`south`, top to bottom, by default), as the cells `FillGradientEnabled`, `FillGradientDir` 0,
//!   `FillGradientAngle` and two rows of `FillGradient`. **A colour's own opacity** (`#rrggbbaa`, `rgba()`) is part of it: it is drawn with it, as a browser draws it, which does
//!   not say, and the transparency the cell holds is the share of it that is left.
//! * **Line**: a colour gives `LineColor` and a `LinePattern` (1 for solid, a dash for `dashed=1`), no colour `LinePattern` 0; `strokeWidth` gives `LineWeight`;
//!   `strokeOpacity` and `opacity` give `LineColorTrans`.
//! * **Shadow**: `shadow=1`, or the page's, gives a black shadow at a quarter's opacity offset 2 px right and 3 px down, which the model draws offset and not blurred.

use std::sync::Arc;

use diacraft_doc::{Cell, Row, Section, Sheet};

use crate::style::{Colour, Direction, Key, Paints, SHADOW_COLOUR, SHADOW_OFFSET, SHADOW_OPACITY, Style};

/// What a shape's paint came to: whether it has a fill and whether it has a line, which the outlines are marked with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::model) struct Look {
    pub(in crate::model) fill: bool,
    pub(in crate::model) line: bool,
}

/// What the paint of a shape depends on beside its style.
#[derive(Clone, Copy, Debug, Default)]
pub(in crate::model) struct Opts {
    /// The page's `shadow="1"`: every shape of it has a shadow.
    pub(in crate::model) page_shadow: bool,
    /// A `waypoint`: a disc filled with the line colour.
    pub(in crate::model) dot: bool,
}

/// The transparency of a part that has the opacity `f` of its own and the opacity `o` of the shape, both in percent: `1 - f/100 * o/100`, within 0 to 1 for every input,
/// and 0 for one that is no number.
pub fn transparency(f: f64, o: f64) -> f64 {
    let t = 1.0 - (f / 100.0) * (o / 100.0);
    if t.is_finite() { t.clamp(0.0, 1.0) } else { 0.0 }
}

/// The `LinePattern` of a `dashPattern` of two numbers, the lengths of a mark and a gap in line widths: 10 (close dot) when the mark is at most 1 and the gap at most 3, else 3
/// (dot) when the mark is at most 1, else 9 (close dash, 3 and 3) when both are at most 4, else 2 (dash, 7 and 5). The tests run in that order.
pub fn dash_code(a: f64, b: f64) -> u8 {
    if a <= 1.0 && b <= 3.0 {
        10
    } else if a <= 1.0 {
        3
    } else if a <= 4.0 && b <= 4.0 {
        9
    } else {
        2
    }
}

/// The `LinePattern` of a shape with a line: 1 for a solid one; for `dashed=1` 9 when no pattern is given (draw.io's `3 3`), the code of two numbers, 11 for four numbers
/// whose second mark is at most 1 when every number is at most 4 (else 4), and 2 for any other pattern.
fn line_pattern(style: &Style) -> u8 {
    if !style.flag(Key::Dashed) {
        return 1;
    }
    match style.dash_pattern() {
        None => 9,
        Some(pattern) => match pattern.as_slice() {
            [a, b] => dash_code(*a, *b),
            [a, b, c, d] if *c <= 1.0 => {
                if [a, b, c, d].iter().all(|n| **n <= 4.0) {
                    11
                } else {
                    4
                }
            }
            _ => 2,
        },
    }
}

/// `a` of a colour as the share of opacity it leaves: the transparency `t` given, less what the colour's own opacity takes.
pub(in crate::model) fn with_alpha(t: f64, a: u8) -> f64 {
    if a == 255 { t } else { 1.0 - (1.0 - t) * f64::from(a) / 255.0 }
}

/// The percent a style key holds, 100 when it holds none.
fn percent(style: &Style, key: Key) -> f64 {
    style.num(key).unwrap_or(100.0)
}

/// The degrees of a linear gradient's direction (the angle grows clockwise on the page, so 90 runs top to bottom with the first stop at the top).
fn degrees(direction: Direction) -> f64 {
    match direction {
        Direction::South => 90.0,
        Direction::North => 270.0,
        Direction::East => 0.0,
        Direction::West => 180.0,
    }
}

/// The two rows of a gradient's stops: the fill colour at 0 and the gradient colour at 1.
fn stops(from: Colour, to: Colour, style: &Style) -> Arc<Section> {
    let mut section = Section::new("FillGradient", None);
    let base = transparency(percent(style, Key::FillOpacity), percent(style, Key::Opacity));
    for (ix, (colour, at)) in [(from, 0.0), (to, 1.0)].into_iter().enumerate() {
        let trans = with_alpha(base, colour.a);
        let mut cells = vec![("GradientStopColor", Cell::text_constant(&colour.to_hex()))];
        if trans > 0.0 {
            cells.push(("GradientStopColorTrans", Cell::number(trans)));
        }
        cells.push(("GradientStopPosition", Cell::number(at)));
        section.rows.push(Row::indexed(u32::try_from(ix).unwrap_or(0), None, cells));
    }
    Arc::new(section)
}

/// The cells of a fill, and of a gradient when there is one.
fn fill(sheet: &mut Sheet, style: &Style, paints: &Paints, fill: Option<Colour>) {
    let Some(colour) = fill else {
        sheet.cells.put("FillPattern", Cell::number(0.0));
        return;
    };
    sheet.cells.put("FillPattern", Cell::number(1.0));
    sheet.cells.put("FillForegnd", Cell::text_constant(&colour.to_hex()));
    let trans = with_alpha(transparency(percent(style, Key::FillOpacity), percent(style, Key::Opacity)), colour.a);
    if trans > 0.0 {
        sheet.cells.put("FillForegndTrans", Cell::number(trans));
    }
    if let Some(to) = paints.gradient {
        sheet.cells.put("FillGradientEnabled", Cell::number(1.0));
        sheet.cells.put("FillGradientDir", Cell::number(0.0));
        sheet.cells.put("FillGradientAngle", Cell::angle(degrees(style.gradient_direction()).to_radians()));
        sheet.sections.push(stops(colour, to, style));
    }
}

/// The cells of a line.
pub(in crate::model) fn line(sheet: &mut Sheet, style: &Style, stroke: Option<Colour>) {
    sheet.cells.put("LineWeight", Cell::inches(style.stroke_width().max(0.0) / 100.0));
    let Some(colour) = stroke else {
        sheet.cells.put("LinePattern", Cell::number(0.0));
        return;
    };
    sheet.cells.put("LinePattern", Cell::number(f64::from(line_pattern(style))));
    sheet.cells.put("LineColor", Cell::text_constant(&colour.to_hex()));
    let trans = with_alpha(transparency(percent(style, Key::StrokeOpacity), percent(style, Key::Opacity)), colour.a);
    if trans > 0.0 {
        sheet.cells.put("LineColorTrans", Cell::number(trans));
    }
}

/// The cells of a shadow: black at a quarter's opacity, 2 px right and 3 px down (the model's y is up).
fn shadow(sheet: &mut Sheet) {
    sheet.cells.put("ShdwPattern", Cell::number(1.0));
    sheet.cells.put("ShapeShdwType", Cell::number(1.0));
    sheet.cells.put("ShdwForegnd", Cell::text_constant(&SHADOW_COLOUR.to_hex()));
    sheet.cells.put("ShdwForegndTrans", Cell::number(1.0 - SHADOW_OPACITY));
    sheet.cells.put("ShapeShdwOffsetX", Cell::inches(SHADOW_OFFSET.0 / 100.0));
    sheet.cells.put("ShapeShdwOffsetY", Cell::inches(-SHADOW_OFFSET.1 / 100.0));
}

/// Writes the paint of a shape into `sheet` and says what it has.
pub(in crate::model) fn write(sheet: &mut Sheet, style: &Style, paints: &Paints, opts: Opts) -> Look {
    // A waypoint is filled with the line colour.
    let fill_colour = if opts.dot { paints.stroke } else { paints.fill };
    fill(sheet, style, paints, fill_colour);
    line(sheet, style, paints.stroke);
    if style.flag(Key::Shadow) || opts.page_shadow {
        shadow(sheet);
    }
    Look { fill: fill_colour.is_some(), line: paints.stroke.is_some() }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/mxfile/src/model/figures/fill/tests.rs"]
mod tests;
