//! **The stand-in of a `draw:gradient`** (LibreOffice measured): the cells DiaCraft draws another
//! program's gradient with ([`stand_in`]), made once, when the definition is read, and shared by every style that names it. The definition and the
//! fill that names it are held as written (`odfdoc.rs`, `held.rs`), so nothing here is written back: this is what DiaCraft **draws**.
//!
//! The colours run along a ramp of places 0 to 1 ([`ramp_of`]), each scaled toward black by its intensity, and `draw:border` is a band of the start
//! colour. A layout with a centre is taken to the nearest of DiaCraft's origins ([`dir_of`]), and the rows' places are divided by the writer's own
//! ratio of the two programs' sizes from that origin (`write::fx::lo_scale_of`). **What DiaCraft cannot draw** stays a difference: bands of an
//! ellipse, a square or a rectangle that keep the gap between their sides, a circle on a box that is not square, the turn of a layout that has a
//! centre, and a centre between DiaCraft's origins. More than [`MOST_ROWS`] rows are drawn from ten places evenly along the gradient.

use diacraft_container::xml::El;
use diacraft_sort::SharedSort as _;

use crate::error::OdgError;
use crate::read::values::names::{LOEXT_URI, Names, Ns};
use crate::read::values::units;
use crate::read::{Reader, values};
use crate::write::styling::fx::lo_scale_of;

/// The most rows of `FillGradient` DiaCraft draws (only the first ten count).
pub(crate) const MOST_ROWS: usize = 10;

/// The most `loext:gradient-stop` children of one definition the reader reads; those after them are left in the definition, which is held whole, and counted as kept.
pub(crate) const MOST_STOPS_READ: usize = 256;

/// The six layouts of `draw:style` (ODF 1.4 Part 3 §19.218.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Layout {
    Linear,
    Axial,
    Radial,
    Ellipsoid,
    Square,
    Rectangular,
}

/// A `draw:gradient` as the file says it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Definition {
    pub layout: Layout,
    pub start: Option<[u8; 3]>,
    pub end: Option<[u8; 3]>,
    /// Percentages, 100 when absent.
    pub start_intensity: f64,
    pub end_intensity: f64,
    /// `draw:border`, a percentage, 0 when absent.
    pub border: f64,
    /// `draw:angle` in degrees, 0 when absent.
    pub angle: f64,
    /// `draw:cx` and `draw:cy`, percentages from the top left, 0 when absent.
    pub cx: f64,
    pub cy: f64,
    /// The `loext:gradient-stop` children read: place and colour, sorted by place (stable).
    pub stops: Vec<(f64, [u8; 3])>,
}

/// The cells the reader gives a fill of the gradient: `FillGradientDir`, `FillGradientAngle` (radians, for the layouts that have one) and the rows of `FillGradient`, each a colour and a
/// place from 0 to 1, rising, at most [`MOST_ROWS`].
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct StandIn {
    pub dir: u8,
    pub angle: Option<f64>,
    pub stops: Vec<([u8; 3], f64)>,
}

/// A colour of the ramp, its channels as numbers so that a blend is rounded once.
type Rgb = [f64; 3];

impl Layout {
    /// The layout `draw:style` names: `linear` when it is absent (measured: LibreOffice draws a definition with no `draw:style` as a linear one), `None` for a word the standard does not have.
    pub(crate) fn of(text: Option<&str>) -> Option<Layout> {
        Some(match text {
            None | Some("linear") => Layout::Linear,
            Some("axial") => Layout::Axial,
            Some("radial") => Layout::Radial,
            Some("ellipsoid") => Layout::Ellipsoid,
            Some("square") => Layout::Square,
            Some("rectangular") => Layout::Rectangular,
            Some(_) => return None,
        })
    }
}

/// The place of a stop, `svg:offset`: a number, as LibreOffice writes it, **not cut to 0 to 1** (measured: a stop at -0.5 or 1.5 is drawn where it is, the ramp crossing 0 and 1 between
/// stops), and a number followed by `%` as the number itself (measured: LibreOffice 26.8.2.2 draws `25%` at the place 25, not 0.25).
fn offset(text: &str) -> Option<f64> {
    units::number_any(text.strip_suffix('%').unwrap_or(text))
}

/// **The `loext:gradient-stop` children of a `draw:gradient`** (LibreOffice's form of a gradient of more than two colours), in the order of their places (a stable sort, so
/// that two stops at one place are a hard edge in the order written). A stop is read when it is in LibreOffice's namespace, has a place and a colour `loext:color-value` of the type `rgb` (or
/// of no type); any other is left in the definition, which is held whole, and counted as kept (measured: LibreOffice draws neither a stop of the type `theme` nor one with no colour). Past
/// [`MOST_STOPS_READ`] stops the rest are kept the same way. Each stop read is charged as an item before it is stored.
pub(crate) fn read_stops<'t>(r: &mut Reader, names: &mut Names<'t>, el: &'t El) -> Result<Vec<(f64, [u8; 3])>, OdgError> {
    let mut stops: Vec<(f64, [u8; 3])> = Vec::new();
    for child in el.elements() {
        r.saw_element();
        let mark = names.enter(child);
        if names.element(child) == (Ns::Other, "gradient-stop") && names.uri_of(&child.name) == Some(LOEXT_URI) {
            let attrs = names.attrs(child);
            r.saw_attrs(attrs.len());
            let loext = |local: &str| {
                attrs.iter().find(|a| a.ns == Ns::Other && a.local == local && names.uri_of(a.name) == Some(LOEXT_URI)).map(|a| a.value)
            };
            let place = attrs.peek(Ns::Svg, "offset").and_then(offset);
            let colour = loext("color-type").is_none_or(|t| t == "rgb").then(|| loext("color-value").and_then(units::rgb)).flatten();
            match (place, colour) {
                (Some(at), Some(c)) if stops.len() < MOST_STOPS_READ => {
                    r.take_items(1)?;
                    stops.push((at, c));
                }
                _ => r.keep("gradient_stop"),
            }
        }
        names.leave(mark);
    }
    stops.shared_sort_by(|a, b| a.0.total_cmp(&b.0));
    Ok(stops)
}

fn rgb_of(c: [u8; 3]) -> Rgb {
    [f64::from(c[0]), f64::from(c[1]), f64::from(c[2])]
}

/// A channel rounded to a byte.
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a finite channel is rounded and clamped to 0 to 255")]
fn byte(v: f64) -> u8 {
    if v.is_finite() { v.round().clamp(0.0, 255.0) as u8 } else { 0 }
}

/// The colour a list of (place, colour), sorted by place, has at `x`: the first colour before the first place, the last after the last, and the straight blend between two (the later of two
/// stops at one place starts the next span, so they are a hard edge).
fn colour_at(list: &[(f64, Rgb)], x: f64) -> Rgb {
    let (Some(first), Some(last)) = (list.first(), list.last()) else { return [0.0; 3] };
    if x <= first.0 {
        return first.1;
    }
    if x >= last.0 {
        return last.1;
    }
    for pair in list.windows(2) {
        if let [(a, ca), (b, cb)] = pair
            && *a <= x
            && x < *b
        {
            let share = (x - a) / (b - a);
            return [ca[0] + (cb[0] - ca[0]) * share, ca[1] + (cb[1] - ca[1]) * share, ca[2] + (cb[2] - ca[2]) * share];
        }
    }
    last.1
}

/// Where a centre percentage is, by thirds: 0 for the near edge, 1 for the middle, 2 for the far edge.
pub(crate) fn third(percent: f64) -> u8 {
    if percent < 25.0 {
        0
    } else if percent > 75.0 {
        2
    } else {
        // The middle third, and a number that is no number (the reader gives none: a percentage is a decimal).
        1
    }
}

/// `FillGradientDir` for a layout with a centre at (`cx`, `cy`) percent of the box from its top left, taken to the nearest of the origins: each
/// of `cx` and `cy` read as 0, 50 or 100 % by thirds, a corner or the centre, and the middle of the top or bottom edge as a radial layout (DiaCraft
/// has no rectangular one there); the middle of the left or right edge, which DiaCraft has no layout from, as the centre.
pub(crate) fn dir_of(layout: Layout, cx: f64, cy: f64) -> u8 {
    let rectangular = matches!(layout, Layout::Square | Layout::Rectangular);
    match (third(cx), third(cy), rectangular) {
        (1, 1, false) | (0 | 2, 1, false) => 3,
        (1, 1, true) | (0 | 2, 1, true) => 10,
        (1, 2, _) => 4,
        (1, 0, _) => 5,
        (0, 0, false) => 7,
        (2, 0, false) => 6,
        (0, 2, false) => 2,
        (2, 2, false) => 1,
        (0, 0, true) => 12,
        (2, 0, true) => 11,
        (0, 2, true) => 9,
        _ => 8,
    }
}

/// `FillGradientAngle` for a `draw:angle` of `degrees`: 90 degrees less it, from 0 up to a whole turn, in radians.
pub(crate) fn angle_of(degrees: f64) -> f64 {
    let turned = (90.0 - degrees).rem_euclid(360.0);
    // `rem_euclid` of a number just under 0 may round up to the whole turn itself.
    let turned = if turned.is_finite() && turned < 360.0 { turned } else { 0.0 };
    turned.to_radians()
}

/// The ramp of the definition: its stops (or the two colours), each scaled by its intensity, cut to the places 0 to 1 with a stop at each (the colour there).
fn ramp_of(d: &Definition) -> Vec<(f64, Rgb)> {
    let black = [0u8; 3];
    let raw: Vec<(f64, [u8; 3])> =
        if d.stops.is_empty() { vec![(0.0, d.start.unwrap_or(black)), (1.0, d.end.unwrap_or(black))] } else { d.stops.clone() };
    let (si, ei) = ((d.start_intensity / 100.0).clamp(0.0, 1.0), (d.end_intensity / 100.0).clamp(0.0, 1.0));
    let scaled: Vec<(f64, Rgb)> = raw
        .iter()
        .map(|(o, c)| {
            let k = si + (ei - si) * o.clamp(0.0, 1.0);
            let c = rgb_of(*c);
            (*o, [c[0] * k, c[1] * k, c[2] * k])
        })
        .collect();
    let mut ramp: Vec<(f64, Rgb)> = Vec::with_capacity(scaled.len() + 2);
    if scaled.first().is_none_or(|(o, _)| *o != 0.0) {
        ramp.push((0.0, colour_at(&scaled, 0.0)));
    }
    ramp.extend(scaled.iter().filter(|(o, _)| (0.0..=1.0).contains(o)).copied());
    if scaled.last().is_none_or(|(o, _)| *o != 1.0) {
        ramp.push((1.0, colour_at(&scaled, 1.0)));
    }
    ramp
}

/// The stand-in of a definition: the direction, the angle and the rows of the table for its layout, each row's place divided by the writer's ratio
/// *k* from the layout's origin (`write::fx::lo_scale_of`: 2 from a corner, 1.58 from an edge's middle, 1 from the centre).
pub(crate) fn stand_in(d: &Definition) -> StandIn {
    let b = (d.border / 100.0).clamp(0.0, 1.0);
    let ramp = ramp_of(d);
    let (dir, angle, mut rows): (u8, Option<f64>, Vec<(f64, Rgb)>) = match d.layout {
        Layout::Linear => (0, Some(angle_of(d.angle)), ramp.iter().map(|(o, c)| (b + o * (1.0 - b), *c)).collect()),
        Layout::Axial => {
            // From one edge to the axis, then from the axis to the other edge: the stop on the axis once.
            let half = |o: f64| 0.5 * o * (1.0 - b);
            let mut rows: Vec<(f64, Rgb)> = ramp.iter().rev().map(|(o, c)| (0.5 - half(*o), *c)).collect();
            rows.extend(ramp.iter().skip(1).map(|(o, c)| (0.5 + half(*o), *c)));
            (0, Some(angle_of(d.angle)), rows)
        }
        Layout::Radial | Layout::Ellipsoid | Layout::Square | Layout::Rectangular => {
            let dir = dir_of(d.layout, d.cx, d.cy);
            let k = lo_scale_of(dir);
            let r = |o: f64| if d.layout == Layout::Radial { (1.0 - b) - o * (1.0 - b) * (1.0 - b) } else { (1.0 - b) * (1.0 - o) };
            (dir, None, ramp.iter().rev().map(|(o, c)| (r(*o) / k, *c)).collect())
        }
    };
    // The rows run from DiaCraft's place 0 to 1, the colour of each end held to it (the start colour's border, the radial core).
    if let Some(&(at, c)) = rows.first()
        && at > 0.0
    {
        rows.insert(0, (0.0, c));
    }
    if let Some(&(at, c)) = rows.last()
        && at < 1.0
    {
        rows.push((1.0, c));
    }
    StandIn { dir, angle, stops: thin(rows) }
}

/// At most [`MOST_ROWS`] rows: the rows without the two that only hold an end, when that is enough, or else the colours at ten places evenly from 0 to 1.
#[expect(clippy::cast_precision_loss, reason = "MOST_ROWS is 10, so the count and indices are exact in f64")]
fn thin(rows: Vec<(f64, Rgb)>) -> Vec<([u8; 3], f64)> {
    let out =
        |list: &[(f64, Rgb)]| list.iter().map(|(at, c)| ([byte(c[0]), byte(c[1]), byte(c[2])], values::cells::round9(at.clamp(0.0, 1.0)))).collect();
    if rows.len() <= MOST_ROWS {
        return out(&rows);
    }
    // An end held by a row of its own is held by the renderer as well: the first row at 0 with the next one's colour after it, and the last at 1 with the one before's.
    let held_first = matches!(rows.as_slice(), [(at, c), (next, nc), ..] if *at == 0.0 && *next > 0.0 && c == nc);
    let held_last = matches!(rows.as_slice(), [.., (before, bc), (at, c)] if *at == 1.0 && *before < 1.0 && c == bc);
    let (from, to) = (usize::from(held_first), rows.len().saturating_sub(usize::from(held_last)));
    let inner: Vec<(f64, Rgb)> = rows.get(from..to).map(<[(f64, Rgb)]>::to_vec).unwrap_or_default();
    if inner.len() <= MOST_ROWS {
        return out(&inner);
    }
    let last = (MOST_ROWS - 1) as f64;
    let sampled: Vec<(f64, Rgb)> = (0..MOST_ROWS).map(|i| i as f64 / last).map(|at| (at, colour_at(&rows, at))).collect();
    out(&sampled)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/read/styling/gradient/tests.rs"]
mod tests;
