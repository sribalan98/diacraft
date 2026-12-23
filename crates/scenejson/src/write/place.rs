//! Where a scene's elements stand: numbers as they are written, a text in its container, and an arrow's end in the box it is held to.
mod box_kind;

pub use box_kind::BoxKind;

use std::f64::consts::{FRAC_1_SQRT_2, TAU};

use super::{Align, VerticalAlign};
use crate::scene::Element;
use crate::setting::Setting;

/// What the source editor keeps free round a text in its container, px.
const PADDING: f64 = 5.;

/// A box on the page, px: its top left corner and its size before its turn, and the turn about its middle, radians clockwise as a person sees it.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Place {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub angle: f64,
}

/// A path as an element holds it: its first point, its points less that one, and the spread of them.
pub(super) struct Path {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub points: Vec<[f64; 2]>,
}

impl Place {
    /// The place as it is written: to a millionth of a pixel, the turn from 0 to less than a whole one.
    pub(super) fn written(self) -> Place {
        Place { x: px(self.x), y: px(self.y), width: px(self.width), height: px(self.height), angle: turn(self.angle) }
    }
}

/// A length or a position as it is written: to a millionth of a pixel, and never -0.
pub(super) fn px(n: f64) -> f64 {
    let rounded = (n * 1e6).round() / 1e6;
    // Past 2^53 millionths a number has no such digits to round.
    if rounded.is_finite() { rounded + 0. } else { n }
}

/// `n` within the range the reader takes; `usual` for what is no number.
pub(super) fn within(n: f64, [least, most]: [f64; 2], usual: f64) -> f64 {
    if n.is_nan() { usual } else { n.clamp(least, most) }
}

/// The width of a text as it is written: up to the next thousandth of a pixel, so that its lines still fit when the file is opened.
pub(super) fn px_up(n: f64) -> f64 {
    px((n * 1e3).ceil() / 1e3)
}

/// A turn as it is written: from 0 to less than a whole turn, with what is left of a rounding taken for no turn at all.
pub(super) fn turn(angle: f64) -> f64 {
    const NOTHING: f64 = 1e-9;
    let turn = angle.rem_euclid(TAU);
    if turn.is_finite() && (turn < NOTHING || TAU - turn < NOTHING) { 0. } else { turn }
}

/// The path through `points`; `None` for one of no point.
pub(super) fn path(points: &[[f64; 2]]) -> Option<Path> {
    let &[x, y] = points.first()?;
    let points: Vec<[f64; 2]> = points.iter().map(|[px_x, px_y]| [px(px_x - x), px(px_y - y)]).collect();
    let [width, height] = spread(&points);
    Some(Path { x: px(x), y: px(y), width: px(width), height: px(height), points })
}

/// How far `points` reach across and down.
pub(super) fn spread(points: &[[f64; 2]]) -> [f64; 2] {
    let mut low = [f64::INFINITY; 2];
    let mut high = [f64::NEG_INFINITY; 2];
    for point in points {
        for ((low, high), n) in low.iter_mut().zip(&mut high).zip(point) {
            (*low, *high) = (low.min(*n), high.max(*n));
        }
    }
    let [lx, ly] = low;
    let [hx, hy] = high;
    if points.is_empty() { [0., 0.] } else { [hx - lx, hy - ly] }
}

/// Whether the source editor would take a line or an arrow through `points` out when it opens the file, as one wider or taller than it draws.
pub fn is_too_long(points: &[[f64; 2]]) -> bool {
    const MOST: f64 = 75_000.;
    spread(points).into_iter().any(|side| side > MOST)
}

/// Whether the points lie so near each other that the source editor would take an arrow through them out when it opens the file.
pub fn is_a_dot(points: &[[f64; 2]]) -> bool {
    const LEAST: f64 = 0.1;
    spread(points).into_iter().all(|side| side <= LEAST)
}

/// The place of a text of `size` in the box element `held`: in the box less the padding, and in an ellipse or a diamond in the box that fits inside it, less the padding. The text of
/// a turned box turns with it: its middle goes round the middle of the box.
pub(super) fn inside(held: &Element, [width, height]: [f64; 2], align: Align, vertical: VerticalAlign) -> Place {
    let (wide, high) = match held.kind.as_str() {
        "ellipse" => ((held.width * FRAC_1_SQRT_2).round(), (held.height * FRAC_1_SQRT_2).round()),
        "diamond" => ((held.width / 2.).round(), (held.height / 2.).round()),
        _ => (held.width, held.height),
    };
    let (wide, high) = (wide - 2. * PADDING, high - 2. * PADDING);
    let (left, top) = (held.x + (held.width - wide) / 2., held.y + (held.height - high) / 2.);
    let across = match align {
        Align::Left => 0.,
        Align::Center => (wide - width) / 2.,
        Align::Right => wide - width,
    };
    let down = match vertical {
        VerticalAlign::Top => 0.,
        VerticalAlign::Middle => (high - height) / 2.,
        VerticalAlign::Bottom => high - height,
    };
    let (sin, cos) = held.angle.sin_cos();
    let middle = [held.x + held.width / 2., held.y + held.height / 2.];
    let (dx, dy) = (left + across + width / 2. - middle[0], top + down + height / 2. - middle[1]);
    let x = middle[0] + dx * cos - dy * sin - width / 2.;
    let y = middle[1] + dx * sin + dy * cos - height / 2.;
    Place { x, y, width, height, angle: held.angle }
}

/// The place `at` of the page as shares of the box of `held` before its turn.
pub(super) fn fixed_point(held: &Element, [x, y]: [f64; 2]) -> [f64; 2] {
    let (sin, cos) = held.angle.sin_cos();
    let (dx, dy) = (x - held.x - held.width / 2., y - held.y - held.height / 2.);
    let (across, down) = (dx * cos + dy * sin, dy * cos - dx * sin);
    [share(across, held.width), share(down, held.height)]
}

/// How far along a side of the length `side` a place is that lies `from_middle` from its middle.
fn share(from_middle: f64, side: f64) -> f64 {
    normal(if side > 0. { from_middle / side + 0.5 } else { 0.5 })
}

/// A share as the source editor holds it: within -10 to 10, to a millionth, and never the middle itself, which it reads as a little past it.
pub(super) fn normal(share: f64) -> f64 {
    const MIDDLE: f64 = 0.5;
    const BESIDE: f64 = 0.5001;
    let rounded = (share * 1e6).round() / 1e6 + 0.;
    if rounded.is_nan() || (rounded - MIDDLE).abs() < 0.0001 { BESIDE } else { rounded.clamp(-10., 10.) }
}

/// How far an arrow aimed at `held` stops from its box: 5 px and half the width of its line.
pub(super) fn gap(held: &Element) -> f64 {
    const CLEAR: f64 = 5.;
    let width = match held.stroke_width {
        Setting::Number(n) => n,
        _ => 0.,
    };
    px(CLEAR + width / 2.)
}

#[cfg(kani)]
#[path = "../../../../kani-tests/crates/scenejson/src/write/place/kani_proofs.rs"]
mod kani_proofs;
